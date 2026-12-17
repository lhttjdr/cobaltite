//! Compiles the programs in `tests/compile` with `cobaltite compile`, and checks that each does
//! what `cobaltite run` does with it: the same output, messages, exit code and files.
//! `<name>.in` is the standard input of `<name>.cbl`, and `<name>.args` has more options, such as the dialect.
//! `rules/<name>.toml`, if there is one, is given to both with `--rules`.
//! `<name>.execute` has what the program gets when it is executed: its arguments, and `--debugging`
//! for the switch for USE FOR DEBUGGING. `<name>.mcs` names the configuration of a message control
//! system, which `run` gets with `--mcs` and the program with `COBALTITE_MCS`. `<name>.sources`
//! names more sources, in this folder, which both get after `<name>.cbl`, in that order.
//! Needs clang, as `tests/native` tells; without it the tests are skipped.

mod native;

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

const PROGRAMS: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/compile");

fn cobaltite() -> Command {
    Command::new(env!("CARGO_BIN_EXE_cobaltite"))
}

fn input(name: &str) -> Stdio {
    fs::File::open(Path::new(PROGRAMS).join(format!("{name}.in"))).map_or_else(|_| Stdio::null(), Stdio::from)
}

fn words(name: &str, extension: &str) -> Vec<String> {
    let text = fs::read_to_string(Path::new(PROGRAMS).join(format!("{name}.{extension}"))).unwrap_or_default();
    text.split_whitespace().map(String::from).collect()
}

fn args(name: &str) -> Vec<String> {
    words(name, "args")
}

fn shown(o: &Output) -> String {
    format!("exit {:?}\n--- out\n{}--- errors\n{}", o.status.code(), String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr))
}

/// The files in a folder, with what they have.
fn files(folder: &Path) -> Vec<(std::ffi::OsString, Vec<u8>)> {
    let mut all: Vec<_> = fs::read_dir(folder).unwrap().flatten().map(|e| (e.file_name(), fs::read(e.path()).unwrap())).collect();
    all.sort();
    all
}

