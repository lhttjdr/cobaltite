//! `cobaltite test`: the test runner of the Micro Focus Unit Testing Framework, as mfurun of
//! GUID-E3D17BF8 (Visual COBOL 11.0), for the interpreter, and with `--compiled` for the native
//! program which `cobaltite compile` makes. The test suite is the first program of
//! the first source, its test cases the entry points whose names begin with MFUT_ (GUID-E6B7EBE0),
//! and each test case runs in a machine of its own, as -isolate:true and -process:separate, the
//! defaults, have it.
//!
//! What none of the pages tells is refused, with the error code of "feature not available"
//! (GUID-C5A44CCA): the Status line of a test case which failed, the `<failure>` element of its
//! JUnit report, and the name of a JUnit report without -junit-packname. These were looked for in
//! the pages of Visual COBOL and Enterprise Developer 5.0 to 11.0 (Japanese), in the tutorials
//! CBVCEL00_1100_NAUT and CBVCEL00_1100_01_JVUT, and in the English pages of 7.0 to 12.0 on
//! docs.rocketsoftware.com (docs/evidence/micro-focus.md, "the reports of a failed MFUnit test case").
//!
//! With `--coverage` or `COBALTITE_COVERAGE` each test case is counted in a session of its name
//! (docs/execution/coverage.md, "Unit tests"), which is Cobaltite's own.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::Instant;

use cobaltite_interp::{run_entries, run_entries_counted, Came, Coverage, Failure, World};

use crate::coverage::Agent;
use crate::json::{self, Sink};
use crate::run::{lowered_suite, Lowered};
use crate::targets::{self, Made};
use crate::terminal::complain;

/// The options of the runner (GUID-E3D17BF8), without the dash and the value.
const RUNNER: &[&str] = &[
    "testcase", "ignore-options-in-mfu", "ignore-return-code", "verbose", "process", "isolate", "report", "generate-flist",
    "reportfile", "junit-packname", "generate-app-exe-ep", "application-exe", "outdir", "trait", "jenkins-ci",
    "diagnostics-color", "silk-central", "jit", "debugbreak", "debugstart", "csv-line-filter", "generate-csv-snippet",
    "generate-mfu", "high-res-timer", "shortcuts",
];

// The error codes of the runner (GUID-C5A44CCA).
const ONE_OR_MORE_ERRORS: u8 = 1;
const INVALID_ARGUMENT: u8 = 32;
const NO_FIXTURE: u8 = 34;
const NO_TEST_CASE: u8 = 35;
const NOT_LOADED: u8 = 36;
const CANNOT_CREATE: u8 = 38;
const NOT_AVAILABLE: u8 = 42;

/// The prefixes of the entry points (GUID-E6B7EBE0, the level-78 constants of mfunit.cpy).
const TEST: &str = "MFUT_";
const SETUP: &str = "MFUS_";
const TEARDOWN: &str = "MFUE_";
/// Those of what `cobaltite test` does not do: metadata, data-driven tests, and the global ones.
const OTHERS: &[(&str, &str)] = &[
    ("MFUM_", "the metadata of a test case"),
    ("MFUDS_", "the set-up of a data-driven test"),
    ("MFUDE_", "the teardown of a data-driven test"),
    ("MFUGM_", "global metadata"),
    ("MFUGA_", "global command line arguments"),
];

/// Ends the command with an error code of the runner.
struct Stop(u8);

/// Whether a file is in the current folder.
fn is_here(file: &Path) -> bool {
    let folder = file.parent().filter(|p| !p.as_os_str().is_empty()).unwrap_or(Path::new("."));
    match (folder.canonicalize(), std::env::current_dir().and_then(|d| d.canonicalize())) {
        (Ok(a), Ok(b)) => a == b,
        _ => false,
    }
}

fn stop(code: u8, text: &str) -> Stop {
    complain(text);
    Stop(code)
}

/// The options of the runner which were given.
struct Runner {
    test_cases: Option<Vec<String>>,
    ignore_return_code: bool,
    verbose: bool,
    printfile: bool,
    junit: bool,
    report_file: Option<String>,
    outdir: Option<PathBuf>,
    package: Option<String>,
    /// Whether the test suite is compiled, and each test case run as a process of its own.
    compiled: bool,
    /// Whether the test suite is translated to Java, and each test case run in a JVM of its own.
    java: bool,
    /// With `--json`: what file names are made relative to. The outcome is then one JSON document
    /// (docs/using/json.md), and what the test cases display goes into it.
    json: Option<json::Paths>,
}

impl Runner {
    /// Takes the options of the runner out of `args`, and leaves those of Cobaltite.
    fn take(args: &[String]) -> Result<(Runner, Vec<String>), Stop> {
        let mut r = Runner { test_cases: None, ignore_return_code: false, verbose: true, printfile: true, junit: false, report_file: None, outdir: None, package: None, compiled: false, java: false, json: None };
        let mut rest = Vec::new();
        for (i, a) in args.iter().enumerate() {
            if a == "--" {
                rest.extend_from_slice(&args[i..]);
                break;
            }
            if a == "--compiled" {
                r.compiled = true;
                continue;
            }
            if a == "--java" {
                r.java = true;
                continue;
            }
            // The project is not known yet; see `test`.
            if a == "--json" {
                r.json = Some(json::Paths::new(None));
                continue;
            }
            let Some((name, value)) = a.strip_prefix('-').filter(|n| !n.starts_with('-')).map(|n| n.split_once(':').map_or((n, None), |(n, v)| (n, Some(v)))) else {
                rest.push(a.clone());
                continue;
            };
            if !RUNNER.contains(&name) {
                rest.push(a.clone());
                continue;
            }
            r.option(name, value)?;
        }
        Ok((r, rest))
    }

