//! The exit status of a run which an error ends (design/exit-status.md): 255 for a run-time error of Micro Focus, 32 on Windows (emrunt, 4.2.6
//! "Return-code Values", Server Express 2.0 and 4.0 SP2; RC 9583), and 3 for everything else. Here are the rows of
//! `design/cases/exit-status.tsv` which need a description of the input, a device, a pipe or another command than `run`; the others are in
//! `exit_status_cases.txt`, which `call_cases.rs` runs.

mod native;

use std::path::PathBuf;
use std::process::{Command, Output, Stdio};

/// The number of a run-time error with rules without a platform.
const OF_HOST: i32 = if cfg!(windows) { 32 } else { 255 };

struct Folder(PathBuf);

impl Folder {
    /// With `unix.toml`, `windows.toml` and `host.toml`, rules of Micro Focus for these platforms.
    fn new(name: &str, files: &[(&str, &str)]) -> Folder {
        let root = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("exit-status-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        let f = Folder(root);
        for (platform, line) in [("unix", "platform = \"unix\"\n"), ("windows", "platform = \"windows\"\n"), ("host", "")] {
            f.write(&format!("{platform}.toml"), &format!("format = 1\nname = \"{platform}-mf\"\nextends = [\"MF\"]\n{line}"));
        }
        files.iter().for_each(|(name, text)| f.write(name, text));
        f
    }

    fn write(&self, name: &str, text: &str) {
        std::fs::write(self.0.join(name), text).unwrap();
    }

    fn done(&self, command: &mut Command) -> Output {
        command.current_dir(&self.0).env_remove("ORACLE_HOME").env_remove("COBDIR").stdin(Stdio::null()).output().unwrap()
    }

    fn cobaltite(&self, arguments: &[&str]) -> Output {
        self.done(Command::new(env!("CARGO_BIN_EXE_cobaltite")).args(arguments))
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        if !std::thread::panicking() {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }
}

fn shown(o: &Output) -> String {
    format!("{:?}\n{}{}", o.status.code(), String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr))
}

/// Pro*COBOL reads the fixed format alone: see [`fixed`].
const SQL: &[&str] = &["--dialect", "MF", "--rules", "unix.toml", "--sql", "oracle", "--preprocess"];
const MF: &[&str] = &["--format", "FREE", "--dialect", "MF", "--rules", "unix.toml"];
const RUN: &str = "run";
const COMPILED: &str = "compiled";
const JAVA: &str = "java";
const ALL: &[&str] = &[RUN, COMPILED, JAVA];
const NATIVE: &[&str] = &[RUN, COMPILED];

/// What one program does.
struct Case<'a> {
    name: &'a str,
    source: String,
    options: &'a [&'a str],
    /// The description of the input.
    input: Option<&'a str>,
    env: &'a [(&'a str, &'a str)],
    /// Those which can have the program; the others refuse it before it runs.
    ways: &'a [&'a str],
    status: i32,
    out: &'a str,
    told: &'a [&'a str],
}