#[test]
fn compiled_programs_do_what_run_does() {
    let options = match native::options() {
        Ok(o) => o,
        Err(why) => return eprintln!("Skipped: {why}."),
    };
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("compile-{}", std::process::id()));
    fs::create_dir_all(&work).unwrap();
    let mut names: Vec<String> = fs::read_dir(PROGRAMS).unwrap().flatten().filter_map(|e| e.file_name().to_str()?.strip_suffix(".cbl").map(String::from)).collect();
    names.sort();
    let mut wrong = Vec::new();
    for name in &names {
        let source = Path::new(PROGRAMS).join(format!("{name}.cbl"));
        let folders = ["run", "compiled"].map(|f| work.join(name).join(f));
        folders.iter().for_each(|f| fs::create_dir_all(f).unwrap());
        let (debugging, arguments): (Vec<String>, Vec<String>) = words(name, "execute").into_iter().partition(|w| w == "--debugging");
        // A description of the input, as --input of run and COBALTITE_INPUT of the program.
        let described = Path::new(PROGRAMS).join(format!("{name}.toml"));
        let described = described.exists().then_some(described);
        let input_option = described.iter().flat_map(|d| [std::ffi::OsStr::new("--input"), d.as_os_str()]);
        let mcs = words(name, "mcs").first().map(|m| Path::new(PROGRAMS).join(m));
        let mcs_option = mcs.iter().flat_map(|m| [std::ffi::OsStr::new("--mcs"), m.as_os_str()]);
        // Rules of its own, for both.
        let rules = Path::new(PROGRAMS).join("rules").join(format!("{name}.toml"));
        let rules = rules.exists().then_some(rules);
        let rules_option = || rules.iter().flat_map(|r| [std::ffi::OsStr::new("--rules"), r.as_os_str()]);
        let more: Vec<PathBuf> = words(name, "sources").iter().map(|s| Path::new(PROGRAMS).join(s)).collect();
        let ran = cobaltite()
            .arg("run")
            .args(input_option)
            .args(mcs_option)
            .args(rules_option())
            .args(args(name))
            .args(&debugging)
            .arg(&source)
            .args(&more)
            .arg("--")
            .args(&arguments)
            .current_dir(&folders[0])
            .stdin(input(name))
            .output()
            .unwrap();
        let program = work.join(name).join("program");
        let compiled = cobaltite().arg("compile").args(options).args(rules_option()).args(args(name)).arg(&source).args(&more).arg("-o").arg(&program).output().unwrap();
        if !compiled.status.success() {
            wrong.push(format!("{name}: not compiled\n{}", shown(&compiled)));
            continue;
        }
        // Nothing else, such as a warning of the linker.
        let told = String::from_utf8_lossy(&compiled.stderr).lines().filter(|l| !l.contains("only assumed")).count();
        if !compiled.stdout.is_empty() || told > 0 {
            wrong.push(format!("{name}: compile told more than the rules which are only assumed\n{}", shown(&compiled)));
            continue;
        }
        let executed = Command::new(&program)
            .args(&arguments)
            .envs((!debugging.is_empty()).then_some(("COBALTITE_DEBUGGING", "1")))
            .envs(described.iter().map(|d| ("COBALTITE_INPUT", d.as_os_str())))
            .envs(mcs.iter().map(|m| ("COBALTITE_MCS", m.as_os_str())))
            .current_dir(&folders[1])
            .stdin(input(name))
            .output()
            .unwrap();
        // Which rules are only assumed, compile tells when it compiles, and run when it executes.
        let assumed = |o: &Output| String::from_utf8_lossy(&o.stderr).lines().find(|l| l.contains("only assumed")).map(String::from);
        if assumed(&ran) != assumed(&compiled) {
            wrong.push(format!("{name}: run and compile do not tell the same rules which are only assumed\n{}\n{}", shown(&ran), shown(&compiled)));
            continue;
        }
        let ran = match assumed(&ran) {
            Some(line) => Output { stderr: String::from_utf8_lossy(&ran.stderr).replacen(&format!("{line}\n"), "", 1).into_bytes(), ..ran },
            None => ran,
        };
        // Messages tell the file as it was given.
        let (ran, executed) = (shown(&ran), shown(&executed));
        if ran != executed {
            wrong.push(format!("{name}: run\n{ran}\ncompiled\n{executed}"));
        } else if files(&folders[0]) != files(&folders[1]) {
            wrong.push(format!("{name}: the files which it wrote differ, in {}", work.join(name).display()));
        }
    }
    assert!(wrong.is_empty(), "{} of {} programs differ:\n{}", wrong.len(), names.len(), wrong.join("\n\n"));
    // Kept when something differs, to look at.
    fs::remove_dir_all(&work).unwrap();
}