    fn option(&mut self, name: &str, value: Option<&str>) -> Result<(), Stop> {
        let invalid = |what: &str| stop(INVALID_ARGUMENT, &format!("-{name}: {what}"));
        let truth = || match value {
            None | Some("true") => Ok(true),
            Some("false") => Ok(false),
            Some(v) => Err(invalid(&format!("{v} is neither true nor false"))),
        };
        let text = || value.filter(|v| !v.is_empty()).map(str::to_string).ok_or_else(|| invalid("needs a value after the colon"));
        match name {
            "testcase" => {
                let v = text()?;
                if v.starts_with('@') {
                    return Err(stop(NOT_AVAILABLE, "not supported: -testcase:@file, as no page tells how the test cases are written in the file (GUID-E3D17BF8)"));
                }
                let names: Vec<String> = v.split(',').map(|n| n.trim().to_string()).collect();
                if names.iter().any(String::is_empty) {
                    return Err(invalid("a test case without a name"));
                }
                self.test_cases.get_or_insert_with(Vec::new).extend(names);
            }
            "ignore-return-code" => self.ignore_return_code = truth()?,
            "verbose" => self.verbose = truth()?,
            "process" => match value {
                Some("separate") => {}
                Some("single") => return Err(stop(NOT_AVAILABLE, "not supported: -process:single, as no page tells what the test cases then share; each test case runs as if in a process of its own (GUID-E3D17BF8)")),
                _ => return Err(invalid("is single or separate")),
            },
            "isolate" => {
                if !truth()? {
                    return Err(stop(NOT_AVAILABLE, "not supported: -isolate:false, as no page tells which resources the test cases then share (GUID-E3D17BF8)"));
                }
            }
            "report" => match value {
                Some("printfile") => self.printfile = true,
                Some("noprintfile") => self.printfile = false,
                Some("junit") => self.junit = true,
                Some("nojunit") => self.junit = false,
                Some(v @ ("markdown" | "timings-csv")) => return Err(stop(NOT_AVAILABLE, &format!("not supported: -report:{v}, as no page shows what the file has (GUID-E3D17BF8)"))),
                _ => return Err(invalid("is printfile, noprintfile, junit or nojunit")),
            },
            "reportfile" => self.report_file = Some(text()?),
            "outdir" => self.outdir = Some(PathBuf::from(text()?)),
            "junit-packname" => self.package = Some(text()?),
            other => return Err(stop(NOT_AVAILABLE, &format!("not supported: -{other} of the test runner (GUID-E3D17BF8), which `cobaltite test` does not do"))),
        }
        Ok(())
    }

    /// As the Options line of the report shows them (GUID-F0EE10E3).
    fn shown(&self) -> String {
        format!("verbose={},process=separate,junit={},printfile={}", self.verbose, self.junit, self.printfile)
    }
}

/// A test case, and the entry points which are called for it, in this order.
struct TestCase {
    name: String,
    /// Whether the program itself is the test case, as MFUT_DATECHK of GUID-03EA7C79.
    is_program: bool,
    setup: Option<String>,
    teardown: Option<String>,
}

impl TestCase {
    fn entries(&self) -> Vec<&str> {
        let test = (!self.is_program).then_some(self.name.as_str());
        self.setup.as_deref().into_iter().chain(test).chain(self.teardown.as_deref()).collect()
    }

    /// Of the calls in [`cobaltite_interp::Called::came`], which is the test case.
    fn index(&self) -> usize {
        if self.is_program {
            0
        } else {
            1 + self.setup.is_some() as usize
        }
    }
}

/// What a name with one of the prefixes is, if it has one.
fn prefix_of(name: &str) -> Option<&'static str> {
    let upper = name.to_uppercase();
    let all = [TEST, SETUP, TEARDOWN].into_iter().chain(OTHERS.iter().map(|(p, _)| *p));
    let prefix = all.into_iter().find(|p| upper.starts_with(p))?;
    Some(prefix)
}

/// The test cases of the first program, in the order of the source.
fn test_cases(all: &Lowered) -> Result<Vec<TestCase>, Stop> {
    let refuse = |text: String| stop(NOT_AVAILABLE, &format!("not supported: {text}"));
    for p in all.programs.iter().skip(1).filter(|p| p.parent.is_none()) {
        if let Some(name) = std::iter::once(&p.name).chain(p.entries.iter().map(|e| &e.name)).find(|n| prefix_of(n).is_some()) {
            return Err(refuse(format!("{name} in {}, which is not the first program, the test suite; no page tells whether the runner looks in other programs", p.name)));
        }
    }
    let suite = &all.programs[0];
    let mut names = Vec::new();
    for name in &suite.entries {
        let name = &name.name;
        let Some(prefix) = prefix_of(name) else { continue };
        if !name.starts_with(prefix) {
            return Err(refuse(format!("ENTRY {name}, whose prefix is not in capitals as {prefix} of mfunit.cpy is; no page tells whether the runner takes it (GUID-E6B7EBE0)")));
        }
        if let Some((_, what)) = OTHERS.iter().find(|(p, _)| *p == prefix) {
            return Err(refuse(format!("ENTRY {name}, {what} (GUID-E6B7EBE0), which `cobaltite test` does not run")));
        }
        names.push((prefix, name.as_str()));
    }
    let named = |prefix: &str, test: &str| names.iter().find(|(p, n)| *p == prefix && n[p.len()..] == test[TEST.len()..]).map(|(_, n)| n.to_string());
    if prefix_of(&suite.name) == Some(TEST) && suite.name.starts_with(TEST) {
        // The program is the test case (GUID-03EA7C79).
        if let Some((_, name)) = names.first() {
            return Err(refuse(format!("ENTRY {name} in {}, a program which is a test case itself; no page tells what the runner does with it", suite.name)));
        }
        return Ok(vec![TestCase { name: suite.name.clone(), is_program: true, setup: None, teardown: None }]);
    }
    let mut cases = Vec::new();
    for (prefix, name) in &names {
        let test = format!("{TEST}{}", &name[prefix.len()..]);
        if *prefix != TEST {
            if !names.iter().any(|(p, n)| *p == TEST && *n == test) {
                return Err(refuse(format!("ENTRY {name} without ENTRY {test}; no page tells what the runner does with a set-up or teardown of no test case (GUID-E6B7EBE0)")));
            }
            continue;
        }
        cases.push(TestCase { name: name.to_string(), is_program: false, setup: named(SETUP, name), teardown: named(TEARDOWN, name) });
    }
    Ok(cases)
}