/// A case of Micro Focus without a description, which all three ways can have.
fn case<'a>(name: &'a str, source: String, status: i32, out: &'a str, told: &'a [&'a str]) -> Case<'a> {
    Case { name, source, options: MF, input: None, env: &[], ways: ALL, status, out, told }
}

/// Runs each case in each way. `prepare` makes the folder ready before each run.
#[track_caller]
fn check(cases: &[Case], prepare: impl Fn(&Folder)) {
    let options = native::options();
    if let Err(why) = &options {
        eprintln!("Skipped: compiled programs: {why}.");
    }
    let mut wrong = Vec::new();
    for c in cases {
        let f = Folder::new(c.name, &[("m.cbl", &c.source)]);
        let input: &[&str] = if c.input.is_some() { &["--input", "in.toml"] } else { &[] };
        c.input.iter().for_each(|text| f.write("in.toml", text));
        for way in ["run", "compiled", "java"] {
            prepare(&f);
            let ran = match way {
                "run" => f.done(Command::new(env!("CARGO_BIN_EXE_cobaltite")).arg("run").args(c.options).args(input).arg("m.cbl").envs(c.env.iter().copied())),
                "compiled" => {
                    let Ok(options) = options else { continue };
                    let made = f.cobaltite(&[&["compile"], c.options, &["m.cbl", "-o", "program"], &options.iter().map(String::as_str).collect::<Vec<_>>()].concat());
                    match made.status.success() {
                        true => {
                            let mut program = Command::new(f.0.join("program"));
                            if c.input.is_some() {
                                program.env("COBALTITE_INPUT", "in.toml");
                            }
                            f.done(program.envs(c.env.iter().copied()))
                        }
                        false if c.ways.contains(&way) => made,
                        false => continue,
                    }
                }
                _ => {
                    let made = f.cobaltite(&[&["java"], c.options, &["m.cbl", "-o", "j"]].concat());
                    if !made.status.success() && !c.ways.contains(&way) {
                        continue;
                    }
                    assert!(made.status.success(), "{}: {}", c.name, shown(&made));
                    let files: Vec<PathBuf> = std::fs::read_dir(f.0.join("j")).unwrap().map(|e| e.unwrap().path()).filter(|p| p.extension().is_some_and(|e| e == "java")).collect();
                    let made = f.done(Command::new("javac").args(["-J-XX:TieredStopAtLevel=1", "-J-XX:-UsePerfData", "-encoding", "UTF-8", "-nowarn", "-d", "j"]).args(files));
                    assert!(made.status.success(), "{}: {}", c.name, shown(&made));
                    let mut java = Command::new("java");
                    if c.input.is_some() {
                        java.arg("-Dcobaltite.input=in.toml");
                    }
                    f.done(java.args(["-XX:TieredStopAtLevel=1", "-XX:-UsePerfData", "-cp", "j", "M"]).envs(c.env.iter().copied()))
                }
            };
            if !c.ways.contains(&way) {
                wrong.push(format!("{}: {way} runs it now: {}", c.name, shown(&ran)));
                continue;
            }
            let (out, errors) = (String::from_utf8_lossy(&ran.stdout).replace("\r\n", "\n"), String::from_utf8_lossy(&ran.stderr).into_owned());
            if ran.status.code() != Some(c.status) || out != c.out || !c.told.iter().all(|t| errors.contains(t)) {
                wrong.push(format!("{}, {way}: {:?} and {:?} with {:?} expected: {}", c.name, c.status, c.out, c.told, shown(&ran)));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// Program M in free format.
fn program(data: &str, procedure: &str) -> String {
    format!("identification division.\nprogram-id. M.\ndata division.\nworking-storage section.\n{data}\nprocedure division.\n{procedure}\n")
}

/// The same text in fixed format.
fn fixed(text: &str) -> String {
    text.lines().map(|l| format!("       {l}\n")).collect()
}

/// Program M with the file F.
fn with_file(assigned: &str, procedure: &str) -> String {
    format!(
        "identification division.\nprogram-id. M.\nenvironment division.\ninput-output section.\nfile-control.\n    select f assign to \"{assigned}\" organization line sequential.\n\
         data division.\nfile section.\nfd f.\n01 r pic x(10).\nworking-storage section.\n01 nam pic x(8) value \"NOWHERE\".\nprocedure division.\n{procedure}\n"
    )
}

/// The program of EXS-001, which error 163 ends after "A".
fn not_a_number() -> String {
    program("01 g.\n 03 n pic 9(3).\n01 m1 pic 9(3) value 0.", "display \"A\"\nmove \"1 2\" to g\nadd n to m1\nstop run.")
}

/// EXS-022, 023, 026, 027 and 063: what the program did not get, or what is not known, is no run-time error of Micro Focus: 3, after what
/// was shown.
#[test]
fn what_is_not_known_or_not_described_keeps_3() {
    let sql = |data: &str, procedure: &str| fixed(&program(&format!("exec sql include sqlca end-exec.\n{data}"), procedure));
    let failed = "format = 1\n[[sql]]\nstatement = \"delete from t\"\nsqlcode = -942\nsqlstate = \"42000\"\n";
    check(
        &[
            Case {
                ways: NATIVE,
                ..case("exs-022", program("01 v pic x(5).\n01 e pic x(20) value \"NO_SUCH_VAR_X\".", "display \"A\"\naccept v from environment e\ndisplay v\nstop run."), 3, "A\n", &["V is used, but ACCEPT ... FROM ENVIRONMENT left it undefined"])
            },
            Case {
                options: SQL,
                input: Some(failed),
                ..case("exs-023", sql("01 n pic s9(9) comp-5.", "display \"A\"\nexec sql delete from t end-exec\nmove sqlerrd(3) to n\ndisplay n\nstop run."), 3, "A\n", &["what is in it is not known"])
            },
            Case {
                ways: NATIVE,
                input: Some("format = 1\n"),
                ..case("exs-026", program("01 v pic x(5).", "display \"A\"\naccept v from command-line\ndisplay v\nstop run."), 3, "A\n", &["there is no `arguments` in the description of the input"])
            },
            Case { input: Some("format = 1\n"), ..case("exs-027", program("", "display \"A\"\ncall \"NOSUCH\"\nstop run."), 3, "A\n", &["there is no program \"NOSUCH\", and nothing about it in the description of the input"]) },
            Case {
                options: SQL,
                input: Some("format = 1\n[[sql]]\nstatement = \"commit\"\nsqlcode = 0\n"),
                ..case("exs-063", sql("01 w pic x(4) value \"abcd\".", "display \"A\"\nexec sql insert into x values (:w) end-exec\nstop run."), 3, "A\n", &["the description of the input has no answer for insert into x values (:w)"])
            },
        ],
        |_| {},
    );
}

/// EXS-062: a host variable without storage is an error of the program, as anywhere else (emrunt 203 and 114): a parameter which nobody
/// gives, and an item without an address.
#[test]
fn a_host_variable_without_storage_is_a_run_time_error_emrunt() {
    let input = Some("format = 1\n[[sql]]\nstatement = \"insert into x values (:l)\"\nsqlcode = 0\n");
    let source = |using: &str, before: &str| {
        fixed(&format!(
            "identification division.\nprogram-id. M.\ndata division.\nworking-storage section.\nexec sql include sqlca end-exec.\nlinkage section.\n01 l pic x(4).\n\
             procedure division{using}.\ndisplay \"A\"\n{before}exec sql insert into x values (:l) end-exec\ndisplay \"B\"\nstop run.\n"
        ))
    };
    check(
        &[
            Case { options: SQL, input, ..case("exs-062-parameter", source(" using l", ""), 255, "A\n", &["L is used, but the program was called without it"]) },
            Case { options: SQL, input, ..case("exs-062-address", source("", "set address of l to null\n"), 255, "A\n", &["it has no address"]) },
        ],
        |_| {},
    );
}

/// EXS-028 to 033: what stops before the first program is entered has executed nothing: 3, and nothing is shown.
#[test]
fn what_stops_before_the_first_program_keeps_3() {
    let own = |division: &str, body: &str| format!("identification division.\nprogram-id. M.\ndata division.\n{division}\n{body}\n");
    // The communication module is in COBOL of these levels.
    let level_11: &[&str] = &["--format", "FREE", "--dialect", "mf:level-11", "--rules", "MF"];
    check(
        &[
            Case { options: SQL, ..case("exs-028", fixed(&program("exec sql include sqlca end-exec.", "display \"A\"\nexec sql commit end-exec\nstop run.")), 3, "", &["EXEC SQL is only executed with a description of the input"]) },
            Case { ways: NATIVE, ..case("exs-029-cics", program("01 a pic x.", "display \"A\"\nexec cics return end-exec."), 3, "", &["EXEC CICS is only executed with a description of the input"]) },
            Case { options: level_11, ways: NATIVE, ..case("exs-030", own("communication section.\ncd c1 for input.\n01 cr pic x(87).", "procedure division.\ndisplay \"A\"\nstop run."), 3, "", &["C1 needs a message control system"]) },
            Case { ways: &[RUN, JAVA], ..case("exs-031", program("01 b pic s9(18) comp value 5.", "display \"A\"\ngoback giving b."), 3, "", &["(UCA041 "]) },
            Case { ways: &[RUN], ..case("exs-032-returning", own("linkage section.\n01 l pic s9(4) comp-5.", "procedure division returning l.\ndisplay \"A\"\ngoback."), 3, "", &["so it has to be called by another program"]) },
            Case { ways: &[RUN], ..case("exs-032-any-length", own("linkage section.\n01 p pic x any length.", "procedure division using p.\ndisplay \"A\"\ngoback."), 3, "", &["with ANY LENGTH, so it has to be called by another program"]) },
        ],
        |_| {},
    );
    // The tuners of native COBOL are not those of Java, and the other way round.
    let tuner = [("COBCONFIG", "own.cfg")];
    check(
        &[Case { env: &tuner, ways: ALL, ..case("exs-033-handler", with_file("f.dat", "display \"A\"\nopen output f\nstop run."), 3, "", &["WRITETHRU=on"]) }],
        |f| {
            f.write("extfh.cfg", "[XFH-DEFAULT]\nWRITETHRU=on\n");
            f.write("own.cfg", "");
        },
    );
    let f = Folder::new("exs-033", &[("m.cbl", &program("", "display \"A\"\nstop run.")), ("own.cfg", "set core_on_error=2\n")]);
    let o = f.done(Command::new(env!("CARGO_BIN_EXE_cobaltite")).arg("run").args(MF).arg("m.cbl").env("COBCONFIG", "own.cfg"));
    assert!(o.status.code() == Some(3) && o.stdout.is_empty() && String::from_utf8_lossy(&o.stderr).contains("core_on_error"), "{}", shown(&o));
    let made = f.cobaltite(&[&["java"], MF, &["m.cbl", "-o", "j"]].concat());
    assert!(made.status.success(), "{}", shown(&made));
    let made = f.done(Command::new("sh").args(["-c", "javac -J-XX:-UsePerfData -encoding UTF-8 -nowarn -d j j/*.java"]));
    assert!(cfg!(windows) || made.status.success(), "{}", shown(&made));
    if cfg!(unix) {
        let o = f.done(Command::new("java").args(["-XX:-UsePerfData", "-cp", "j", "M"]).env("COBCONFIGJVM", "x.properties"));
        assert!(o.status.code() == Some(3) && o.stdout.is_empty() && String::from_utf8_lossy(&o.stderr).contains("COBCONFIGJVM"), "{}", shown(&o));
    }
}

/// EXS-029: EXEC DLI without a description of the input: 3, and nothing is shown.
#[test]
fn exec_dli_without_a_description_keeps_3() {
    let source = program("01 dibstat pic xx.\n01 seg pic x(4).", "display \"A\"\nexec dli get unique using pcb(1) segment(s) into(seg) end-exec\nstop run.");
    let options: &[&str] = &["--format", "FREE", "--dialect", "IBM"];
    check(&[Case { options, ways: NATIVE, ..case("exs-029-dli", source, 3, "", &["with a description of the input"]) }], |_| {});
}

/// EXS-020: `not yet:` of a MOVE to an external floating-point item is no run-time error (HRLHLHCLANU0A5).
#[test]
fn what_is_not_yet_done_keeps_3() {
    let source = program("01 a pic +9.9(3)e+99.\n01 c comp-2.", "display \"A\"\nmove 1.2345 to c\nmove c to a\nmove 0.1 to c\nmove c to a\ndisplay a\nstop run.");
    check(&[case("exs-020", source, 3, "A\n", &["not yet: "])], |_| {});
}

/// EXS-037, 038, 040 and 072: what cannot be written, in the middle of the run, at its end and before CANCEL and ACCEPT (emrunt 4.2.6). Java
/// loses it without a word, not yet (EXS-039).
#[cfg(unix)]
#[test]
fn output_which_cannot_be_written_is_a_run_time_error_emrunt() {
    let options = native::options();
    let many = program("01 n pic 9(5).", "perform varying n from 1 by 1 until n > 20000\n display \"0123456789012345678901234567890\"\nend-perform\nmove 5 to return-code\nstop run.");
    let one = |more: &str| program("", &format!("display \"x\"\n{more}\nstop run."));
    let pipe = |name: &str| {
        format!(
            "identification division.\nprogram-id. {name}.\nenvironment division.\ninput-output section.\nfile-control.\n    select f assign to \">cat >f.txt\" organization line sequential.\n\
             data division.\nfile section.\nfd f.\n01 r pic x(10).\nprocedure division.\nopen output f\nwrite r from \"abc\"\ngoback.\nend program {name}.\n"
        )
    };
    let cancels = format!("{}end program M.\n{}", one("call \"P\"\ndisplay \"y\"\ncancel \"P\""), pipe("P"));
    let accepts = program("01 v pic x(5).", "display \"x\"\naccept v\nstop run.");
    let ibm: &[&str] = &["--format", "FREE", "--dialect", "IBM"];
    let windows: &[&str] = &["--format", "FREE", "--dialect", "MF", "--rules", "windows.toml"];
    for (name, source, dialect, status) in [
        ("exs-037", &many, MF, 255),
        ("exs-038", &one(""), MF, 255),
        ("exs-038-code", &one("move 5 to return-code"), MF, 255),
        ("exs-038-windows", &one(""), windows, 32),
        ("exs-040", &one(""), ibm, 3),
        ("exs-072-cancel", &cancels, MF, 255),
        ("exs-072-accept", &accepts, MF, 255),
    ] {
        let f = Folder::new(name, &[("m.cbl", source)]);
        let full = |c: &mut Command| {
            let out = std::fs::OpenOptions::new().write(true).open("/dev/full").unwrap();
            let done = c.current_dir(&f.0).stdin(Stdio::null()).stdout(out).stderr(Stdio::piped()).spawn().unwrap().wait_with_output().unwrap();
            assert!(done.status.code() == Some(status) && String::from_utf8_lossy(&done.stderr).contains("No space left on device"), "{name}: {}", shown(&done));
        };
        full(Command::new(env!("CARGO_BIN_EXE_cobaltite")).arg("run").args(dialect).arg("m.cbl"));
        if let Ok(options) = options {
            let made = f.cobaltite(&[&["compile"], dialect, &["m.cbl", "-o", "program"], &options.iter().map(String::as_str).collect::<Vec<_>>()].concat());
            assert!(made.status.success(), "{name}: {}", shown(&made));
            full(&mut Command::new(f.0.join("program")));
        }
    }
}

/// EXS-075: input which cannot be read, here a folder as the standard input: for ACCEPT, for the line which the system exception handler of the
/// class library waits for (base.cbl of Personal COBOL for Windows 1.1), and for a file assigned to `stdin` (emrunt 4.2.6). What that handler displays goes
/// to /dev/full too: Java loses it, not yet (EXS-039).
#[cfg(unix)]
#[test]
fn input_which_cannot_be_read_is_a_run_time_error_emrunt() {
    let options = native::options();
    let accepts = program("01 v pic x(5).", "display \"A\"\naccept v\ndisplay \"B\"\nstop run.");
    let reads = "identification division.\nprogram-id. M.\nenvironment division.\ninput-output section.\nfile-control.\n    select f assign to \"stdin\" organization line sequential.\n\
                 data division.\nfile section.\nfd f.\n01 r pic x(10).\nprocedure division.\ndisplay \"A\"\nopen input f\nread f\ndisplay \"B\"\nstop run.\n";
    let invokes = "program-id. M.\nclass-control.\n    greeter is class \"greeter\".\ndata division.\nworking-storage section.\n01 g object reference.\nprocedure division.\n\
                   display \"A\"\ninvoke greeter \"new\" returning g\ninvoke g \"fail\" returning g\ndisplay \"B\"\nstop run.\nend program M.\n";
    let class = "class-id. greeter inherits from base.\nobject section.\nclass-control.\n    base is class \"base\"\n    greeter is class \"greeter\".\nclass-object.\nend class-object.\nobject.\n\
                 method-id. \"fail\".\nlocal-storage section.\n01 num pic x(4) comp-5.\nlinkage section.\n01 r object reference.\nprocedure division returning r.\n\
                 move 7 to num\ninvoke self \"raiseException\" using num returning r\nexit method.\nend method \"fail\".\nend object.\nend class greeter.\n";
    for (name, source, told) in [("accept", accepts.as_str(), "Is a directory"), ("handler", invokes, "Is a directory"), ("file", reads, "")] {
        let f = Folder::new(&format!("exs-075-{name}"), &[("m.cbl", source), ("greeter.cbl", class)]);
        let sources: &[&str] = if name == "handler" { &["m.cbl", "greeter.cbl"] } else { &["m.cbl"] };
        let ended = |way: &str, c: &mut Command, is_full: bool| {
            let out = if is_full { Stdio::from(std::fs::OpenOptions::new().write(true).open("/dev/full").unwrap()) } else { Stdio::piped() };
            let folder = std::fs::File::open("/").unwrap();
            let o = c.current_dir(&f.0).stdin(folder).stdout(out).stderr(Stdio::piped()).spawn().unwrap().wait_with_output().unwrap();
            let (shown_first, errors) = (String::from_utf8_lossy(&o.stdout).into_owned(), String::from_utf8_lossy(&o.stderr).into_owned());
            let is_told = errors.contains(if is_full { "No space left on device" } else { told });
            assert!(o.status.code() == Some(255) && is_told && (is_full || shown_first.starts_with("A\n")) && !shown_first.contains("B\n"), "{name} {way}, full {is_full}: {}", shown(&o));
        };
        let run = || {
            let mut c = Command::new(env!("CARGO_BIN_EXE_cobaltite"));
            c.arg("run").args(MF).args(sources);
            c
        };
        ended(RUN, &mut run(), false);
        // READ comes to the folder before anything has to be written.
        let fills = name != "file";
        if fills {
            ended(RUN, &mut run(), true);
        }
        if let Ok(options) = options {
            let made = f.cobaltite(&[&["compile"], MF, sources, &["-o", "program"], &options.iter().map(String::as_str).collect::<Vec<_>>()].concat());
            assert!(made.status.success(), "{name}: {}", shown(&made));
            ended(COMPILED, &mut Command::new(f.0.join("program")), false);
            if fills {
                ended(COMPILED, &mut Command::new(f.0.join("program")), true);
            }
        }
        let made = f.cobaltite(&[&["java"], MF, sources, &["-o", "j"]].concat());
        assert!(made.status.success(), "{name}: {}", shown(&made));
        let made = f.done(Command::new("sh").args(["-c", "javac -J-XX:-UsePerfData -encoding UTF-8 -nowarn -d j j/*.java"]));
        assert!(made.status.success(), "{name}: {}", shown(&made));
        ended(JAVA, Command::new("java").args(["-XX:-UsePerfData", "-cp", "j", "M"]), false);
    }
}

/// EXS-080: a line which is no number, for ACCEPT into a number in a program of GnuCOBOL, in a run which one of Micro Focus started: as error 163 in a program
/// of IBM (EXS-034), the first program decides (emrunt, 163 and 4.2.6).
#[test]
fn a_typed_line_which_is_no_number_emrunt_163() {
    let sub = "identification division.\nprogram-id. S.\ndata division.\nworking-storage section.\n01 v pic 9(3) value 7.\nprocedure division.\naccept v\ndisplay \"B\" v\ngoback.\n";
    // One of Micro Focus cannot call it itself, as it has no system area (HRLHLHPDF804): one of IBM is between them.
    let between = "cbl dynam\nidentification division.\nprogram-id. T.\ndata division.\nlinkage section.\n01 r pic x(4).\nprocedure division returning r.\nmove \"abcd\" to r\ncall \"S\"\ngoback.\n";
    let project = "[source]\nformat = \"free\"\ndialect = \"mf\"\n[[override]]\nfiles = \"s.cbl\"\ndialect = \"gc\"\n[[override]]\nfiles = \"t.cbl\"\ndialect = \"ibm\"\n";
    let f = Folder::new("exs-080", &[("m.cbl", &program("01 r pic x(4).", "display \"A\"\ncall \"T\" returning r\nstop run.")), ("t.cbl", between), ("s.cbl", sub), ("cobaltite.toml", project), ("typed", "1x\n")]);
    let of = |command: &str, more: &[&str]| f.cobaltite(&[&[command, "--project", ".", "m.cbl", "t.cbl", "s.cbl"], more].concat());
    let ended = |way: &str, c: &mut Command| {
        let o = c.current_dir(&f.0).stdin(std::fs::File::open(f.0.join("typed")).unwrap()).output().unwrap();
        let number = if cfg!(windows) { 32 } else { 255 };
        assert!(o.status.code() == Some(number) && String::from_utf8_lossy(&o.stdout).lines().eq(["A"]) && String::from_utf8_lossy(&o.stderr).contains("is not a number"), "{way}: {}", shown(&o));
    };
    ended(RUN, Command::new(env!("CARGO_BIN_EXE_cobaltite")).args(["run", "--project", ".", "m.cbl", "t.cbl", "s.cbl"]));
    if let Ok(options) = native::options() {
        let made = of("compile", &[&["-o", "program"], &options.iter().map(String::as_str).collect::<Vec<_>>()[..]].concat());
        assert!(made.status.success(), "{}", shown(&made));
        ended(COMPILED, &mut Command::new(f.0.join("program")));
    }
    let made = of("java", &["-o", "j"]);
    assert!(made.status.success(), "{}", shown(&made));
    let files: Vec<PathBuf> = std::fs::read_dir(f.0.join("j")).unwrap().map(|e| e.unwrap().path()).filter(|p| p.extension().is_some_and(|e| e == "java")).collect();
    let made = f.done(Command::new("javac").args(["-J-XX:-UsePerfData", "-encoding", "UTF-8", "-nowarn", "-d", "j"]).args(files));
    assert!(made.status.success(), "{}", shown(&made));
    ended(JAVA, Command::new("java").args(["-XX:-UsePerfData", "-cp", "j", "M"]));
}

/// EXS-041, 059 and 060: a file and a pipe which the program leaves open, at the end of the run and at CANCEL: the file cannot be written, 255
/// (emrunt 4.2.6), and a command which failed is the point UFI020, 3, whatever STOP RUN GIVING says (HRLHLHPDFC06).
#[cfg(unix)]
#[test]
fn files_left_open_which_cannot_be_closed_emrunt_hrlhlhpdfc06() {
    let write = "display \"A\"\nopen output f\nwrite r from \"abc\"\n";
    let failed = ">cat >/dev/null; exit 3";
    let called = with_file("data", &format!("{write}goback.\nend program M.")).replace("program-id. M.", "program-id. P.").replace("end program M.", "end program P.");
    let cancels = format!("{}end program M.\n{called}", program("", "call \"P\"\ncancel \"P\"\ndisplay \"B\"\nstop run."));
    check(
        &[
            case("exs-041-end", with_file("data", &format!("{write}stop run.")), 255, "A\n", &["F could not be written"]),
            case("exs-041-cancel", cancels, 255, "A\n", &["F could not be written"]),
            case("exs-059", with_file("data", &format!("{write}stop run giving 5.")), 255, "A\n", &["F could not be written"]),
            case("exs-060", with_file(failed, &format!("{write}stop run giving 5.")), 3, "A\n", &["not supported: closing the file F", "(UFI020 "]),
        ],
        |f| {
            let _ = std::fs::remove_file(f.0.join("data"));
            std::os::unix::fs::symlink("/dev/full", f.0.join("data")).unwrap();
        },
    );
}

/// EXS-073: the text which a DISPLAY WITH NO ADVANCING left for the file of OUTDD (HRCDRHCDIR4Z), which has no room for it: lost at the end of the
/// run, 255 (emrunt 4.2.6). That it is written at all is the point UDI079, whose refusal keeps 3.
#[cfg(unix)]
#[test]
fn text_left_for_a_full_file_of_outdd_emrunt_hrcdrhcdir4z() {
    let source = format!("$SET OUTDD\"list\"\n{}", program("", "display \"two\" with no advancing\nstop run."));
    let accepts = [MF, &["--unspecified", "UDI079=unguaranteed"]].concat();
    check(
        &[
            Case { options: &accepts, ..case("exs-073", source.clone(), 255, "", &[]) },
            case("exs-073-refused", source, 3, "", &["(UDI079 "]),
        ],
        |f| {
            let _ = std::fs::remove_file(f.0.join("list"));
            std::os::unix::fs::symlink("/dev/full", f.0.join("list")).unwrap();
        },
    );
}

/// EXS-071: WRITE on a full disk without FILE STATUS, 9/007 (emrunt 007 and 4.2.6).
#[cfg(unix)]
#[test]
fn a_full_disk_without_file_status_emrunt_007() {
    let source = with_file("data", "display \"A\"\nopen output f\nperform 20000 times write r from \"abcdefghij\" end-perform\nstop run.");
    check(&[case("exs-071-full", source, 255, "A\n", &["failed with the status 9/007"])], |f| {
        let _ = std::fs::remove_file(f.0.join("data"));
        std::os::unix::fs::symlink("/dev/full", f.0.join("data")).unwrap();
    });
}

/// EXS-048: COBALTITE_PIPE_WAIT, which ends a READ from a command, is a limit of ours: 3 (BKFHFHNAMES015).
#[cfg(unix)]
#[test]
fn the_longest_wait_for_a_pipe_keeps_3() {
    let source = with_file("| sleep 3; echo late", "display \"A\"\nopen i-o f\nread f\ndisplay r\nstop run.");
    check(&[Case { env: &[("COBALTITE_PIPE_WAIT", "1")], ..case("exs-048", source, 3, "A\n", &["the longest time which COBALTITE_PIPE_WAIT allows"]) }], |_| {});
}

/// EXS-044 to 046: `exit` of `run --json` is the status of the process, 255 or 32 for a run-time error (emrunt 4.2.6), and `end` tells how the
/// run ended.
#[test]
fn run_json_has_the_status_of_the_process_emrunt() {
    let f = Folder::new("json", &[]);
    let unsupported = program("01 f pic x comp-x value 0.\n01 p procedure-pointer.", "display \"A\"\ncall \"CBL_ERROR_PROC\" using f p\nstop run.");
    let sql = fixed(&program("exec sql include sqlca end-exec.", "exec sql commit end-exec\nstop run."));
    let error = |source: &str, rules: &str, more: &[&str], end: &str, status: i32| {
        f.write("m.cbl", source);
        let format: &[&str] = if more.contains(&"--sql") { &[] } else { &["--format", "FREE"] };
        let o = f.cobaltite(&[&["run", "--json", "--dialect", "MF", "--rules", rules], format, more, &["m.cbl"]].concat());
        let document: serde_json::Value = serde_json::from_slice(&o.stdout).unwrap_or_else(|e| panic!("{e}: {}", shown(&o)));
        assert_eq!((document["end"].as_str(), document["exit"].as_i64(), o.status.code()), (Some(end), Some(status as i64), Some(status)), "{document}");
        assert!(document["return_code"].is_null(), "{document}");
    };
    error(&not_a_number(), "unix.toml", &[], "error", 255);
    error(&not_a_number(), "windows.toml", &[], "error", 32);
    error(&not_a_number(), "host.toml", &[], "error", OF_HOST);
    error(&unsupported, "unix.toml", &[], "error", 3);
    error(&sql, "unix.toml", &["--sql", "oracle", "--preprocess"], "error", 3);
    // A description which does not fit the program.
    f.write("in.toml", "format = 1\n[[parameters]]\nname = \"L\"\nrest = \"initialized\"\n");
    error(&not_a_number(), "unix.toml", &["--input", "in.toml"], "input", 3);
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink("/dev/full", f.0.join("data")).unwrap();
        error(&with_file("data", "open output f\nwrite r from \"abc\"\nstop run."), "unix.toml", &[], "output", 255);
    }
}

/// EXS-047 and 053: `cobaltite test` tells of its cases as before: a run-time error and an item whose content is not known end only their case.
#[test]
fn cobaltite_test_has_its_own_status() {
    let unknown = "entry \"MFUT_UNKNOWN\".\naccept v from environment e\ndisplay v\ngoback.\n";
    let suite = |more: &str| {
        format!(
            "identification division.\nprogram-id. M.\ndata division.\nworking-storage section.\n01 g.\n 03 n pic 9(3).\n01 m1 pic 9(3) value 0.\n01 v pic x(5).\n\
             01 e pic x(20) value \"NO_SUCH_VAR_X\".\nprocedure division.\ngoback.\nentry \"MFUT_GOOD\".\ngoback.\nentry \"MFUT_BAD\".\nmove \"1 2\" to g\nadd n to m1\ngoback.\n{more}end program M.\n"
        )
    };
    let native: Vec<&str> = match native::options() {
        Ok(options) => ["--compiled"].into_iter().chain(options.iter().map(String::as_str)).collect(),
        Err(why) => return eprintln!("Skipped: {why}."),
    };
    let f = Folder::new("test", &[]);
    for (way, source, errored) in [(&[][..], suite(unknown), 2), (&native, suite(unknown), 2), (&["--java"], suite(""), 1)] {
        f.write("m.cbl", &source);
        let o = f.cobaltite(&[&["test", "--json"], MF, way, &["m.cbl"]].concat());
        let document: serde_json::Value = serde_json::from_slice(&o.stdout).unwrap_or_else(|e| panic!("{way:?} {e}: {}", shown(&o)));
        let of = |name: &str| document["summary"][name].as_i64();
        assert_eq!((o.status.code(), of("passed"), of("errored"), of("failed")), (Some(1), Some(1), Some(errored), Some(0)), "{way:?}: {document}");
        assert!(document.to_string().contains("(error 163, COBRT163"), "{way:?}: {document}");
    }
}

/// EXS-049: `cobaltite sql` keeps 3 for a program which error 163 ends: it is the status of the command, not that of the program.
#[test]
fn cobaltite_sql_has_its_own_status() {
    let source = fixed(&program("exec sql include sqlca end-exec.\n01 g.\n 03 n pic 9(3).\n01 m1 pic 9(3) value 0.", "exec sql commit end-exec\nmove \"1 2\" to g\nadd n to m1\nstop run."));
    let f = Folder::new("sql", &[("m.cbl", &source), ("in.toml", "format = 1\n[[sql]]\nstatement = \"commit\"\nsqlcode = 0\n")]);
    let o = f.cobaltite(&[&["sql"], SQL, &["--input", "in.toml", "m.cbl"]].concat());
    assert!(o.status.code() == Some(3) && String::from_utf8_lossy(&o.stderr).contains("(error 163, COBRT163"), "{}", shown(&o));
}

/// EXS-050: a run with --coverage which a run-time error ends has its status, and its file (emrunt 4.2.6).
#[test]
fn a_run_with_coverage_has_the_status_too_emrunt() {
    let f = Folder::new("coverage", &[("m.cbl", &not_a_number())]);
    let o = f.cobaltite(&[&["run"], MF, &["--coverage=cov.json", "m.cbl"]].concat());
    assert!(o.status.code() == Some(255) && f.0.join("cov.json").is_file(), "{}", shown(&o));
}

/// EXS-066: INVOKE of a class of the class library which is not executed is no run-time error: 3.
#[test]
fn a_class_which_is_not_executed_keeps_3() {
    let source = "program-id. M.\nclass-control.\n    colr is class \"colrdlg\".\ndata division.\nworking-storage section.\n01 o object reference.\nprocedure division.\n    display \"A\"\n    invoke colr \"new\" returning o\n    stop run.\nend program M.\n";
    check(&[Case { ways: &[RUN], ..case("exs-066", source.to_string(), 3, "A\n", &["there is no class \"colrdlg\" in this run"]) }], |_| {});
}

/// EXS-052: the example of docs/using/status.md, the same in the three languages: the script finds 255 and 3 apart, and the page tells where else
/// 255 comes from: RETURN-CODE of -1 (HRLHLHPDFC06), `ssh` and `xargs`, which stops at it.
#[test]
fn the_guide_on_the_status_of_a_run_time_error_emrunt() {
    let pages = [include_str!("../../../docs/using/status.md"), include_str!("../../../docs/zh/using/status.md"), include_str!("../../../docs/ja/using/status.md")].map(|p| p.replace('\r', ""));
    let script = |page: &str| {
        let section = page.split_once("<a id=\"a-run-time-error-ends-with-255\"></a>\n").expect("the section").1;
        let section = section[3..].split("\n## ").next().unwrap().to_string();
        let script = section.split_once("```sh\n").expect("the script").1.split_once("```").unwrap().0.to_string();
        (section, script)
    };
    let [english, chinese, japanese] = pages.each_ref().map(|p| script(p));
    for (section, own) in [&english, &chinese, &japanese] {
        assert_eq!(own, &english.1);
        for part in ["255", "32", "`platform = \"windows\"`", "`MOVE -1 TO RETURN-CODE`", "`STOP RUN GIVING 3`", "`end`", "`ssh`", "`xargs`", "`sh -c '… || exit 1'`", "CHECKDIV\"OSVS\""] {
            assert!(section.contains(part), "{part} is not in {section}");
        }
    }
    if cfg!(windows) {
        return;
    }
    let f = Folder::new("guide", &[]);
    f.write("cobaltite", &format!("#!/bin/sh\ncommand=$1; shift\nexec '{}' $command --format FREE --rules unix.toml \"$@\"\n", env!("CARGO_BIN_EXE_cobaltite")));
    let path = format!("{}:{}", f.0.display(), std::env::var("PATH").unwrap());
    f.done(Command::new("chmod").args(["+x", "cobaltite"]));
    let sh = |script: &str| f.done(Command::new("sh").args(["-c", script]).env("PATH", &path));
    let told = |source: &str| {
        f.write("pay.cbl", source);
        String::from_utf8(sh(&english.1).stdout).unwrap().lines().last().unwrap().to_string()
    };
    assert_eq!(told(&program("", "stop run.")), "done");
    assert_eq!(told(&not_a_number()), "run-time error");
    assert_eq!(told(&program("", "call \"CBL_ERROR_PROC\"\nstop run.")), "stopped by Cobaltite, or before the run");
    assert_eq!(told(&program("", "move 7 to return-code\nstop run.")), "the program gave a return code");
    // The same numbers without an error: only `end` of --json tells.
    assert_eq!(told(&program("", "move -1 to return-code\nstop run.")), "run-time error");
    let o = f.cobaltite(&[&["run", "--json"], MF, &["pay.cbl"]].concat());
    let document: serde_json::Value = serde_json::from_slice(&o.stdout).unwrap();
    assert_eq!((document["end"].as_str(), document["exit"].as_i64()), (Some("returned"), Some(255)), "{document}");
    assert_eq!(told(&program("", "stop run giving 3.")), "stopped by Cobaltite, or before the run");
    // xargs starts no further program after 255, and goes on with what the page advises.
    f.write("pay.cbl", &not_a_number());
    let runs = |command: &str| String::from_utf8(sh(&format!("printf 'pay.cbl\\npay.cbl\\n' | xargs -n 1 {command}")).stdout).unwrap().matches("A\n").count();
    assert_eq!((runs("cobaltite run --dialect mf"), runs("sh -c 'cobaltite run --dialect mf \"$1\" || exit 1' x")), (1, 2));
}