/// [MF] What a compiled program cannot do yet of native OO COBOL, and which is seen only when it
/// is executed, ends it with a message: "raiseException" of Base (20.2.2 of "OO Programming
/// with Object COBOL"), whose exception handler is a method written in COBOL.
#[test]
fn objects_which_are_not_compiled_yet_end_the_program() {
    let options = match native::options() {
        Ok(o) => o,
        Err(why) => return eprintln!("Skipped: {why}."),
    };
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("raising-{}", std::process::id()));
    fs::create_dir_all(&work).unwrap();
    let source = work.join("raising.cbl");
    let lines = [
        "       IDENTIFICATION DIVISION.",
        "       PROGRAM-ID. RAISING.",
        "       ENVIRONMENT DIVISION.",
        "       OBJECT SECTION.",
        "       CLASS-CONTROL.",
        "           Account IS CLASS \"account\".",
        "       DATA DIVISION.",
        "       WORKING-STORAGE SECTION.",
        "       01 A OBJECT REFERENCE.",
        "       01 N PIC X(4) COMP-5 VALUE 3.",
        "       PROCEDURE DIVISION.",
        "           INVOKE Account \"new\" RETURNING A",
        "           INVOKE A \"raiseException\" USING N",
        "           STOP RUN.",
        "       END PROGRAM RAISING.",
        "       CLASS-ID. Account INHERITS FROM Base.",
        "       OBJECT SECTION.",
        "       CLASS-CONTROL.",
        "           Account IS CLASS \"account\"",
        "           Base IS CLASS \"base\".",
        "       END CLASS Account.",
    ];
    fs::write(&source, lines.join("\n") + "\n").unwrap();
    let program = work.join("raising");
    let o = cobaltite().arg("compile").args(options).args(["--dialect", "MF"]).arg(&source).arg("-o").arg(&program).output().unwrap();
    assert!(o.status.success(), "{}", shown(&o));
    let o = Command::new(&program).current_dir(&work).output().unwrap();
    let errors = String::from_utf8_lossy(&o.stderr);
    assert!(
        errors.contains("not supported in a compiled program yet: \"raiseException\" of Base, which executes the exception handler, a method written in COBOL"),
        "{}",
        shown(&o)
    );
    assert_ne!(o.status.code(), Some(0), "{}", shown(&o));
    fs::remove_dir_all(&work).unwrap();
}

/// The arithmetic which compiled programs do in their code instead of calling the runtime is
/// the same: each program in `tests/inline` does the same with `run`, compiled, and compiled
/// with `COBALTITE_NO_INLINE`, with each of the rules in `tests/inline/rules` which
/// `<name>.rules` names; and its code is not the same with and without that.
#[test]
fn numbers_in_the_code_are_what_run_has() {
    let options = match native::options() {
        Ok(o) => o,
        Err(why) => return eprintln!("Skipped: {why}."),
    };
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/inline");
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("inline-{}", std::process::id()));
    let mut names: Vec<String> = fs::read_dir(&folder).unwrap().flatten().filter_map(|e| e.file_name().to_str()?.strip_suffix(".cbl").map(String::from)).collect();
    names.sort();
    let without_assumed = |o: &Output| {
        let errors = String::from_utf8_lossy(&o.stderr).lines().filter(|l| !l.contains("only assumed")).map(|l| format!("{l}\n")).collect::<String>();
        shown(&Output { stderr: errors.into_bytes(), ..o.clone() })
    };
    let mut wrong = Vec::new();
    let mut count = 0;
    for name in &names {
        let source = folder.join(format!("{name}.cbl"));
        let all = fs::read_to_string(folder.join(format!("{name}.rules"))).unwrap();
        for rules in all.split_whitespace() {
            count += 1;
            let rules_file = folder.join("rules").join(format!("{rules}.toml"));
            let here = work.join(name).join(rules);
            fs::create_dir_all(&here).unwrap();
            let with_rules = |command: &str| {
                let mut c = cobaltite();
                c.arg(command).arg("--rules").arg(&rules_file).current_dir(&here).stdin(Stdio::null()).env_remove("COBALTITE_NO_INLINE");
                c
            };
            let ran = with_rules("run").arg(&source).output().unwrap();
            let mut code = Vec::new();
            for inline in [true, false] {
                let program = here.join(if inline { "inline" } else { "calls" });
                let compile = |c: &mut Command| {
                    if !inline {
                        c.env("COBALTITE_NO_INLINE", "1");
                    }
                    c.args(options).arg(&source).arg("-o").arg(&program).output().unwrap()
                };
                let compiled = compile(with_rules("compile").arg("--emit-llvm"));
                code.push(fs::read_to_string(program.with_extension("ll")).unwrap_or_default());
                let compiled = if compiled.status.success() { compile(&mut with_rules("compile")) } else { compiled };
                if !compiled.status.success() {
                    wrong.push(format!("{name} with {rules}: not compiled\n{}", shown(&compiled)));
                    continue;
                }
                let executed = Command::new(&program).current_dir(&here).stdin(Stdio::null()).output().unwrap();
                let (ran, executed) = (without_assumed(&ran), shown(&executed));
                if ran != executed {
                    wrong.push(format!("{name} with {rules}, {}: run\n{ran}\ncompiled\n{executed}", if inline { "in the code" } else { "with calls" }));
                }
            }
            if code[0] == code[1] {
                wrong.push(format!("{name} with {rules}: nothing is in the code"));
            }
        }
    }
    assert!(wrong.is_empty(), "{} of {count} differ:\n{}", wrong.len(), wrong.join("\n\n"));
    fs::remove_dir_all(&work).unwrap();
}