/// How a test case ended.
enum Outcome {
    /// With this RETURN-CODE (GUID-338FFB06).
    Passed(i32),
    /// With this RETURN-CODE, and the messages of the unit test routines (GUID-338FFB06).
    Failed(i32, Vec<String>),
    /// A run-time error, as Cobaltite tells it.
    Errored(String),
}

struct Ran {
    case: TestCase,
    outcome: Outcome,
    millis: u128,
    started: cobaltite_runtime::functions::Now,
    /// For `--json`: the error, with where it is if the interpreter ran the test case, and what
    /// the test case displayed, and displayed upon SYSERR.
    error: Option<serde_json::Value>,
    output: Vec<u8>,
    errors: Vec<u8>,
    /// For `--json`: the points of behaviour no manual settles which the test case reached and a
    /// level accepted, as in the document of run; null when it ran as a process of its own, whose
    /// warnings are in `errors`.
    unspecified: serde_json::Value,
    /// The warnings which only the run could give, for the document.
    told: Vec<serde_json::Value>,
}

/// What came of the calls of a test case, as [`cobaltite_interp::Called`] has it, however it ran.
struct Calls {
    came: Vec<Came>,
    /// What went wrong, as `cobaltite run` would tell it, and whether it is something which
    /// Cobaltite does not do.
    failure: Option<(String, bool)>,
    /// The messages of the unit test routines, with the call which they came in.
    asserted: Vec<(usize, Vec<u8>)>,
    /// For `--json`: the text of the failure without its place, and the place.
    failure_at: Option<(String, serde_json::Value)>,
}

/// Runs a test case in a machine of its own: the program, then its set-up, the test case and its
/// teardown (GUID-E6B7EBE0).
fn run_one(all: &Lowered, case: TestCase, runner: &Runner, counting: &mut Option<Agent>) -> Result<Ran, Stop> {
    let mut counts = Coverage::default();
    let (mut written, mut written_errors) = (Vec::new(), Vec::new());
    let _kept = runner.json.is_some().then(cobaltite_runtime::pipes::keep_output);
    let mut out: Box<dyn Write + '_> = if runner.json.is_some() { Box::new(&mut written) } else { Box::new(std::io::stdout()) };
    let mut errors: Box<dyn Write + '_> = if runner.json.is_some() { Box::new(&mut written_errors) } else { Box::new(std::io::stderr()) };
    let mut input = std::io::stdin().lock();
    let world = World { input: &mut input, out: &mut out, errors: &mut errors, now: &cobaltite_interp::now, switches: Vec::new(), arguments: Vec::new(), debugging: false, mcs: None, described: None, terminal: None };
    let started = cobaltite_interp::now();
    let clock = Instant::now();
    let entries = case.entries();
    let called = match counting {
        Some(_) => run_entries_counted(&all.programs, world, &entries, &mut counts),
        None => run_entries(&all.programs, world, &entries),
    };
    let millis = clock.elapsed().as_millis();
    let _ = out.flush();
    drop((out, errors));
    // The points of behaviour no manual settles which the test case reached and accepted, as `cobaltite run` tells them.
    let reached = cobaltite_interp::reached();
    let unspecified = match &runner.json {
        Some(paths) => cobaltite_cli::unspecified::reached(&reached, |(program, position)| all.json_position(paths, *program, position)),
        None => {
            cobaltite_cli::unspecified::lines(&reached).iter().for_each(|l| eprintln!("{l}"));
            reached.told.iter().for_each(|t| eprintln!("{}", crate::run::told_line(t)));
            serde_json::Value::Null
        }
    };
    let told = runner.json.iter().flat_map(|paths| reached.told.iter().map(|t| json::diagnostic("warning", "uncertain", t.id, &t.text, all.json_position(paths, t.position.0, &t.position.1)))).collect();
    // Also when the test case failed or errored, as `run --coverage` writes whatever the end.
    if let Some(agent) = counting {
        let counted = crate::coverage::counted(&all.programs, &all.sources, &all.texts, &all.ids, &counts, Some(&session_of(agent, &case)));
        let path = agent.path();
        crate::coverage::write(&path, counted, agent.append).map_err(|e| stop(CANNOT_CREATE, &format!("{}: {e}", path.display())))?;
        agent.append = true;
    }
    let failure = called.failure.as_ref().map(|f| (all.explained(f), match f {
        Failure::Program { text, .. } => text.starts_with("not supported"),
        other => matches!(other, Failure::Output(_)) && other.to_string().starts_with("not supported"),
    }));
    let failure_at = match (&called.failure, &runner.json) {
        (Some(Failure::Program { program, position, text }), Some(paths)) => Some((text.clone(), all.json_position(paths, *program, position))),
        _ => None,
    };
    let calls = Calls { came: called.came, failure, asserted: called.asserted, failure_at };
    let mut ran = judge(all, case, calls, millis, started, runner)?;
    (ran.output, ran.errors, ran.unspecified, ran.told) = (written, written_errors, unspecified, told);
    Ok(ran)
}

/// What a test case came to, from what came of its calls.
fn judge(all: &Lowered, case: TestCase, called: Calls, millis: u128, started: cobaltite_runtime::functions::Now, runner: &Runner) -> Result<Ran, Stop> {
    let entries = case.entries();
    let refuse = |text: String| stop(NOT_AVAILABLE, &format!("{}: not supported: {text}", case.name));
    let what = |i: usize| if i == 0 { format!("the program {}", all.programs[0].name) } else { format!("ENTRY {}", entries[i - 1]) };
    if let Some(i) = called.came.iter().position(|c| matches!(c, Came::Stopped(_))) {
        return Err(refuse(format!("STOP RUN in {}, which ends the run; no page tells what the runner then does", what(i))));
    }
    let test = case.index();
    if let Some((text, refused)) = called.failure {
        if refused {
            return Err(stop(NOT_AVAILABLE, &format!("{}: {text}", case.name)));
        }
        // Its place is in the text when the test case ran as a process of its own.
        let (plain, at) = called.failure_at.unwrap_or_else(|| (text.clone(), serde_json::Value::Null));
        // The code of a point of behaviour no manual settles which the run refused, also of Java (docs/using/json.md).
        let id = cobaltite_rules::unspecified::registry().named_in(&text).map(|p| p.code.as_str());
        let error = Some(serde_json::json!({ "text": plain, "id": id, "position": at }));
        return Ok(Ran { case, outcome: Outcome::Errored(text), millis, started, error, output: Vec::new(), errors: Vec::new(), unspecified: serde_json::Value::Null, told: Vec::new() });
    }
    for (i, came) in called.came.iter().enumerate() {
        if let Came::Back(code) = came {
            if i != test && *code != 0 {
                return Err(refuse(format!("RETURN-CODE {code} of {}; no page tells what the runner does with one which is not 0 but of a test case (GUID-338FFB06); RETURN-CODE keeps what a call before left in it, as it is set to zero only when the program first starts (HRLHLHCLANU020)", what(i))));
            }
        }
    }
    if let Some((i, _)) = called.asserted.iter().find(|(i, _)| *i != test) {
        return Err(refuse(format!("a unit test routine in {}; no page tells what it does outside the test case itself (GUID-D6AC86CD)", what(*i))));
    }
    let Some(Came::Back(code)) = called.came.get(test).copied() else {
        unreachable!("without a failure or STOP RUN every entry point was called");
    };
    let messages: Vec<String> = called.asserted.into_iter().map(|(_, m)| String::from_utf8_lossy(&m).into_owned()).collect();
    let fails = (code != 0 && !runner.ignore_return_code) || !messages.is_empty();
    let outcome = if fails { Outcome::Failed(code, messages) } else { Outcome::Passed(code) };
    Ok(Ran { case, outcome, millis, started, error: None, output: Vec::new(), errors: Vec::new(), unspecified: serde_json::Value::Null, told: Vec::new() })
}

pub fn cmd_test(args: &[String]) -> ExitCode {
    test(args).unwrap_or_else(|Stop(code)| ExitCode::from(code))
}