/// A link level of CICS cannot have the storage of a program which a level before it uses while
/// something still uses it, as the programs in `tests/compile/refused` do: the run ends there,
/// and does not go on with what would be wrong.
#[test]
fn storage_which_a_link_level_still_uses_is_not_supported() {
    let options = match native::options() {
        Ok(o) => o,
        Err(why) => return eprintln!("Skipped: {why}."),
    };
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("refused-levels-{}", std::process::id()));
    fs::create_dir_all(&work).unwrap();
    let refused = Path::new(PROGRAMS).join("refused");
    let cases = [
        ("cics-commarea", "A\nB abcd\n", "not supported when compiling: RCMA is used in a program which LINK started, while its storage has the COMMAREA of a link level"),
        ("cics-address", "U\nB\n", "not supported when compiling: RADU is used in a program which LINK started, after an address of its storage was given"),
    ];
    for (name, out, text) in cases {
        let program = work.join(name);
        let compiled = cobaltite().arg("compile").args(options).args(["--dialect", "ibm"]).arg(refused.join(format!("{name}.cbl"))).arg("-o").arg(&program).output().unwrap();
        assert!(compiled.status.success(), "{name}: {}", shown(&compiled));
        let executed = Command::new(&program).env("COBALTITE_INPUT", refused.join(format!("{name}.toml"))).current_dir(&work).stdin(Stdio::null()).output().unwrap();
        assert_eq!(executed.status.code(), Some(3), "{name}: {}", shown(&executed));
        assert_eq!(String::from_utf8_lossy(&executed.stdout), out, "{name}: {}", shown(&executed));
        assert!(String::from_utf8_lossy(&executed.stderr).contains(text), "{name}: {}", shown(&executed));
    }
    fs::remove_dir_all(&work).unwrap();
}

#[test]
fn what_is_not_supported_is_reported() {
    let options = match native::options() {
        Ok(o) => o,
        Err(why) => return eprintln!("Skipped: {why}."),
    };
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("refused-{}", std::process::id()));
    fs::create_dir_all(&work).unwrap();
    let source = work.join("refused.cbl");
    fs::write(&source, "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. REFUSED.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n       01 X PIC X(5) VALUE \"ABCDE\".\n       01 N PIC 99.\n       PROCEDURE DIVISION.\n           DISPLAY FUNCTION EXCEPTION-STATUS.\n           STOP RUN.\n").unwrap();
    let program = work.join("refused");
    let o = cobaltite().arg("compile").args(options).args(["--dialect", "GC"]).arg(&source).arg("-o").arg(&program).output().unwrap();
    assert_eq!(o.status.code(), Some(1), "{}", shown(&o));
    let errors = String::from_utf8_lossy(&o.stderr);
    assert!(errors.contains("refused.cbl:8:12: not supported when compiling: EXCEPTION-STATUS and EXCEPTION-FILE"), "{errors}");
    assert!(!program.exists());
    fs::remove_dir_all(&work).unwrap();
}