fn test(args: &[String]) -> Result<ExitCode, Stop> {
    let (mut runner, mut rest) = Runner::take(args)?;
    // The test cases are entry points of Micro Focus, which copy mfunit.cpy.
    let before = rest.iter().position(|a| a == "--").unwrap_or(rest.len());
    if !rest[..before].iter().any(|a| a == "--project") {
        let mut added = Vec::new();
        if !rest[..before].iter().any(|a| a == "--dialect") {
            added.extend(["--dialect".to_string(), "MF".to_string()]);
        }
        if !rest[..before].iter().any(|a| a == "--preprocess") {
            added.push("--preprocess".to_string());
        }
        rest.splice(0..0, added);
    }
    let mut o = crate::parse_args(&rest).map_err(|e| stop(INVALID_ARGUMENT, &format!("{e}\n\n{}", crate::USAGE)))?;
    if !o.arguments.is_empty() || !o.inputs.is_empty() || o.switches.is_some() || o.mcs.is_some() {
        return Err(stop(INVALID_ARGUMENT, "test takes no --input, --switches, --mcs, nor arguments after --, which are for run."));
    }
    let Some(first) = o.args.first() else {
        return Err(stop(INVALID_ARGUMENT, &format!("No test suite given.\n\n{}", crate::USAGE)));
    };
    if let Some(missing) = o.args.iter().find(|a| !Path::new(a).exists()) {
        return Err(stop(NO_FIXTURE, &format!("No such file or folder: {missing}")));
    }
    let suite = Path::new(first);
    if suite.is_dir() {
        return Err(stop(INVALID_ARGUMENT, &format!("{first}: the test suite is a source, not a folder")));
    }
    // Without -outdir the reports are in "the directory in which the tests were run" (GUID-E3D17BF8),
    // but "in the same directory as the test suite" by GUID-F0EE10E3 (also in English, Visual COBOL
    // 9.0): only where both are the same is it known.
    if runner.outdir.is_none() && (runner.printfile || runner.junit) && !is_here(suite) {
        return Err(stop(NOT_AVAILABLE, &format!("not supported: {first} is not in the current folder, and without -outdir one page puts the reports where the tests were run (GUID-E3D17BF8) and another where the test suite is (GUID-F0EE10E3)")));
    }
    if o.emit_llvm || o.output.is_some() {
        return Err(stop(INVALID_ARGUMENT, "test takes neither -o nor --emit-llvm, which are for compile."));
    }
    if runner.compiled && runner.java {
        return Err(stop(INVALID_ARGUMENT, "test takes either --compiled or --java."));
    }
    if !runner.compiled && (o.clang.is_some() || o.native_lib.is_some()) {
        return Err(stop(INVALID_ARGUMENT, "--clang and --native-lib are for test --compiled."));
    }
    if runner.json.is_some() {
        runner.json = Some(json::Paths::new(o.project.as_deref()));
    }
    let mut counting = counting(&o, &runner)?;
    // The programs are lowered, and compiled, with the probes of coverage.
    if let Some(agent) = &counting {
        o.coverage = Some(PathBuf::from(&agent.destfile));
    }
    let mut sink = Sink::new(runner.json.is_some(), o.project.as_deref());
    let all = match lowered_suite(&o, &mut sink) {
        Ok(all) => all,
        // The sources have mistakes: the document tells them.
        Err(code) if runner.json.is_some() && code == ExitCode::from(1) => return document(&o, sink, &[], NOT_LOADED),
        Err(_) => return Err(Stop(NOT_LOADED)),
    };
    // The translation to Java names them itself, as text.
    if !runner.java || runner.json.is_some() {
        crate::run::warn_of_library(&all, None, &mut sink);
    }
    crate::run::report_assumed(&all, &mut sink);
    let mut cases = test_cases(&all)?;
    if let Some(wanted) = &runner.test_cases {
        if let Some(missing) = wanted.iter().find(|w| !cases.iter().any(|c| c.name == **w)) {
            return Err(stop(NO_TEST_CASE, &format!("No test case {missing} in {first}")));
        }
        cases.retain(|c| wanted.contains(&c.name));
    }
    if cases.is_empty() {
        return Err(stop(NO_TEST_CASE, &format!("No test case in {first}: no ENTRY of a name which begins with {TEST} (GUID-E6B7EBE0)")));
    }
    let name = suite.file_name().map_or_else(|| first.clone(), |n| n.to_string_lossy().into_owned());
    let folder = runner.outdir.clone().unwrap_or_else(|| PathBuf::from("."));
    let text_file = folder.join(runner.report_file.clone().unwrap_or_else(|| format!("{}-report.txt", suite.file_stem().unwrap_or_default().to_string_lossy())));
    let junit_file = |package: &str, case: &str| folder.join(format!("TEST-{package}-{case}.xml"));
    // Before a test case is executed: reports and counts of an earlier run may be written over, other files not.
    let mut reports = Vec::new();
    if runner.printfile {
        reports.push((text_file.clone(), Made::Shape("Cobaltite - cobaltite test\n".into(), "")));
    }
    if let (true, Some(package)) = (runner.junit, &runner.package) {
        reports.extend(cases.iter().map(|c| (junit_file(package, &c.name), Made::Shape("<?xml version=\"1.0\"?>\n<testsuite name=\"".into(), "<testcase name=\""))));
    }
    if let Some(agent) = &counting {
        reports.push((agent.path(), Made::Coverage));
    }
    targets::checked(&reports, &all.sources).map_err(|e| stop(CANNOT_CREATE, &e))?;
    let compiled = match () {
        _ if runner.compiled => Some(Compiled::build(&o, &all)?),
        _ if runner.java => Some(Compiled::translate(&o)?),
        _ => None,
    };
    let mut ran = Vec::new();
    for case in cases {
        let one = match &compiled {
            Some(c) => c.run(&all, case, &runner, &mut counting)?,
            None => run_one(&all, case, &runner, &mut counting)?,
        };
        if runner.verbose && runner.json.is_none() {
            show(&one);
        }
        ran.push(one);
    }
    let passed = ran.iter().filter(|r| matches!(r.outcome, Outcome::Passed(_))).count();
    let code = if passed == ran.len() { 0 } else { ONE_OR_MORE_ERRORS };
    if runner.json.is_none() {
        println!("{} run, {passed} passed, {} failed, {} errored", ran.len(), count(&ran, |o| matches!(o, Outcome::Failed(..))), count(&ran, |o| matches!(o, Outcome::Errored(_))));
    }
    if runner.printfile {
        write(&text_file, &text_report(&runner, &name, &ran)?)?;
    }
    if runner.junit {
        let Some(package) = &runner.package else {
            return Err(stop(NOT_AVAILABLE, "not supported: -report:junit without -junit-packname, as no page tells the name of the file without the package name, which is not set by default (GUID-E3D17BF8)"));
        };
        let host = host_name()?;
        for r in &ran {
            write(&junit_file(package, &r.case.name), &junit_report(r, &host)?)?;
        }
    }
    if runner.json.is_some() {
        return document(&o, sink, &ran, code);
    }
    Ok(ExitCode::from(code))
}

/// The agent of coverage, as for `cobaltite run`: `--coverage[=<file>]`, or `COBALTITE_COVERAGE`
/// (docs/execution/coverage.md). Not in Java, where JaCoCo counts.
fn counting(o: &crate::Options, runner: &Runner) -> Result<Option<Agent>, Stop> {
    let agent = match &o.coverage {
        _ if runner.java && o.coverage.is_some() => {
            return Err(stop(INVALID_ARGUMENT, "test --java takes no --coverage: in Java JaCoCo counts, and `cobaltite coverage jacoco` maps its report to the COBOL (docs/execution/coverage.md)."));
        }
        _ if runner.java && Agent::from_env().is_some() => {
            return Err(stop(INVALID_ARGUMENT, "test --java does not count with COBALTITE_COVERAGE: in Java JaCoCo counts, and `cobaltite coverage jacoco` maps its report to the COBOL (docs/execution/coverage.md)."));
        }
        _ if runner.java => None,
        Some(path) => Some(Agent { destfile: path.to_string_lossy().into_owned(), append: true, session: Agent::from_env().and_then(|a| a.session), output: None, address: "127.0.0.1:6300".into() }),
        None => Agent::from_env(),
    };
    if agent.as_ref().is_some_and(|a| a.output.is_some()) {
        return Err(stop(INVALID_ARGUMENT, "output= of COBALTITE_COVERAGE is for run: test writes the counts of each test case when it ends (docs/execution/coverage.md)."));
    }
    if agent.as_ref().is_some_and(|a| a.destfile.contains(',')) {
        return Err(stop(INVALID_ARGUMENT, "the file of coverage of test has no comma, as COBALTITE_COVERAGE takes it so (docs/execution/coverage.md)."));
    }
    Ok(agent)
}

/// The session of the counts of a test case: its name, after the session of the agent and a slash
/// if it has one, so that `cobaltite coverage report --session` shows those of one test case.
fn session_of(agent: &Agent, case: &TestCase) -> String {
    match &agent.session {
        Some(s) => format!("{s}/{}", case.name),
        None => case.name.clone(),
    }
}

/// The document of `test --json` (docs/using/json.md).
fn document(o: &crate::Options, sink: Sink, ran: &[Ran], code: u8) -> Result<ExitCode, Stop> {
    let Sink::Json(paths, mut diagnostics) = sink else { unreachable!("document is only for --json") };
    diagnostics.splice(0..0, crate::reading::settings_diagnostics());
    diagnostics.extend(ran.iter().flat_map(|r| r.told.iter().cloned()));
    let cases: Vec<serde_json::Value> = ran
        .iter()
        .map(|r| {
            let (outcome, return_code, messages) = match &r.outcome {
                Outcome::Passed(code) => ("passed", Some(*code), Vec::new()),
                Outcome::Failed(code, messages) => ("failed", Some(*code), messages.clone()),
                Outcome::Errored(_) => ("errored", None, Vec::new()),
            };
            let mut case = serde_json::Map::new();
            case.insert("name".into(), r.case.name.clone().into());
            case.insert("outcome".into(), outcome.into());
            case.insert("return_code".into(), return_code.into());
            case.insert("messages".into(), messages.into());
            case.insert("error".into(), r.error.clone().unwrap_or_default());
            case.insert("millis".into(), (r.millis as u64).into());
            json::written(&mut case, "output", &r.output);
            json::written(&mut case, "errors", &r.errors);
            case.insert("unspecified".into(), r.unspecified.clone());
            serde_json::Value::Object(case)
        })
        .collect();
    let count = |which: &str| cases.iter().filter(|c| c["outcome"] == which).count();
    let document = serde_json::json!({
        "version": json::VERSION,
        "command": "test",
        "files": o.args.iter().map(|f| paths.name(f)).collect::<Vec<_>>(),
        "diagnostics": diagnostics,
        "cases": cases,
        "summary": { "run": cases.len(), "passed": count("passed"), "failed": count("failed"), "errored": count("errored") },
        "exit": code,
    });
    json::print(&document).map_err(|_| Stop(CANNOT_CREATE))?;
    Ok(ExitCode::from(code))
}

/// The test suite, compiled to a native program or translated to Java, in a folder of its own,
/// which is removed after.
struct Compiled {
    folder: PathBuf,
    /// The native program; none for Java.
    program: Option<PathBuf>,
}

impl Compiled {
    fn folder() -> Result<PathBuf, Stop> {
        // Made here, as it is removed at the end.
        targets::own_folder("cobaltite-test").map_err(|e| stop(CANNOT_CREATE, &format!("{}: {e}", std::env::temp_dir().display())))
    }

    fn build(o: &crate::Options, all: &Lowered) -> Result<Compiled, Stop> {
        let folder = Compiled::folder()?;
        let program = folder.join(if cfg!(windows) { "suite.exe" } else { "suite" });
        let compiled = Compiled { program: Some(program.clone()), folder };
        crate::compile::build(o, all, &program).map_err(|_| Stop(NOT_LOADED))?;
        Ok(compiled)
    }