/// The libraries which `compile` links a program with are those which rustc tells that the
/// runtime needs, as a static library: a new version of Rust can need others. On Windows rustc
/// also tells `/defaultlib:msvcrt`, for the C runtime, which the linker gets from the runtime
/// itself; if it does not go with what clang gives, the linker warns, and
/// `compiled_programs_do_what_run_does` fails. On macOS rustc also tells `-framework` and a
/// framework, which `FRAMEWORKS` has. Anything else which rustc tells is not given.
#[test]
fn the_libraries_are_those_which_the_runtime_needs() {
    let profile = Path::new(env!("CARGO_BIN_EXE_cobaltite")).parent().unwrap();
    let mut rustc = Command::new(std::env::var("CARGO").unwrap_or_else(|_| "cargo".into()));
    rustc.args(["rustc", "-p", "cobaltite-native", "--lib", "--target-dir"]).arg(profile.parent().unwrap());
    if !cfg!(debug_assertions) {
        rustc.arg("--release");
    }
    let o = rustc.args(["--", "--print", "native-static-libs"]).output().unwrap();
    let errors = String::from_utf8_lossy(&o.stderr);
    let Some(told) = errors.lines().find_map(|l| l.split_once("native-static-libs:")).map(|(_, all)| all.trim().to_string()) else {
        panic!("rustc did not tell the libraries\n{}", shown(&o));
    };
    fn library(w: &str) -> Option<&str> {
        if cfg!(windows) { w.strip_suffix(".lib") } else { w.strip_prefix("-l") }
    }
    let (mut needed, mut frameworks, mut others) = (Vec::new(), Vec::new(), Vec::new());
    let mut words = told.split_whitespace();
    while let Some(w) = words.next() {
        match library(w) {
            Some(l) => needed.push(l),
            None if cfg!(windows) && w.starts_with("/defaultlib:") => {}
            None if w == "-framework" => frameworks.push(words.next().expect("a framework after -framework")),
            None => others.push(w),
        }
    }
    needed.sort_unstable();
    needed.dedup();
    let mut given = cobaltite_cli::link::LIBRARIES.to_vec();
    given.sort_unstable();
    let mut given_frameworks = cobaltite_cli::link::FRAMEWORKS.to_vec();
    given_frameworks.sort_unstable();
    assert_eq!((given, given_frameworks, others), (needed, frameworks, Vec::new()), "cobaltite_cli::link::LIBRARIES and FRAMEWORKS are not what rustc tells: {told}");
}

/// [MF] What a compiled program cannot do yet of native OO COBOL, and which can be seen when it
/// is compiled, is refused then: a message to a class of the class library whose methods execute
/// methods written in COBOL, as Callback does (clcalb00). Messages to its other classes are
/// executed, as `tests/compile/oo-characters-mf.cbl` and `oo-collections-mf.cbl` show.
#[test]
fn objects_which_are_not_compiled_yet_are_refused() {
    let options = match native::options() {
        Ok(o) => o,
        Err(why) => return eprintln!("Skipped: {why}."),
    };
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("refused-objects-{}", std::process::id()));
    fs::create_dir_all(&work).unwrap();
    let source = work.join("objects.cbl");
    let lines = [
        "       IDENTIFICATION DIVISION.",
        "       PROGRAM-ID. OBJECTS.",
        "       ENVIRONMENT DIVISION.",
        "       OBJECT SECTION.",
        "       CLASS-CONTROL.",
        "           Callback IS CLASS \"callback\".",
        "       DATA DIVISION.",
        "       WORKING-STORAGE SECTION.",
        "       01 A OBJECT REFERENCE.",
        "       PROCEDURE DIVISION.",
        "           INVOKE Callback \"new\" USING A RETURNING A",
        "           STOP RUN.",
    ];
    fs::write(&source, lines.join("\n") + "\n").unwrap();
    let program = work.join("objects");
    let o = cobaltite().arg("compile").args(options).args(["--dialect", "MF"]).arg(&source).arg("-o").arg(&program).output().unwrap();
    assert_eq!(o.status.code(), Some(1), "{}", shown(&o));
    let errors = String::from_utf8_lossy(&o.stderr);
    assert!(errors.contains("objects.cbl:11:12: not supported when compiling: INVOKE of callback, a class of the class library"), "{errors}");
    assert!(!program.exists());
    fs::remove_dir_all(&work).unwrap();
}