    /// The suite in Java, with the class which runs a test case (`cobaltite_java::Options::unit_test`),
    /// compiled by javac. What Java does not do is refused, with 42.
    fn translate(o: &crate::Options) -> Result<Compiled, Stop> {
        let classes = crate::java::translated(o, true).map_err(|(_, refused)| Stop(if refused { NOT_AVAILABLE } else { NOT_LOADED }))?;
        let compiled = Compiled { program: None, folder: Compiled::folder()? };
        crate::java::write(&classes, &compiled.folder, false).map_err(|_| Stop(CANNOT_CREATE))?;
        let mut files: Vec<String> = classes.iter().map(|c| format!("{}.java", c.name)).collect();
        files.extend(cobaltite_java::runtime(&classes).into_iter().map(|(name, _)| format!("{name}.java")));
        let mut made = std::process::Command::new("javac");
        crate::java::without_javaagent(&mut made);
        let made = made.args(["-J-XX:-UsePerfData", "-encoding", "UTF-8", "-nowarn"]).args(&files).current_dir(&compiled.folder).status();
        match made {
            Ok(s) if s.success() => {
                // The lines of COBOL in the classes, for JaCoCo and debuggers.
                if let Err(e) = cobaltite_java::smap::inject_folder(&compiled.folder, &classes) {
                    return Err(stop(NOT_LOADED, &format!("{e}")));
                }
                Ok(compiled)
            }
            Ok(s) => Err(stop(NOT_LOADED, &format!("javac failed ({s})."))),
            Err(e) => Err(stop(NOT_LOADED, &format!("javac: {e}. test --java needs javac and java on the PATH."))),
        }
    }

    /// Runs a test case as a process of its own, as -process:separate has it (GUID-E3D17BF8): the
    /// program, then its set-up, the test case and its teardown (GUID-E6B7EBE0), which the
    /// runtime calls, and tells what came of them in a file (see `cobaltite_native::unit`).
    fn run(&self, all: &Lowered, case: TestCase, runner: &Runner, counting: &mut Option<Agent>) -> Result<Ran, Stop> {
        let results = self.folder.join("results");
        let _ = std::fs::remove_file(&results);
        let started = cobaltite_interp::now();
        let clock = Instant::now();
        let mut command = match &self.program {
            Some(program) => {
                let mut c = std::process::Command::new(program);
                c.env("COBALTITE_UNIT_TEST", case.entries().join(","));
                c
            }
            // The driver gets the numbers of the entry points.
            None => {
                let mut c = std::process::Command::new("java");
                c.arg("-XX:-UsePerfData").args(["-Xss64m", "-cp"]).arg(&self.folder).arg(cobaltite_java::UNIT_DRIVER);
                let entries = &all.programs[0].entries;
                c.args(case.entries().iter().map(|n| entries.iter().position(|e| e.name == *n).expect("a test case of the suite").to_string()));
                c
            }
        };
        command.env("COBALTITE_UNIT_RESULTS", &results);
        // The runtime of the compiled suite writes the counts of the test case when it ends.
        if let Some(agent) = counting.as_mut() {
            command.env("COBALTITE_COVERAGE", format!("destfile={},append={},sessionid={}", agent.destfile, agent.append, session_of(agent, &case)));
            agent.append = true;
        }
        let (status, written) = match runner.json {
            Some(_) => match command.stdin(std::process::Stdio::inherit()).output() {
                Ok(o) => (Ok(o.status), Some((o.stdout, o.stderr))),
                Err(e) => (Err(e), None),
            },
            None => (command.status(), None),
        };
        let millis = clock.elapsed().as_millis();
        let status = status.map_err(|e| stop(NOT_LOADED, &format!("{}: {e}", self.program.as_deref().map_or("java".into(), |p| p.display().to_string()))))?;
        let told = std::fs::read_to_string(&results).unwrap_or_default();
        let mut calls = Calls { came: Vec::new(), failure: None, asserted: Vec::new(), failure_at: None };
        let mut is_done = false;
        for line in told.lines() {
            let words: Vec<&str> = line.split(' ').collect();
            let number = |w: &str| w.parse::<i64>().ok();
            match words[..] {
                ["back", code] if number(code).is_some() => calls.came.push(Came::Back(number(code).unwrap_or_default() as i32)),
                ["stopped", code] if number(code).is_some() => calls.came.push(Came::Stopped(number(code).unwrap_or_default() as i32)),
                ["said", call, message] => match (call.parse::<usize>(), unhex(message)) {
                    (Ok(call), Some(message)) => calls.asserted.push((call, message)),
                    _ => unreachable!("the runtime tells it so: {line}"),
                },
                ["failed", refused, text] => match unhex(text) {
                    Some(text) => calls.failure = Some((String::from_utf8_lossy(&text).into_owned(), refused == "1")),
                    None => unreachable!("the runtime tells it so: {line}"),
                },
                ["done"] => is_done = true,
                _ => unreachable!("the runtime tells it so: {line}"),
            }
        }
        let is_stopped = calls.came.iter().any(|c| matches!(c, Came::Stopped(_)));
        if calls.failure.is_none() && !is_done && !is_stopped {
            calls.failure = Some((format!("the test suite ended ({status}) before it told what came of its calls"), false));
        }
        let mut ran = judge(all, case, calls, millis, started, runner)?;
        if let Some((out, errors)) = written {
            (ran.output, ran.errors) = (out, errors);
        }
        Ok(ran)
    }
}

impl Drop for Compiled {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.folder);
    }
}

/// The bytes of two hexadecimal digits each.
fn unhex(text: &str) -> Option<Vec<u8>> {
    if text.len() % 2 != 0 {
        return None;
    }
    (0..text.len()).step_by(2).map(|i| u8::from_str_radix(text.get(i..i + 2)?, 16).ok()).collect()
}

fn count(ran: &[Ran], which: impl Fn(&Outcome) -> bool) -> usize {
    ran.iter().filter(|r| which(&r.outcome)).count()
}

/// What Cobaltite shows of a test case.
fn show(r: &Ran) {
    match &r.outcome {
        Outcome::Passed(_) => println!("{}: passed", r.case.name),
        Outcome::Failed(code, messages) => {
            println!("{}: failed", r.case.name);
            if *code != 0 {
                println!("  RETURN-CODE {code}");
            }
            messages.iter().for_each(|m| println!("  {m}"));
        }
        Outcome::Errored(text) => println!("{}: errored\n  {text}", r.case.name),
    }
}

fn write(file: &Path, text: &str) -> Result<(), Stop> {
    let made = file.parent().filter(|p| !p.as_os_str().is_empty()).map_or(Ok(()), std::fs::create_dir_all);
    made.and_then(|_| targets::write(file, text.as_bytes())).map_err(|e| stop(CANNOT_CREATE, &format!("{}: {e}", file.display())))
}

/// A test case which failed: no page shows how a report tells it.
fn failed_is_not_told(r: &Ran, what: &str) -> Stop {
    stop(NOT_AVAILABLE, &format!("{}: not supported: {what} of a test case which failed, which no page shows; looked for in the pages of Visual COBOL and Enterprise Developer 5.0 to 11.0 (GUID-F0EE10E3, GUID-8BC34B95, GUID-82AD0B05) and the tutorials CBVCEL00_1100_NAUT and CBVCEL00_1100_01_JVUT", r.case.name))
}

/// The text report, as GUID-F0EE10E3 shows it, but for the first two lines, which name the tool.
/// "Overall Result : Passed" is of CBVCEL00_1100_NAUT (p. 26).
fn text_report(runner: &Runner, suite: &str, ran: &[Ran]) -> Result<String, Stop> {
    let mut t = String::new();
    t.push_str(&format!("Cobaltite - cobaltite test\nUnit Testing Framework, {}\n\n", if runner.compiled { "compiled" } else if runner.java { "in Java" } else { "interpreted" }));
    t.push_str(&format!("Options : {}\nTestsuite filename : {suite}\n\n", runner.shown()));
    let line = |t: &mut String, label: &str, value: &str| t.push_str(&format!(" {label:<26}: {value}\n"));
    for r in ran {
        t.push_str(&format!("{:<27}: {}\n", "Test case", r.case.name));
        match &r.outcome {
            Outcome::Passed(code) => {
                line(&mut t, "Status", "Completed / Passed");
                line(&mut t, "Time taken in ms", &format!("{:09}", r.millis));
                line(&mut t, "Return Code", &format!("{code:09}"));
            }
            Outcome::Errored(text) => {
                line(&mut t, "Status", "Errored");
                line(&mut t, "Time taken in ms", &format!("{:09}", r.millis));
                line(&mut t, "Runtime error", "");
                text.lines().for_each(|l| t.push_str(&format!("  {l}\n")));
                line(&mut t, "Fail message count", &format!("{:09}", 0));
            }
            Outcome::Failed(..) => return Err(failed_is_not_told(r, "the Status line of the text report")),
        }
        t.push('\n');
    }
    let errored = count(ran, |o| matches!(o, Outcome::Errored(_)));
    let passed = count(ran, |o| matches!(o, Outcome::Passed(_)));
    t.push_str("Test Run Summary\n");
    line(&mut t, "Overall Result", if passed == ran.len() { "Passed" } else { "Failed" });
    line(&mut t, "Tests run", &ran.len().to_string());
    line(&mut t, "Tests passed", &passed.to_string());
    line(&mut t, "Tests failed", &count(ran, |o| matches!(o, Outcome::Failed(..))).to_string());
    line(&mut t, "Tests errored", &errored.to_string());
    line(&mut t, "Total execution time", &ran.iter().map(|r| r.millis).sum::<u128>().to_string());
    Ok(t)
}

/// The JUnit report of a test case, as the picture of GUID-8BC34B95 shows it: its time in seconds
/// with 34 digits before the point, and an error element with the first line of the error as its
/// message and the whole error as its text.
fn junit_report(r: &Ran, host: &str) -> Result<String, Stop> {
    let time = format!("{:034}.{:03}", r.millis / 1000, r.millis % 1000);
    let s = &r.started;
    let stamp = format!("{:04}-{:02}-{:02}T{:02}:{:02}:{:02}", s.year, s.month, s.day, s.hour, s.minute, s.second);
    let name = escape(&r.case.name);
    let (errors, inside) = match &r.outcome {
        Outcome::Passed(_) => (0, String::new()),
        Outcome::Errored(text) => {
            let first = text.lines().next().unwrap_or_default();
            let whole = text.lines().collect::<Vec<_>>().join(" ");
            (1, format!("    <error message=\"{}\">{}</error>\n", escape(first), escape(&whole)))
        }
        Outcome::Failed(..) => return Err(failed_is_not_told(r, "the JUnit report")),
    };
    Ok(format!(
        "<?xml version=\"1.0\"?>\n<testsuite name=\"{name}\" time=\"{time}\" timestamp=\"{stamp}\" hostname=\"{}\" skipped=\"0\" errors=\"{errors}\" failures=\"0\" tests=\"1\">\n  <testcase name=\"{name}\" time=\"{time}\" classname=\"{name}\">\n{inside}  </testcase>\n</testsuite>\n",
        escape(host)
    ))
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;").replace('\'', "&apos;")
}

/// The name of this computer, for the hostname of a JUnit report.
fn host_name() -> Result<String, Stop> {
    let from_file = || std::fs::read_to_string("/etc/hostname").ok().map(|h| h.trim().to_string());
    let name = std::env::var("COMPUTERNAME").ok().or_else(|| std::env::var("HOSTNAME").ok()).or_else(from_file);
    name.filter(|n| !n.is_empty()).ok_or_else(|| stop(NOT_AVAILABLE, "the name of this computer, for the hostname of the JUnit report, is not known: COMPUTERNAME, HOSTNAME and /etc/hostname have none"))
}
