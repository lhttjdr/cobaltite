//! Compiles the programs in `tests/compile` with `cobaltite compile`, and checks that each does
//! what `cobaltite run` does with it: the same output, messages, exit code and files.
//! `<name>.in` is the standard input of `<name>.cbl`, and `<name>.args` has more options, such as the dialect
//! (`{programs}` in them being this folder of the programs). `<name>.bytes` has the bytes which `run` writes,
//! exactly: on each line `out` (its standard output) or the name of a file, and the bytes in hexadecimal.
//! `rules/<name>.toml`, if there is one, is given to both with `--rules`.
//! `<name>.execute` has what the program gets when it is executed: its arguments, and `--debugging`
//! for the switch for USE FOR DEBUGGING. `<name>.mcs` names the configuration of a message control
//! system, which `run` gets with `--mcs` and the program with `COBALTITE_MCS`. `<name>.sources`
//! names more sources, in this folder, which both get after `<name>.cbl`, in that order. `<name>.env` has
//! environment variables for both, a `NAME=value` on each line, `@` in the value being the folder where it runs and
//! `{programs}` this folder of the programs. Each line of `<name>.shows` is in what `run` shows (its exit
//! code, output and messages); with `!` before it, it is not; with `unix:` or `windows:` before either, the line holds only
//! there. Each line of `<name>.disk` is the name of a file which it writes, as the system has it: hexadecimal bytes for
//! UNIX, and characters behind `windows:` for Windows.
//! Needs clang, as `tests/native` tells; without it the tests are skipped.

mod limit;
mod native;
mod parallel;
mod selection;
mod short_lines;
#[path = "../../../crates/cobaltite-interp/tests/mf_record_locks/relative_key.rs"]
mod relative_key;

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

const PROGRAMS: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/compile");

fn cobaltite() -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_cobaltite"));
    // Its configuration file of Pro*COBOL would count.
    command.env_remove("ORACLE_HOME");
    command
}

fn input(name: &str) -> Stdio {
    fs::File::open(Path::new(PROGRAMS).join(format!("{name}.in"))).map_or_else(|_| Stdio::null(), Stdio::from)
}

fn words(name: &str, extension: &str) -> Vec<String> {
    let text = fs::read_to_string(Path::new(PROGRAMS).join(format!("{name}.{extension}"))).unwrap_or_default();
    text.split_whitespace().map(String::from).collect()
}

/// The variables of `<name>.env`, for a program which runs in `folder`.
fn environment(name: &str, folder: &Path) -> Vec<(String, String)> {
    let text = fs::read_to_string(Path::new(PROGRAMS).join(format!("{name}.env"))).unwrap_or_default();
    let at = folder.display().to_string().replace('\\', "/");
    text.lines().filter_map(|l| l.split_once('=')).map(|(n, v)| (n.to_string(), v.replace('@', &at).replace("{programs}", PROGRAMS))).collect()
}

fn args(name: &str) -> Vec<String> {
    words(name, "args").into_iter().map(|w| w.replace("{programs}", PROGRAMS)).collect()
}

/// What `<name>.bytes` has: on each line `out` or the name of a file which it writes, and the
/// hexadecimal bytes which `run` writes there, exactly.
fn expected_bytes(name: &str) -> Vec<(String, Vec<u8>)> {
    let text = fs::read_to_string(Path::new(PROGRAMS).join(format!("{name}.bytes"))).unwrap_or_default();
    let hex = |h: &str| -> Vec<u8> { (0..h.len()).step_by(2).map(|i| u8::from_str_radix(&h[i..i + 2], 16).unwrap()).collect() };
    text.lines().filter_map(|l| l.trim().split_once(' ')).map(|(what, h)| (what.to_string(), hex(h))).collect()
}

/// Whether a line of messages is the warning of a point of behaviour no manual settles which the policy accepted,
/// `<file>: warning: <code> ...` (docs/unspecified-behaviour.md), that of an SQLCA which goes to a copy as a whole, or that of a
/// RETURN-CODE whose digits are shown.
fn is_accepted_point(line: &str) -> bool {
    let is_one = |rest: &str| rest.get(..6).is_some_and(cobaltite_rules::unspecified::is_code) || rest.starts_with(SQLCA_COPIED) || rest.contains(RETURN_CODE_DIGITS);
    line.split_once(": warning: ").is_some_and(|(_, rest)| is_one(rest))
}

/// The warning of a program which moves the SQLCA as a whole or passes it on (docs/using/input/sql.md).
const SQLCA_COPIED: &str = "the SQLCA goes as a whole to a copy or to another program.";

/// The warning of a program which shows RETURN-CODE or moves it to characters without a platform (docs/using/directives.md).
const RETURN_CODE_DIGITS: &str = "RETURN-CODE with 9 digits, and with 18 where it has 8 bytes, ";

fn shown(o: &Output) -> String {
    format!("exit {:?}\n--- out\n{}--- errors\n{}", o.status.code(), String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr))
}

/// The first line of `<name>.disk` for this system whose file is not in `folder`: the names of files go to UNIX as the bytes of the
/// program, hexadecimal there, and to Windows as its characters, behind `windows:` (docs/using/input/README.md, "The encoding of the source").
fn names_on_disk(name: &str, folder: &Path) -> Option<String> {
    let text = fs::read_to_string(Path::new(PROGRAMS).join(format!("{name}.disk"))).ok()?;
    let there: Vec<Vec<u8>> = fs::read_dir(folder).unwrap().flatten().map(|e| e.file_name().as_encoded_bytes().to_vec()).collect();
    let hex = |line: &str| (0..line.len()).step_by(2).map(|i| u8::from_str_radix(&line[i..i + 2], 16).unwrap()).collect::<Vec<u8>>();
    let is_missing = |line: &str| match line.strip_prefix("windows:") {
        Some(characters) => cfg!(windows) && !there.iter().any(|n| n == characters.as_bytes()),
        None => cfg!(unix) && !there.contains(&hex(line)),
    };
    text.lines().map(str::trim).filter(|l| !l.is_empty()).find(|l| is_missing(l)).map(String::from)
}

/// The files in a folder, with what they have.
fn files(folder: &Path) -> Vec<(std::ffi::OsString, Vec<u8>)> {
    let mut all: Vec<_> = fs::read_dir(folder).unwrap().flatten().map(|e| (e.file_name(), fs::read(e.path()).unwrap())).collect();
    all.sort();
    all
}

/// What differs between `run` and the compiled program for the program `name`, if anything.
fn compiled_differs(name: &str, work: &Path, options: &[String]) -> Option<String> {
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
        .envs(environment(name, &folders[0]))
        .current_dir(&folders[0])
        .stdin(input(name))
        .output()
        .unwrap();
    // What `run` has to show, so that the program fails on its own and not only when compiled
    // programs differ.
    let text = fs::read_to_string(Path::new(PROGRAMS).join(format!("{name}.shows"))).unwrap_or_default();
    let shows = shown(&ran);
    for line in text.lines().filter(|l| !l.is_empty()) {
        // A line with `unix:` or `windows:` before it holds only there.
        let line = match (line.strip_prefix("unix:"), line.strip_prefix("windows:")) {
            (Some(rest), _) if cfg!(unix) => rest,
            (_, Some(rest)) if cfg!(windows) => rest,
            (None, None) => line,
            _ => continue,
        };
        let is_wrong = match line.strip_prefix('!') {
            Some(not) => shows.contains(not),
            None => !shows.contains(line),
        };
        if is_wrong {
            return Some(format!("{name}: run does not show what {name}.shows has: {line}\n{shows}"));
        }
    }
    let program = work.join(name).join("program");
    let compiled = cobaltite().arg("compile").args(options).args(rules_option()).args(args(name)).arg(&source).args(&more).arg("-o").arg(&program).output().unwrap();
    if !compiled.status.success() {
        return Some(format!("{name}: not compiled\n{}", shown(&compiled)));
    }
    // Nothing else, such as a warning of the linker.
    let told = String::from_utf8_lossy(&compiled.stderr).lines().filter(|l| !l.contains("only assumed") && !is_accepted_point(l)).count();
    if !compiled.stdout.is_empty() || told > 0 {
        return Some(format!("{name}: compile told more than the rules which are only assumed\n{}", shown(&compiled)));
    }
    let executed = Command::new(&program)
        .args(&arguments)
        .envs((!debugging.is_empty()).then_some(("COBALTITE_DEBUGGING", "1")))
        .envs(described.iter().map(|d| ("COBALTITE_INPUT", d.as_os_str())))
        .envs(mcs.iter().map(|m| ("COBALTITE_MCS", m.as_os_str())))
        .envs(environment(name, &folders[1]))
        .current_dir(&folders[1])
        .stdin(input(name))
        .output()
        .unwrap();
    // Which rules are only assumed, compile tells when it compiles, and run when it executes.
    let assumed = |o: &Output| String::from_utf8_lossy(&o.stderr).lines().find(|l| l.contains("only assumed")).map(String::from);
    if assumed(&ran) != assumed(&compiled) {
        return Some(format!("{name}: run and compile do not tell the same rules which are only assumed\n{}\n{}", shown(&ran), shown(&compiled)));
    }
    let ran = match assumed(&ran) {
        Some(line) => Output { stderr: String::from_utf8_lossy(&ran.stderr).replacen(&format!("{line}\n"), "", 1).into_bytes(), ..ran },
        None => ran,
    };
    // So are the points of behaviour no manual settles which the policy accepted when the program was lowered
    // (docs/unspecified-behaviour.md): the same warnings, which the compiled program does not tell again.
    let accepted = |o: &Output| String::from_utf8_lossy(&o.stderr).lines().filter(|l| is_accepted_point(l)).map(String::from).collect::<Vec<_>>();
    if accepted(&ran) != accepted(&compiled) {
        return Some(format!("{name}: run and compile do not tell the same accepted points\n{}\n{}", shown(&ran), shown(&compiled)));
    }
    let ran = match accepted(&ran).is_empty() {
        true => ran,
        false => Output { stderr: String::from_utf8_lossy(&ran.stderr).lines().filter(|l| !is_accepted_point(l)).map(|l| format!("{l}\n")).collect::<String>().into_bytes(), ..ran },
    };
    // The bytes of the output, which the text below shows only as far as they are UTF-8.
    if ran.stdout != executed.stdout {
        return Some(format!("{name}: run wrote {:02X?}\ncompiled {:02X?}", ran.stdout, executed.stdout));
    }
    for (what, bytes) in expected_bytes(name) {
        let written = if what == "out" { Some(ran.stdout.clone()) } else { fs::read(folders[0].join(&what)).ok() };
        if written.as_ref() != Some(&bytes) {
            return Some(format!("{name}: run wrote {written:02X?} to {what}, not {bytes:02X?}"));
        }
    }
    // Messages tell the file as it was given.
    let (ran, executed) = (shown(&ran), shown(&executed));
    if ran != executed {
        return Some(format!("{name}: run\n{ran}\ncompiled\n{executed}"));
    } else if files(&folders[0]) != files(&folders[1]) {
        return Some(format!("{name}: the files which it wrote differ, in {}", work.join(name).display()));
    } else if let Some(missing) = names_on_disk(name, &folders[0]) {
        return Some(format!("{name}: there is no file with the name which {name}.disk has: {missing}"));
    }
    None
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
    assert!(names.len() >= 434, "only {} programs in {PROGRAMS}", names.len());
    // The programs are compiled and executed on several threads; the messages keep their order.
    let names = selection::selected(names, |n| n);
    let wrong: Vec<String> = parallel::each(&names, || (), |_, name| compiled_differs(name, &work, options)).into_iter().flatten().collect();
    assert!(wrong.is_empty(), "{} of {} programs differ:\n{}", wrong.len(), names.len(), wrong.join("\n\n"));
    // Kept when something differs, to look at.
    fs::remove_dir_all(&work).unwrap();
}

/// An EXTERNAL file which one program writes with ADVANCING and another without is not translated to Java: IBM, as all have to write it
/// with the phrase (Enterprise COBOL 6.4 Language Reference, p. 474), and Micro Focus with variable format, where no page tells
/// what is written (HRLHLHPDFC0E), UFI052.
#[test]
fn external_file_with_and_without_advancing_is_not_translated_to_java() {
    for (name, dialect, places) in [("external-advancing-ibm", "IBM", ["30:19", "10:19"]), ("external-advancing-mf", "MF", ["28:19", "8:19"])] {
        let to = std::env::temp_dir().join(format!("cobaltite-{name}-{}", std::process::id()));
        let program = Path::new(PROGRAMS).join(format!("{name}.cbl"));
        let run = Command::new(env!("CARGO_BIN_EXE_cobaltite")).args(["java", "--dialect", dialect]).arg(program).arg("-o").arg(&to).output().unwrap();
        let _ = fs::remove_dir_all(&to);
        let text = String::from_utf8_lossy(&run.stderr).into_owned() + &String::from_utf8_lossy(&run.stdout);
        assert!(!run.status.success(), "{name}: {text}");
        for place in places {
            let message = format!("{name}.cbl:{place}: not supported in Java: the EXTERNAL file F, as whether it is written with ADVANCING is not the same in all programs");
            assert!(text.contains(&message), "{name}: {text}");
        }
        assert_eq!(text.contains(" (UFI052 unspecified.files."), dialect == "MF", "{name}: {text}");
    }
}

/// A message without a place in the program names the first file as it was given, in compiled programs too: not its whole path, and not a copybook
/// which the program has first. No manual tells it, as it is how `cobaltite run` words its messages.
#[test]
fn a_message_without_a_place_names_the_source_as_given() {
    let options = match native::options() {
        Ok(o) => o,
        Err(why) => return eprintln!("Skipped: {why}."),
    };
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("source-as-given-{}", std::process::id()));
    fs::create_dir_all(work.join("sub")).unwrap();
    let text = fs::read_to_string(Path::new(PROGRAMS).join("needs-description-commarea-ibm.cbl")).unwrap().replace("\r\n", "\n");
    let with_copy = text.replace("           DISPLAY \"A\".\n", "           COPY SHOWS.\n");
    assert_ne!(text, with_copy);
    fs::write(work.join("sub/SHOWS.cpy"), "           DISPLAY \"A\".\n").unwrap();
    let needs = "the program needs CICS, but there is no `cics` in the description of the input";
    for language in ["", "zh/", "ja/"] {
        let page = fs::read_to_string(format!("{}/../../docs/{language}using/compiled.md", env!("CARGO_MANIFEST_DIR"))).unwrap();
        assert!(page.contains(&format!("sub/orders.cbl:0:0: {needs}")), "{language}");
    }
    // `./` stays only in the name as it was given.
    for (source, text) in [("sub/orders.cbl", &text), ("./sub/orders.cbl", &text), ("./sub/copies.cbl", &with_copy)] {
        fs::write(work.join(source), text).unwrap();
        let given = ["--dialect", "IBM", "--preprocess", "-I", "sub", source];
        let ran = cobaltite().arg("run").args(given).current_dir(&work).stdin(Stdio::null()).output().unwrap();
        let program = work.join("orders");
        let compiled = cobaltite().arg("compile").args(options).args(given).arg("-o").arg(&program).current_dir(&work).output().unwrap();
        assert!(compiled.status.success(), "{}", shown(&compiled));
        let executed = Command::new(&program).current_dir(&work).stdin(Stdio::null()).output().unwrap();
        assert!(String::from_utf8_lossy(&ran.stderr).contains(&format!("{source}:0:0: {needs}")), "{}", shown(&ran));
        assert_eq!(shown(&executed), shown(&ran));
    }
    fs::remove_dir_all(&work).unwrap();
}

/// The guide on compiled programs, `docs/using/compiled.md`, in each language: its example is the program `external-advancing-ibm`, its
/// description that of `needs-description-given-ibm`, and its messages those which these tests want.
#[test]
fn guide_on_compiled_programs_has_the_tested_programs() {
    let read = |name: &str| fs::read_to_string(Path::new(PROGRAMS).join(name)).unwrap().replace("\r\n", "\n");
    let example: String = read("external-advancing-ibm.cbl").lines().filter(|l| l.get(6..7) != Some("*")).map(|l| format!("{l}\n")).collect();
    let refused = "writing without ADVANCING to the EXTERNAL file F, which another program writes with ADVANCING";
    let needs = "EXEC CICS is only executed with a description of the input, which has what it gives";
    assert!(read("external-advancing-ibm.shows").contains(refused) && read("needs-description-cics-ibm.shows").contains(needs));
    assert_eq!(read("external-advancing-level-mf.args"), "--dialect MF --unspecified UFI052=unguaranteed\n");
    assert!(read("external-advancing-all-ibm.cbl").contains("AFTER ADVANCING 1 LINE"));
    for language in ["", "zh/", "ja/"] {
        let path = format!("{}/../../docs/{language}using/compiled.md", env!("CARGO_MANIFEST_DIR"));
        let page = fs::read_to_string(&path).unwrap().replace("\r\n", "\n");
        assert!(page.contains("`aaaa<LF>bbbbeeeecccc<LF>`") && page.contains("`<LF>aaaa<LF>bbbb<LF>eeee<LF>cccc<LF>`"), "{path}");
        for part in [&format!("```cobol\n{example}```"), &format!("```toml\n{}```", read("needs-description-given-ibm.toml")), refused, needs, "AFTER ADVANCING 1 LINE", "COBALTITE_INPUT=case.toml", "--dialect MF --unspecified UFI052=unguaranteed"] {
            assert!(page.contains(part), "{path} does not have {part}");
        }
    }
    // With the dialect of Micro Focus the example is written, also where UFI052 is accepted (HRLHLHPDFC0E).
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("advancing-guide-{}", std::process::id()));
    fs::create_dir_all(&work).unwrap();
    let named = example.replace("ASSIGN TO OUTF", "ASSIGN TO \"OUTF\"");
    let with_phrase = ["aaaa", "cccc", "eeee"].iter().fold(named.clone(), |p, r| p.replace(&format!("FROM \"{r}\""), &format!("FROM \"{r}\" AFTER ADVANCING 1 LINE")));
    assert_eq!((named.matches("\"OUTF\"").count(), with_phrase.matches("AFTER ADVANCING 1 LINE").count()), (2, 3));
    let (alone, lines) = ("aaaa\nbbbbeeeecccc\n", "\naaaa\nbbbb\neeee\ncccc\n");
    for (source, more, bytes) in [(&named, &[][..], alone), (&named, &["--unspecified", "UFI052=unguaranteed"][..], alone), (&with_phrase, &[][..], lines)] {
        fs::write(work.join("a.cbl"), source).unwrap();
        let o = cobaltite().args(["run", "--dialect", "MF"]).args(more).arg("a.cbl").current_dir(&work).stdin(Stdio::null()).output().unwrap();
        assert!(o.status.success() && String::from_utf8_lossy(&o.stdout).replace("\r\n", "\n") == "OPEN\nEND\n", "{}", shown(&o));
        assert!(!String::from_utf8_lossy(&o.stderr).contains("UFI052"), "{}", shown(&o));
        assert_eq!(fs::read_to_string(work.join("OUTF")).unwrap(), bytes);
    }
    fs::remove_dir_all(&work).unwrap();
}

/// HOSTFD (HRCDRHCDIR8S) in compiled programs, as `run` has it: the record area of a file is there only while the file is
/// open; access outside OPEN and bytes which nothing has filled since OPEN are UFI039 and UFI040, those after a shorter record
/// (HRLHLHPDFB02) UFI041, and a closed file keeps its statuses.
#[test]
fn record_areas_while_open_in_compiled_programs_hrcdrhcdir8s() {
    let options = match native::options() {
        Ok(o) => o,
        Err(why) => return eprintln!("Skipped: {why}."),
    };
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("compile-hostfd-{}", std::process::id()));
    fs::create_dir_all(&work).unwrap();
    for name in [
        "hostfd-ufi039-mf",
        "hostfd-ufi040-mf",
        "hostfd-ufi041-mf",
        "hostfd-ufi041-unguaranteed-mf",
        "rest-of-area-mf",
        "hostfd-environment-mf",
        "hostfd-argument-mf",
        "hostfd-set-mf",
        "hostfd-unguaranteed-mf",
        "hostfd-status-mf",
        "hostfd-initialize-mf",
        "hostfd-same-area-mf",
        "hostfd-external-mf",
        "hostfd-exit-giving-mf",
        "hostfd-stop-giving-mf",
        "hostfd-status-part-mf",
    ] {
        if let Some(wrong) = compiled_differs(name, &work, options) {
            panic!("{wrong}");
        }
    }
    fs::remove_dir_all(&work).unwrap();
}

/// A READ of a two-way pipe in a compiled program (BKFHFHNAMES015), as with `run`: it waits for a slow command and warns once, and
/// only COBALTITE_PIPE_WAIT ends it.
#[cfg(unix)]
#[test]
fn compiled_programs_wait_for_a_two_way_pipe_bkfhfhnames015() {
    let options = match native::options() {
        Ok(o) => o,
        Err(why) => return eprintln!("Skipped: {why}."),
    };
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("pipe-wait-{}", std::process::id()));
    fs::create_dir_all(&work).unwrap();
    let (source, rules, program) = (work.join("p.cbl"), Path::new(PROGRAMS).join("rules/pipes-mf.toml"), work.join("program"));
    let text = "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. P.\n       ENVIRONMENT DIVISION.\n       INPUT-OUTPUT SECTION.\n       FILE-CONTROL.\n\
                \x20          SELECT F ASSIGN TO \"| sleep 3; echo late\"\n           LINE SEQUENTIAL FILE STATUS S.\n       DATA DIVISION.\n       FILE SECTION.\n\
                \x20      FD F.\n       01 R PIC X(5).\n       WORKING-STORAGE SECTION.\n       01 S PIC XX.\n       PROCEDURE DIVISION.\n           OPEN I-O F\n\
                \x20          READ F\n           DISPLAY R S\n           CLOSE F\n           STOP RUN.\n";
    fs::write(&source, text).unwrap();
    let compiled = cobaltite().arg("compile").args(options).args(["--dialect", "MF", "--rules"]).arg(&rules).arg(&source).arg("-o").arg(&program).output().unwrap();
    assert!(compiled.status.success(), "{}", shown(&compiled));
    for (variable, is_well, out, told) in [
        ("COBALTITE_PIPE_WARNING", true, "late 00\n", "warning: the command sleep 3; echo late of the file F has written nothing for 1 seconds; it may wait for the end of its input"),
        ("COBALTITE_PIPE_WAIT", false, "", "reading F: the command sleep 3; echo late of the file F has written nothing for 1 seconds, the longest time which COBALTITE_PIPE_WAIT allows"),
    ] {
        let ran = Command::new(&program).env(variable, "1").current_dir(&work).stdin(Stdio::null()).output().unwrap();
        assert_eq!((ran.status.success(), String::from_utf8_lossy(&ran.stdout).as_ref()), (is_well, out), "{variable}: {}", shown(&ran));
        assert_eq!(String::from_utf8_lossy(&ran.stderr).matches(told).count(), 1, "{variable}: {}", shown(&ran));
    }
    let _ = fs::remove_dir_all(&work);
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
    // Each program with each of its rules, on several threads; the messages keep their order.
    let cases: Vec<(String, String)> = names
        .iter()
        .flat_map(|name| {
            let all = fs::read_to_string(folder.join(format!("{name}.rules"))).unwrap();
            all.split_whitespace().map(|rules| (name.clone(), rules.to_string())).collect::<Vec<_>>()
        })
        .collect();
    let count = cases.len();
    assert!(count >= 72, "only {count} cases in {}", folder.display());
    let wrong: Vec<String> = parallel::each(&cases, || (), |_, (name, rules)| {
        let mut wrong = Vec::new();
        let source = folder.join(format!("{name}.cbl"));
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
        wrong
    })
    .into_iter()
    .flatten()
    .collect();
    assert!(wrong.is_empty(), "{} of {count} differ:\n{}", wrong.len(), wrong.join("\n\n"));
    fs::remove_dir_all(&work).unwrap();
}

/// UDI016 where a compiled program reads a COMP item with COMP"UNPACKED" which has a byte that is neither a digit nor its
/// sign, besides arithmetic and SORT (`comp-unpacked-mf`, `comp-unpacked-sort-mf`): in XML GENERATE and JSON GENERATE, as a
/// value and where SUPPRESS compares it with ZERO, as the place of a DISPLAY on the screen, and as a host variable of EXEC
/// SQL. At the default level and at one which asks for more, compiled as with `run`: nothing
/// is shown after it (zms1742952256573, ldo1742952238637; RM/COBOL User's Guide 12, pp. 461-462).
#[test]
fn comp_unpacked_bytes_not_valid_are_refused_where_read_udi016_zms1742952256573() {
    let options = match native::options() {
        Ok(o) => o,
        Err(why) => return eprintln!("Skipped: {why}."),
    };
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("comp-unpacked-{}", std::process::id()));
    let cases = [
        ("xml", "XML GENERATE X FROM G"),
        ("json", "JSON GENERATE X FROM G"),
        ("suppress", "XML GENERATE X FROM G SUPPRESS WHEN ZERO"),
        ("screen", "DISPLAY 'A' AT U"),
        ("sql", "EXEC SQL INSERT INTO T VALUES (:U) END-EXEC"),
    ];
    let levels: [&[&str]; 2] = [&[], &["--unspecified", "unguaranteed"]];
    let all: Vec<_> = cases.iter().flat_map(|c| (0..levels.len()).map(move |l| (*c, l))).collect();
    let wrong: Vec<String> = parallel::each(&all, || (), |_, &((name, statement), level)| {
        let folder = work.join(format!("{name}-{level}"));
        fs::create_dir_all(&folder).unwrap();
        let (source, input, program) = (folder.join("t.cbl"), folder.join("in.toml"), folder.join("program"));
        // The first time with valid bytes, so that the statement itself is known to be executed.
        let text = format!(
            "      $SET COMP\"UNPACKED\" SQL\n       IDENTIFICATION DIVISION.\n       PROGRAM-ID. T.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n       \
             01 G.\n          05 U PIC 9(4) COMP VALUE 0305.\n       01 X PIC X(200).\n       01 SQLCODE PIC S9(9) COMP-5.\n       PROCEDURE DIVISION.\n           \
             PERFORM P\n           DISPLAY 'READ' UPON SYSERR\n           MOVE X'0003001F' TO G\n           PERFORM P\n           \
             DISPLAY 'NOT HERE' UPON SYSERR\n           STOP RUN.\n       P.\n           {statement}.\n"
        );
        fs::write(&source, text).unwrap();
        fs::write(&input, "format = 1\nkeys = []\n[[sql]]\nstatement = \"INSERT INTO T VALUES (:U)\"\nsqlcode = 0\n").unwrap();
        let ran = cobaltite().arg("run").arg("--input").arg(&input).args(["--dialect", "MF"]).args(levels[level]).arg(&source).current_dir(&folder).stdin(Stdio::null()).output().unwrap();
        let compiled = cobaltite().arg("compile").args(options).args(["--dialect", "MF"]).args(levels[level]).arg(&source).arg("-o").arg(&program).output().unwrap();
        if !compiled.status.success() {
            return Some(format!("{name}: not compiled\n{}", shown(&compiled)));
        }
        let executed = Command::new(&program).env("COBALTITE_INPUT", &input).current_dir(&folder).stdin(Stdio::null()).output().unwrap();
        // The rules which are only assumed and the points accepted when it was lowered: compile tells them, not the program.
        let told: String = String::from_utf8_lossy(&ran.stderr).lines().filter(|l| !l.contains("only assumed") && !is_accepted_point(l)).map(|l| format!("{l}\n")).collect();
        let ran = Output { stderr: told.clone().into_bytes(), ..ran };
        let asked = "; unguaranteed was asked, but no choice is recorded;";
        let is_right = shown(&ran) == shown(&executed)
            && !ran.status.success()
            && told.contains("READ")
            && !told.contains("NOT HERE")
            && told.contains("not supported: reading a COMP item with COMP\"UNPACKED\" of Micro Focus which has the byte X\"1F\"")
            && told.contains("(UDI016 unspecified.directives.comp-unpacked, unknown: ")
            && told.contains(asked) == (level == 1);
        (!is_right).then(|| format!("{name}, level {level}: run\n{}\ncompiled\n{}", shown(&ran), shown(&executed)))
    }).into_iter().flatten().collect();
    assert!(wrong.is_empty(), "{}", wrong.join("\n\n"));
    fs::remove_dir_all(&work).unwrap();
}

/// IDENTIFIERLEN"30" cuts host variables as it cuts items, and what follows one in the statement is no part of it, whether the rest
/// of the name is on its line or on the next one (GUID-E0DE015B).
#[test]
fn host_variables_cut_by_identifierlen_guid_e0de015b() {
    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("cut-host-variables-{}", std::process::id()));
    fs::create_dir_all(&folder).unwrap();
    let (source, input, program) = (folder.join("t.cbl"), folder.join("in.toml"), folder.join("program"));
    let text = r#"      $SET IDENTIFIERLEN"30" SQL
       IDENTIFICATION DIVISION.
       PROGRAM-ID. SQLIDLEN.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 CUSTOMER-BALANCE-OF-LAST-MONTH-2024 PIC X(5) VALUE 'NONE'.
       01 SUPPLIER-BALANCE-OF-LAST-MONTH-2024 PIC X(5) VALUE 'NONE'.
       PROCEDURE DIVISION.
           EXEC SQL CONNECT TO 'D' AS A END-EXEC
           EXEC SQL SELECT A, B
               INTO :CUSTOMER-BALANCE-OF-LAST-MONTH
      -    -2025, :SUPPLIER-BALANCE-OF-LAST-MONTH-2025
               FROM T END-EXEC
           DISPLAY CUSTOMER-BALANCE-OF-LAST-MONTH-2024
           DISPLAY SUPPLIER-BALANCE-OF-LAST-MONTH-2024
           EXEC SQL DISCONNECT ALL END-EXEC
           STOP RUN.
"#;
    let answer = "format = 1\nother-sql = { sqlcode = 0 }\n[[sql]]\nstatement = \"SELECT A, B INTO :CUSTOMER-BALANCE-OF-LAST-MONTH, :SUPPLIER-BALANCE-OF-LAST-MONTH FROM T\"\nrows = [['A1', 'B1']]\n";
    fs::write(&source, text).unwrap();
    fs::write(&input, answer).unwrap();
    let shows = |o: &Output| (o.status.code(), String::from_utf8_lossy(&o.stdout).replace("\r\n", "\n"));
    let expected = (Some(0), "A1   \nB1   \n".to_string());
    let ran = cobaltite().arg("run").arg("--input").arg(&input).args(["--dialect", "MF"]).arg(&source).current_dir(&folder).stdin(Stdio::null()).output().unwrap();
    assert_eq!(shows(&ran), expected, "{}", shown(&ran));
    let cut = "the word CUSTOMER-BALANCE-OF-LAST-MONTH-2025 is taken as CUSTOMER-BALANCE-OF-LAST-MONTH, as only 30 bytes of a name count";
    assert!(String::from_utf8_lossy(&ran.stderr).contains(cut), "{}", shown(&ran));
    match native::options() {
        Ok(options) => {
            let compiled = cobaltite().arg("compile").args(options).args(["--dialect", "MF"]).arg(&source).arg("-o").arg(&program).output().unwrap();
            assert!(compiled.status.success(), "{}", shown(&compiled));
            let executed = Command::new(&program).env("COBALTITE_INPUT", &input).current_dir(&folder).stdin(Stdio::null()).output().unwrap();
            assert_eq!(shows(&executed), expected, "{}", shown(&executed));
        }
        Err(why) => eprintln!("Skipped: compiled programs: {why}."),
    }
    fs::remove_dir_all(&folder).unwrap();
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

/// Pro*COBOL with ORACA=YES: ORASFNMC holds the name of the file, at most 70 bytes, and ORASFNML
/// their number (Pro*COBOL Programmer's Guide 19, 8.4.5.9, 8-23; Figure 8-3, 8-20), in the bytes
/// of the encoding of the source (T0319): here 顧客更新.cbl in Shift_JIS, X'8CDA8B718D589056' and
/// .cbl, 12 bytes, the same compiled as with `run`. With ≒ in the name, X'81E0' and X'8790' of
/// Shift_JIS, the bytes are not known: `run` stops where the program reads them, a compiled
/// program at the statement.
#[test]
fn orasfnmc_in_the_encoding_of_the_source_compiled_8_23() {
    let options = match native::options() {
        Ok(o) => o,
        Err(why) => return eprintln!("Skipped: {why}."),
    };
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("orasfnmc-{}", std::process::id()));
    fs::create_dir_all(&work).unwrap();
    let program = "       IDENTIFICATION DIVISION.
       PROGRAM-ID. ORAFNM.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 SQLCA.
          05 SQLCODE PIC S9(9) COMP-5.
          05 SQLERRM.
             49 SQLERRML PIC S9(4) COMP-5.
             49 SQLERRMC PIC X(70).
          05 SQLERRD OCCURS 6 TIMES PIC S9(9) COMP-5.
       01 ORACA.
          05 ORACAID PIC X(8).
          05 ORACABC PIC S9(9) COMP.
          05 ORACCHF PIC S9(9) COMP.
          05 ORADBGF PIC S9(9) COMP.
          05 ORAHCHF PIC S9(9) COMP.
          05 ORASTXTF PIC S9(9) COMP.
          05 ORASTXT.
             49 ORASTXTL PIC S9(4) COMP.
             49 ORASTXTC PIC X(70).
          05 ORASFNM.
             49 ORASFNML PIC S9(4) COMP.
             49 ORASFNMC PIC X(70).
          05 ORASLNR PIC S9(9) COMP.
          05 ORAHOC PIC S9(9) COMP.
          05 ORAMOC PIC S9(9) COMP.
          05 ORACOC PIC S9(9) COMP.
          05 ORANOR PIC S9(9) COMP.
          05 ORANPR PIC S9(9) COMP.
          05 ORANEX PIC S9(9) COMP.
           EXEC ORACLE OPTION (ORACA=YES) END-EXEC.
       01 NAME-LEN PIC 9(4).
       PROCEDURE DIVISION.
           MOVE 3 TO ORASTXTF.
           DISPLAY \"STARTED\".
           EXEC SQL INSERT INTO T VALUES (1) END-EXEC.
           MOVE ORASFNML TO NAME-LEN.
           DISPLAY \"ORASFNML \" NAME-LEN.
           IF ORASFNMC(1:8) = X'8CDA8B718D589056'
             DISPLAY \"ORASFNMC IN SHIFT_JIS\"
           END-IF.
           IF ORASFNMC(9:62) = \".cbl\"
             DISPLAY \"ORASFNMC ENDS AFTER THE NAME\"
           END-IF.
           STOP RUN.
";
    let input = work.join("in.toml");
    fs::write(&input, "format = 1\n[[sql]]\nstatement = \"INSERT INTO T VALUES (1)\"\nsqlcode = 0\n").unwrap();
    let language = ["--dialect", "ibm", "--sql", "oracle", "--encoding", "Shift_JIS"];
    let shows = "STARTED\nORASFNML 0012\nORASFNMC IN SHIFT_JIS\nORASFNMC ENDS AFTER THE NAME\n";
    let why = "ORASFNMC of the ORACA holds what is not known: the bytes of the name of the file \u{2252}.cbl, as Shift_JIS, the encoding of \
        the source, has no code for its character \u{2252} (U+2252), or more than one";
    for (name, known) in [("\u{9867}\u{5BA2}\u{66F4}\u{65B0}.cbl", true), ("\u{2252}.cbl", false)] {
        let source = work.join(name);
        fs::write(&source, program).unwrap();
        let ran = cobaltite().arg("run").arg("--input").arg(&input).args(language).arg(&source).current_dir(&work).stdin(Stdio::null()).output().unwrap();
        let executable = work.join("orafnm");
        let compiled = cobaltite().arg("compile").args(options).args(language).arg(&source).arg("-o").arg(&executable).output().unwrap();
        assert!(compiled.status.success(), "{name}: {}", shown(&compiled));
        let executed = Command::new(&executable).env("COBALTITE_INPUT", &input).current_dir(&work).stdin(Stdio::null()).output().unwrap();
        if known {
            assert!(ran.status.success(), "{name}: {}", shown(&ran));
            assert_eq!(String::from_utf8_lossy(&ran.stdout), shows, "{name}: {}", shown(&ran));
            assert!(executed.status.success(), "{name}: {}", shown(&executed));
            assert_eq!(String::from_utf8_lossy(&executed.stdout), shows, "{name}: {}", shown(&executed));
        } else {
            assert!(!ran.status.success(), "{name}: {}", shown(&ran));
            assert_eq!(String::from_utf8_lossy(&ran.stdout), "STARTED\n", "{name}: {}", shown(&ran));
            assert!(String::from_utf8_lossy(&ran.stderr).contains(why), "{name}: {}", shown(&ran));
            assert_eq!(executed.status.code(), Some(3), "{name}: {}", shown(&executed));
            assert_eq!(String::from_utf8_lossy(&executed.stdout), "STARTED\n", "{name}: {}", shown(&executed));
            for o in [&ran, &executed] {
                let end = format!("NAME-LEN is used, but what is in it is not known, as it comes from {why}");
                assert!(String::from_utf8_lossy(&o.stderr).contains(&end), "{name}: {}", shown(o));
            }
        }
        fs::remove_file(&source).unwrap();
    }
    fs::remove_dir_all(&work).unwrap();
}

/// Pro*COBOL with ORACA=YES: where the bytes of the text which ORASTXTC holds are not known
/// (Pro*COBOL Programmer's Guide 19, 8.4.5.8, 8-22), here two codes of one character in the text
/// of the statement, `run` and a compiled program go on after it and end where the program looks at
/// the field, with the reason. Neither goes on with bytes which are not those of Pro*COBOL.
#[test]
fn oraca_text_not_known_stops_a_compiled_program_8_22() {
    let options = match native::options() {
        Ok(o) => o,
        Err(why) => return eprintln!("Skipped: {why}."),
    };
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("refused-oraca-{}", std::process::id()));
    fs::create_dir_all(&work).unwrap();
    let refused = Path::new(PROGRAMS).join("refused");
    let (source, input) = (refused.join("oraca-text-not-known.cbl"), refused.join("oraca-text-not-known.toml"));
    let language = ["--dialect", "ibm", "--sql", "oracle", "--encoding", "Shift_JIS"];
    let why = "ORASTXTC of the ORACA holds what is not known: the bytes of the text of INSERT INTO T VALUES ('\u{2252}\u{2252}'), which Pro*COBOL has, \
        as its text has the character \u{2252} (U+2252) both as X'81E0' and as X'8790' of Shift_JIS";
    let ran = cobaltite().arg("run").arg("--input").arg(&input).args(language).arg(&source).current_dir(&work).stdin(Stdio::null()).output().unwrap();
    assert!(!ran.status.success(), "{}", shown(&ran));
    assert_eq!(String::from_utf8_lossy(&ran.stdout), "STARTED\nSENT\n", "{}", shown(&ran));
    assert!(String::from_utf8_lossy(&ran.stderr).contains(why), "{}", shown(&ran));
    let program = work.join("oraca-text-not-known");
    let compiled = cobaltite().arg("compile").args(options).args(language).arg(&source).arg("-o").arg(&program).output().unwrap();
    assert!(compiled.status.success(), "{}", shown(&compiled));
    let executed = Command::new(&program).env("COBALTITE_INPUT", &input).current_dir(&work).stdin(Stdio::null()).output().unwrap();
    assert_eq!(executed.status.code(), Some(3), "{}", shown(&executed));
    assert_eq!(String::from_utf8_lossy(&executed.stdout), "STARTED\nSENT\n", "{}", shown(&executed));
    let end = format!("ORASTXTC is used, but what is in it is not known, as it comes from {why}");
    assert!([&ran, &executed].iter().all(|o| String::from_utf8_lossy(&o.stderr).contains(&end)), "{}", shown(&executed));
    fs::remove_dir_all(&work).unwrap();
}

/// Pro*COBOL: SQLERRD(3) after a statement which failed is "undefined" (Programmer's Guide 10.2, 8-9; USQ118), and after
/// CREATE MATERIALIZED VIEW ... AS SELECT the guide does not tell it (USQ119). A compiled program goes on after the statement and ends
/// where it looks at SQLERRD(3), as `run` does: with the same output before it and the same words. One which looks at it only
/// after `IF SQLCODE = 0`, gives it a value first, or only moves or passes the SQLCA, does not end. At `measured` it is as at
/// the default; at `unguaranteed` it has 0.
#[test]
fn rows_processed_not_known_stop_a_compiled_program_8_9_usq118_usq119() {
    let options = match native::options() {
        Ok(o) => o,
        Err(why) => return eprintln!("Skipped: {why}."),
    };
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("usq118-{}", std::process::id()));
    fs::create_dir_all(&work).unwrap();
    let input = work.join("usq118.toml");
    fs::write(&input, "format = 1\nother-sql = { sqlcode = 0 }\n[[sql]]\nstatement = \"DELETE FROM T\"\nsqlcode = -942\nsqlstate = \"42000\"\nparse-offset = 0\n\
        [[sql]]\nstatement = \"UPDATE T SET A = 1\"\nsqlcode = 0\nrow-count = 7\n").unwrap();
    // The SQLCA of the precompiler is 136 bytes long; SQLERRD(3) is at byte 105.
    let source = |name: &str, statement: &str, then: &str| {
        let mut lines = vec!["IDENTIFICATION DIVISION.", "PROGRAM-ID. T.", "DATA DIVISION.", "WORKING-STORAGE SECTION.", "    EXEC SQL INCLUDE SQLCA END-EXEC.",
            "01 SHOWN PIC -(8)9.", "01 COUNTED PIC S9(9) COMP-5.", "01 SAVED.", "   05 FILLER PIC X(104).", "   05 SAVED-ROWS PIC S9(9) COMP-5.", "   05 FILLER PIC X(28).",
            "PROCEDURE DIVISION.", "    DISPLAY \"STARTED\".", statement];
        lines.extend(then.lines());
        lines.extend(["    DISPLAY \"DONE\".", "    STOP RUN."]);
        for (called, look) in [("ONLY", "    EXIT PROGRAM."), ("LOOK", "    MOVE L-ROWS TO S. DISPLAY S.")] {
            lines.extend(["IDENTIFICATION DIVISION.", if called == "ONLY" { "PROGRAM-ID. ONLY1." } else { "PROGRAM-ID. LOOK1." }, "DATA DIVISION.", "WORKING-STORAGE SECTION.",
                "01 S PIC -(8)9.", "LINKAGE SECTION.", "01 L.", "   05 FILLER PIC X(104).", "   05 L-ROWS PIC S9(9) COMP-5.", "   05 FILLER PIC X(28).",
                "PROCEDURE DIVISION USING L.", "    DISPLAY \"CALLED\".", look, if called == "ONLY" { "END PROGRAM ONLY1." } else { "END PROGRAM LOOK1." }]);
        }
        lines.push("END PROGRAM T.");
        let path = work.join(format!("{name}.cbl"));
        fs::write(&path, lines.iter().map(|l| format!("       {l}\n")).collect::<String>()).unwrap();
        path
    };
    let language = ["--dialect", "ibm", "--sql", "oracle", "--preprocess"];
    let compiled = |source: &Path, level: &[&str]| {
        let program = work.join(source.file_stem().unwrap());
        let made = cobaltite().arg("compile").args(options).args(language).args(level).arg(source).arg("-o").arg(&program).output().unwrap();
        assert!(made.status.success(), "{level:?}: {}", shown(&made));
        Command::new(&program).env("COBALTITE_INPUT", &input).current_dir(&work).stdin(Stdio::null()).output().unwrap()
    };
    let ran = |source: &Path, level: &[&str]| {
        cobaltite().arg("run").arg("--input").arg(&input).args(language).args(level).arg(source).current_dir(&work).stdin(Stdio::null()).output().unwrap()
    };
    let (delete, create) = ("    EXEC SQL DELETE FROM T END-EXEC.", "    EXEC SQL CREATE MATERIALIZED VIEW U\n           AS SELECT A FROM T END-EXEC.");
    let look = "    MOVE SQLERRD(3) TO SHOWN.\n    DISPLAY SHOWN.";
    let guarded = "    IF SQLCODE = 0\n        MOVE SQLERRD(3) TO SHOWN\n        DISPLAY SHOWN\n    ELSE\n        DISPLAY \"FAILED\"\n    END-IF.";
    let again = format!("    EXEC SQL UPDATE T SET A = 1 END-EXEC.\n{look}");
    let after = format!("    DISPLAY \"HERE\".\n{look}");
    // What is after the statement, what is displayed at the default and at `unguaranteed` (`None`: the same), and whether it ends at the default.
    let cases: [(&str, &str, &str, &str, Option<&str>, bool); 17] = [
        ("guarded", delete, guarded, "FAILED\nDONE\n", None, false),
        ("after", delete, &after, "HERE\n", Some("HERE\n        0\nDONE\n"), true),
        ("condition", delete, "    IF SQLERRD(3) = 0 DISPLAY \"ZERO\".", "", Some("ZERO\nDONE\n"), true),
        // MOVE to an item of the program is no look, also to a number: the end is where that is looked at.
        ("number", delete, "    MOVE SQLERRD(3) TO COUNTED.\n    DISPLAY \"MOVED\".\n    IF COUNTED = 0 DISPLAY \"ZERO\".", "MOVED\n", Some("MOVED\nZERO\nDONE\n"), true),
        ("number-guarded", delete, "    MOVE SQLERRD(3) TO COUNTED.\n    IF SQLCODE = 0 DISPLAY COUNTED ELSE DISPLAY \"FAILED\".", "FAILED\nDONE\n", None, false),
        ("number-again", delete, "    MOVE SQLERRD(3) TO COUNTED. MOVE 4 TO COUNTED.\n    IF COUNTED = 4 DISPLAY \"FOUR\".", "FOUR\nDONE\n", None, false),
        ("computed", delete, "    COMPUTE SHOWN = SQLERRD(3) + 1.\n    DISPLAY SHOWN.", "", Some("        1\nDONE\n"), true),
        ("given", delete, "    MOVE 5 TO SQLERRD(3).\n    MOVE SQLERRD(3) TO SHOWN. DISPLAY SHOWN.", "        5\nDONE\n", None, false),
        ("again", delete, &again, "        7\nDONE\n", None, false),
        ("moved", delete, "    MOVE SQLCA TO SAVED.\n    DISPLAY \"MOVED\".", "MOVED\nDONE\n", None, false),
        ("copy", delete, "    MOVE SQLCA TO SAVED.\n    DISPLAY \"MOVED\".\n    MOVE SAVED-ROWS TO SHOWN. DISPLAY SHOWN.", "MOVED\n", Some("MOVED\n        0\nDONE\n"), true),
        ("copy-again", delete, "    MOVE SQLCA TO SAVED. MOVE SPACES TO SAVED.\n    IF SAVED = SPACES DISPLAY \"SPACES\".", "SPACES\nDONE\n", None, false),
        ("whole", delete, "    IF SQLCA = SPACES DISPLAY \"SPACES\".", "", Some("DONE\n"), true),
        ("passed", delete, "    CALL \"ONLY1\" USING SQLCA.", "CALLED\nDONE\n", None, false),
        ("callee", delete, "    CALL \"LOOK1\" USING SQLCA.", "CALLED\n", Some("CALLED\n        0\nDONE\n"), true),
        ("created", create, look, "", Some("        0\nDONE\n"), true),
        ("created-moved", create, "    MOVE SQLCA TO SAVED.", "DONE\n", None, false),
    ];
    for (name, statement, then, out, accepted, ends) in cases {
        let code = if statement == create { "USQ119" } else { "USQ118" };
        let source = source(name, statement, then);
        let (measured, unguaranteed) = (format!("{code}=measured"), format!("{code}=unguaranteed"));
        for level in [&[] as &[&str], &["--unspecified", &measured]] {
            for (way, o) in [("run", ran(&source, level)), ("compiled", compiled(&source, level))] {
                let (code_of, shows) = (o.status.code(), String::from_utf8_lossy(&o.stdout).into_owned());
                assert_eq!((code_of, shows), (Some(if ends { 3 } else { 0 }), format!("STARTED\n{out}")), "{name} {way} {level:?}: {}", shown(&o));
                let errors = String::from_utf8_lossy(&o.stderr);
                let told = errors.contains("is used, but what is in it is not known, as it comes from") && errors.contains("the program looks at SQLERRD(3) after ") && errors.contains(code);
                assert!(told == ends, "{name} {way} {level:?}: {errors}");
            }
        }
        for (way, o) in [("run", ran(&source, &["--unspecified", &unguaranteed])), ("compiled", compiled(&source, &["--unspecified", &unguaranteed]))] {
            assert_eq!((o.status.code(), String::from_utf8_lossy(&o.stdout).into_owned()), (Some(0), format!("STARTED\n{}", accepted.unwrap_or(out))), "{name} {way}: {}", shown(&o));
        }
    }
    // The SQLCA as a whole on the way out: what is before the statement stays, nothing of the SQLCA is displayed.
    let displayed = source("displayed", delete, "    DISPLAY SQLCA.");
    for o in [ran(&displayed, &[]), compiled(&displayed, &[])] {
        assert_eq!((o.status.code(), o.stdout.as_slice()), (Some(3), b"STARTED\n".as_slice()), "{}", shown(&o));
        assert!(String::from_utf8_lossy(&o.stderr).contains("USQ118"), "{}", shown(&o));
    }
    // STRING of a copy moves the characters on.
    let strung = source("strung", delete, "    MOVE SQLCA TO SAVED.\n    DISPLAY \"MOVED\".\n    STRING SAVED DELIMITED BY SIZE INTO SQLCA.\n    DISPLAY \"STRUNG\".");
    for o in [ran(&strung, &[]), compiled(&strung, &[])] {
        assert_eq!((o.status.code(), String::from_utf8_lossy(&o.stdout).into_owned()), (Some(0), "STARTED\nMOVED\nSTRUNG\nDONE\n".to_string()), "{}", shown(&o));
    }
    // `run` accepts it with a warning.
    let warned = ran(&source("warned", delete, look), &["--unspecified", "USQ118=unguaranteed"]);
    assert!(String::from_utf8_lossy(&warned.stderr).contains("USQ118"), "{}", shown(&warned));
    fs::remove_dir_all(&work).unwrap();
}

/// Pro*COBOL: with FOR of 0 "no rows are processed" (Programmer's Guide 8.0.5, 10-12), and no page tells what the SQLCA has then (USQ138). A
/// compiled program goes on after the statement and ends where it looks at the SQLCA, or at the statement if WHENEVER does, as `run` does, also
/// where it looks at SQLCODE alone. At `unguaranteed` it has 0. PHV-344 to PHV-346 of design/cases/procobol-host-variables.tsv; in Java
/// `for_of_zero_in_pro_cobol_usq138` of sql.rs.
#[test]
fn for_of_zero_stops_a_compiled_program_at_the_look_10_12_usq138() {
    let options = match native::options() {
        Ok(o) => o,
        Err(why) => return eprintln!("Skipped: {why}."),
    };
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("usq138-{}", std::process::id()));
    fs::create_dir_all(&work).unwrap();
    let input = work.join("input.toml");
    fs::write(&input, "format = 1\nother-sql = { sqlcode = 0, row-count = 1 }\n").unwrap();
    let source = |name: &str, statement: &str, then: &str| {
        let mut lines = vec!["IDENTIFICATION DIVISION.", "PROGRAM-ID. T.", "DATA DIVISION.", "WORKING-STORAGE SECTION.", "    EXEC SQL INCLUDE SQLCA END-EXEC.",
            "01 N PIC S9(4) COMP VALUE 0.", "01 TAB.", "   05 A PIC X(2) OCCURS 3 VALUE \"aa\".", "01 SHOWN PIC -(8)9.", "01 SAVED PIC X(136).",
            "PROCEDURE DIVISION.", "    DISPLAY \"STARTED\"."];
        lines.extend(statement.lines().chain(then.lines()));
        lines.extend(["    DISPLAY \"DONE\".", "    STOP RUN."]);
        let path = work.join(format!("{name}.cbl"));
        fs::write(&path, lines.iter().map(|l| format!("       {l}\n")).collect::<String>()).unwrap();
        path
    };
    let language = ["--dialect", "ibm", "--sql", "oracle", "--preprocess"];
    let compiled = |source: &Path, level: &[&str]| {
        let program = work.join(source.file_stem().unwrap());
        let made = cobaltite().arg("compile").args(options).args(language).args(level).arg(source).arg("-o").arg(&program).output().unwrap();
        assert!(made.status.success(), "{level:?}: {}", shown(&made));
        Command::new(&program).env("COBALTITE_INPUT", &input).current_dir(&work).stdin(Stdio::null()).output().unwrap()
    };
    let ran = |source: &Path, level: &[&str]| {
        cobaltite().arg("run").arg("--input").arg(&input).args(language).args(level).arg(source).current_dir(&work).stdin(Stdio::null()).output().unwrap()
    };
    let insert = "    EXEC SQL FOR :N INSERT INTO T VALUES (:A) END-EXEC.";
    let literal = "    EXEC SQL FOR 0 INSERT INTO T VALUES (:A) END-EXEC.";
    let whenever = format!("    EXEC SQL WHENEVER SQLERROR STOP END-EXEC.\n{insert}");
    let code = "    DISPLAY \"HERE\".\n    IF SQLCODE = 0 DISPLAY \"ZERO\".";
    let again = format!("    MOVE 2 TO N.\n{insert}\n    IF SQLCODE = 0 DISPLAY \"ZERO\".");
    // What is after the statement, what is displayed at the default and at `unguaranteed`, and what the message begins with if it ends at the default.
    let cases: [(&str, &str, &str, &str, &str, Option<&str>); 9] = [
        ("code", insert, code, "HERE\n", "HERE\nZERO\nDONE\n", Some("is used, but what is in it is not known")),
        ("code-literal", literal, code, "HERE\n", "HERE\nZERO\nDONE\n", Some("is used, but what is in it is not known")),
        ("rows", insert, "    DISPLAY \"HERE\".\n    MOVE SQLERRD(3) TO SHOWN. DISPLAY SHOWN.", "HERE\n", "HERE\n        0\nDONE\n", Some("is used, but what is in it is not known")),
        ("whole", insert, "    DISPLAY \"HERE\".\n    IF SQLCA = SPACES DISPLAY \"SPACES\".", "HERE\n", "HERE\nDONE\n", Some("is used, but what is in it is not known")),
        ("whenever", &whenever, "    DISPLAY \"HERE\".", "", "HERE\nDONE\n", Some("WHENEVER looks at how the last SQL statement ended")),
        ("none", insert, "    DISPLAY \"HERE\".", "HERE\nDONE\n", "HERE\nDONE\n", None),
        ("none-literal", literal, "    DISPLAY \"HERE\".", "HERE\nDONE\n", "HERE\nDONE\n", None),
        ("again", insert, &again, "ZERO\nDONE\n", "ZERO\nDONE\n", None),
        ("moved", insert, "    MOVE SQLCA TO SAVED.\n    DISPLAY \"MOVED\".", "MOVED\nDONE\n", "MOVED\nDONE\n", None),
    ];
    for (name, statement, then, out, accepted, why) in cases {
        let source = source(name, statement, then);
        for level in [&[] as &[&str], &["--unspecified", "USQ138=measured"]] {
            for (way, o) in [("run", ran(&source, level)), ("compiled", compiled(&source, level))] {
                let expected = (Some(if why.is_some() { 3 } else { 0 }), format!("STARTED\n{out}"));
                assert_eq!((o.status.code(), String::from_utf8_lossy(&o.stdout).into_owned()), expected, "{name} {way} {level:?}: {}", shown(&o));
                let errors = String::from_utf8_lossy(&o.stderr);
                let told = why.is_some_and(|w| errors.contains(w)) && errors.contains("which was not executed, as FOR has the value 0") && errors.contains("USQ138");
                assert!(told == why.is_some(), "{name} {way} {level:?}: {errors}");
            }
        }
        let level = ["--unspecified", "USQ138=unguaranteed"];
        for (way, o) in [("run", ran(&source, &level)), ("compiled", compiled(&source, &level))] {
            assert_eq!((o.status.code(), String::from_utf8_lossy(&o.stdout).into_owned()), (Some(0), format!("STARTED\n{accepted}")), "{name} {way}: {}", shown(&o));
        }
    }
    fs::remove_dir_all(&work).unwrap();
}

/// Pro*COBOL: after a DELETE without WHERE only SQLWARN4, SQLWARN5 and SQLWARN0 are not known (Programmer's Guide 10.2, 5-8 and E-66 against 8-9;
/// USQ115). A compiled program goes on after the statement and at a look at SQLWARN1, and ends where it looks at one of the three, as `run` does;
/// the next statement sets them again. At `unguaranteed` they are blank. PHV-098 of design/cases/procobol-host-variables.tsv.
#[test]
fn flags_of_sqlwarn_not_known_stop_a_compiled_program_at_the_look_8_9_usq115() {
    let options = match native::options() {
        Ok(o) => o,
        Err(why) => return eprintln!("Skipped: {why}."),
    };
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("usq115-{}", std::process::id()));
    fs::create_dir_all(&work).unwrap();
    let input = work.join("input.toml");
    fs::write(&input, "format = 1\nother-sql = { sqlcode = 0, row-count = 1 }\n").unwrap();
    // What is after the statement, what is displayed at the default and at `unguaranteed`, and whether it ends at the default.
    for (name, then, out, accepted, ends) in [
        ("known", "DISPLAY \"[\" SQLWARN1 SQLWARN2 SQLWARN3 \"]\".", "[   ]\nDONE\n", "[   ]\nDONE\n", false),
        ("zero", "DISPLAY \"HERE\".\nDISPLAY \"[\" SQLWARN0 \"]\".", "HERE\n", "HERE\n[ ]\nDONE\n", true),
        ("four", "DISPLAY \"[\" SQLWARN1 \"]\".\nDISPLAY \"[\" SQLWARN4 \"]\".", "[ ]\n", "[ ]\n[ ]\nDONE\n", true),
        ("five", "IF SQLWARN5 = \"W\" DISPLAY \"W\".", "", "DONE\n", true),
        ("again", "EXEC SQL DELETE FROM T WHERE 1 = 1 END-EXEC.\nDISPLAY \"[\" SQLWARN0 SQLWARN4 SQLWARN5 \"]\".", "[   ]\nDONE\n", "[   ]\nDONE\n", false),
    ] {
        let mut lines = vec!["IDENTIFICATION DIVISION.", "PROGRAM-ID. T.", "DATA DIVISION.", "WORKING-STORAGE SECTION.", "    EXEC SQL INCLUDE SQLCA END-EXEC.",
            "PROCEDURE DIVISION.", "    EXEC SQL DELETE FROM T END-EXEC."];
        let then: Vec<String> = then.lines().map(|l| format!("    {l}")).collect();
        lines.extend(then.iter().map(String::as_str));
        lines.extend(["    DISPLAY \"DONE\".", "    STOP RUN."]);
        let source = work.join(format!("{name}.cbl"));
        fs::write(&source, lines.iter().map(|l| format!("       {l}\n")).collect::<String>()).unwrap();
        for (level, out, ends) in [(&[] as &[&str], out, ends), (&["--unspecified", "USQ115=unguaranteed"], accepted, false)] {
            let language = ["--dialect", "ibm", "--sql", "oracle", "--preprocess"];
            let program = work.join(name);
            let made = cobaltite().arg("compile").args(options).args(language).args(level).arg(&source).arg("-o").arg(&program).output().unwrap();
            assert!(made.status.success(), "{name} {level:?}: {}", shown(&made));
            let ran = cobaltite().arg("run").arg("--input").arg(&input).args(language).args(level).arg(&source).current_dir(&work).stdin(Stdio::null()).output().unwrap();
            let executed = Command::new(&program).env("COBALTITE_INPUT", &input).current_dir(&work).stdin(Stdio::null()).output().unwrap();
            for (way, o) in [("run", ran), ("compiled", executed)] {
                let wanted = (Some(if ends { 3 } else { 0 }), out.to_string());
                assert_eq!((o.status.code(), String::from_utf8_lossy(&o.stdout).into_owned()), wanted, "{name} {way} {level:?}: {}", shown(&o));
                let errors = String::from_utf8_lossy(&o.stderr);
                let told = errors.contains("what is in it is not known, as it comes from") && errors.contains("SQLWARN after DELETE without WHERE") && errors.contains("USQ115");
                assert!(told == ends, "{name} {way} {level:?}: {errors}");
            }
        }
    }
    fs::remove_dir_all(&work).unwrap();
}

/// STRING, UNSTRING, INSPECT and the functions which move characters on do so with those which are not known, here SQLERRD(3) after an error in a copy
/// (Pro*COBOL Programmer's Guide 10.2, 8-9; USQ118): the program goes on and ends where it looks at them. Where what the statement does depends on
/// one of them (a delimiter, a phrase or the end of TRIM to compare with it, a number to make of it), it ends there. `run` and a compiled program do the same.
#[test]
fn characters_not_known_move_on_in_a_compiled_program_8_9_usq118() {
    let options = match native::options() {
        Ok(o) => o,
        Err(why) => return eprintln!("Skipped: {why}."),
    };
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("moved-on-{}", std::process::id()));
    fs::create_dir_all(&work).unwrap();
    let input = work.join("input.toml");
    fs::write(&input, "format = 1\n[[sql]]\nstatement = \"DELETE FROM T\"\nsqlcode = -942\nsqlstate = \"42000\"\nparse-offset = 0\n").unwrap();
    // PART is "abcd", the four bytes of SQLERRD(3), and "wxyz".
    for (name, then, out, used) in [
        ("string", "STRING PART DELIMITED BY SIZE INTO DEST.\nDISPLAY DEST(1:4) DEST(9:4).\nDISPLAY DEST(1:5).", "abcdwxyz\n", Some("DEST")),
        ("string-before", "STRING PART DELIMITED BY \"c\" INTO DEST.\nDISPLAY DEST(1:2).", "ab\nDONE\n", None),
        ("string-delimiter", "STRING PART DELIMITED BY \"w\" INTO DEST.", "", Some("PART")),
        ("string-pointer", "MOVE 3 TO N.\nSTRING PART DELIMITED BY SIZE INTO DEST POINTER N.\nDISPLAY DEST(3:4) DEST(11:4) N.\nDISPLAY DEST(7:1).", "abcdwxyz0015\n", Some("DEST")),
        ("string-overflow", "STRING PART DELIMITED BY SIZE INTO FOUR-A\nON OVERFLOW DISPLAY \"OVER\".\nDISPLAY FOUR-A.", "OVER\nabcd\nDONE\n", None),
        ("unstring", "UNSTRING PART INTO FOUR-A FOUR-B FOUR-C.\nDISPLAY FOUR-A FOUR-C.\nDISPLAY FOUR-B.", "abcdwxyz\n", Some("FOUR-B")),
        ("unstring-before", "UNSTRING PART DELIMITED BY \"c\" INTO DEST.\nDISPLAY DEST(1:2).", "ab\nDONE\n", None),
        ("unstring-delimiter", "UNSTRING PART DELIMITED BY \"w\" INTO DEST.", "", Some("PART")),
        ("unstring-number", "UNSTRING PART INTO FOUR-A N.", "", Some("PART")),
        ("inspect-counts", "INSPECT PART TALLYING N FOR CHARACTERS.\nDISPLAY N.", "0012\nDONE\n", None),
        ("inspect-tallies", "INSPECT PART TALLYING N FOR ALL \"a\".", "", Some("PART")),
        ("inspect-characters", "INSPECT PART REPLACING CHARACTERS BY \"x\".\nDISPLAY PART.", "xxxxxxxxxxxx\nDONE\n", None),
        ("inspect-one", "INSPECT PART REPLACING ALL \"a\" BY \"b\".\nDISPLAY PART(1:4).\nDISPLAY PART(5:1).", "bbcd\n", Some("PART")),
        ("inspect-two", "INSPECT PART REPLACING ALL \"ab\" BY \"xy\".", "", Some("PART")),
        ("inspect-converts", "INSPECT PART CONVERTING \"abc\" TO \"ABC\".\nDISPLAY PART(1:4).\nDISPLAY PART(5:1).", "ABCd\n", Some("PART")),
        ("upper", "MOVE FUNCTION UPPER-CASE(PART) TO DEST.\nDISPLAY DEST(1:4) DEST(9:4).\nDISPLAY DEST.", "ABCDWXYZ\n", Some("DEST")),
        ("lower", "MOVE FUNCTION LOWER-CASE(PART) TO DEST.\nDISPLAY DEST(1:4) DEST(9:4).\nDISPLAY DEST.", "abcdwxyz\n", Some("DEST")),
        ("reverse", "MOVE FUNCTION REVERSE(PART) TO DEST.\nDISPLAY DEST(1:4) DEST(9:4).\nDISPLAY DEST.", "zyxwdcba\n", Some("DEST")),
        ("trim", "MOVE FUNCTION TRIM(PART) TO DEST.\nDISPLAY DEST(1:4) DEST(9:4).\nDISPLAY DEST.", "abcdwxyz\n", Some("DEST")),
        ("trim-end", "MOVE PART(5:4) TO PART(9:4).\nMOVE FUNCTION TRIM(PART) TO DEST.", "", Some("PART")),
    ] {
        let mut lines = vec!["IDENTIFICATION DIVISION.", "PROGRAM-ID. T.", "DATA DIVISION.", "WORKING-STORAGE SECTION.", "    EXEC SQL INCLUDE SQLCA END-EXEC.",
            "01 SAVED PIC X(136).", "01 PART PIC X(12) VALUE \"abcd----wxyz\".", "01 DEST PIC X(20) VALUE SPACES.", "01 FOUR-A PIC X(4).", "01 FOUR-B PIC X(4).",
            "01 FOUR-C PIC X(4).", "01 N PIC 9(4) VALUE 0.", "PROCEDURE DIVISION.", "    EXEC SQL DELETE FROM T END-EXEC.", "    MOVE SQLCA TO SAVED.",
            "    MOVE SAVED(105:4) TO PART(5:4)."];
        let then: Vec<String> = then.lines().map(|l| format!("    {l}")).collect();
        lines.extend(then.iter().map(String::as_str));
        lines.extend(["    DISPLAY \"DONE\".", "    STOP RUN."]);
        let (source, program) = (work.join(format!("{name}.cbl")), work.join(name));
        fs::write(&source, lines.iter().map(|l| format!("       {l}\n")).collect::<String>()).unwrap();
        let language = ["--dialect", "ibm", "--sql", "oracle", "--preprocess"];
        let ran = cobaltite().arg("run").arg("--input").arg(&input).args(language).arg(&source).current_dir(&work).stdin(Stdio::null()).output().unwrap();
        let made = cobaltite().arg("compile").args(options).args(language).arg(&source).arg("-o").arg(&program).output().unwrap();
        assert!(made.status.success(), "{name}: {}", shown(&made));
        let executed = Command::new(&program).env("COBALTITE_INPUT", &input).current_dir(&work).stdin(Stdio::null()).output().unwrap();
        for (way, o) in [("run", ran), ("compiled", executed)] {
            let errors = String::from_utf8_lossy(&o.stderr);
            assert_eq!((o.status.code(), String::from_utf8_lossy(&o.stdout).as_ref()), (Some(if used.is_some() { 3 } else { 0 }), out), "{name} {way}: {}", shown(&o));
            if let Some(used) = used {
                assert!(errors.contains(&format!("{used} is used, but what is in it is not known, as it comes from ")) && errors.contains("USQ118"), "{name} {way}: {errors}");
            }
        }
    }
    fs::remove_dir_all(&work).unwrap();
}

/// CBL_OR (HRCLRHCALL3I) reads as many bytes as its length says, also behind the item which it gets: `run` and a compiled program end where some of
/// them are not known, here SQLERRD(3) after an error (USQ118), and go on where they are.
#[test]
fn library_routine_with_bytes_not_known_in_a_compiled_program_hrclrhcall3i_usq118() {
    let options = match native::options() {
        Ok(o) => o,
        Err(why) => return eprintln!("Skipped: {why}."),
    };
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("library-not-known-{}", std::process::id()));
    fs::create_dir_all(&work).unwrap();
    let input = work.join("input.toml");
    fs::write(&input, "format = 1\n[[sql]]\nstatement = \"DELETE FROM T\"\nsqlcode = -942\nsqlstate = \"42000\"\nparse-offset = 0\n").unwrap();
    for (name, length, is_known) in [("known", 4, true), ("not-known", 8, false)] {
        let call = format!("    CALL \"CBL_OR\" USING FIRST-FOUR DEST BY VALUE {length}.");
        let lines = ["IDENTIFICATION DIVISION.", "PROGRAM-ID. T.", "DATA DIVISION.", "WORKING-STORAGE SECTION.", "    EXEC SQL INCLUDE SQLCA END-EXEC.",
            "01 PART.", "   03 FIRST-FOUR PIC X(4).", "   03 LAST-FOUR PIC X(4).", "01 SAVED PIC X(136).", "01 DEST PIC X(8) VALUE LOW-VALUES.", "PROCEDURE DIVISION.",
            "    EXEC SQL DELETE FROM T END-EXEC.", "    MOVE SQLCA TO SAVED.", "    MOVE SAVED(105:4) TO LAST-FOUR.", "    MOVE \"abcd\" TO FIRST-FOUR.", &call,
            "    DISPLAY DEST(1:4).", "    STOP RUN."];
        let (source, program) = (work.join(format!("{name}.cbl")), work.join(name));
        fs::write(&source, lines.iter().map(|l| format!("       {l}\n")).collect::<String>()).unwrap();
        let language = ["--dialect", "MF", "--sql", "oracle", "--preprocess"];
        let ran = cobaltite().arg("run").arg("--input").arg(&input).args(language).arg(&source).current_dir(&work).stdin(Stdio::null()).output().unwrap();
        let made = cobaltite().arg("compile").args(options).args(language).arg(&source).arg("-o").arg(&program).output().unwrap();
        assert!(made.status.success(), "{name}: {}", shown(&made));
        let executed = Command::new(&program).env("COBALTITE_INPUT", &input).current_dir(&work).stdin(Stdio::null()).output().unwrap();
        for (way, o) in [("run", ran), ("compiled", executed)] {
            let errors = String::from_utf8_lossy(&o.stderr);
            assert_eq!((o.status.code(), String::from_utf8_lossy(&o.stdout).as_ref()), if is_known { (Some(0), "abcd\n") } else { (Some(3), "") }, "{name} {way}: {}", shown(&o));
            assert!(is_known || errors.contains("FIRST-FOUR is used, but what is in it is not known") && errors.contains("USQ118"), "{name} {way}: {errors}");
        }
    }
    fs::remove_dir_all(&work).unwrap();
}

/// WHENEVER ... DO CALL (Pro*COBOL Programmer's Guide 10.2, 8-13) gives KEPT to the program itself, here from a copybook: `run` and the compiled
/// program end at the MOVE between KEPT and the parameter (URR061; HRLHLHDPF60RU031; Enterprise COBOL 6.4 Language Reference, PDF p. 327).
#[test]
fn storage_given_by_do_call_in_a_compiled_program_hrlhlhdpf60ru031() {
    let options = match native::options() {
        Ok(o) => o,
        Err(why) => return eprintln!("Skipped: {why}."),
    };
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("do-call-given-{}", std::process::id()));
    fs::create_dir_all(&work).unwrap();
    let input = work.join("input.toml");
    fs::write(&input, "format = 1\n[[sql]]\nstatement = \"COMMIT\"\nsqlcode = -1\n").unwrap();
    fs::write(work.join("KEPTS.cpy"), "       01 KEPT PIC X(8) VALUE \"ABCDEFGH\".\n").unwrap();
    for (name, condition, given, shows) in [("kept", "SQLERROR", "KEPT", None), ("other", "SQLERROR", "OTHER", Some("345678GH\n")), ("not-called", "NOTFOUND", "KEPT", Some("ABCDEFGH\n"))] {
        let on = format!("       EXEC SQL WHENEVER {condition}");
        let whenever = format!("         DO CALL \"AGAIN\" USING {given} END-EXEC");
        let lines = ["IDENTIFICATION DIVISION.", "PROGRAM-ID. T.", "DATA DIVISION.", "WORKING-STORAGE SECTION.", "01 FIRST-ONE PIC X(8).", "PROCEDURE DIVISION.",
            "    CALL \"AGAIN\" USING FIRST-ONE", "    STOP RUN.", "END PROGRAM T.", "IDENTIFICATION DIVISION.", "PROGRAM-ID. AGAIN RECURSIVE.", "DATA DIVISION.",
            "WORKING-STORAGE SECTION.", "    EXEC SQL INCLUDE SQLCA END-EXEC.", "    COPY KEPTS.", "01 OTHER PIC X(8) VALUE \"12345678\".", "01 DEPTH PIC 9 VALUE 0.",
            "LOCAL-STORAGE SECTION.", "01 L PIC X.", "LINKAGE SECTION.", "01 GIVEN PIC X(8).", "PROCEDURE DIVISION USING GIVEN.", "    ADD 1 TO DEPTH", "    IF DEPTH = 1",
            &on, &whenever, "       EXEC SQL COMMIT END-EXEC", "       DISPLAY KEPT", "    ELSE", "       MOVE GIVEN(3:6) TO KEPT(1:6)", "    END-IF", "    GOBACK.", "END PROGRAM AGAIN."];
        let source = work.join(format!("{name}.cbl"));
        fs::write(&source, lines.iter().map(|l| format!("       {l}\n")).collect::<String>()).unwrap();
        for dialect in ["IBM", "MF"] {
            for level in [None, Some("URR061=unguaranteed")] {
                let program = work.join(format!("{name}-{dialect}"));
                let mut language = vec!["--dialect", dialect, "--sql", "oracle", "--preprocess", "-I", "."];
                language.extend(level.iter().flat_map(|l| ["--unspecified", l]));
                let ran = cobaltite().arg("run").arg("--input").arg(&input).args(&language).arg(&source).current_dir(&work).stdin(Stdio::null()).output().unwrap();
                let made = cobaltite().arg("compile").args(options).args(&language).arg(&source).arg("-o").arg(&program).current_dir(&work).output().unwrap();
                assert!(made.status.success(), "{name}: {}", shown(&made));
                let executed = Command::new(&program).env("COBALTITE_INPUT", &input).current_dir(&work).stdin(Stdio::null()).output().unwrap();
                for (way, o) in [("run", ran), ("compiled", executed)] {
                    let expected = shows.or(level.map(|_| "CDEFGHGH\n"));
                    assert_eq!((o.status.success(), String::from_utf8_lossy(&o.stdout).as_ref()), (expected.is_some(), expected.unwrap_or_default()), "{name} {dialect} {way} {level:?}: {}", shown(&o));
                    let errors = String::from_utf8_lossy(&o.stderr);
                    assert_eq!(errors.contains("URR061"), shows.is_none(), "{name} {dialect} {way} {level:?}: {errors}");
                    assert!(expected.is_some() || errors.contains("MOVE with GIVEN and KEPT, which share storage"), "{errors}");
                }
            }
        }
    }
    fs::remove_dir_all(&work).unwrap();
}

/// [IBM] A program which LINK or XCTL started has WORKING-STORAGE of its own, so its COMMAREA is another item than W, also if it is the same program
/// (CICS TS 5.3 Application Programming Guide, SC34-7401, p. 35; XCTL: p. 308). An address which it gives back is that of the item of the caller, and
/// the MOVE between both is the point URR061 (Enterprise COBOL 6.4 Language Reference, PDF p. 327).
#[test]
fn a_commarea_of_link_and_xctl_enterprise_cobol_6_4_p_327() {
    let options = match native::options() {
        Ok(o) => o,
        Err(why) => return eprintln!("Skipped: {why}."),
    };
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("commarea-given-{}", std::process::id()));
    fs::create_dir_all(&work).unwrap();
    let input = work.join("input.toml");
    fs::write(&input, "format = 1\n[cics]\n").unwrap();
    let itself = |command: &str| {
        let start = format!("       EXEC CICS {command} PROGRAM('T')");
        ["IDENTIFICATION DIVISION.", "PROGRAM-ID. T.", "DATA DIVISION.", "WORKING-STORAGE SECTION.", "01 W PIC X(8) VALUE \"ABCDEFGH\".", "LINKAGE SECTION.", "01 DFHCOMMAREA PIC X(8).",
            "PROCEDURE DIVISION.", "    IF EIBCALEN = 0", "       MOVE \"12345678\" TO W", &start, "         COMMAREA(W) END-EXEC", "       DISPLAY \"AFTER \" W", "    ELSE",
            "       MOVE DFHCOMMAREA(3:6) TO W(1:6)", "       DISPLAY \"IN \" W \" \" DFHCOMMAREA", "    END-IF", "    EXEC CICS RETURN END-EXEC."].map(|l| format!("       {l}\n")).concat()
    };
    let back = fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../design/probes/shared-storage/back.cbl")).unwrap();
    let not_yet = "is used in a program which LINK started, while its storage has the COMMAREA of a link level";
    let all = [
        ("link", itself("LINK"), None, Some("IN 345678GH 12345678\nAFTER 12345678\n"), Err(not_yet)),
        ("xctl", itself("XCTL"), None, Some("IN 345678GH 12345678\n"), Ok(())),
        ("back", back.clone(), None, None, Ok(())),
        ("back-accepted", back, Some("URR061=unguaranteed"), Some("CDEFGHGH\n"), Ok(())),
    ];
    for (name, text, level, shows, compiles) in all {
        let (source, program) = (work.join(format!("{name}.cbl")), work.join(name));
        fs::write(&source, text).unwrap();
        let mut language = vec!["--dialect", "ibm"];
        language.extend(level.iter().flat_map(|l| ["--unspecified", l]));
        let ran = cobaltite().arg("run").arg("--input").arg(&input).args(&language).arg(&source).current_dir(&work).stdin(Stdio::null()).output().unwrap();
        let made = cobaltite().arg("compile").args(options).args(&language).arg(&source).arg("-o").arg(&program).current_dir(&work).output().unwrap();
        assert!(made.status.success(), "{name}: {}", shown(&made));
        let executed = Command::new(&program).env("COBALTITE_INPUT", &input).current_dir(&work).stdin(Stdio::null()).output().unwrap();
        for (way, o) in [("run", ran), ("compiled", executed)] {
            let (out, errors) = (String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr));
            if let (Err(words), "compiled") = (compiles, way) {
                assert!(!o.status.success() && errors.contains(words), "{name} {way}: {}", shown(&o));
                continue;
            }
            assert_eq!((o.status.success(), out.as_ref()), (shows.is_some(), shows.unwrap_or_default()), "{name} {way}: {}", shown(&o));
            assert_eq!(errors.contains("URR061"), name.starts_with("back"), "{name} {way}: {errors}");
        }
    }
    fs::remove_dir_all(&work).unwrap();
}

/// SQLERRM after ORA-01405 for a release whose Error Messages manual does not give its text (USQ017): `run` and a compiled program end where the program
/// looks at the text or its length, not at the statement (Pro*COBOL Programmer's Guide 10.2, 8-9).
#[test]
fn a_message_not_known_in_a_compiled_program_8_9_usq017() {
    let options = match native::options() {
        Ok(o) => o,
        Err(why) => return eprintln!("Skipped: {why}."),
    };
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("usq017-{}", std::process::id()));
    fs::create_dir_all(&work).unwrap();
    let input = work.join("input.toml");
    fs::write(&input, "format = 1\n[[sql]]\nstatement = \"SELECT A ...\"\nrows = [[{ null = true }]]\n").unwrap();
    for (name, then, out, used) in [
        ("guarded", "    IF SQLCODE = 0 DISPLAY SQLERRMC ELSE DISPLAY \"FAILED\".", "FAILED\nDONE\n", None),
        ("text", "    DISPLAY \"HERE\". DISPLAY SQLERRMC.", "HERE\n", Some("SQLERRMC")),
        ("length", "    MOVE SQLERRML TO N. DISPLAY \"HERE\". DISPLAY N.", "HERE\n", Some("N")),
    ] {
        let lines = ["IDENTIFICATION DIVISION.", "PROGRAM-ID. T.", "DATA DIVISION.", "WORKING-STORAGE SECTION.", "    EXEC SQL INCLUDE SQLCA END-EXEC.",
            "01 A PIC X(5).", "01 N PIC 9(4).", "PROCEDURE DIVISION.", "    EXEC SQL SELECT A INTO :A FROM T END-EXEC.", then, "    DISPLAY \"DONE\".", "    STOP RUN."];
        let (source, program) = (work.join(format!("{name}.cbl")), work.join(name));
        fs::write(&source, lines.iter().map(|l| format!("       {l}\n")).collect::<String>()).unwrap();
        let language = ["--dialect", "ibm", "--sql", "oracle:21", "--preprocess"];
        let ran = cobaltite().arg("run").arg("--input").arg(&input).args(language).arg(&source).current_dir(&work).stdin(Stdio::null()).output().unwrap();
        let made = cobaltite().arg("compile").args(options).args(language).arg(&source).arg("-o").arg(&program).output().unwrap();
        assert!(made.status.success(), "{name}: {}", shown(&made));
        let executed = Command::new(&program).env("COBALTITE_INPUT", &input).current_dir(&work).stdin(Stdio::null()).output().unwrap();
        for (way, o) in [("run", ran), ("compiled", executed)] {
            let errors = String::from_utf8_lossy(&o.stderr);
            assert_eq!((o.status.code(), String::from_utf8_lossy(&o.stdout).as_ref()), (Some(if used.is_some() { 3 } else { 0 }), out), "{name} {way}: {}", shown(&o));
            if let Some(used) = used {
                assert!(errors.contains(&format!("{used} is used, but what is in it is not known, as it comes from ")) && errors.contains("USQ017"), "{name} {way}: {errors}");
            }
        }
    }
    fs::remove_dir_all(&work).unwrap();
}

/// UPL002 in a compiled program: a host variable which a block of PL/SQL leaves undefined after TOO_MANY_ROWS (PL/SQL Language
/// Reference 23, 7-2) ends it where it looks at the variable, as `run`; one which gets a value first goes on. With `measured`
/// it has what it had, and after NO_DATA_FOUND at each level (Example 12-3, 12-8).
#[test]
fn host_variables_of_a_block_not_known_in_a_compiled_program_7_2_upl002() {
    let options = match native::options() {
        Ok(o) => o,
        Err(why) => return eprintln!("Skipped: {why}."),
    };
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("upl002-{}", std::process::id()));
    fs::create_dir_all(&work).unwrap();
    let input = work.join("input.toml");
    fs::write(&input, "format = 1\n[database]\nkind = \"oracle:23\"\nplsql = \"interpreter\"\n[[sql]]\nstatement = \"SELECT S INTO ... FROM T\"\nrows = [[\"a\"], [\"b\"]]\n[[sql]]\nstatement = \"SELECT R INTO ... FROM T\"\nrows = []\n").unwrap();
    let language = ["--dialect", "ibm", "--sql", "oracle", "--preprocess"];
    for (name, then, level, code, out) in [
        ("looks", "    DISPLAY NAME.", "refuse", 3, "STARTED\nHERE\n"),
        ("given", "    MOVE \"new\" TO NAME. DISPLAY NAME.", "refuse", 0, "STARTED\nHERE\nnew  \n"),
        ("measured", "    DISPLAY NAME.", "measured", 0, "STARTED\nHERE\nx    \n"),
        ("none", "    DISPLAY NAME.", "refuse", 0, "STARTED\nHERE\nx    \n"),
    ] {
        let select = if name == "none" { "      BEGIN SELECT R INTO :NAME FROM T;" } else { "      BEGIN SELECT S INTO :NAME FROM T;" };
        let lines = ["IDENTIFICATION DIVISION.", "PROGRAM-ID. T.", "DATA DIVISION.", "WORKING-STORAGE SECTION.", "    EXEC SQL INCLUDE SQLCA END-EXEC.",
            "01 NAME PIC X(5) VALUE \"x\".", "PROCEDURE DIVISION.", "    DISPLAY \"STARTED\".", "    EXEC SQL EXECUTE", select,
            "      EXCEPTION WHEN OTHERS THEN NULL; END;", "    END-EXEC.", "    DISPLAY \"HERE\".", then, "    STOP RUN."];
        let (source, program) = (work.join(format!("{name}.cbl")), work.join(name));
        fs::write(&source, lines.iter().map(|l| format!("       {l}\n")).collect::<String>()).unwrap();
        let level = format!("UPL002={level}");
        let made = cobaltite().arg("compile").args(options).args(language).args(["--unspecified", &level]).arg(&source).arg("-o").arg(&program).output().unwrap();
        assert!(made.status.success(), "{name}: {}", shown(&made));
        let compiled = Command::new(&program).env("COBALTITE_INPUT", &input).current_dir(&work).stdin(Stdio::null()).output().unwrap();
        let ran = cobaltite().arg("run").arg("--input").arg(&input).args(language).args(["--unspecified", &level]).arg(&source).current_dir(&work).stdin(Stdio::null()).output().unwrap();
        for (way, o) in [("run", ran), ("compiled", compiled)] {
            assert_eq!((o.status.code(), String::from_utf8_lossy(&o.stdout).into_owned()), (Some(code), out.to_string()), "{name} {way}: {}", shown(&o));
            let told = String::from_utf8_lossy(&o.stderr).contains("a variable of INTO has no defined value after a SELECT or FETCH which raised an exception");
            assert_eq!(told, code == 3, "{name} {way}: {}", shown(&o));
        }
    }
    fs::remove_dir_all(&work).unwrap();
}

/// Pro*COBOL: a NULL without an indicator with UNSAFE_NULL=YES leaves the host variable "undefined" (Programmer's Guide 10.2, 5-4, 14-30), also with
/// PICX=VARCHAR2, where 4-8 has blanks: `run` and a compiled program go on, and end where the program looks at the item, in any program of the run. The
/// same for the other host variables of a block which ends with ORA-01405 (USQ034; 14-30). PHV-048, PHV-146, PHV-150.
#[test]
fn null_with_unsafe_null_in_a_compiled_program_5_4_14_30() {
    let options = match native::options() {
        Ok(o) => o,
        Err(why) => return eprintln!("Skipped: {why}."),
    };
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("unsafe-null-{}", std::process::id()));
    fs::create_dir_all(&work).unwrap();
    let input = work.join("input.toml");
    let answers = "format = 1\nother-sql = { sqlcode = 0, row-count = 1 }\n[[sql]]\nstatement = \"SELECT V ...\"\nrows = [[{ null = true }]]\n\
                   [[sql]]\nstatement = \"SELECT W ...\"\nrows = [[\"a\"], [{ null = true }], [\"c\"]]\n\
                   [[sql]]\nstatement = \"EXECUTE BEGIN ...\"\nsqlcode = 0\nsets = { NAME = { null = true }, N = 8 }\n";
    fs::write(&input, answers).unwrap();
    let null = "a NULL, which Pro*COBOL leaves as it is with UNSAFE_NULL=YES (Pro*COBOL Programmer's Guide 10.2, 5-4)";
    let block = "what the other host variables of a block get when a NULL for one without an indicator ends it with ORA-01405";
    let (one, all, gives) = ("SELECT V INTO :NAME FROM T", "SELECT W INTO :TB FROM T", "EXECUTE BEGIN :NAME := NULL; :N := 8; END;");
    // The program which it calls, if any: SHOWS displays its parameter, SETS gives it a NULL.
    let called = |statements: &[&str]| {
        let lines = ["IDENTIFICATION DIVISION.", "PROGRAM-ID. SUB.", "DATA DIVISION.", "WORKING-STORAGE SECTION.", "    EXEC SQL INCLUDE SQLCA END-EXEC.",
            "LINKAGE SECTION.", "01 PARAMETER PIC X(5).", "PROCEDURE DIVISION USING PARAMETER."];
        lines.iter().chain(statements).chain(&["    GOBACK.", "END PROGRAM SUB."]).map(|l| format!("       {l}\n")).collect::<String>()
    };
    let (shows, sets) = (called(&["    DISPLAY PARAMETER."]), called(&["    EXEC SQL SELECT V INTO :PARAMETER FROM T", "    END-EXEC."]));
    let cases: [(&str, &str, &[&str], &[&str], &str, &str, Option<&str>); 15] = [
        ("unused", one, &["    DISPLAY \"DONE\"."], &[], "", "DONE\n", None),
        ("shown", one, &["    DISPLAY NAME."], &[], "", "", Some(null)),
        ("picx", one, &["    DISPLAY NAME."], &["PICX=VARCHAR2"], "", "", Some(null)),
        ("given", one, &["    MOVE \"new\" TO NAME.", "    DISPLAY NAME."], &[], "", "new  \n", None),
        ("compared", one, &["    IF NAME = \"x\" DISPLAY \"SAME\"."], &[], "", "", Some(null)),
        ("copied", one, &["    MOVE NAME TO COPIED.", "    DISPLAY \"MOVED\".", "    DISPLAY COPIED."], &[], "", "MOVED\n", Some(null)),
        ("sent", one, &["    EXEC SQL INSERT INTO T VALUES (:NAME) END-EXEC.", "    DISPLAY \"NOT HERE\"."], &[], "", "", Some(null)),
        ("passed", one, &["    CALL \"SUB\" USING NAME.", "    DISPLAY \"NOT HERE\"."], &[], &shows, "", Some(null)),
        ("set-there", "COMMIT", &["    CALL \"SUB\" USING NAME.", "    DISPLAY \"BACK\".", "    DISPLAY NAME."], &[], &sets, "BACK\n", Some(null)),
        ("elements", all, &["    DISPLAY TB(1) TB(3)."], &[], "", "a    c    \n", None),
        ("element", all, &["    DISPLAY TB(1).", "    DISPLAY TB(2)."], &[], "", "a    \n", Some(null)),
        ("varying-unused", "SELECT V INTO :TEXTS FROM T", &["    DISPLAY \"DONE\"."], &["VARCHAR=YES"], "", "DONE\n", None),
        ("varying", "SELECT V INTO :TEXTS FROM T", &["    DISPLAY TEXTS-T."], &["VARCHAR=YES"], "", "", Some(null)),
        ("block-unused", gives, &["    IF SQLCODE = -1405 DISPLAY \"DONE\"."], &[], "", "DONE\n", None),
        ("block", gives, &["    IF N = 8 DISPLAY \"EIGHT\"."], &[], "", "", Some(block)),
    ];
    for (name, sql, then, more, called, out, ends) in cases {
        let statement = format!("    EXEC SQL {sql}");
        let lines = ["IDENTIFICATION DIVISION.", "PROGRAM-ID. T.", "DATA DIVISION.", "WORKING-STORAGE SECTION.", "    EXEC SQL INCLUDE SQLCA END-EXEC.",
            "01 NAME PIC X(5) VALUE \"x\".", "01 COPIED PIC X(5).", "01 N PIC S9(4) COMP VALUE 7.", "01 TBS.", "   05 TB PIC X(5) OCCURS 3.", "01 TEXTS.",
            "   49 TEXTS-L PIC S9(4) COMP.", "   49 TEXTS-T PIC X(5).", "PROCEDURE DIVISION.", &statement, "    END-EXEC.", "    DISPLAY \"HERE\"."];
        let text = lines.iter().chain(then).chain(&["    STOP RUN.", "END PROGRAM T."]).map(|l| format!("       {l}\n")).collect::<String>() + called;
        let (source, program) = (work.join(format!("{name}.cbl")), work.join(name));
        fs::write(&source, text).unwrap();
        let mut language = vec!["--dialect", "ibm", "--sql", "oracle", "--preprocess"];
        for o in ["UNSAFE_NULL=YES"].iter().chain(more) {
            language.extend(["--precompiler-option", o]);
        }
        let made = cobaltite().arg("compile").args(options).args(&language).arg(&source).arg("-o").arg(&program).output().unwrap();
        assert!(made.status.success(), "{name}: {}", shown(&made));
        let compiled = Command::new(&program).env("COBALTITE_INPUT", &input).current_dir(&work).stdin(Stdio::null()).output().unwrap();
        let ran = cobaltite().arg("run").arg("--input").arg(&input).args(&language).arg(&source).current_dir(&work).stdin(Stdio::null()).output().unwrap();
        for (way, o) in [("run", ran), ("compiled", compiled)] {
            let code = if ends.is_some() { 3 } else { 0 };
            assert_eq!((o.status.code(), String::from_utf8_lossy(&o.stdout).into_owned()), (Some(code), format!("HERE\n{out}")), "{name} {way}: {}", shown(&o));
            let errors = String::from_utf8_lossy(&o.stderr).into_owned();
            assert_eq!(ends.is_some_and(|why| errors.contains(why)), ends.is_some(), "{name} {way}: {errors}");
        }
    }
    fs::remove_dir_all(&work).unwrap();
}

/// Pro*COBOL: SQLERRD(5) after COMMIT, which the guide does not say Oracle parses (USQ076; Programmer's Guide 19,
/// 8.3.3.4, p. 8-7; 10.2, 8-20). `run` and a compiled program go on after the statement and end where the program looks at
/// SQLERRD(5), in the SQLCA, in what it was moved to or in a copy of the SQLCA, at the default level and at `measured`; at
/// `unguaranteed` it has 0. One which looks at it in a branch not taken, or after it got a value, does not end.
#[test]
fn parse_error_offset_not_known_stops_a_compiled_program_8_3_3_4_usq076() {
    let options = match native::options() {
        Ok(o) => o,
        Err(why) => return eprintln!("Skipped: {why}."),
    };
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("usq076-{}", std::process::id()));
    fs::create_dir_all(&work).unwrap();
    let input = work.join("usq076.toml");
    fs::write(&input, "format = 1\nother-sql = { sqlcode = 0 }\n[[sql]]\nstatement = \"DELETE FROM T\"\nsqlcode = -942\nsqlstate = \"42000\"\nparse-offset = 12\nrow-count = 0\nrepeat = true\n").unwrap();
    // SQLERRD(5) is at byte 113 of the 136 of the SQLCA of the precompiler.
    let source = |name: &str, reading: &str| {
        let lines = ["IDENTIFICATION DIVISION.", "PROGRAM-ID. T.", "DATA DIVISION.", "WORKING-STORAGE SECTION.", "    EXEC SQL INCLUDE SQLCA END-EXEC.",
            "01 WHERE-AT PIC -(8)9.", "01 SAVED.", "   05 FILLER PIC X(112).", "   05 SAVED-AT PIC S9(9) COMP-5.", "   05 FILLER PIC X(20).", "PROCEDURE DIVISION.", "    DISPLAY \"STARTED\".", "    EXEC SQL COMMIT END-EXEC.", reading, "    DISPLAY \"DONE\".",
            "    STOP RUN."];
        let path = work.join(format!("{name}.cbl"));
        fs::write(&path, lines.iter().map(|l| format!("       {l}\n")).collect::<String>()).unwrap();
        path
    };
    let language = ["--dialect", "ibm", "--sql", "oracle", "--preprocess"];
    let compiled = |source: &Path, level: &[&str]| {
        let program = work.join(source.file_stem().unwrap());
        let made = cobaltite().arg("compile").args(options).args(language).args(level).arg(source).arg("-o").arg(&program).output().unwrap();
        assert!(made.status.success(), "{level:?}: {}", shown(&made));
        Command::new(&program).env("COBALTITE_INPUT", &input).current_dir(&work).stdin(Stdio::null()).output().unwrap()
    };
    let ran = |source: &Path, level: &[&str]| {
        cobaltite().arg("run").arg("--input").arg(&input).args(language).args(level).arg(source).current_dir(&work).stdin(Stdio::null()).output().unwrap()
    };
    let place = "not supported: the program looks at SQLERRD(5) after COMMIT, of which the guide does not say whether Oracle parses it";
    // What is displayed at the default, what is used there where it ends, and what is displayed at `unguaranteed`.
    for (name, reading, out, used, accepted) in [
        // Only the SQLCA of EXEC SQL INCLUDE: no look at SQLERRD(5).
        ("included", "    CONTINUE.", "DONE\n", None, "DONE\n"),
        ("guarded", "    IF SQLCODE = 0 DISPLAY \"FINE\" ELSE DISPLAY SQLERRD(5).", "FINE\nDONE\n", None, "FINE\nDONE\n"),
        ("reads", "    MOVE SQLERRD(5) TO WHERE-AT.\n           DISPLAY \"MOVED\". DISPLAY WHERE-AT.", "MOVED\n", Some("WHERE-AT"), "MOVED\n        0\nDONE\n"),
        ("condition", "    DISPLAY \"HERE\". IF SQLERRD(5) = 0 DISPLAY \"ZERO\".", "HERE\n", Some("SQLERRD"), "HERE\nZERO\nDONE\n"),
        ("given", "    MOVE 5 TO SQLERRD(5).\n           MOVE SQLERRD(5) TO WHERE-AT. DISPLAY WHERE-AT.", "        5\nDONE\n", None, "        5\nDONE\n"),
        ("again", "    EXEC SQL DELETE FROM T END-EXEC.\n           MOVE SQLERRD(5) TO WHERE-AT. DISPLAY WHERE-AT.", "       12\nDONE\n", None, "       12\nDONE\n"),
        ("moved", "    MOVE SQLCA TO SAVED.", "DONE\n", None, "DONE\n"),
        ("copy", "    MOVE SQLCA TO SAVED. DISPLAY \"MOVED\".\n           MOVE SAVED-AT TO WHERE-AT. DISPLAY WHERE-AT.", "MOVED\n", Some("SAVED-AT"), "MOVED\n        0\nDONE\n"),
    ] {
        let program = source(name, reading);
        for level in [None, Some("USQ076=measured")] {
            let mut policy = cobaltite_rules::unspecified::Policy::default();
            let mut given = Vec::new();
            if let Some(level) = level {
                policy.take(level).unwrap();
                given = vec!["--unspecified", level];
            }
            let refusal = match cobaltite_rules::unspecified::registry().decide("USQ076", &policy) {
                cobaltite_rules::unspecified::Decision::Refuse(r) => r.text,
                d => panic!("USQ076: {d:?}"),
            };
            for (way, o) in [("run", ran(&program, &given)), ("compiled", compiled(&program, &given))] {
                let code = if used.is_some() { 3 } else { 0 };
                assert_eq!((o.status.code(), String::from_utf8_lossy(&o.stdout).into_owned()), (Some(code), format!("STARTED\n{out}")), "{name} {way} {level:?}: {}", shown(&o));
                if let Some(used) = used {
                    let errors = String::from_utf8_lossy(&o.stderr);
                    let end = format!("{used} is used, but what is in it is not known, as it comes from {place}");
                    assert!(errors.contains(&end) && errors.contains(&refusal), "{name} {way} {level:?}: {errors}");
                }
            }
        }
        let level = ["--unspecified", "USQ076=unguaranteed"];
        for (way, o) in [("run", ran(&program, &level)), ("compiled", compiled(&program, &level))] {
            assert_eq!((o.status.code(), String::from_utf8_lossy(&o.stdout).into_owned()), (Some(0), format!("STARTED\n{accepted}")), "{name} {way}: {}", shown(&o));
        }
    }
    fs::remove_dir_all(&work).unwrap();
}

/// SQLERRD(5) after COMMIT, which is not known (USQ076; Pro*COBOL Programmer's Guide 19, 8.3.3.4), in an item of the program: arithmetic in the code
/// itself ends the program where it reads the item, as an operand, a subscript or in a condition, and what it stores is known. After a size error the
/// item is as it was, and so not known. WRITE, a host variable, and a copy of the SQLCA BY CONTENT are looks too. The same by `run`, compiled, and compiled with
/// `COBALTITE_NO_INLINE`, and there is arithmetic in the code.
#[test]
fn arithmetic_with_a_number_not_known_in_a_compiled_program_8_3_3_4_usq076() {
    let options = match native::options() {
        Ok(o) => o,
        Err(why) => return eprintln!("Skipped: {why}."),
    };
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("not-known-arithmetic-{}", std::process::id()));
    fs::create_dir_all(&work).unwrap();
    let input = work.join("input.toml");
    fs::write(&input, "format = 1\nother-sql = { sqlcode = 0 }\n[files]\nRECORDS = \"records.dat\"\n").unwrap();
    // N, S and R-N are not known at the start, M is 2.
    for (name, then, out, used) in [
        ("into", "COMPUTE N = M + 3.\nMOVE N TO SHOWN. DISPLAY SHOWN.", "        5\nDONE\n", None),
        ("into-digits", "COMPUTE S = M * 10.\nDISPLAY S.", "20\nDONE\n", None),
        ("into-checked", "COMPUTE S = M * 10\nON SIZE ERROR DISPLAY \"SIZE\" END-COMPUTE.\nDISPLAY S.", "20\nDONE\n", None),
        ("size-error", "COMPUTE S = M * 100\nON SIZE ERROR DISPLAY \"SIZE\" END-COMPUTE.\nDISPLAY S.", "SIZE\n", Some("S")),
        ("size-error-of-one", "COMPUTE N S = M * 100\nON SIZE ERROR DISPLAY \"SIZE\" END-COMPUTE.\nMOVE N TO SHOWN. DISPLAY SHOWN.\nDISPLAY S.", "SIZE\n      200\n", Some("S")),
        ("divided-by-zero", "COMPUTE S = M / Z\nON SIZE ERROR DISPLAY \"SIZE\" END-COMPUTE.\nDISPLAY S.", "SIZE\n", Some("S")),
        ("operand", "COMPUTE M = N + 1.", "", Some("N")),
        ("added-to", "ADD 1 TO N.", "", Some("N")),
        ("condition", "IF N = 1 DISPLAY \"ONE\".", "", Some("N")),
        ("subscript", "DISPLAY E(N).", "", Some("N")),
        ("target-subscript", "COMPUTE E(N) = M + 1.", "", Some("N")),
        ("others", "COMPUTE M = M * 3 + 1.\nIF M = 7 DISPLAY E(M - 4).", "3\nDONE\n", None),
        ("write", "OPEN OUTPUT F.\nWRITE R.", "", Some("R")),
        ("input", "EXEC SQL INSERT INTO T VALUES (:N) END-EXEC.", "", Some("N")),
        ("by-content", "CALL \"LOOK\" USING BY CONTENT SQLCA.", "CALLED\n", Some("L")),
    ] {
        let mut lines: Vec<String> = ["IDENTIFICATION DIVISION.", "PROGRAM-ID. T.", "ENVIRONMENT DIVISION.", "INPUT-OUTPUT SECTION.", "FILE-CONTROL.",
            "    SELECT F ASSIGN TO \"RECORDS\" FILE STATUS IS FS.", "DATA DIVISION.", "FILE SECTION.", "FD F.", "01 R.", "   05 R-N PIC S9(9) COMP-5.", "WORKING-STORAGE SECTION.",
            "    EXEC SQL INCLUDE SQLCA END-EXEC.", "01 FS PIC XX.", "01 N PIC S9(9) COMP-5.", "01 S PIC 9(2).", "01 M PIC S9(4) COMP-5 VALUE 2.", "01 Z PIC S9(4) COMP-5 VALUE 0.",
            "01 SHOWN PIC -(8)9.", "01 TAB VALUE \"12345\".", "   05 E PIC 9 OCCURS 5.", "PROCEDURE DIVISION.", "    EXEC SQL COMMIT END-EXEC.",
            "    MOVE SQLERRD(5) TO N S R-N."].map(String::from).to_vec();
        lines.extend(then.lines().map(|l| format!("    {l}")));
        lines.extend(["    DISPLAY \"DONE\".", "    STOP RUN.", "IDENTIFICATION DIVISION.", "PROGRAM-ID. LOOK.", "DATA DIVISION.", "LINKAGE SECTION.", "01 L PIC X(136).",
            "PROCEDURE DIVISION USING L.", "    DISPLAY \"CALLED\".", "    DISPLAY L(113:4).", "    EXIT PROGRAM.", "END PROGRAM LOOK.", "END PROGRAM T."].map(String::from));
        let source = work.join(format!("{name}.cbl"));
        fs::write(&source, lines.iter().map(|l| format!("       {l}\n")).collect::<String>()).unwrap();
        let language = ["--dialect", "ibm", "--sql", "oracle", "--preprocess"];
        let mut done = vec![("run", cobaltite().arg("run").arg("--input").arg(&input).args(language).arg(&source).current_dir(&work).stdin(Stdio::null()).output().unwrap())];
        let mut code = Vec::new();
        for (way, inline) in [("compiled", true), ("compiled with calls", false)] {
            let program = work.join(format!("{name}-{inline}"));
            let compile = |more: &[&str]| {
                let mut c = cobaltite();
                c.arg("compile").args(options).args(language).args(more).arg(&source).arg("-o").arg(&program).env_remove("COBALTITE_NO_INLINE");
                if !inline {
                    c.env("COBALTITE_NO_INLINE", "1");
                }
                let made = c.output().unwrap();
                assert!(made.status.success(), "{name} {way}: {}", shown(&made));
            };
            compile(&["--emit-llvm"]);
            code.push(fs::read_to_string(program.with_extension("ll")).unwrap());
            compile(&[]);
            done.push((way, Command::new(&program).env("COBALTITE_INPUT", &input).current_dir(&work).stdin(Stdio::null()).output().unwrap()));
        }
        assert!(name != "others" || code[0] != code[1], "nothing is in the code");
        for (way, o) in &done {
            assert_eq!((o.status.code(), String::from_utf8_lossy(&o.stdout).as_ref()), (Some(if used.is_some() { 3 } else { 0 }), out), "{name} {way}: {}", shown(o));
            if let Some(used) = used {
                let errors = String::from_utf8_lossy(&o.stderr);
                assert!(errors.contains(&format!("{used} is used, but what is in it is not known, as it comes from ")) && errors.contains("USQ076"), "{name} {way}: {errors}");
            }
        }
    }
    fs::remove_dir_all(&work).unwrap();
}

/// A field of the SQLCA or the ORACA which a compiled program looks at by another name of its storage: SQLSTATE and SQLERRD(3) by what redefines the SQLCA, or as a part of
/// it, stop it at the statement where the answer does not give them. The statistics of the cursor cache, which COMMIT sets (Pro*COBOL Programmer's Guide
/// 10.2, 8-20), are not known: it ends where it looks at one, here by a condition (level 88), as at SQLSTATE in the SQLCA as a whole or in a copy of it. One
/// which looks at SQLCODE only goes on, as one which only moves the SQLCA as a whole: compile warns of it. All as `run`.
#[test]
fn fields_by_other_names_of_their_storage_stop_a_compiled_program_8_20() {
    let options = match native::options() {
        Ok(o) => o,
        Err(why) => return eprintln!("Skipped: {why}."),
    };
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("other-names-{}", std::process::id()));
    fs::create_dir_all(&work).unwrap();
    let input = work.join("input.toml");
    fs::write(&input, "format = 1\nother-sql = { sqlcode = 0 }\n[[sql]]\nstatement = \"UPDATE ...\"\nsqlcode = -904\n").unwrap();
    let (update, delete, commit) = ("UPDATE T SET A = 1", "DELETE FROM T", "COMMIT");
    let state = "the program uses SQLSTATE, so the description of the input needs `sqlstate` with the SQLCODE -904 for UPDATE T SET A = 1";
    let rows = "the program uses SQLERRD, so the description of the input needs `row-count` for DELETE FROM T";
    let no_state = "which has no `sqlstate` with the SQLCODE -904 for UPDATE T SET A = 1";
    let statistics = "is used, but what is in it is not known, as it comes from the statistics of the cursor cache in the ORACA";
    let db2: &[&str] = &["--dialect", "ibm"];
    let oracle: &[&str] = &["--dialect", "ibm", "--sql", "oracle"];
    for (name, language, statement, reading, why) in [
        ("state", db2, update, "    DISPLAY V-STATE.", Some(("", state))),
        ("moved", db2, update, "    MOVE SQLCA TO SAVED.", None),
        ("moved-rows", db2, delete, "    MOVE SQLCA TO SAVED.", None),
        ("moved-looks", db2, update, "    MOVE SQLCA TO SAVED. DISPLAY \"HERE\".\n           DISPLAY SAVED(109:5).", Some(("HERE\n", no_state))),
        ("whole", db2, update, "    DISPLAY \"HERE\". IF SQLCA = SPACES DISPLAY \"NONE\".", Some(("HERE\n", no_state))),
        ("rows", db2, delete, "    DISPLAY V-ROWS.", Some(("", rows))),
        ("code", db2, update, "    IF V-CODE = 0 DISPLAY \"NONE\".", None),
        ("condition", oracle, commit, "    DISPLAY \"HERE\". IF NONE-PARSED DISPLAY \"NONE\".", Some(("HERE\n", statistics))),
        ("not-taken", oracle, commit, "    IF SQLCODE NOT = 0 DISPLAY ORAHOC.", None),
        ("number", oracle, commit, "    MOVE ORANEX TO SEEN. DISPLAY \"HERE\". DISPLAY SEEN.", Some(("HERE\n", statistics))),
        ("no-condition", oracle, commit, "    CONTINUE.", None),
    ] {
        let mut lines = vec!["IDENTIFICATION DIVISION.", "PROGRAM-ID. T.", "DATA DIVISION.", "WORKING-STORAGE SECTION.", "01 SQLCA.", "   05 SQLCODE PIC S9(9) COMP-5.",
            "   05 SQLERRM.", "      49 SQLERRML PIC S9(4) COMP-5.", "      49 SQLERRMC PIC X(70).", "   05 SQLERRD OCCURS 6 TIMES PIC S9(9) COMP-5.", "   05 SQLWARN PIC X(8).",
            "   05 SQLEXT.", "      10 SQLSTATE PIC X(5)."];
        if language == db2 {
            lines.extend(["01 V REDEFINES SQLCA.", "   05 V-CODE PIC S9(9) COMP-5.", "   05 FILLER PIC X(80).", "   05 V-ROWS PIC S9(9) COMP-5.", "   05 FILLER PIC X(20).",
                "   05 V-STATE PIC X(5).", "01 SAVED PIC X(113)."]);
        } else {
            lines.extend(["01 ORACA.", "   05 ORACAID PIC X(8).", "   05 ORACABC PIC S9(9) COMP.", "   05 ORACCHF PIC S9(9) COMP.", "   05 ORADBGF PIC S9(9) COMP.",
                "   05 ORAHCHF PIC S9(9) COMP.", "   05 ORASTXTF PIC S9(9) COMP.", "   05 ORASTXT.", "      49 ORASTXTL PIC S9(4) COMP.", "      49 ORASTXTC PIC X(70).",
                "   05 ORASFNM.", "      49 ORASFNML PIC S9(4) COMP.", "      49 ORASFNMC PIC X(70).", "   05 ORASLNR PIC S9(9) COMP.", "   05 ORAHOC PIC S9(9) COMP.",
                "   05 ORAMOC PIC S9(9) COMP.", "   05 ORACOC PIC S9(9) COMP.", "   05 ORANOR PIC S9(9) COMP.", "   05 ORANPR PIC S9(9) COMP.", "      88 NONE-PARSED VALUE 0.",
                "   05 ORANEX PIC S9(9) COMP.", "    EXEC ORACLE OPTION (ORACA=YES) END-EXEC.", "01 SEEN PIC 9(5)."]);
        }
        let executes = format!("    EXEC SQL {statement} END-EXEC.");
        lines.extend(["PROCEDURE DIVISION.", "    DISPLAY \"STARTED\".", executes.as_str(), reading, "    DISPLAY \"DONE\".", "    STOP RUN."]);
        let source = work.join(format!("{name}.cbl"));
        fs::write(&source, lines.iter().map(|l| format!("       {l}\n")).collect::<String>()).unwrap();
        let program = work.join(name);
        let made = cobaltite().arg("compile").args(options).args(language).arg(&source).arg("-o").arg(&program).output().unwrap();
        assert!(made.status.success(), "{name}: {}", shown(&made));
        assert_eq!(String::from_utf8_lossy(&made.stderr).contains(SQLCA_COPIED), name.starts_with("moved"), "{name}: {}", shown(&made));
        let executed = Command::new(&program).env("COBALTITE_INPUT", &input).current_dir(&work).stdin(Stdio::null()).output().unwrap();
        let ran = cobaltite().arg("run").arg("--input").arg(&input).args(language).arg(&source).current_dir(&work).stdin(Stdio::null()).output().unwrap();
        for (way, o) in [("run", ran), ("compiled", executed)] {
            let out = String::from_utf8_lossy(&o.stdout).into_owned();
            match why {
                Some((before, why)) => {
                    assert_eq!((o.status.code(), out), (Some(3), format!("STARTED\n{before}")), "{name} {way}: {}", shown(&o));
                    assert!(String::from_utf8_lossy(&o.stderr).contains(why), "{name} {way}: {}", shown(&o));
                }
                None => assert_eq!((o.status.code(), out.as_str()), (Some(0), "STARTED\nDONE\n"), "{name} {way}: {}", shown(&o)),
            }
        }
    }
    fs::remove_dir_all(&work).unwrap();
}

/// The files F, LOCK MODE IS AUTOMATIC, G, MANUAL, and M, MANUAL with several locks, or with these clauses, on one path; `<F2>` in `procedure` names the second
/// record for F, `~` displays the status, and `~F` the record area of F after it. `MADE` writes the records 01one, 02two and 03six.
fn locking_program(name: &str, head: &str, kind: &str, clauses: [&str; 3], procedure: &str) -> String {
    let made = "OPEN OUTPUT F <F1> MOVE '01one' TO FR WRITE FR <F2> MOVE '02two' TO FR WRITE FR <F3> MOVE '03six' TO FR WRITE FR CLOSE F\n    ";
    let mut procedure = procedure.replace("MADE", made);
    let (mut selects, mut files, mut numbers) = (String::new(), String::new(), String::new());
    for (file, clauses) in ["F", "G", "M"].into_iter().zip(clauses) {
        let key = if kind == "INDEXED" { format!("RECORD KEY {file}K") } else { format!("RELATIVE KEY {file}N") };
        selects += &format!("    SELECT {file} ASSIGN TO \"path.dat\" ORGANIZATION {kind} ACCESS DYNAMIC {key} {clauses} FILE STATUS S.\n");
        files += &format!("FD {file}.\n01 {file}R.\n 05 {file}K PIC XX.\n 05 {file}T PIC X(3).\n");
        numbers += &format!("01 {file}N PIC 9(4).\n");
        for n in 1..=5 {
            procedure = procedure.replace(&format!("<{file}{n}>"), &format!("MOVE '0{n}' TO {file}K MOVE {n} TO {file}N"));
        }
        procedure = procedure.replace(&format!("~{file}"), &format!("PERFORM TELL DISPLAY {file}R"));
    }
    let procedure = procedure.replace('~', "PERFORM TELL");
    format!(
        "{head}\nIDENTIFICATION DIVISION.\nPROGRAM-ID. {name}.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n{selects}DATA DIVISION.\nFILE SECTION.\n{files}\
         WORKING-STORAGE SECTION.\n01 S.\n 02 S1 PIC X.\n 02 S2 PIC X.\n{numbers}01 W PIC X(5) VALUE 'empty'.\nPROCEDURE DIVISION.\n    {procedure}\n    GOBACK.\nTELL.\n    \
         EVALUATE TRUE\n        WHEN S1 = '9' AND S2 = X'44' DISPLAY '9/068'\n        WHEN S1 = '9' AND S2 = X'41' DISPLAY '9/065'\n        WHEN OTHER DISPLAY S\n    END-EVALUATE.\n"
    )
}

/// Locks for records in compiled programs, as `run` has them (crates/cobaltite-interp/tests/mf_record_locks/cases.rs has each rule): which READ locks (HRLHLHPDFB03), what
/// frees the lock (BKFHFHSHAFS008, BKFHFHSHAFS011, HRLHLHPDFC0A, HRLHLHPDF808, HRLHLHPDFB06), 9/068 (BKFHFHSHAFS012, HRLHLHPDFB07, HRLHLHPDF80B), WRITELOCK (HRCDRHCDIR7C),
/// LOCKING of MS and of the OPEN (HRLHLHDMSO01U914), READ PREVIOUS (HRLHLHPDFB03), and the refusals: a READ which would wait for ever (HRLHLHPDFB03, HRCDRHCDIR5P), the points UFI033 to UFI038, an EXTERNAL
/// file which two programs lock in two ways (HRLHLHPDF409), SORT USING (HRLHLHPDFA07); and sequential files: locks with I-O, and EXTEND of both (HRLHLHPDF611).
#[test]
fn locks_for_records_in_compiled_programs_hrlhlhpdfb03_bkfhfhshafs012_hrlhlhpdf409() {
    let options = match native::options() {
        Ok(o) => o,
        Err(why) => return eprintln!("Skipped: {why}."),
    };
    const MODES: [&str; 3] = ["LOCK MODE IS AUTOMATIC", "LOCK MODE IS MANUAL", "LOCK MODE IS MANUAL WITH LOCK ON MULTIPLE RECORDS"];
    const UNKNOWN: &str = "as it is not known whether another file of the run unit still has it locked (UFI03";
    let both = "MADE OPEN I-O F OPEN I-O G";
    // The name, the directives, the clauses, the statements, the level of the points, what is displayed, and the refusal or nothing.
    let mut cases: Vec<(&str, &str, [&str; 3], String, &str, &str, &str)> = vec![
        ("reads", "", MODES, format!("{both} <F1> READ F ~F <G1> READ G INTO W INVALID KEY DISPLAY 'INVALID' NOT INVALID KEY DISPLAY 'NOT INVALID' END-READ ~G DISPLAY W \
            READ G NEXT ~G REWRITE GR ~ DELETE G ~ START G ~ READ G NEXT WITH IGNORE LOCK ~ UNLOCK F <G1> READ G ~G <F1> READ F <F2> READ F <G1> READ G ~ <G2> READ G ~"), "",
            "00 01one 9/068 01one empty 9/068 01one 9/068 9/068 00 00 00 01one 00 9/068", ""),
        ("several", "", MODES, "MADE OPEN I-O M OPEN I-O G <M1> READ M WITH KEPT LOCK <M2> READ M WITH KEPT LOCK <G1> READ G ~ COMMIT READ G ~ <M1> READ M WITH LOCK <G1> READ G ~ ROLLBACK \
            READ G ~ <M1> READ M WITH LOCK MOVE 'new' TO MT REWRITE MR <G1> READ G ~G CLOSE M READ G ~G".into(), "", "9/068 00 9/068 00 9/068 01new 00 01new", ""),
        ("writelock", "$SET WRITELOCK", MODES, "MADE OPEN I-O M OPEN I-O G <M4> MOVE 'new' TO MT WRITE MR <G4> READ G ~".into(), "", "9/068", ""),
        ("ms-manual", "$SET MS\"2\"", ["", "", ""], "MADE OPEN LOCKING IS MANUAL I-O F OPEN I-O G <F1> READ F <G1> READ G ~ <F2> READ F LOCK <F3> READ F LOCK <G2> READ G ~".into(), "", "00 9/068", ""),
        ("ms-automatic", "$SET MS\"2\"", ["LOCKING IS MANUAL", "", ""], "MADE OPEN LOCKING IS AUTOMATIC I-O F OPEN I-O G <F1> READ F <G1> READ G ~".into(), "", "9/068", ""),
        ("previous", "", MODES, format!("{both} READ G PREVIOUS ~ READ G PREVIOUS ~ READ G NEXT ~ <G1> START G READ G NEXT ~G READ G PREVIOUS AT END DISPLAY 'END' END-READ ~ <G3> START G READ G PREVIOUS ~G READ G PREVIOUS ~G <F1> READ F \
            MOVE 1 TO GN READ G PREVIOUS ~G UNLOCK F READ G PREVIOUS ~G <G3> READ G READ G NEXT ~ READ G PREVIOUS ~"), "",
            "10 46 46 00 01one END 10 00 03six 00 02two 9/068 01one 00 01one 10 46", ""),
        ("wait", "", MODES, format!("{both} <F1> READ F ~ <G1> READ G WITH WAIT ~"), "", "00", "not supported: READ of a record of the file G WITH WAIT: another file of the same run unit has locked it"),
        ("retry", "$SET RETRYLOCK", MODES, format!("{both} <F1> READ F ~ <G1> READ G ~"), "", "00", "with RETRYLOCK, which RM sets too, the READ is repeated until it is free"),
    ];
    let points = [
        ("ufi033", ["SHARING WITH READ ONLY", "SHARING WITH ALL OTHER", ""], "MADE OPEN I-O F ~ OPEN INPUT G ~ <F1> READ F <G1> READ G ~".to_string(), "00", "00 00 00", "not supported: OPEN INPUT of the file G ("),
        ("ufi034", MODES, format!("{both} READ F NEXT WITH IGNORE LOCK ~ <G1> MOVE 'new' TO GT REWRITE GR ~"), "00", "00 00", UNKNOWN),
        ("ufi035", MODES, format!("{both} <F1> READ F <F5> READ F ~ <G1> READ G ~"), "23", "23 00", UNKNOWN),
        ("ufi036", MODES, format!("{both} <F1> READ F UNLOCK G ~ <G1> DELETE G ~"), "00", "00 00", UNKNOWN),
        ("ufi038", MODES, format!("{both} READ G PREVIOUS ~ READ G NEXT ~G"), "10", "10 00 01one", "not supported: READ NEXT of the file G after READ PREVIOUS found no record before the first one (UFI038 "),
    ];
    for (name, clauses, procedure, before, all, refusal) in points {
        cases.push((name, "", clauses, procedure.clone(), "", before, refusal));
        cases.push((name, "", clauses, procedure, "unguaranteed", all, ""));
    }
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("record-locks-{}", std::process::id()));
    let mut programs = Vec::new();
    for kind in ["RELATIVE", "INDEXED"] {
        for (name, head, clauses, procedure, level, displayed, refusal) in &cases {
            programs.push((format!("{name}-{level}-{kind}"), locking_program("T", head, kind, *clauses, procedure), *level, *displayed, *refusal));
        }
    }
    let number = "not supported: GN is used, but READ NEXT or PREVIOUS of the file G came to a locked record (9/068), and no page tells whether its RELATIVE KEY has the number of that record (UFI037 ";
    for (level, displayed, refusal) in [("", "00 9/068", number), ("unguaranteed", "00 9/068 0077", "")] {
        programs.push((format!("ufi037-{level}"), locking_program("T", "", "RELATIVE", MODES, &format!("{both} <F1> READ F ~ MOVE 77 TO GN READ G NEXT ~ DISPLAY GN")), level, displayed, refusal));
    }
    let external = |name: &str, clause: &str, procedure: &str| locking_program(name, "", "INDEXED", [clause, MODES[1], MODES[2]], procedure).replace("FD F.", "FD F IS EXTERNAL.");
    for (name, clause, displayed, refusal) in [
        ("external-same", MODES[0], "00 9/068", ""),
        ("external-other", MODES[1], "00", "and no page tells by which of them its records are locked (HRLHLHPDF409, HRLHLHPDF209)"),
    ] {
        let source = external("T", MODES[0], &format!("{both} ~ CALL 'U' <G1> READ G ~")) + "END PROGRAM T.\n" + &external("U", clause, "<F1> READ F") + "END PROGRAM U.\n";
        programs.push((name.to_string(), source, "", displayed, refusal));
    }
    let sort = locking_program("T", "", "RELATIVE", MODES, &format!("{both} CLOSE G <F1> READ F ~ SORT WK ON ASCENDING KEY RW USING G GIVING H ~"))
        .replace("DATA DIVISION.", "    SELECT WK ASSIGN TO \"work\".\n    SELECT H ASSIGN TO \"other.dat\".\nDATA DIVISION.")
        .replace("WORKING-STORAGE", "SD WK.\n01 RW PIC X(5).\nFD H.\n01 RH PIC X(5).\nWORKING-STORAGE");
    programs.push(("sort".into(), sort, "", "00", "with locks for each record, which are not done here"));
    let sequential = "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\nSELECT F ASSIGN TO \"path.dat\" LOCK MODE IS AUTOMATIC FILE STATUS S.\n\
        SELECT G ASSIGN TO \"path.dat\" LOCK MODE IS AUTOMATIC FILE STATUS S.\nDATA DIVISION.\nFILE SECTION.\nFD F.\n01 RF PIC X(3).\nFD G.\n01 RG PIC X(3).\nWORKING-STORAGE SECTION.\n01 S PIC X(2).\n\
        PROCEDURE DIVISION.\nOPEN OUTPUT F WRITE RF FROM \"ONE\" CLOSE F OPEN I-O F DISPLAY S OPEN I-O G DISPLAY S\n\
        READ F READ G DISPLAY S REWRITE RF FROM \"TWO\" DISPLAY S READ G DISPLAY RG REWRITE RG FROM \"SIX\" DISPLAY S CLOSE F G\n\
        OPEN EXTEND F OPEN EXTEND G DISPLAY S WRITE RG FROM \"NEW\" WRITE RF FROM \"END\" CLOSE G OPEN INPUT G PERFORM 3 TIMES READ G DISPLAY RG END-PERFORM.\nSTOP RUN.\n";
    // 9/068 is "9D".
    programs.push(("sequential".into(), sequential.into(), "", "00 00 9D 00 TWO 00 00 SIX NEW END", ""));

    parallel::each(&programs, || (), |_, (name, text, level, displayed, refusal)| {
        let folder = work.join(name);
        let (source, program) = (folder.join("t.cbl"), folder.join("t"));
        fs::create_dir_all(&folder).unwrap();
        fs::write(&source, short_lines::parted(text)).unwrap();
        let mut given = vec!["--format", "FREE", "--dialect", "MF"];
        if !level.is_empty() {
            given.extend(["--unspecified", *level]);
        }
        let compiled = cobaltite().arg("compile").args(options).args(&given).arg(&source).arg("-o").arg(&program).output().unwrap();
        assert!(compiled.status.success(), "{name}: {}\n{text}", shown(&compiled));
        let mut run = cobaltite();
        run.arg("run").args(&given).arg(&source);
        let mut files = Vec::new();
        for (way, mut command) in [("run", run), ("compiled", Command::new(&program))] {
            let data = folder.join(way);
            fs::create_dir_all(&data).unwrap();
            let o = limit::output_of(command.current_dir(&data).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap());
            let out = String::from_utf8_lossy(&o.stdout).lines().map(str::trim_end).collect::<Vec<_>>().join(" ");
            let code = if refusal.is_empty() { 0 } else { 3 };
            assert_eq!((o.status.code(), out.as_str()), (Some(code), *displayed), "{name}, {way}: {}\n{text}", shown(&o));
            assert!(String::from_utf8_lossy(&o.stderr).contains(refusal), "{name}, {way}: {refusal}: {}", shown(&o));
            files.push(fs::read(data.join("path.dat")).unwrap());
        }
        assert!(files[0] == files[1], "{name}: the file is not the same");
    });
    fs::remove_dir_all(&work).unwrap();
}

/// The RELATIVE KEY after READ NEXT came to a locked record, 9/068, which no page settles (UFI037, HRLHLHPDFB03): compiled programs refuse its next use, or
/// the READ, where `run` does, with the same text, and display the same before.
#[test]
fn relative_key_in_doubt_in_compiled_programs_ufi037_hrlhlhpdfb03() {
    let options = match native::options() {
        Ok(o) => o,
        Err(why) => return eprintln!("Skipped: {why}."),
    };
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("relative-key-{}", std::process::id()));
    let cases = [relative_key::statements(), relative_key::files(), relative_key::calls(), relative_key::without_use(), relative_key::not_followed(), relative_key::not_followed_nor_in_java(), relative_key::host_variables()];
    let cases: Vec<(relative_key::Case, bool)> = cases.into_iter().flatten().map(|c| (c, false)).collect();
    let accepted = [relative_key::statements(), relative_key::files(), relative_key::calls(), relative_key::not_followed(), relative_key::not_followed_nor_in_java(), relative_key::host_variables()];
    let cases: Vec<(relative_key::Case, bool)> = cases.into_iter().chain(accepted.into_iter().flatten().map(|c| (c, true))).collect();
    parallel::each(&cases, || (), |_, (case, is_accepted)| {
        let name = format!("{}{}", case.name, if *is_accepted { "-accepted" } else { "" });
        let folder = work.join(&name);
        let (source, program) = (folder.join("t.cbl"), folder.join("t"));
        fs::create_dir_all(&folder).unwrap();
        fs::write(&source, short_lines::parted(&case.source.replace("@/", ""))).unwrap();
        let mut given = vec!["--format", "FREE", "--dialect", "MF"];
        if *is_accepted {
            given.extend(["--unspecified", "UFI037=unguaranteed"]);
        }
        let compiled = cobaltite().arg("compile").args(options).args(&given).arg(&source).arg("-o").arg(&program).output().unwrap();
        assert!(compiled.status.success(), "{name}: {}\n{}", shown(&compiled), case.source);
        let mut run = cobaltite();
        run.arg("run").args(&given).arg(&source);
        let mut made = Command::new(&program);
        if !case.input.is_empty() {
            let input = folder.join("input.toml");
            fs::write(&input, case.input).unwrap();
            run.arg("--input").arg(&input);
            made.env("COBALTITE_INPUT", &input);
        }
        let refusal = if *is_accepted { "" } else { case.refusal.as_str() };
        let (code, displayed) = if refusal.is_empty() { (0, case.all) } else { (3, case.before) };
        for (way, mut command) in [("run", run), ("compiled", made)] {
            let data = folder.join(way);
            fs::create_dir_all(&data).unwrap();
            let o = limit::output_of(command.current_dir(&data).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap());
            let out = String::from_utf8_lossy(&o.stdout).lines().map(str::trim_end).collect::<Vec<_>>().join(" ");
            assert_eq!((o.status.code(), out.as_str()), (Some(code), displayed), "{name}, {way}: {}\n{}", shown(&o), case.source);
            assert!(String::from_utf8_lossy(&o.stderr).contains(refusal), "{name}, {way}: {refusal}: {}", shown(&o));
        }
    });
    fs::remove_dir_all(&work).unwrap();
}

/// A bit data item of Micro Focus (HRLHLHPDF40Q), which `run` executes, is refused when compiling, and no program is made.
#[test]
fn bit_items_are_refused_when_compiling_hrlhlhpdf40q() {
    let options = match native::options() {
        Ok(o) => o,
        Err(why) => return eprintln!("Skipped: {why}."),
    };
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("refused-bits-{}", std::process::id()));
    fs::create_dir_all(&work).unwrap();
    let source = work.join("bits.cbl");
    fs::write(&source, "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. BITS.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n       01 A PIC 1(4) USAGE BIT VALUE B\"0110\".\n       PROCEDURE DIVISION.\n           DISPLAY A.\n           STOP RUN.\n").unwrap();
    let program = work.join("bits");
    let compiled = cobaltite().arg("compile").args(options).args(["--dialect", "MF"]).arg(&source).arg("-o").arg(&program).output().unwrap();
    let ran = cobaltite().arg("run").args(["--dialect", "MF"]).arg(&source).output().unwrap();
    assert!(ran.status.success(), "{}", shown(&ran));
    assert_eq!(String::from_utf8_lossy(&ran.stdout).trim_end(), "0110", "{}", shown(&ran));
    assert!(!compiled.status.success() && compiled.stdout.is_empty(), "{}", shown(&compiled));
    assert!(String::from_utf8_lossy(&compiled.stderr).contains("not supported when compiling: A has USAGE BIT (HRLHLHPDF40Q)"), "{}", shown(&compiled));
    assert!(!program.exists());
    fs::remove_dir_all(&work).unwrap();
}

/// The phrases of METHOD-ID which change what a method does (HRLHLHPDFX06; ASYNC, L~sgAzfTLui2B4yRxcgBDA of Visual COBOL 12.0) are refused when
/// compiling, as `run` refuses them, and nothing is executed. Those which are accepted are in oo-method-modifiers-mf and
/// oo-method-abstract-mf.
#[test]
fn method_modifiers_are_refused_when_compiling_as_run_does_hrlhlhpdfx06() {
    let options = match native::options() {
        Ok(o) => o,
        Err(why) => return eprintln!("Skipped: {why}."),
    };
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("refused-modifiers-{}", std::process::id()));
    fs::create_dir_all(&work).unwrap();
    let shared = fs::read_to_string(Path::new(PROGRAMS).join("oo-method-modifiers-mf.cbl")).unwrap();
    for (n, (phrase, expected)) in [
        ("\"both\" STATIC", "not supported: STATIC of a method in the OBJECT paragraph"),
        ("\"both\" EXTENSION", "not supported: EXTENSION of a method"),
        ("\"both\" IS ABSTRACT", "has the ABSTRACT method \"both\" and is not ABSTRACT itself"),
        ("\"both\" REDEFINE", "not supported: REDEFINE of a method"),
        ("\"both\" ASYNC", "not supported: ASYNC of a method"),
        ("\"both\" ASYNC-VALUE", "not supported: ASYNC-VALUE of a method"),
        ("\"both\" ASYNC-VOID", "not supported: ASYNC-VOID of a method"),
        ("GET PROPERTY both", "a method with GET PROPERTY has no USING and has RETURNING"),
        ("SET PROPERTY both", "a method with SET PROPERTY has one parameter after USING and no RETURNING"),
    ].into_iter().enumerate() {
        let text = shared.replace("METHOD-ID. \"both\" PROTECTED INTERNAL.", &format!("METHOD-ID. {phrase}."));
        assert_ne!(text, shared);
        let (source, program) = (work.join(format!("m{n}.cbl")), work.join(format!("m{n}")));
        fs::write(&source, text).unwrap();
        let compiled = cobaltite().arg("compile").args(options).args(["--dialect", "MF"]).arg(&source).arg("-o").arg(&program).output().unwrap();
        let ran = cobaltite().arg("run").args(["--dialect", "MF"]).arg(&source).output().unwrap();
        for o in [&compiled, &ran] {
            assert!(!o.status.success() && o.stdout.is_empty(), "{phrase}: {}", shown(o));
            assert!(String::from_utf8_lossy(&o.stderr).contains(expected), "{phrase}: {}", shown(o));
        }
        assert!(!program.exists(), "{phrase}");
    }
    fs::remove_dir_all(&work).unwrap();
}

/// [MF] A STATIC item of another class of the source (GUID-1DFADC8F), a subscript in square brackets (GUID-FB81E549) and an item
/// of the CLASS-OBJECT paragraph by the name of the class are refused when compiling, as `run` refuses them, and nothing is
/// executed. What is accepted is in oo-static-item-mf and oo-type-static-mf.
#[test]
fn static_items_are_refused_when_compiling_as_run_does_guid_cf8f85bd() {
    let options = match native::options() {
        Ok(o) => o,
        Err(why) => return eprintln!("Skipped: {why}."),
    };
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("refused-static-{}", std::process::id()));
    fs::create_dir_all(&work).unwrap();
    // A checkout on Windows can have CR LF.
    let shared = fs::read_to_string(Path::new(PROGRAMS).join("oo-type-static-mf.cbl")).unwrap().replace("\r\n", "\n");
    for (n, (from, to, expected)) in [
        ("DISPLAY \"part \" S(2:3)", "DISPLAY BANK::T[1]", "not supported: BANK::T[1]"),
        ("DISPLAY \"part \" S(2:3)", "DISPLAY BANK::S(2:3)", "not supported: a reference modifier after S"),
        ("DISPLAY \"part \" S(2:3)", "IF BANK::C1 DISPLAY 1 END-IF", "not supported: the condition-name C1"),
        ("INVOKE BANK \"show\"", "DISPLAY BANK::P", "not supported: P, which belongs to another program"),
        ("INVOKE BANK \"show\"", "DISPLAY TYPE BANK::P", "not supported: P, which belongs to another program"),
        ("INVOKE BANK \"show\"", "DISPLAY P OF BANK", "not supported: P, which belongs to another program"),
        ("INVOKE BANK \"show\"", "DISPLAY N OF BANK", "not supported: N here"),
        ("INVOKE BANK \"show\"", "DISPLAY TYPE BANK::N", "not supported: TYPE BANK::N"),
        ("DISPLAY \"part \" S(2:3)", "DISPLAY BANK::O", "not supported: O by the name of its class"),
    ].into_iter().enumerate() {
        let text = shared
            .replace("       78 M VALUE 5.\n       CLASS-OBJECT.\n", "       01 P PIC 9 STATIC PUBLIC.\n       78 M VALUE 5.\n       CLASS-OBJECT.\n       OBJECT-STORAGE SECTION.\n       01 O PIC 9.\n")
            .replace(from, to);
        assert!(text.contains(to) && text.contains("01 O PIC 9."), "{to}");
        let (source, program) = (work.join(format!("s{n}.cbl")), work.join(format!("s{n}")));
        fs::write(&source, text).unwrap();
        let compiled = cobaltite().arg("compile").args(options).args(["--dialect", "MF"]).arg(&source).arg("-o").arg(&program).output().unwrap();
        let ran = cobaltite().arg("run").args(["--dialect", "MF"]).arg(&source).output().unwrap();
        for o in [&compiled, &ran] {
            assert!(!o.status.success() && o.stdout.is_empty(), "{to}: {}", shown(o));
            assert!(String::from_utf8_lossy(&o.stderr).contains(expected), "{to}: {}", shown(o));
        }
        assert!(!program.exists(), "{to}");
    }
    fs::remove_dir_all(&work).unwrap();
}

/// Pro*COBOL: a block which gives a host variable a longer text, which is cut (Programmer's Guide 26, 6.1.3.2). Whether SQLWARN and
/// SQLSTATE tell it is not known: `run` and a compiled program end where the program looks at them, by any name of their storage or in a copy
/// of the SQLCA, or where WHENEVER SQLWARNING would. One which gives the flag a value, does not come to the look, or only moves or passes
/// the SQLCA as a whole goes on: compile warns of that.
#[test]
fn a_text_cut_by_a_block_stops_a_compiled_program_which_looks_at_sqlwarn_6_1_3_2() {
    let options = match native::options() {
        Ok(o) => o,
        Err(why) => return eprintln!("Skipped: {why}."),
    };
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("cut-by-block-{}", std::process::id()));
    fs::create_dir_all(&work).unwrap();
    let input = work.join("input.toml");
    fs::write(&input, "format = 1\n[[sql]]\nstatement = \"EXECUTE BEGIN :T:I := F; END;\"\nsqlcode = 0\nsets = { T = \"abcdef\" }\n").unwrap();
    for (name, data, reading, used) in [
        ("goes-on", "01 S PIC X.", "    CONTINUE.", None),
        ("warnings", "01 S PIC X.", "    DISPLAY SQLWARN0.", Some("SQLWARN0")),
        ("state", "01 SQLSTATE PIC X(5).", "    DISPLAY SQLSTATE.", Some("SQLSTATE")),
        ("state-condition", "01 SQLSTATE PIC X(5). 88 S-OK VALUE \"00000\".", "    IF S-OK DISPLAY \"OK\".", Some("S-OK")),
        ("state-item", "01 SQLSTATE. 05 S-CLASS PIC XX. 05 S-REST PIC XXX.", "    DISPLAY S-CLASS.", Some("S-CLASS")),
        ("state-view", "01 SQLSTATE PIC X(5). 01 S-V REDEFINES SQLSTATE PIC XX.", "    DISPLAY S-V.", Some("S-V")),
        ("given", "01 S PIC X.", "    MOVE \"W\" TO SQLWARN0. IF SQLWARN0 = SPACE DISPLAY \"NO\".", None),
        ("moved", "01 S PIC X(200).", "    MOVE SQLCA TO S.", None),
        ("moved-looks", "01 S PIC X(200).", "    MOVE SQLCA TO S. DISPLAY S(121:1).", Some("S")),
        ("passed", "01 S PIC X.", "    CALL \"SHOW\" USING SQLCA.", None),
        ("never", "01 S PIC X VALUE \"A\".", "    IF S = HIGH-VALUE AND S = SPACE DISPLAY SQLWARN0.", None),
        ("other-condition", "01 S PIC X VALUE \"B\". 88 S-OK VALUE \"A\".", "    IF S-OK DISPLAY \"OK\".", None),
        ("whenever", "01 S PIC X.", "    CONTINUE.", None),
    ] {
        let lines = ["IDENTIFICATION DIVISION.", "PROGRAM-ID. T.", "DATA DIVISION.", "WORKING-STORAGE SECTION.", "    EXEC SQL INCLUDE SQLCA END-EXEC.",
            "    EXEC SQL BEGIN DECLARE SECTION END-EXEC.", data, "01 T PIC X(5).", "01 I PIC S9(4) COMP VALUE 0.", "    EXEC SQL END DECLARE SECTION END-EXEC.",
            "01 L PIC 9(4).", "PROCEDURE DIVISION.", "    DISPLAY \"STARTED\".",
            if name == "whenever" { "    EXEC SQL WHENEVER SQLWARNING STOP END-EXEC." } else { "    CONTINUE." },
            "    EXEC SQL EXECUTE BEGIN :T:I := F; END; END-EXEC.", "    MOVE I TO L.", "    DISPLAY T L.", reading, "    STOP RUN."];
        let called: &[&str] = match name {
            "passed" => &["IDENTIFICATION DIVISION.", "PROGRAM-ID. SHOW.", "DATA DIVISION.", "LINKAGE SECTION.", "01 A PIC X(8).", "PROCEDURE DIVISION USING A.",
                "    EXIT PROGRAM.", "END PROGRAM SHOW.", "END PROGRAM T."],
            _ => &[],
        };
        let source = work.join(format!("{name}.cbl"));
        fs::write(&source, lines.iter().chain(called).map(|l| format!("       {l}\n")).collect::<String>()).unwrap();
        let program = work.join(name);
        // MODE=ANSI fills a SQLSTATE of the program itself (10.2, 8-3).
        let mode: &[&str] = if name.starts_with("state") { &["--precompiler-option", "MODE=ANSI"] } else { &[] };
        let made = cobaltite().arg("compile").args(options).args(["--dialect", "ibm", "--sql", "oracle", "--preprocess"]).args(mode).arg(&source).arg("-o").arg(&program).output().unwrap();
        assert!(made.status.success(), "{name}: {}", shown(&made));
        assert_eq!(String::from_utf8_lossy(&made.stderr).contains(SQLCA_COPIED), matches!(name, "moved" | "moved-looks" | "passed"), "{name}: {}", shown(&made));
        let executed = Command::new(&program).env("COBALTITE_INPUT", &input).current_dir(&work).stdin(Stdio::null()).output().unwrap();
        let ran = cobaltite().arg("run").arg("--input").arg(&input).args(["--dialect", "ibm", "--sql", "oracle", "--preprocess"]).args(mode).arg(&source).current_dir(&work).stdin(Stdio::null()).output().unwrap();
        for (way, o) in [("run", ran), ("compiled", executed)] {
            let (out, errors) = (String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr));
            let cut = "a block or CALL which gave :T a longer text than it holds";
            let (code, shows) = match (name, used) {
                ("whenever", _) => {
                    assert!(errors.contains("WHENEVER looks at how the last SQL statement ended, which is not known, as it is ") && errors.contains(cut) && !errors.contains("internal error"), "{name} {way}: {errors}");
                    (3, "STARTED\n")
                }
                (_, Some(used)) => {
                    assert!(errors.contains(&format!("{used} is used, but what is in it is not known, as it comes from ")) && errors.contains(cut), "{name} {way}: {errors}");
                    (3, "STARTED\nabcde0006\n")
                }
                _ => (0, "STARTED\nabcde0006\n"),
            };
            assert_eq!((o.status.code(), out.as_ref()), (Some(code), shows), "{name} {way}: {}", shown(&o));
        }
    }
    fs::remove_dir_all(&work).unwrap();
}

/// A parameter which only EXEC SQL sets is the argument (HRLHLHPDF804; Enterprise COBOL 6.4 Language Reference, CALL): SELECT INTO, FETCH and a block of
/// PL/SQL in a compiled program, as with `run`. calls-437.
#[test]
fn parameters_set_by_sql_come_back_in_compiled_programs_hrlhlhpdf804() {
    let options = match native::options() {
        Ok(o) => o,
        Err(why) => return eprintln!("Skipped: {why}."),
    };
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("set-by-sql-{}", std::process::id()));
    fs::create_dir_all(&work).unwrap();
    let input = work.join("input.toml");
    let rows = ["one", "two"].map(|r| format!("[[sql]]\nstatement = \"SELECT {} ...\"\nrows = [[\"{r}\"]]\n", r.to_uppercase())).concat();
    fs::write(&input, format!("format = 1\n{rows}[[sql]]\nstatement = \"EXECUTE BEGIN :A := 'three'; END;\"\nsqlcode = 0\nsets = {{ A = \"three\" }}\n")).unwrap();
    let lines = ["IDENTIFICATION DIVISION.", "PROGRAM-ID. T.", "DATA DIVISION.", "WORKING-STORAGE SECTION.", "01 X PIC X(5) VALUE \"old\".", "01 HOW PIC 9 VALUE 0.",
        "PROCEDURE DIVISION.", "    PERFORM 3 TIMES", "        ADD 1 TO HOW", "        CALL \"GETS\" USING X HOW", "        DISPLAY X", "    END-PERFORM.", "    STOP RUN.", "END PROGRAM T.",
        "IDENTIFICATION DIVISION.", "PROGRAM-ID. GETS.", "DATA DIVISION.", "WORKING-STORAGE SECTION.", "    EXEC SQL INCLUDE SQLCA END-EXEC.", "LINKAGE SECTION.",
        "    EXEC SQL BEGIN DECLARE SECTION END-EXEC.", "01 A PIC X(5).", "    EXEC SQL END DECLARE SECTION END-EXEC.", "01 HOW PIC 9.", "PROCEDURE DIVISION USING A HOW.",
        "    EXEC SQL DECLARE C1 CURSOR FOR SELECT TWO FROM T END-EXEC.",
        "    IF HOW = 1", "        EXEC SQL SELECT ONE INTO :A FROM T END-EXEC", "    END-IF.",
        "    IF HOW = 2", "        EXEC SQL OPEN C1 END-EXEC", "        EXEC SQL FETCH C1 INTO :A END-EXEC", "    END-IF.",
        "    IF HOW = 3", "        EXEC SQL EXECUTE BEGIN :A := 'three'; END; END-EXEC", "    END-IF.", "    GOBACK.", "END PROGRAM GETS."];
    let (source, program) = (work.join("t.cbl"), work.join("t"));
    fs::write(&source, lines.iter().map(|l| format!("       {l}\n")).collect::<String>()).unwrap();
    let language = ["--dialect", "ibm", "--sql", "oracle", "--preprocess"];
    let made = cobaltite().arg("compile").args(options).args(language).arg(&source).arg("-o").arg(&program).output().unwrap();
    assert!(made.status.success(), "{}", shown(&made));
    let run = cobaltite().arg("run").args(language).arg("--input").arg(&input).arg(&source).current_dir(&work).stdin(Stdio::null()).output().unwrap();
    let compiled = Command::new(&program).env("COBALTITE_INPUT", &input).current_dir(&work).stdin(Stdio::null()).output().unwrap();
    for executed in [run, compiled] {
        assert_eq!((executed.status.code(), String::from_utf8_lossy(&executed.stdout).as_ref()), (Some(0), "one  \ntwo  \nthree\n"), "{}", shown(&executed));
    }
    fs::remove_dir_all(&work).unwrap();
}

include!("../../../crates/cobaltite-interp/tests/sql/ref_data.rs");

/// REF of SET DESCRIPTOR keeps the address which the host variable has at the SET (Pro*COBOL Programmer's Guide 10.2, 10-6; Developer's
/// Guide 26, 10.4.1) in a compiled program as with `run`, and storage which is gone is refused with the same message.
#[test]
fn ref_of_a_descriptor_keeps_an_address_in_compiled_programs_10_6() {
    let options = match native::options() {
        Ok(o) => o,
        Err(why) => return eprintln!("Skipped: {why}."),
    };
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("ref-data-{}", std::process::id()));
    fs::create_dir_all(&work).unwrap();
    let language = ["--dialect", "ibm", "--sql", "oracle", "--precompiler-option", "DYNAMIC=ANSI"];
    for (row, text, toml, expected, why) in ref_data_programs() {
        let name = row.replace(' ', "-");
        let (source, input, program) = (work.join(format!("{name}.cbl")), work.join(format!("{name}.toml")), work.join(&name));
        fs::write(&source, text).unwrap();
        fs::write(&input, format!("format = 1\n{toml}")).unwrap();
        let made = cobaltite().arg("compile").args(options).args(language).arg(&source).arg("-o").arg(&program).output().unwrap();
        assert!(made.status.success(), "{row}: {}", shown(&made));
        let run = cobaltite().arg("run").args(language).arg("--input").arg(&input).arg(&source).current_dir(&work).stdin(Stdio::null()).output().unwrap();
        let compiled = Command::new(&program).env("COBALTITE_INPUT", &input).current_dir(&work).stdin(Stdio::null()).output().unwrap();
        for executed in [run, compiled] {
            let errors = String::from_utf8_lossy(&executed.stderr);
            assert_eq!(String::from_utf8_lossy(&executed.stdout), expected, "{row}: {}", shown(&executed));
            assert_eq!(executed.status.success(), why.is_none(), "{row}: {}", shown(&executed));
            assert!(why.is_none_or(|w| errors.contains(w)), "{row}: {}", shown(&executed));
        }
    }
    fs::remove_dir_all(&work).unwrap();
}

/// A compiled program which only moves the SQLCA as a whole or passes it goes on after a statement after which a field of it is not known: ORA-01405, after
/// which SQLERRD(3) is not (Pro*COBOL Programmer's Guide 10.2, 8-9), and an error of OpenESQL itself, -19701, which has no SQLSTATE (hqm1742952528237 of
/// Visual COBOL 12.0). One which looks at the field ends there, also in the copy or in the program which got it, as `run` does.
#[test]
fn the_sqlca_as_a_whole_goes_on_in_a_compiled_program_8_9_hqm1742952528237() {
    let options = match native::options() {
        Ok(o) => o,
        Err(why) => return eprintln!("Skipped: {why}."),
    };
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("sqlca-whole-{}", std::process::id()));
    fs::create_dir_all(&work).unwrap();
    let null = "format = 1\n[[sql]]\nstatement = \"SELECT A ...\"\nrows = [[{ null = true }]]\n";
    let odbc = "format = 1\n[database]\nkind = \"postgresql\"\n";
    let oracle: &[&str] = &["--dialect", "ibm", "--sql", "oracle"];
    let open: &[&str] = &["--dialect", "MF", "--sql", "openesql"];
    let (select, delete) = ("SELECT A INTO :A FROM T", "DELETE FROM T");
    let (rows, state) = ("    DISPLAY SQLERRD(3).", "    DISPLAY SQLSTATE.");
    for (name, language, input, statement, field, part, code) in [("null", oracle, null, select, rows, "(85:4)", "1405"), ("own-error", open, odbc, delete, state, "(101:5)", "19701")] {
        let toml = work.join(format!("{name}.toml"));
        fs::write(&toml, input).unwrap();
        // The field of the copy and of the parameter: SQLERRD(3) and SQLSTATE by their bytes.
        let (copy, look) = (format!("    MOVE SQLCA TO SAVED. DISPLAY \"HERE\".\n           DISPLAY SAVED{part}."), format!("    DISPLAY \"HERE\". DISPLAY L{part}."));
        let guarded = format!("    IF SQLCODE = 0 {}", field.trim());
        for (which, reading) in [("guarded", guarded.as_str()), ("moved", "    MOVE SQLCA TO SAVED."), ("passed", "    CALL \"SHOW\" USING SQLCA."), ("looks", field), ("copy", copy.as_str()), ("callee", "    CALL \"LOOK\" USING SQLCA.")] {
            let executes = format!("    EXEC SQL {statement} END-EXEC.");
            let lines = ["IDENTIFICATION DIVISION.", "PROGRAM-ID. T.", "DATA DIVISION.", "WORKING-STORAGE SECTION.", "01 SQLCA.", "   05 SQLCODE PIC S9(9) COMP-5.",
                "   05 SQLERRM.", "      49 SQLERRML PIC S9(4) COMP-5.", "      49 SQLERRMC PIC X(70).", "   05 SQLERRD OCCURS 6 TIMES PIC S9(9) COMP-5.", "   05 SQLSTATE PIC X(5).",
                "01 SAVED PIC X(105).", "01 A PIC X(5).", "01 N PIC 9(5).", "PROCEDURE DIVISION.", "    DISPLAY \"STARTED\".", executes.as_str(), reading,
                "    COMPUTE N = 0 - SQLCODE.", "    DISPLAY N.", "    STOP RUN.",
                "IDENTIFICATION DIVISION.", "PROGRAM-ID. SHOW.", "DATA DIVISION.", "LINKAGE SECTION.", "01 L PIC X(105).", "PROCEDURE DIVISION USING L.", "    EXIT PROGRAM.",
                "END PROGRAM SHOW.",
                "IDENTIFICATION DIVISION.", "PROGRAM-ID. LOOK.", "DATA DIVISION.", "LINKAGE SECTION.", "01 L PIC X(105).", "PROCEDURE DIVISION USING L.", look.as_str(), "    EXIT PROGRAM.",
                "END PROGRAM LOOK.", "END PROGRAM T."];
            let source = work.join(format!("{name}-{which}.cbl"));
            fs::write(&source, lines.iter().map(|l| format!("       {l}\n")).collect::<String>()).unwrap();
            let program = work.join(format!("{name}-{which}"));
            let made = cobaltite().arg("compile").args(options).args(language).arg(&source).arg("-o").arg(&program).output().unwrap();
            assert!(made.status.success(), "{name} {which}: {}", shown(&made));
            assert_eq!(String::from_utf8_lossy(&made.stderr).contains(SQLCA_COPIED), !matches!(which, "looks" | "guarded"), "{name} {which}: {}", shown(&made));
            let executed = Command::new(&program).env("COBALTITE_INPUT", &toml).current_dir(&work).stdin(Stdio::null()).output().unwrap();
            let ran = cobaltite().arg("run").arg("--input").arg(&toml).args(language).arg(&source).current_dir(&work).stdin(Stdio::null()).output().unwrap();
            let why = if name == "own-error" { "SQLSTATE after DELETE FROM T, which ended with SQLCODE -19701, for which the pages of OpenESQL give no SQLSTATE" } else { "not supported: a NULL for a host variable without an indicator ends with ORA-01405" };
            for (way, o) in [("run", ran), ("compiled", executed)] {
                let (out, errors) = (String::from_utf8_lossy(&o.stdout).into_owned(), String::from_utf8_lossy(&o.stderr));
                let used = match which {
                    "looks" => field.trim().trim_start_matches("DISPLAY ").split(['(', '.']).next().unwrap(),
                    "copy" => "SAVED",
                    "callee" => "L",
                    _ => {
                        assert_eq!((o.status.code(), out), (Some(0), format!("STARTED\n{code:0>5}\n")), "{name} {which} {way}: {}", shown(&o));
                        continue;
                    }
                };
                assert_eq!((o.status.code(), out.as_str()), (Some(3), if which == "looks" { "STARTED\n" } else { "STARTED\nHERE\n" }), "{name} {which} {way}: {}", shown(&o));
                assert!(errors.contains(&format!("{used} is used, but what is in it is not known, as it comes from {why}")), "{name} {which} {way}: {errors}");
            }
        }
    }
    fs::remove_dir_all(&work).unwrap();
}

/// OpenESQL as its examples write it, run and compiled: `include sqlca` in lower case with no platform given (GUID-0BEAA445 of Visual COBOL
/// 9.0), `03 mf-col-date sql type date` and the record of dbdtyp.htm of Server Express 5.1 (rkz1742952528124 of 12.0: 678000000 is
/// .678), and `declare c1 scroll cursor for dsql2 for read only` of dbdyna.htm.
#[test]
fn examples_of_openesql_run_and_compiled_guid_0beaa445_dbdtyp_dbdyna_rkz1742952528124() {
    let options = match native::options() {
        Ok(o) => o,
        Err(why) => return eprintln!("Skipped: {why}."),
    };
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("openesql-examples-{}", std::process::id()));
    fs::create_dir_all(&work).unwrap();
    let toml = work.join("input.toml");
    fs::write(&toml, "format = 1\nother-sql = { sqlcode = 0 }\n[[sql]]\nstatement = \"insert into mf_datetime values (:mf-col-date, :mf-col-tsrec)\"\nwith = { mf-col-date = { date = \"2005-03-31\" }, mf-col-tsrec = { timestamp = \"2005-04-16 16:55:58.678\" } }\nsqlcode = 0\n[[sql]]\nstatement = \"select d from t\"\nrows = [[{ date = \"2005-03-31\" }], [{ date = \"2024-02-29\" }]]\n").unwrap();
    let lines = ["identification division.", "program-id. t.", "data division.", "working-storage section.", "    exec sql include sqlca end-exec.", "01 mf.", "   03 mf-col-date sql type date.",
        "   03 mf-col-tsrec sql type timestamp-record.", "01 rec sql type date-record.", "procedure division.",
        "    move \"2005-03-31\" to mf-col-date", "    move 2005 to mf-col-tsrec-year", "    move 04 to mf-col-tsrec-month", "    move 16 to mf-col-tsrec-day",
        "    move 16 to mf-col-tsrec-hour", "    move 55 to mf-col-tsrec-min", "    move 58 to mf-col-tsrec-sec", "    move 678000000 to mf-col-tsrec-frac",
        "    exec sql insert into mf_datetime", "        values (:mf-col-date, :mf-col-tsrec) end-exec", "    if sqlcode = 0 display \"sent\" end-if",
        "    exec sql declare c1 scroll cursor for dsql2", "        for read only end-exec", "    exec sql prepare dsql2 from 'select d from t' end-exec",
        "    exec sql open c1 end-exec", "    exec sql fetch last c1 into :rec end-exec",
        "    if rec-year = 2024 and rec-month = 2 and rec-day = 29", "        display \"back\" end-if", "    stop run."];
    let source = work.join("t.cbl");
    fs::write(&source, lines.iter().map(|l| format!("       {l}\n")).collect::<String>()).unwrap();
    let language: &[&str] = &["--preprocess", "--dialect", "MF", "--sql", "openesql"];
    let program = work.join("t");
    let made = cobaltite().arg("compile").args(options).args(language).arg(&source).arg("-o").arg(&program).output().unwrap();
    assert!(made.status.success(), "{}", shown(&made));
    let compiled = Command::new(&program).env("COBALTITE_INPUT", &toml).current_dir(&work).stdin(Stdio::null()).output().unwrap();
    let ran = cobaltite().arg("run").arg("--input").arg(&toml).args(language).arg(&source).current_dir(&work).stdin(Stdio::null()).output().unwrap();
    for (way, o) in [("run", ran), ("compiled", compiled)] {
        assert_eq!((o.status.code(), String::from_utf8_lossy(&o.stdout).as_ref()), (Some(0), "sent\nback\n"), "{way}: {}", shown(&o));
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

/// The number of a table is no group whose length depends on such a table (HRLHLHPDF40F): run, compile and java refuse it with the same
/// words before anything runs.
#[test]
fn circular_tables_are_refused_in_each_way_hrlhlhpdf40f() {
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("circular-{}", std::process::id()));
    fs::create_dir_all(&work).unwrap();
    let source = work.join("circular.cbl");
    let to = work.join("made");
    let program = |section: &str, using: &str, statement: &str| format!("       IDENTIFICATION DIVISION.\n       PROGRAM-ID. CIRCULAR.\n       DATA DIVISION.\n       {section} SECTION.\n       01 A.\n          02 B PIC 9 OCCURS 1 TO 5 DEPENDING ON A.\n       PROCEDURE DIVISION{using}.\n           DISPLAY \"RUNS\".\n{statement}           STOP RUN.\n");
    // In the LINKAGE SECTION, where a statement uses it (TLK-012).
    for (text, at) in [(program("WORKING-STORAGE", "", ""), "6:49"), (program("LINKAGE", " USING A", "           DISPLAY A.\n"), "6:49")] {
        fs::write(&source, text).unwrap();
        for dialect in ["MF", "IBM", "GC"] {
            for (command, more) in [("run", vec![]), ("compile", vec!["-o".into(), to.clone()]), ("java", vec!["-o".into(), to.clone()])] {
                let o = cobaltite().arg(command).args(["--dialect", dialect]).args(&more).arg(&source).output().unwrap();
                assert_eq!(o.status.code(), Some(1), "{command}: {}", shown(&o));
                assert!(o.stdout.is_empty(), "{command}: {}", shown(&o));
                let errors = String::from_utf8_lossy(&o.stderr);
                assert!(errors.contains(&format!("circular.cbl:{at}: A is not an integer")), "{command}: {errors}");
                assert!(!to.exists());
            }
        }
    }
    fs::remove_dir_all(&work).unwrap();
}

/// Pro*COBOL: a block of PL/SQL which gives back NULL for a host variable without an indicator
/// ends with ORA-01405 (G 14-30), and the manual does not tell what its other host variables get
/// then. They are not known: a program goes on after the block, and ends where it uses one of them, compiled as by `run`
/// (docs/using/input/sql.md, "A block of PL/SQL, or CALL, which gives back NULL").
#[test]
fn a_block_which_gives_back_null_without_an_indicator_and_more() {
    let options = match native::options() {
        Ok(o) => o,
        Err(why) => return eprintln!("Skipped: {why}."),
    };
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("null-block-{}", std::process::id()));
    fs::create_dir_all(&work).unwrap();
    let program_text = "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. NULBLK.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n       01 SQLCA.\n          05 SQLCAID PIC X(8).\n          05 SQLCABC PIC S9(9) COMP-5.\n          05 SQLCODE PIC S9(9) COMP-5.\n          05 SQLERRM.\n             49 SQLERRML PIC S9(4) COMP-5.\n             49 SQLERRMC PIC X(70).\n          05 SQLERRP PIC X(8).\n          05 SQLERRD OCCURS 6 TIMES PIC S9(9) COMP-5.\n          05 SQLWARN PIC X(8).\n          05 SQLEXT PIC X(8).\n       01 C PIC S9(5)V99.\n       01 N PIC S9(4).\n       PROCEDURE DIVISION.\n           MOVE 0 TO C N.\n           EXEC SQL EXECUTE BEGIN :C := NULL; :N := 8; END; END-EXEC.\n           DISPLAY SQLCODE.\n           STOP RUN.\n";
    let input = work.join("nulls.toml");
    fs::write(&input, "format = 1\n[[sql]]\nstatement = \"EXECUTE BEGIN :C := NULL; ...\"\nsqlcode = 0\nsets = { C = { null = true }, N = 8 }\n").unwrap();
    // The code of the point no manual settles (USQ034, docs/unspecified-behaviour.md).
    let usq034 = match cobaltite_rules::unspecified::registry().decide("USQ034", &Default::default()) {
        cobaltite_rules::unspecified::Decision::Refuse(r) => format!(" ({})", r.text),
        d => panic!("USQ034 is accepted: {d:?}"),
    };
    let place = format!("N is used, but what is in it is not known, as it comes from what the other host variables of a block get when a NULL for one without an indicator ends it with ORA-01405, which the manual does not tell (Pro*COBOL Programmer's Guide 10.2, 14-30){usq034}");
    for (name, uses) in [("nulls", false), ("uses", true)] {
        let source = work.join(format!("{name}.cbl"));
        fs::write(&source, program_text.replace("DISPLAY SQLCODE.\n", if uses { "DISPLAY SQLCODE.\n           DISPLAY N.\n" } else { "DISPLAY SQLCODE.\n" })).unwrap();
        let program = work.join(name);
        let language = ["--dialect", "ibm", "--sql", "oracle"];
        let o = cobaltite().arg("compile").args(options).args(language).arg(&source).arg("-o").arg(&program).output().unwrap();
        assert!(o.status.success(), "{}", shown(&o));
        let compiled = Command::new(&program).env("COBALTITE_INPUT", &input).current_dir(&work).output().unwrap();
        let ran = cobaltite().arg("run").args(language).arg("--input").arg(&input).arg(&source).current_dir(&work).output().unwrap();
        for (way, o) in [("run", ran), ("compiled", compiled)] {
            assert_eq!((o.status.code(), String::from_utf8_lossy(&o.stdout).as_ref()), (Some(if uses { 3 } else { 0 }), "000000140N\n"), "{name} {way}: {}", shown(&o));
            assert_eq!(String::from_utf8_lossy(&o.stderr).contains(&place), uses, "{name} {way}: {}", shown(&o));
        }
    }
    fs::remove_dir_all(&work).unwrap();
}

/// FETCH of OpenESQL which gets a NULL for a host variable without an indicator gives SQLCODE 0, 22002 and SQLWARN2, and no page tells what the
/// host variable has then (wyi1742952484157 of Visual COBOL 12.0). A compiled program goes on as `run` does, and ends where it uses the host
/// variable; also one which looks at SQLCODE only, or not at SQLWARN2 (docs/using/input/openesql.md, "Errors of cursors, NULL and EXECUTE
/// IMMEDIATE"). The other uses: openesql_null.rs.
#[test]
fn a_fetch_of_open_esql_which_gets_null_without_an_indicator_wyi1742952484157() {
    let options = match native::options() {
        Ok(o) => o,
        Err(why) => return eprintln!("Skipped: {why}."),
    };
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("null-fetch-{}", std::process::id()));
    fs::create_dir_all(&work).unwrap();
    let input = work.join("nullf.toml");
    fs::write(&input, "format = 1\n[[sql]]\nstatement = \"SELECT A FROM T\"\nrows = [[{ null = true }]]\n").unwrap();
    let all = "SQLCODE = 0 AND SQLSTATE = '22002' AND SQLWARN2 = 'W'";
    let why = "D is used, but what is in it is not known, as it comes from a NULL without an indicator, after which the page of FETCH of OpenESQL does not tell what the host variable has (wyi1742952484157)";
    for (name, look, then, status) in [("unused", all, "CONTINUE", 0), ("code", "SQLCODE = 0", "CONTINUE", 0), ("used", all, "DISPLAY D", 3), ("coded", "SQLCODE = 0", "DISPLAY D", 3)] {
        let source = work.join(format!("{name}.cbl"));
        let program_text = format!(
            "      $SET SQL(GEN-SQLCA)\n       IDENTIFICATION DIVISION.\n       PROGRAM-ID. NULLF.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n       01 D PIC X(5) VALUE 'old'.\n       PROCEDURE DIVISION.\n           EXEC SQL DECLARE C1 CURSOR FOR SELECT A FROM T END-EXEC\n           EXEC SQL OPEN C1 END-EXEC\n           EXEC SQL FETCH C1 INTO :D END-EXEC\n           IF {look}\n               DISPLAY 'NULL'\n           END-IF\n           {then}\n           STOP RUN.\n"
        );
        fs::write(&source, program_text).unwrap();
        let ran = cobaltite().args(["run", "--dialect", "MF", "--input"]).arg(&input).arg(&source).output().unwrap();
        let program = work.join(name);
        let made = cobaltite().arg("compile").args(options).args(["--dialect", "MF"]).arg(&source).arg("-o").arg(&program).output().unwrap();
        assert!(made.status.success(), "{}", shown(&made));
        let executed = Command::new(&program).env("COBALTITE_INPUT", &input).current_dir(&work).output().unwrap();
        for (way, o) in [("run", ran), ("compiled", executed)] {
            assert_eq!((o.status.code(), String::from_utf8_lossy(&o.stdout).replace("\r\n", "\n")), (Some(status), "NULL\n".into()), "{name} {way}: {}", shown(&o));
            assert_eq!(String::from_utf8_lossy(&o.stderr).contains(why), status == 3, "{name} {way}: {}", shown(&o));
        }
    }
    fs::remove_dir_all(&work).unwrap();
}

/// What no page of OpenESQL tells of a connection which ended stops a compiled program where `run` stops, with the same message: a statement
/// without AT after the current one ended (USQ130), one AT its name (USQ072), CLOSE of its cursor and EXECUTE of what was prepared at it
/// (USQ131) (iij1742952484981, yfj1742952516683, upl1742952514415, jmt1742952515913 of Visual COBOL 12.0).
#[test]
fn connections_of_open_esql_which_ended_stop_a_compiled_program_iij1742952484981() {
    let options = match native::options() {
        Ok(o) => o,
        Err(why) => return eprintln!("Skipped: {why}."),
    };
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("connections-{}", std::process::id()));
    fs::create_dir_all(&work).unwrap();
    let input = work.join("input.toml");
    fs::write(&input, "format = 1\nother-sql = { sqlcode = 0 }\n[[sql]]\nstatement = \"SELECT A FROM T\"\nrows = [[\"A1\"]]\n").unwrap();
    for (n, (statement, why)) in [
        ("DELETE FROM U", "(USQ130 "),
        ("SET CONNECTION B", "SET CONNECTION to B, which is no connection"),
        ("AT B DELETE FROM U", "a statement AT B, which is no connection"),
        ("CLOSE C1", "DISCONNECT closed the cursor C1, or may have"),
        ("AT A EXECUTE S1", "DISCONNECT ended the connection of the statement S1 after its PREPARE"),
    ]
    .into_iter()
    .enumerate()
    {
        let source = work.join(format!("conn{n}.cbl"));
        let text = format!(
            "      $SET SQL\n       IDENTIFICATION DIVISION.\n       PROGRAM-ID. CONN{n}.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n       01 SQLCODE PIC S9(9) COMP-5.\n\
             \x20      01 Q PIC X(40) VALUE 'DELETE FROM U'.\n       PROCEDURE DIVISION.\n           EXEC SQL DECLARE C1 CURSOR FOR SELECT A FROM T END-EXEC\n\
             \x20          EXEC SQL CONNECT TO 'D' AS A END-EXEC\n           EXEC SQL CONNECT TO 'D' AS B END-EXEC\n           EXEC SQL PREPARE S1 FROM :Q END-EXEC\n\
             \x20          EXEC SQL OPEN C1 END-EXEC\n           EXEC SQL DISCONNECT B END-EXEC\n           DISPLAY 'BEFORE'\n           EXEC SQL {statement} END-EXEC\n\
             \x20          DISPLAY 'AFTER'\n           STOP RUN.\n"
        );
        fs::write(&source, text).unwrap();
        let program = work.join(format!("conn{n}"));
        let o = cobaltite().arg("compile").args(options).args(["--dialect", "MF"]).arg(&source).arg("-o").arg(&program).output().unwrap();
        assert!(o.status.success(), "{statement}: {}", shown(&o));
        let ran = cobaltite().args(["run", "--dialect", "MF", "--input"]).arg(&input).arg(&source).output().unwrap();
        let compiled = Command::new(&program).env("COBALTITE_INPUT", &input).current_dir(&work).output().unwrap();
        for o in [&ran, &compiled] {
            assert!(!o.status.success() && String::from_utf8_lossy(&o.stdout) == "BEFORE\n" && String::from_utf8_lossy(&o.stderr).contains(why), "{statement}: {}", shown(o));
        }
    }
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

/// SWITCH-TYPE"1" of Micro Focus (HRCDRHCDIR6V): each program has its own switches, which the switches of the run
/// are not, so SET of a switch is refused where there is more than one program.
#[test]
fn switches_of_each_program_are_not_supported() {
    let options = match native::options() {
        Ok(o) => o,
        Err(why) => return eprintln!("Skipped: {why}."),
    };
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("switches-{}", std::process::id()));
    fs::create_dir_all(&work).unwrap();
    let source = work.join("switches.cbl");
    let lines = ["IDENTIFICATION DIVISION.", "PROGRAM-ID. SW1.", "ENVIRONMENT DIVISION.", "CONFIGURATION SECTION.",
        "SPECIAL-NAMES. SWITCH-1 IS S1 ON IS S1-ON.", "PROCEDURE DIVISION.", "    SET S1 TO ON", "    CALL \"SW2\"",
        "    STOP RUN.", "END PROGRAM SW1.", "IDENTIFICATION DIVISION.", "PROGRAM-ID. SW2.", "PROCEDURE DIVISION.",
        "    EXIT PROGRAM.", "END PROGRAM SW2."];
    fs::write(&source, lines.iter().map(|l| format!("       {l}\n")).collect::<String>()).unwrap();
    let program = work.join("switches");
    let o = cobaltite().arg("compile").args(options).args(["--dialect", "MF"]).arg(&source).arg("-o").arg(&program).output().unwrap();
    assert_eq!(o.status.code(), Some(1), "{}", shown(&o));
    let errors = String::from_utf8_lossy(&o.stderr);
    let expected = "not supported when compiling: SET of a switch where each program has switches of its own (SWITCH-TYPE\"1\" of Micro Focus) and the run has more than one program";
    assert!(errors.contains(expected), "{errors}");
    assert!(!program.exists());
    fs::remove_dir_all(&work).unwrap();
}

/// The dialects of the mainframe of Micro Focus: a statement which uses the file of `OUTDD` (HRCDRHCDIR4Z), in code
/// which is not reached, and what `STICKY-LINKAGE` without a value keeps (HRCDRHCDIR6S) are refused before anything runs, and not compiled,
/// with the same message. What runs is compiled in `entcobol-mf.cbl` and `entcobol-sep-mf.cbl`.
#[test]
fn mainframe_dialects_refused_when_compiling_as_run_does_hrcdrhcdir4z_hrcdrhcdir6s() {
    let options = match native::options() {
        Ok(o) => o,
        Err(why) => return eprintln!("Skipped: {why}."),
    };
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("mainframe-{}", std::process::id()));
    fs::create_dir_all(&work).unwrap();
    let source = |section: &str, using: &str, last: &str| {
        let lines = ["IDENTIFICATION DIVISION.", "PROGRAM-ID. T.", "DATA DIVISION.", section, "01 N PIC 9.", using,
            "    DISPLAY \"BEFORE\" UPON CONSOLE", "    STOP RUN.", "NEVER.", last];
        "      $SET DIALECT\"ENTCOBOL\"\n".to_string() + &lines.iter().map(|l| format!("       {l}\n")).collect::<String>()
    };
    let (own, plain) = ("WORKING-STORAGE SECTION.", "PROCEDURE DIVISION.");
    let cases = [
        ("MF", source(own, plain, "    DISPLAY N."), "not supported: DISPLAY without UPON with OUTDD\"SYSOUT 121 R\""),
        ("MF:VC-2.2", source("LINKAGE SECTION.", "PROCEDURE DIVISION USING N.", "    CONTINUE.").replace("ENTCOBOL", "COBOL370"), "UDI075"),
        // The signs which DISPSIGN does not settle (GUID-D16C5A95).
        ("MF", source(own, plain, "    DISPLAY N.").replace("ENTCOBOL\"", "ENTCOBOL\" NOOUTDD CHARSET\"ASCII\"").replace("PIC 9.", "PIC S9 COMP."), "UDI076"),
        ("MF", source(own, plain, "    DISPLAY N.").replace("ENTCOBOL\"", "ENTCOBOL\" NOOUTDD DISPSIGN\"SEP\"").replace("PIC 9.", "PIC S9 SIGN TRAILING SEPARATE."), "UDI077"),
        ("MF", source(own, plain, "    EXHIBIT NAMED N."), "not supported: EXHIBIT with OUTDD\"SYSOUT 121 R\""),
        ("MF", source(own, plain, "    READY TRACE\n           DISPLAY N UPON CONSOLE.").replace("ENTCOBOL\"", "ENTCOBOL\" TRACE"), "not supported"),
    ];
    for (i, (dialect, text, expected)) in cases.iter().enumerate() {
        let (file, program) = (work.join(format!("m{i}.cbl")), work.join(format!("m{i}")));
        fs::write(&file, text).unwrap();
        let ran = cobaltite().args(["run", "--dialect", dialect]).arg(&file).current_dir(&work).stdin(Stdio::null()).output().unwrap();
        let compiled = cobaltite().arg("compile").args(options).args(["--dialect", dialect]).arg(&file).arg("-o").arg(&program).output().unwrap();
        for o in [&ran, &compiled] {
            assert_eq!(o.status.code(), Some(1), "{i}: {}", shown(o));
            assert!(String::from_utf8_lossy(&o.stderr).contains(expected) && o.stdout.is_empty(), "{i}: {}", shown(o));
        }
        assert!(!program.exists(), "{i}");
    }
    let _ = fs::remove_dir_all(&work);
}

/// READY TRACE and RESET TRACE with OUTDD and NOTRACE do nothing (HRCDRHCDIR4Z, HRCDRHCDIR71), and `run.display-numbers` of a rule file holds after
/// other directives, but not while a dialect of the mainframe is set (GUID-D16C5A95): compiled as run.
#[test]
fn traces_and_signs_of_a_rule_file_compiled_as_run_hrcdrhcdir4z_hrcdrhcdir71_guid_d16c5a95() {
    let options = match native::options() {
        Ok(o) => o,
        Err(why) => return eprintln!("Skipped: {why}."),
    };
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("signs-{}", std::process::id()));
    fs::create_dir_all(&work).unwrap();
    let rules = work.join("signs.toml");
    fs::write(&rules, "format = 1\nname = \"signs\"\nextends = [\"MF\"]\n\n[run]\ndisplay-numbers = \"micro-focus-sep\"\n").unwrap();
    let source = |set: &str, statements: &str| {
        let lines = ["IDENTIFICATION DIVISION.", "PROGRAM-ID. T.", "DATA DIVISION.", "WORKING-STORAGE SECTION.", "01 N PIC S9(3) VALUE -12.", "PROCEDURE DIVISION.", statements, "    DISPLAY N UPON CONSOLE", "    STOP RUN."];
        format!("      $SET {set}\n") + &lines.iter().map(|l| format!("       {l}\n")).collect::<String>()
    };
    let cases = [
        (source("OUTDD", "    READY TRACE"), false, "012-\n"),
        (source("OUTDD", "    RESET TRACE"), false, "012-\n"),
        (source("DIALECT\"ENTCOBOL\"", "    READY TRACE"), false, "01K\n"),
        (source("TRUNC", "    CONTINUE"), true, "-012\n"),
        (source("DIALECT\"ENTCOBOL\"", "    CONTINUE"), true, "01K\n"),
        (source("DIALECT\"ENTCOBOL\" DIALECT\"MF\"", "    CONTINUE"), true, "-012\n"),
    ];
    for (i, (text, has_rules, expected)) in cases.iter().enumerate() {
        let (file, program) = (work.join(format!("t{i}.cbl")), work.join(format!("t{i}")));
        fs::write(&file, text).unwrap();
        let given: Vec<&std::ffi::OsStr> = if *has_rules { vec!["--rules".as_ref(), rules.as_ref()] } else { Vec::new() };
        let ran = cobaltite().args(["run", "--dialect", "MF"]).args(&given).arg(&file).current_dir(&work).stdin(Stdio::null()).output().unwrap();
        let made = cobaltite().arg("compile").args(options).args(["--dialect", "MF"]).args(&given).arg(&file).arg("-o").arg(&program).output().unwrap();
        assert!(made.status.success(), "{i}: {}", shown(&made));
        let compiled = Command::new(&program).current_dir(&work).stdin(Stdio::null()).output().unwrap();
        for o in [&ran, &compiled] {
            assert_eq!((o.status.code(), String::from_utf8_lossy(&o.stdout).as_ref()), (Some(0), *expected), "{i}: {}", shown(o));
        }
    }
    let _ = fs::remove_dir_all(&work);
}

/// READY TRACE, RESET TRACE and ENTER with their full stop alone on a line are statements: the full stop ends the sentence, so an IF
/// before the line ends there, as it does after them within a line. Micro Focus: HRLHLHDEBU08, HRLHLHDEBU09 and, for ENTER, HRLHLHPDF901,
/// and nothing is done with NOTRACE (HRCDRHCDIR71); with TRACE they are refused. IBM: Enterprise COBOL 6.4 Language Reference, pp. 698 and 699.
/// cobc 3.2 ends the IF too, and refuses ENTER (measured with -std default, mf and ibm).
#[test]
fn trace_and_enter_on_a_line_of_their_own_hrlhlhdebu08_hrlhlhdebu09_hrlhlhpdf901_hrcdrhcdir71() {
    let options = match native::options() {
        Ok(o) => o,
        Err(why) => return eprintln!("Skipped: {why}."),
    };
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("trace-lines-{}", std::process::id()));
    fs::create_dir_all(&work).unwrap();
    let (file, program) = (work.join("t.cbl"), work.join("t"));
    let one = |dialect: &str, free: bool, set: &str, lines: &str, refused: Option<&str>| {
        let text = format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 N PIC 9 VALUE 2.\nPROCEDURE DIVISION.\n    IF N = 1\n    DISPLAY 'IN'\n{lines}\n    DISPLAY 'OUT'.\n    STOP RUN.\n");
        let margin = if free { "" } else { "       " };
        let set = if set.is_empty() { String::new() } else { format!("{}$SET {set}\n", if free { "" } else { "      " }) };
        fs::write(&file, set + &text.lines().map(|l| format!("{margin}{l}\n")).collect::<String>()).unwrap();
        let format = if free { "FREE" } else { "FIXED" };
        let given = ["--dialect", dialect, "--format", format];
        let ran = cobaltite().arg("run").args(given).arg(&file).stdin(Stdio::null()).output().unwrap();
        let what = format!("{dialect} {format} {lines}");
        // Compiled in one format, as the compiler gets the same tree from both.
        if free {
            let out = if refused.is_none() { "OUT\n" } else { "" };
            assert!(String::from_utf8_lossy(&ran.stdout) == out && ran.status.success() == refused.is_none() && refused.is_none_or(|why| String::from_utf8_lossy(&ran.stderr).contains(why)), "{what}: {}", shown(&ran));
            return;
        }
        let made = cobaltite().arg("compile").args(options).args(given).arg(&file).arg("-o").arg(&program).output().unwrap();
        match refused {
            None => {
                assert!(made.status.success(), "{what}: {}", shown(&made));
                let compiled = Command::new(&program).stdin(Stdio::null()).output().unwrap();
                for o in [&ran, &compiled] {
                    assert_eq!((o.status.code(), String::from_utf8_lossy(&o.stdout).as_ref()), (Some(0), "OUT\n"), "{what}: {}", shown(o));
                }
                fs::remove_file(&program).unwrap();
            }
            Some(why) => {
                for o in [&ran, &made] {
                    assert!(o.status.code() == Some(1) && o.stdout.is_empty() && String::from_utf8_lossy(&o.stderr).contains(why), "{what}: {}", shown(o));
                }
                assert!(!program.exists(), "{what}");
            }
        }
    };
    for free in [false, true] {
        for (dialect, statements) in [("MF", &["READY TRACE.", "RESET TRACE.", "ENTER COBOL.", "ENTER ASSEMBLER SUB."][..]), ("IBM", &["READY TRACE.", "RESET TRACE.", "ENTER COBOL."]), ("GC", &["READY TRACE.", "RESET TRACE."])] {
            // Within a line, and alone on one.
            for statement in statements {
                one(dialect, free, "", &format!("    CONTINUE {statement}"), None);
                one(dialect, free, "", &format!("    {statement}"), None);
            }
        }
        for statement in ["READY TRACE", "RESET TRACE"] {
            for lines in [format!("    {statement}."), format!("    {statement}"), format!("    CONTINUE {statement}.")] {
                one("MF", free, "TRACE", &lines, Some(&format!("not supported: {statement}")));
            }
        }
        one("GC", free, "", "    ENTER COBOL.", Some("not supported: ENTER COBOL"));
    }
    // A comment stays one.
    one("MF", false, "TRACE", "    CONTINUE.\n    *> READY TRACE.", None);
    let _ = fs::remove_dir_all(&work);
}

/// A line `READY TRACE.` is a statement in each PROCEDURE DIVISION (HRLHLHDEBU08, HRLHLHDEBU09), also where the header is behind a tab, which IBM
/// and GnuCOBOL keep and Micro Focus pads, where it is over two lines, and where the line is in a copybook; with TRACE it is refused
/// (HRCDRHCDIR71). cobc 3.2 ends the IF in each of them (measured with -std default, mf and ibm).
#[test]
fn trace_behind_other_headers_hrlhlhdebu08_hrlhlhdebu09_hrcdrhcdir71() {
    let options = match native::options() {
        Ok(o) => o,
        Err(why) => return eprintln!("Skipped: {why}."),
    };
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("trace-headers-{}", std::process::id()));
    fs::create_dir_all(&work).unwrap();
    let (file, program) = (work.join("t.cbl"), work.join("t"));
    fs::write(work.join("tr.cpy"), "           READY TRACE.\n").unwrap();
    let spaces = "       ";
    let cases = [
        ("tab", "\t", "PROCEDURE DIVISION.", "    READY TRACE."),
        ("tab before all", "\t", "PROCEDURE DIVISION.", "READY TRACE."),
        ("two lines", spaces, "PROCEDURE\n    DIVISION.", "    READY TRACE."),
        ("two lines and a comment", spaces, "PROCEDURE\n*> DATA DIVISION.\n\n    DIVISION.", "    READY TRACE."),
        ("behind a full stop", spaces, "01 M PIC X. PROCEDURE DIVISION.", "    READY TRACE."),
        ("literal", spaces, "PROCEDURE DIVISION.\n    IF N = 3 DISPLAY 'A. END PROGRAM T.'.", "    READY TRACE."),
        ("copybook", spaces, "PROCEDURE DIVISION.", "    COPY 'tr.cpy'."),
    ];
    for (what, margin, header, line) in cases {
        let text = format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 N PIC 9 VALUE 2.\n{header}\n    IF N = 1\n    DISPLAY 'IN'\n{line}\n    DISPLAY 'OUT'.\n    STOP RUN.\n");
        let text: String = text.lines().map(|l| format!("{margin}{l}\n")).collect();
        for (dialect, traces) in [("MF", false), ("IBM", false), ("GC", false), ("MF", true)] {
            fs::write(&file, if traces { format!("      $SET TRACE\n{text}") } else { text.clone() }).unwrap();
            let given = ["--dialect", dialect, "--format", "FIXED", "--preprocess"];
            let ran = cobaltite().current_dir(&work).arg("run").args(given).arg(&file).stdin(Stdio::null()).output().unwrap();
            let made = cobaltite().current_dir(&work).arg("compile").args(options).args(given).arg(&file).arg("-o").arg(&program).output().unwrap();
            if traces {
                for o in [&ran, &made] {
                    assert!(o.status.code() == Some(1) && o.stdout.is_empty() && String::from_utf8_lossy(&o.stderr).contains("not supported: READY TRACE"), "{what}: {}", shown(o));
                }
                assert!(!program.exists(), "{what}");
                continue;
            }
            assert!(made.status.success(), "{what} {dialect}: {}", shown(&made));
            let compiled = Command::new(&program).stdin(Stdio::null()).output().unwrap();
            for o in [&ran, &compiled] {
                assert_eq!((o.status.code(), String::from_utf8_lossy(&o.stdout).as_ref()), (Some(0), "OUT\n"), "{what} {dialect}: {}", shown(o));
            }
            fs::remove_file(&program).unwrap();
        }
    }
    let _ = fs::remove_dir_all(&work);
}

/// FILETYPE"21" and DIALECT"RM" of Micro Focus: what `run` refuses before anything is executed is not compiled, with the same message:
/// opening an indexed file before 2.2 Update 2, where the value 21 is reserved (HRCDRHCDIR3N, HRCDRHCDIR37, nip1742952235334), FILE STATUS
/// in 2.2 Update 2 (HRLHLHDRMF01U923), and the dialect (sjz1742952238557). What runs is compiled in `filetype-21-mf.cbl`.
#[test]
fn filetype_21_when_compiling_as_run_does_nip1742952235334_bkcgcgrmscs003() {
    let options = match native::options() {
        Ok(o) => o,
        Err(why) => return eprintln!("Skipped: {why}."),
    };
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("filetype-21-{}", std::process::id()));
    fs::create_dir_all(&work).unwrap();
    let source = |set: &str, clauses: &str| {
        let lines = ["IDENTIFICATION DIVISION.", "PROGRAM-ID. FT.", "ENVIRONMENT DIVISION.", "INPUT-OUTPUT SECTION.", "FILE-CONTROL.",
            "    SELECT F ASSIGN TO \"FT.DAT\"", clauses, "DATA DIVISION.", "FILE SECTION.", "FD F.", "01 R.", "   02 K PIC XX.", "   02 X PIC X.",
            "WORKING-STORAGE SECTION.", "01 ST PIC XX.", "PROCEDURE DIVISION.", "    DISPLAY \"start\"", "    OPEN OUTPUT F", "    STOP RUN."];
        format!("      $SET {set}\n") + &lines.iter().map(|l| format!("       {l}\n")).collect::<String>()
    };
    let cases = [
        ("MF:VC-2.2-U1", "IDXFORMAT\"21\"", "    ORGANIZATION INDEXED RECORD KEY K.", "not supported: opening F, an indexed file, with IDXFORMAT\"21\": the values from 16 on are reserved"),
        ("MF:VC-2.2-U2", "FILETYPE\"21\"", "    FILE STATUS ST.", "not supported: FILE STATUS of F with FILETYPE\"21\" in 2.2 Update 2"),
        ("MF", "DIALECT\"RM\"", "    .", "not supported: running a program with DIALECT\"RM\""),
    ];
    for (i, (dialect, set, clauses, expected)) in cases.iter().enumerate() {
        let (file, program) = (work.join(format!("f{i}.cbl")), work.join(format!("f{i}")));
        fs::write(&file, source(set, clauses)).unwrap();
        let ran = cobaltite().args(["run", "--dialect", dialect]).arg(&file).current_dir(&work).stdin(Stdio::null()).output().unwrap();
        let compiled = cobaltite().arg("compile").args(options).args(["--dialect", dialect]).arg(&file).arg("-o").arg(&program).output().unwrap();
        for o in [&ran, &compiled] {
            assert_eq!(o.status.code(), Some(1), "{i}: {}", shown(o));
            assert!(String::from_utf8_lossy(&o.stderr).contains(expected) && o.stdout.is_empty(), "{i}: {}", shown(o));
        }
        assert!(!program.exists() && !work.join("FT.DAT").exists(), "{i}");
    }
    let _ = fs::remove_dir_all(&work);
}

/// The call convention 1024 of Micro Focus (HHMXCHMIXL19, HRCDRHCDIR2M): what `run` refuses before anything is executed is
/// not compiled, at each level: the points UCA018 and UCA019 for a CALL by a literal (HRLHLHPDF804, HRLHLHDPF602), UCA020 and
/// UCA021, and a main program with RETURNING; and with the standard convention UCA022, an item of RETURNING which is not a number and is
/// larger than the system area (HRLHLHDPF602, T0661). With UCA018 accepted a CALL by a literal is not compiled either, as the program
/// cannot give the warning. What compiled programs do otherwise is in the next test, `call-convention-1024-mf.cbl` and the
/// programs beside it (T0595).
#[test]
fn call_convention_1024_refused_when_compiling_hhmxchmixl19_uca018_to_uca021() {
    let options = match native::options() {
        Ok(o) => o,
        Err(why) => return eprintln!("Skipped: {why}."),
    };
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("convention-1024-{}", std::process::id()));
    fs::create_dir_all(&work).unwrap();
    let source = |call: &str, header: &str, set: &str| {
        let lines = ["IDENTIFICATION DIVISION.", "PROGRAM-ID. M.", "ENVIRONMENT DIVISION.", "CONFIGURATION SECTION.", "SPECIAL-NAMES.",
            "    CALL-CONVENTION 1024 IS RMCALL.", "DATA DIVISION.", "WORKING-STORAGE SECTION.", "01 R PIC X(5).",
            "LINKAGE SECTION.", "01 L PIC X.", "PROCEDURE DIVISION.", "    DISPLAY \"start\"", call, "    STOP RUN.", "END PROGRAM M.",
            "IDENTIFICATION DIVISION.", "PROGRAM-ID. S.", "DATA DIVISION.", "LINKAGE SECTION.", "01 LR PIC 9(5).", header, "    GOBACK.", "END PROGRAM S."];
        set.to_string() + &lines.iter().map(|l| format!("       {l}\n")).collect::<String>()
    };
    let set = "      $SET DEFAULTCALLS\"1024\"\n";
    // The system area of 4 bytes (HRCDRHCDIR5S): without a platform its size is not told.
    let four = "      $SET NOP64\n";
    let main = set.to_string() + &["IDENTIFICATION DIVISION.", "PROGRAM-ID. M.", "DATA DIVISION.", "LINKAGE SECTION.", "01 L PIC 9.", "PROCEDURE DIVISION RETURNING L.", "    DISPLAY \"start\"", "    GOBACK."].map(|l| format!("       {l}\n")).concat();
    let plain = "PROCEDURE DIVISION.";
    let returns = "PROCEDURE DIVISION RETURNING LR.";
    let only_header = "its PROCEDURE DIVISION has RETURNING, but the CALL has none";
    let accepted = "a CALL of S with the call convention 1024 where only one of the two has RETURNING (HHMXCHMIXL19): UCA018 is accepted, which compiled programs do not follow yet, as they cannot give its warning";
    let cases: [(String, &[&str], &str, Option<&str>); 10] = [
        (source("    CALL \"S\" RETURNING R", plain, set), &[], "the CALL has R after RETURNING, but the PROCEDURE DIVISION which it calls has no RETURNING", Some("UCA018")),
        (source("    CALL \"S\"", returns, set), &["UCA018=measured"], only_header, Some("UCA018")),
        (source("    CALL \"S\"", returns, set), &["UCA018=unguaranteed"], accepted, None),
        (source("    CALL RMCALL \"S\"", plain, ""), &[], "S has the call convention 0, but is called with 1024", Some("UCA019")),
        (source("    CALL RMCALL \"S\"", plain, ""), &["UCA019=unguaranteed"], "S has the call convention 0, but is called with 1024", Some("UCA019")),
        (source("    CALL \"S\" RETURNING ADDRESS OF L", plain, set), &["UCA020=unguaranteed"], "ADDRESS OF L with the call convention 1024", Some("UCA020")),
        (source("    CALL \"SQLADR\" USING R", plain, set), &["UCA021=unguaranteed"], "CALL \"SQLADR\", a routine of the run-time system, with the call convention 1024", Some("UCA021")),
        (main, &[], "M gives back L with RETURNING, so it has to be called by another program", None),
        (source("    CALL \"S\" RETURNING R", returns, four), &[], "R after RETURNING, which is not a number and has 5 bytes, more than the 4 of the system area", Some("UCA022")),
        (source("    CALL \"S\" RETURNING R", returns, four), &["UCA022=unguaranteed"], "R after RETURNING, which is not a number and has 5 bytes, more than the 4 of the system area", Some("UCA022")),
    ];
    for (i, (text, levels, expected, code)) in cases.iter().enumerate() {
        let file = work.join(format!("c{i}.cbl"));
        fs::write(&file, text).unwrap();
        let program = work.join(format!("c{i}"));
        let asked: Vec<&str> = levels.iter().flat_map(|l| ["--unspecified", *l]).collect();
        let o = cobaltite().arg("compile").args(options).args(["--dialect", "MF"]).args(&asked).arg(&file).arg("-o").arg(&program).output().unwrap();
        assert_eq!(o.status.code(), Some(1), "{i}: {}", shown(&o));
        let errors = String::from_utf8_lossy(&o.stderr);
        assert!(errors.contains(expected), "{i}: {errors}");
        assert!(code.is_none_or(|c| errors.contains(&format!("({c} unspecified.calls."))), "{i}: {errors}");
        assert!(!program.exists(), "{i}");
        // `run` refuses the same before it displays anything, but does what UCA018 accepts.
        let ran = cobaltite().arg("run").args(["--dialect", "MF"]).args(&asked).arg(&file).output().unwrap();
        if *expected == accepted {
            assert_eq!((ran.status.code(), &*ran.stdout), (Some(0), &b"start\n"[..]), "{i}: {}", shown(&ran));
            assert!(String::from_utf8_lossy(&ran.stderr).contains("warning: UCA018"), "{i}: {}", shown(&ran));
        } else {
            assert!(!ran.status.success() && ran.stdout.is_empty(), "{i}: {}", shown(&ran));
            assert!(String::from_utf8_lossy(&ran.stderr).contains(expected), "{i}: {}", shown(&ran));
        }
    }
    fs::remove_dir_all(&work).unwrap();
}

/// The status of the run which STOP RUN, or GOBACK of the program which runs first, cannot give (HRLHLHPDFC06, HRLHLHPDF908): `run` refuses it
/// before anything is executed, and `compile` makes no program, with the same text; UCA041 is named where it is one, at each
/// level which does not accept it.
#[test]
fn status_of_the_run_refused_before_it_starts_uca041_hrlhlhpdfc06_hrlhlhpdf908() {
    let options = match native::options() {
        Ok(o) => o,
        Err(why) => return eprintln!("Skipped: {why}."),
    };
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("status-refused-{}", std::process::id()));
    fs::create_dir_all(&work).unwrap();
    let source = |set: &str, data: &str, statement: &str| {
        let lines = ["IDENTIFICATION DIVISION.", "PROGRAM-ID. M.", "DATA DIVISION.", "WORKING-STORAGE SECTION.", data, "PROCEDURE DIVISION.", "    DISPLAY \"start\".", statement, "END PROGRAM M."];
        set.to_string() + &lines.iter().map(|l| format!("       {l}\n")).collect::<String>()
    };
    let two = "      $SET RTNCODE-SIZE\"2\"\n";
    let binary = "01 B PIC S9(9) COMP VALUE 5.";
    let usage = "B after GIVING as the status of the run, as it is not COMP-5 (UCA041 ";
    let size = "F after GIVING has to have the 2 bytes of the status of the run, which RTNCODE-SIZE gives (HRLHLHPDFC06)";
    let cases: [(String, &str, &[&str], &str); 13] = [
        (source("", binary, "    STOP RUN GIVING B."), "MF", &[], usage),
        (source("", binary, "    STOP RUN GIVING B."), "MF", &["UCA041=measured"], usage),
        (source("", binary, "    GOBACK GIVING B."), "MF", &[], usage),
        (source("", binary, "    GOBACK GIVING B."), "MF", &["measured"], usage),
        (source("", "01 E PIC X(8) VALUE 'abcdefgh'.", "    GOBACK GIVING E(1:4)."), "MF", &[], "E(1:4) after GIVING as the status of the run, as it is not COMP-5 (UCA041 "),
        (source("", "01 V PIC S9(7)V99 COMP-5 VALUE 14.50.", "    GOBACK GIVING V."), "MF", &[], "V after GIVING as the status of the run, as it is not an integer (UCA041 "),
        (source("", "01 P USAGE POINTER.", "    GOBACK GIVING P."), "MF", &["UCA041=unguaranteed"], "P after GIVING as the status of the run, as it is not COMP-5 and cannot be moved to a number (HRLHLHPDFC06)"),
        (source(two, "01 B PIC S9(4) COMP VALUE 5.", "    GOBACK GIVING B."), "MF", &[], "B after GIVING as the status of the run, as it is not COMP-5, and a program which called this one can only get 4 bytes (UCA041 "),
        (source(two, "01 F PIC S9(9) COMP-5 VALUE 6.", "    GOBACK GIVING F."), "MF", &[], size),
        (source(two, "01 F PIC S9(9) COMP-5 VALUE 6.", "    STOP RUN GIVING F."), "MF:VC-3.0", &[], size),
        (source(two, "01 F PIC S9(9) COMP-5 VALUE 6.", "    GOBACK GIVING 70000."), "MF:VC-3.0", &[], "70000 does not fit in the 2 bytes of the status of the run, which RTNCODE-SIZE gives (HRLHLHPDFC06)"),
        (source(two, "01 F PIC S9(4) COMP-5 VALUE 6.", "    STOP RUN GIVING F."), "MF:VC-2.3", &[], "F after GIVING has to have the 4 bytes of the status of the run (HRLHLHPDFC06)"),
        (source("", binary, "    EXIT PROGRAM GIVING B.").replacen("       ID", "      $SET EXITPROGRAM\"GOBACK\"\n       ID", 1), "MF", &[], usage),
    ];
    for (i, (text, dialect, levels, expected)) in cases.iter().enumerate() {
        let file = work.join(format!("c{i}.cbl"));
        fs::write(&file, text).unwrap();
        let program = work.join(format!("c{i}"));
        // The storage rules of 3.0 are not among the built-in ones for its version, so they are given.
        let rules: &[&str] = if *dialect == "MF:VC-3.0" { &["--rules", "MF"] } else { &[] };
        let asked: Vec<&str> = ["--dialect", dialect].into_iter().chain(rules.iter().copied()).chain(levels.iter().flat_map(|l| ["--unspecified", *l])).collect();
        let ran = cobaltite().arg("run").args(&asked).arg(&file).output().unwrap();
        let compiled = cobaltite().arg("compile").args(options).args(&asked).arg(&file).arg("-o").arg(&program).output().unwrap();
        // 3 where the source can be executed but not as the program which runs first, as every refusal at the start of a run (docs/using/json.md).
        let refused = if text.contains("STOP RUN GIVING") || expected.contains("can only get") { 1 } else { 3 };
        for (o, code) in [(&ran, refused), (&compiled, 1)] {
            assert!(o.status.code() == Some(code) && o.stdout.is_empty(), "{i}: {}", shown(o));
            assert!(String::from_utf8_lossy(&o.stderr).contains(expected), "{i}: {}", shown(o));
        }
        assert!(!program.exists(), "{i}");
    }
    fs::remove_dir_all(&work).unwrap();
}

/// `goback returning return-code` (GUID-82574520): the register is taken as without GIVING, by a MOVE to COMP-5 (HRLHLHPDFC06, HRLHLHPDF907),
/// in each size which RTNCODE-SIZE gives it (HRCDRHCDIR5S), before Visual COBOL 3.0 and from it on, as the status and by a program which
/// called this one. And S9(9) COMP-5 with addresses of 8 bytes before 3.0, whose page has it as the usual status.
#[test]
fn return_code_after_giving_in_each_size_guid_82574520_hrlhlhpdfc06_hrcdrhcdir5s() {
    let options = match native::options() {
        Ok(o) => o,
        Err(why) => return eprintln!("Skipped: {why}."),
    };
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("status-register-{}", std::process::id()));
    fs::create_dir_all(&work).unwrap();
    let source = |set: &str, end: &str| {
        let main = ["PROGRAM-ID. M.", "DATA DIVISION.", "WORKING-STORAGE SECTION.", "01 F PIC S9(9) COMP-5.", "01 E PIC 9(4).", "PROCEDURE DIVISION."];
        let calls = ["    CALL \"S\" MOVE RETURN-CODE TO E DISPLAY E.", "    CALL \"S\" GIVING F DISPLAY F.", "    MOVE 6 TO RETURN-CODE.", end, "END PROGRAM M."];
        let called = ["PROGRAM-ID. S.", "PROCEDURE DIVISION.", "    MOVE 300 TO RETURN-CODE.", "    GOBACK RETURNING RETURN-CODE.", "END PROGRAM S."];
        format!("      $SET {set}\n") + &main.iter().chain(&calls).chain(&called).map(|l| format!("       {l}\n")).collect::<String>()
    };
    let mut cases = Vec::new();
    for dialect in ["MF:VC-2.3", "MF:VC-3.0"] {
        for size in [2, 4, 8] {
            for end in ["    GOBACK RETURNING RETURN-CODE.", "    STOP RUN GIVING RETURN-CODE."] {
                cases.push((dialect, source(&format!("RTNCODE-SIZE\"{size}\""), end), "0300\n+0000000300\n", 6));
            }
        }
    }
    for end in ["GOBACK GIVING F.", "STOP RUN GIVING F."] {
        let lines = ["PROGRAM-ID. M.", "DATA DIVISION.", "WORKING-STORAGE SECTION.", "01 F PIC S9(9) COMP-5 VALUE 7.", "PROCEDURE DIVISION.", end, "END PROGRAM M."];
        cases.push(("MF:VC-2.3", "      $SET P64\n".to_string() + &lines.iter().map(|l| format!("       {l}\n")).collect::<String>(), "", 7));
    }
    for (i, (dialect, text, out, status)) in cases.iter().enumerate() {
        let (file, program) = (work.join(format!("r{i}.cbl")), work.join(format!("r{i}")));
        fs::write(&file, text).unwrap();
        let rules: &[&str] = if *dialect == "MF:VC-3.0" { &["--rules", "MF"] } else { &[] };
        let ran = cobaltite().args(["run", "--dialect", dialect]).args(rules).arg(&file).output().unwrap();
        let compiled = cobaltite().arg("compile").args(options).args(["--dialect", dialect]).args(rules).arg(&file).arg("-o").arg(&program).output().unwrap();
        assert!(compiled.status.success(), "{text}: {}", shown(&compiled));
        for o in [&ran, &Command::new(&program).output().unwrap()] {
            assert_eq!((o.status.code(), &*String::from_utf8_lossy(&o.stdout)), (Some(*status), *out), "{dialect}\n{text}: {}", shown(o));
        }
    }
    fs::remove_dir_all(&work).unwrap();
}

/// The programs, the command and the settings of docs/using/status.md: a remedy ends with the status 4, by `run` and compiled, and so does the
/// program where UCA041 is accepted, with the warning (HRLHLHPDFC06, HRCDRHCDIR5S). In Java: `micro_focus.rs` of cobaltite-java.
#[test]
fn examples_of_the_guide_on_the_status_hrlhlhpdfc06_hrcdrhcdir5s() {
    let options = match native::options() {
        Ok(o) => o,
        Err(why) => return eprintln!("Skipped: {why}."),
    };
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("status-guide-{}", std::process::id()));
    fs::create_dir_all(&work).unwrap();
    let guide = include_str!("../../../docs/using/status.md").replace('\r', "");
    let blocks: Vec<&str> = guide.split("```").skip(1).step_by(2).collect();
    let sources: Vec<&str> = blocks.iter().filter_map(|b| b.strip_prefix("cobol\n")).collect();
    // The last one is a test suite, which `unit_test.rs` runs.
    let [usage, through_return_code, size, _] = sources[..] else { panic!("{} sources", sources.len()) };
    let command = blocks.iter().find_map(|b| b.strip_prefix("\ncobaltite ")).unwrap().trim();
    let settings = blocks.iter().find_map(|b| b.strip_prefix("toml\n")).unwrap();
    let file = work.join("JOB.cbl");
    let check = |what: &str, asked: &[&str], warns: bool| {
        let program = work.join("job");
        let ran = cobaltite().arg("run").args(asked).arg("JOB.cbl").current_dir(&work).output().unwrap();
        let compiled = cobaltite().arg("compile").args(options).args(asked).arg("JOB.cbl").arg("-o").arg(&program).current_dir(&work).output().unwrap();
        assert!(compiled.status.success(), "{what}: {}", shown(&compiled));
        let executed = Command::new(&program).current_dir(&work).output().unwrap();
        for o in [&ran, &executed] {
            assert_eq!((o.status.code(), &*o.stdout), (Some(4), &b"done\n"[..]), "{what}: {}", shown(o));
        }
        for o in [&ran, &compiled] {
            assert_eq!(String::from_utf8_lossy(&o.stderr).matches("warning: UCA041").count(), usize::from(warns), "{what}: {}", shown(o));
        }
        fs::remove_file(&program).unwrap();
    };
    for (what, source) in [
        ("COMP-5", usage.replace("S9(9) COMP VALUE", "S9(9) COMP-5 VALUE")),
        ("RETURN-CODE", through_return_code.to_string()),
        ("two bytes", size.replace("S9(9)", "S9(4)")),
        ("RTNCODE-SIZE 4", size.replace("RTNCODE-SIZE\"2\"", "RTNCODE-SIZE\"4\"")),
    ] {
        fs::write(&file, source).unwrap();
        check(what, &["--dialect", "MF"], false);
    }
    // The size before Visual COBOL 3.0, by the table of the guide.
    fs::write(&file, size).unwrap();
    check("2.3", &["--dialect", "MF:VC-2.3"], false);
    // The point accepted, by the command and by the project.
    fs::write(&file, usage).unwrap();
    let words: Vec<&str> = command.split(' ').collect();
    assert_eq!((words[0], words[words.len() - 1]), ("run", "JOB.cbl"));
    check("the command", &words[1..words.len() - 1], true);
    fs::write(work.join("cobaltite.toml"), format!("[project]\nname = \"job\"\nsources = [\".\"]\n\n[source]\nformat = \"fixed\"\ndialect = \"mf\"\n\n{settings}")).unwrap();
    check("the project", &["--project", "."], true);
    fs::remove_dir_all(&work).unwrap();
}

/// UCA040: an item after RETURNING or GIVING of a CALL of DL/I (IMS 10 Application Programming Guide, SC18-9698-01, pp. 45-48)
/// or of SQLLIB (Pro*COBOL Programmer's Guide 10.2, A-2), which give no value back (HRLHLHPDF804): the compiled program ends
/// at the CALL with the text of `run`, for a name in an item too. Where `unguaranteed` accepts it both go on, the item keeps
/// its value, and both tell the same warning when the run ends. An item is not touched without the phrase.
#[test]
fn returning_of_routines_of_the_run_time_system_uca040_hrlhlhpdf804_sc18_9698_01_a_2() {
    let options = match native::options() {
        Ok(o) => o,
        Err(why) => return eprintln!("Skipped: {why}."),
    };
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("returning-routines-{}", std::process::id()));
    fs::create_dir_all(&work).unwrap();
    let fixed = |lines: &[&str]| lines.iter().map(|l| format!("       {l}\n")).collect::<String>();
    let source = |call: &str, phrase: &str| {
        fixed(&["IDENTIFICATION DIVISION.", "PROGRAM-ID. M.", "DATA DIVISION.", "WORKING-STORAGE SECTION.", "01 GU PIC X(4) VALUE 'GU'.", "01 AREA1 PIC X(10).",
            "01 LEN PIC S9(9) COMP VALUE 1794.", "01 PRE PIC S9(9) COMP.", "01 SCA PIC S9(9) COMP.", "01 R PIC 9(4) VALUE 7.", "01 NAM PIC X(8) VALUE 'CBLTDLI'.",
            "LINKAGE SECTION.", "01 PCB PIC X(36).", "PROCEDURE DIVISION.", "    ENTRY 'DLITCBL' USING PCB.", "    DISPLAY 'start'", call, phrase,
            "    DISPLAY 'after ' R", "    STOP RUN."])
    };
    let input = work.join("in.toml");
    fs::write(&input, "format = 1\n[[ims.pcbs]]\ntype = \"db\"\nname = \"SHOP\"\ndatabase = \"SHOPDB\"\nprocopt = \"AP\"\n[[ims.databases]]\nname = \"SHOPDB\"\norganization = \"HIDAM\"\n\
        segments = [{ name = \"CUST\", length = 10, key = { name = \"CUSTNO\", start = 1, length = 3 } }]\nrecords = [[\"CUST\", \"001ALICE  \"]]\n").unwrap();
    let dli = "the format of the calls of DL/I for COBOL has none";
    let oracle = "what a function of SQLLIB leaves in RETURN-CODE is unpredictable";
    let cases = [
        ("    CALL 'CBLTDLI' USING GU PCB AREA1", "CBLTDLI", dli, false),
        ("    CALL NAM USING GU PCB AREA1", "CBLTDLI", dli, false),
        ("    CALL 'SQLPRC' USING LEN PRE SCA", "SQLPRC", oracle, true),
    ];
    let phrases = ["        RETURNING R", "        GIVING R", ""];
    let levels: [&[&str]; 3] = [&[], &["--unspecified", "measured"], &["--unspecified", "UCA040=unguaranteed"]];
    let all: Vec<_> = (0..cases.len()).flat_map(|c| (0..phrases.len()).flat_map(move |p| (0..levels.len()).map(move |l| (c, p, l)))).collect();
    let wrong: Vec<String> = parallel::each(&all, || (), |_, &(c, p, l)| {
        let ((call, name, why, has_sql), phrase, level) = (cases[c], phrases[p], levels[l]);
        let (file, program) = (work.join(format!("c{c}-{p}-{l}.cbl")), work.join(format!("c{c}-{p}-{l}")));
        fs::write(&file, source(call, phrase)).unwrap();
        let sql: &[&str] = if has_sql { &["--sql", "oracle"] } else { &[] };
        let compiled = cobaltite().arg("compile").args(options).args(["--dialect", "MF"]).args(sql).args(level).arg(&file).arg("-o").arg(&program).output().unwrap();
        if !compiled.status.success() {
            return Some(format!("{call} {phrase} {level:?}: not compiled\n{}", shown(&compiled)));
        }
        let executed = Command::new(&program).env("COBALTITE_INPUT", &input).stdin(Stdio::null()).output().unwrap();
        let ran = cobaltite().arg("run").arg("--input").arg(&input).args(["--dialect", "MF"]).args(sql).args(level).arg(&file).stdin(Stdio::null()).output().unwrap();
        let lines = |o: &Output| String::from_utf8_lossy(&o.stdout).lines().map(str::to_string).collect::<Vec<_>>();
        let has = |o: &Output, text: &str| String::from_utf8_lossy(&o.stderr).contains(text);
        let place = format!("R after RETURNING of CALL {name:?}, a routine of the run-time system, which gives no value back: ");
        let went_on = |o: &Output| o.status.success() && lines(o) == ["start", "after 0007"];
        let ended = |o: &Output, text: &str| !o.status.success() && lines(o) == ["start"] && has(o, &format!("{place}{text}"));
        let warnings = |o: &Output| String::from_utf8_lossy(&o.stderr).lines().filter(|l| l.starts_with("warning: UCA040 ") && l.ends_with(" (reached 1 times)")).map(str::to_string).collect::<Vec<_>>();
        let is_right = match (phrase.is_empty(), l) {
            (true, _) => went_on(&ran) && went_on(&executed) && !has(&ran, "UCA040") && !has(&executed, "UCA040"),
            (false, 2) => went_on(&ran) && went_on(&executed) && warnings(&ran).len() == 1 && warnings(&executed) == warnings(&ran),
            (false, _) => [&ran, &executed].iter().all(|o| ended(o, why) && has(o, "(UCA040 unspecified.calls.") && has(o, "measured was asked") == (l == 1)),
        };
        (!is_right).then(|| format!("{call} {phrase} {level:?}: run\n{}\ncompiled\n{}", shown(&ran), shown(&executed)))
    }).into_iter().flatten().collect();
    assert!(wrong.is_empty(), "{}", wrong.join("\n\n"));
    fs::remove_dir_all(&work).unwrap();
}

/// The warning of UCA040 (HRLHLHPDF804; Pro*COBOL Programmer's Guide 10.2, A-2) where a run-time error ends the run after the
/// CALL: the error first, then the warning, once, as `run` tells them, with the same exit code.
#[test]
fn warning_uca040_before_a_run_time_error_hrlhlhpdf804_a_2() {
    let options = match native::options() {
        Ok(o) => o,
        Err(why) => return eprintln!("Skipped: {why}."),
    };
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("returning-then-error-{}", std::process::id()));
    fs::create_dir_all(&work).unwrap();
    let lines = ["IDENTIFICATION DIVISION.", "PROGRAM-ID. M.", "DATA DIVISION.", "WORKING-STORAGE SECTION.", "01 LEN PIC S9(9) COMP VALUE 1794.", "01 PRE PIC S9(9) COMP.",
        "01 SCA PIC S9(9) COMP.", "01 R PIC 9(4) VALUE 7.", "PROCEDURE DIVISION.", "    CALL 'SQLPRC' USING LEN PRE SCA", "        RETURNING R", "    DISPLAY 'after ' R",
        "    CALL 'NOSUCH'", "    DISPLAY 'not here'", "    STOP RUN."];
    let (file, program) = (work.join("m.cbl"), work.join("m"));
    fs::write(&file, lines.iter().map(|l| format!("       {l}\n")).collect::<String>()).unwrap();
    let words = ["--dialect", "MF", "--sql", "oracle", "--unspecified", "UCA040=unguaranteed"];
    let compiled = cobaltite().arg("compile").args(options).args(words).arg(&file).arg("-o").arg(&program).output().unwrap();
    assert!(compiled.status.success(), "{}", shown(&compiled));
    let executed = Command::new(&program).stdin(Stdio::null()).output().unwrap();
    let ran = cobaltite().arg("run").args(words).arg(&file).stdin(Stdio::null()).output().unwrap();
    let told = |o: &Output| String::from_utf8_lossy(&o.stderr).lines().filter(|l| l.contains("there is no program") || l.contains("UCA040")).map(str::to_string).collect::<Vec<_>>();
    for o in [&ran, &executed] {
        let told = told(o);
        assert_eq!(String::from_utf8_lossy(&o.stdout).lines().collect::<Vec<_>>(), ["after 0007"], "{}", shown(o));
        assert!(o.status.code() == Some(if cfg!(windows) { 32 } else { 255 }) && told.len() == 2, "{}", shown(o));
        assert!(told[0].contains("there is no program") && told[1].starts_with("warning: UCA040 ") && told[1].ends_with(" (reached 1 times)"), "{}", shown(o));
    }
    assert_eq!(told(&ran), told(&executed));
    fs::remove_dir_all(&work).unwrap();
}

/// The call convention 1024: a CALL of a name in an item, of a procedure pointer or of an entry point is decided where it is
/// executed, also when a level accepts UCA018: compiled programs show what `run` shows until then and end with the same text,
/// at the default and at another level. UCA018 and UCA019 (HRLHLHPDF804, HRLHLHDPF602), and UCA021 for "invoke" of an
/// entryCallback (clentr08), whose program is in a source of its own, as INVOKE with RETURNING cannot have 1024. With
/// UCA018 accepted a CALL where both have RETURNING runs, and one where only one has it ends the compiled program (T0595).
#[test]
fn call_convention_1024_decided_when_executed_hhmxchmixl19_uca018_uca019_uca021_clentr08() {
    let options = match native::options() {
        Ok(o) => o,
        Err(why) => return eprintln!("Skipped: {why}."),
    };
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("convention-1024-executed-{}", std::process::id()));
    fs::create_dir_all(&work).unwrap();
    let fixed = |lines: &[&str]| lines.iter().map(|l| format!("       {l}\n")).collect::<String>();
    let set = "      $SET DEFAULTCALLS\"1024\"\n";
    let source = |set: &str, calls: &[&str], header: &str| {
        let main = ["IDENTIFICATION DIVISION.", "PROGRAM-ID. M.", "ENVIRONMENT DIVISION.", "CONFIGURATION SECTION.", "SPECIAL-NAMES.",
            "    CALL-CONVENTION 1024 IS RMCALL.", "DATA DIVISION.", "WORKING-STORAGE SECTION.", "01 R PIC 9(5) VALUE 1.", "01 NAM PIC X(3) VALUE \"S\".",
            "01 P PROCEDURE-POINTER.", "PROCEDURE DIVISION."];
        let sub = ["    DISPLAY \"not here\"", "    STOP RUN.", "END PROGRAM M.", "IDENTIFICATION DIVISION.", "PROGRAM-ID. S.", "ENVIRONMENT DIVISION.",
            "CONFIGURATION SECTION.", "SPECIAL-NAMES.", "    CALL-CONVENTION 1024 IS RMCALL.", "DATA DIVISION.", "LINKAGE SECTION.", "01 LR PIC 9(5).", header,
            "    DISPLAY \"start\"", "    GOBACK.", "    ENTRY \"ENT\".", "    DISPLAY \"not here\"", "    GOBACK.", "END PROGRAM S."];
        set.to_string() + &fixed(&main) + &fixed(calls) + &fixed(&sub)
    };
    let client = fixed(&["IDENTIFICATION DIVISION.", "PROGRAM-ID. M.", "ENVIRONMENT DIVISION.", "OBJECT SECTION.", "CLASS-CONTROL.",
        "    entryCallback IS CLASS \"entrycll\".", "DATA DIVISION.", "WORKING-STORAGE SECTION.", "01 E OBJECT REFERENCE.", "01 G OBJECT REFERENCE.",
        "PROCEDURE DIVISION.", "    INVOKE entryCallback \"new\" USING \"show\" RETURNING E", "    DISPLAY \"start\"", "    INVOKE E \"invoke\" USING G",
        "    DISPLAY \"not here\"", "    STOP RUN."]);
    let called = set.to_string() + &fixed(&["IDENTIFICATION DIVISION.", "PROGRAM-ID. show.", "DATA DIVISION.", "LINKAGE SECTION.", "01 L OBJECT REFERENCE.",
        "PROCEDURE DIVISION RETURNING L.", "    DISPLAY \"not here\"", "    GOBACK."]);
    let start = "    DISPLAY \"start\"";
    let pointer = "    SET P TO ENTRY \"S\"";
    let entry = "    MOVE \"ENT\" TO NAM";
    let only_call = "the CALL has R after RETURNING, but the PROCEDURE DIVISION which it calls has no RETURNING";
    let only_header = "its PROCEDURE DIVISION has RETURNING, but the CALL has none";
    let accepted = "not supported in a compiled program yet: a CALL of S with the call convention 1024 where only one of the two has RETURNING (HHMXCHMIXL19): UCA018 is accepted";
    let (plain, returns, named) = ("PROCEDURE DIVISION.", "PROCEDURE DIVISION RETURNING LR.", "PROCEDURE DIVISION RMCALL.");
    // The sources, the other level, the text of the refusal and its point.
    let cases: [(Vec<String>, &str, &str, &str); 7] = [
        (vec![source(set, &[start, pointer, "    CALL P RETURNING R"], plain)], "UCA018=measured", only_call, "UCA018"),
        (vec![source(set, &[start, pointer, "    CALL P"], returns)], "measured", only_header, "UCA018"),
        // The entry point can be called once its program was (HRPGRHPROG03), which displays "start" here.
        (vec![source(set, &["    CALL \"S\" RETURNING R", entry, "    CALL NAM RETURNING R"], returns)], "UCA018=measured", only_call, "UCA018"),
        (vec![source("", &[start, pointer, "    CALL RMCALL P"], plain)], "unguaranteed", "S has the call convention 0, but is called with 1024", "UCA019"),
        (vec![source("", &["    CALL RMCALL \"S\"", entry, "    CALL NAM"], named)], "UCA019=measured", "S has the call convention 1024, but is called with 0", "UCA019"),
        (vec![client, called], "unguaranteed", "\"invoke\" of an entryCallback calls SHOW, which has RETURNING in its header and the call convention 1024", "UCA021"),
        // The text of compiled programs only; `run` goes on, with the warning.
        (vec![source(set, &[start, "    CALL NAM"], returns)], "UCA018=unguaranteed", accepted, ""),
    ];
    for (i, (sources, level, expected, code)) in cases.iter().enumerate() {
        let files: Vec<PathBuf> = (0..sources.len()).map(|k| work.join(format!("e{i}-{k}.cbl"))).collect();
        for (file, text) in files.iter().zip(sources) {
            fs::write(file, text).unwrap();
        }
        for asked in [None, Some(*level)] {
            if code.is_empty() && asked.is_none() {
                continue;
            }
            let levels: Vec<&str> = asked.into_iter().flat_map(|l| ["--unspecified", l]).collect();
            let program = work.join(format!("e{i}{}", if asked.is_some() { "-asked" } else { "" }));
            let o = cobaltite().arg("compile").args(options).args(["--dialect", "MF"]).args(&levels).args(&files).arg("-o").arg(&program).output().unwrap();
            assert!(o.status.success(), "{i} {asked:?}: {}", shown(&o));
            let executed = Command::new(&program).stdin(Stdio::null()).output().unwrap();
            let ran = cobaltite().arg("run").args(["--dialect", "MF"]).args(&levels).args(&files).stdin(Stdio::null()).output().unwrap();
            let refused = |o: &Output| {
                let errors = String::from_utf8_lossy(&o.stderr);
                assert!(!o.status.success() && errors.contains(expected), "{i} {asked:?}: {}", shown(o));
                assert_eq!(String::from_utf8_lossy(&o.stdout).lines().collect::<Vec<_>>(), ["start"], "{i} {asked:?}: {}", shown(o));
                assert!(errors.contains(&format!("({code} unspecified.calls.")), "{i} {asked:?}: {}", shown(o));
                assert_eq!(errors.contains("was asked"), asked.is_some(), "{i} {asked:?}: {}", shown(o));
            };
            if code.is_empty() {
                let errors = String::from_utf8_lossy(&executed.stderr);
                assert!(!executed.status.success() && errors.contains(expected), "{i}: {}", shown(&executed));
                assert_eq!(String::from_utf8_lossy(&executed.stdout).lines().collect::<Vec<_>>(), ["start"], "{i}: {}", shown(&executed));
                assert_eq!(String::from_utf8_lossy(&ran.stdout).lines().collect::<Vec<_>>(), ["start", "start", "not here"], "{i}: {}", shown(&ran));
                assert!(String::from_utf8_lossy(&ran.stderr).contains("warning: UCA018"), "{i}: {}", shown(&ran));
            } else {
                refused(&executed);
                refused(&ran);
            }
        }
    }
    // Every CALL of this program has RETURNING where what it calls has it, so the accepted point is never met.
    let name = "call-convention-1024-mf";
    let file = Path::new(PROGRAMS).join(format!("{name}.cbl"));
    let program = work.join(name);
    let levels = ["--dialect", "MF", "--unspecified", "unguaranteed"];
    let o = cobaltite().arg("compile").args(options).args(levels).arg(&file).arg("-o").arg(&program).output().unwrap();
    assert!(o.status.success(), "{}", shown(&o));
    let executed = Command::new(&program).stdin(Stdio::null()).output().unwrap();
    let ran = cobaltite().arg("run").args(levels).arg(&file).stdin(Stdio::null()).output().unwrap();
    let expected = fs::read_to_string(Path::new(PROGRAMS).join(format!("{name}.shows"))).unwrap();
    for o in [&executed, &ran] {
        assert!(o.status.success(), "{}", shown(o));
        assert_eq!(String::from_utf8_lossy(&o.stdout).lines().collect::<Vec<_>>(), expected.lines().collect::<Vec<_>>(), "{}", shown(o));
    }
    fs::remove_dir_all(&work).unwrap();
}

/// NOPARAMCOUNTCHECK of Micro Focus (HRCDRHCDIR51): `run` refuses a call with fewer arguments than the USING of the
/// program, and a main program whose parameters get no storage, when they happen, which compiled code does not check,
/// so a program with parameters is refused (T0205).
#[test]
fn parameter_count_check_off_is_not_supported() {
    let options = match native::options() {
        Ok(o) => o,
        Err(why) => return eprintln!("Skipped: {why}."),
    };
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("paramcount-{}", std::process::id()));
    fs::create_dir_all(&work).unwrap();
    let source = work.join("paramcount.cbl");
    let lines = ["IDENTIFICATION DIVISION.", "PROGRAM-ID. PC1.", "DATA DIVISION.", "LINKAGE SECTION.", "01 K PIC X.",
        "PROCEDURE DIVISION USING K.", "    CALL \"PC2\" USING K", "    STOP RUN.", "END PROGRAM PC1.",
        "IDENTIFICATION DIVISION.", "PROGRAM-ID. PC2.", "DATA DIVISION.", "LINKAGE SECTION.", "01 A PIC X.",
        "PROCEDURE DIVISION USING A.", "    GOBACK.", "END PROGRAM PC2."];
    let text = "      $SET NOPARAMCOUNTCHECK\n".to_string() + &lines.iter().map(|l| format!("       {l}\n")).collect::<String>();
    fs::write(&source, text).unwrap();
    let program = work.join("paramcount");
    let o = cobaltite().arg("compile").args(options).args(["--dialect", "MF"]).arg(&source).arg("-o").arg(&program).output().unwrap();
    assert_eq!(o.status.code(), Some(1), "{}", shown(&o));
    let errors = String::from_utf8_lossy(&o.stderr);
    for expected in [
        "not supported when compiling: PC1 with NOPARAMCOUNTCHECK and parameters, as compiled code does not check the number of arguments of a call (HRCDRHCDIR51)",
        "not supported when compiling: PC2 with NOPARAMCOUNTCHECK and parameters, as compiled code does not check the number of arguments of a call (HRCDRHCDIR51)",
    ] {
        assert!(errors.contains(expected), "{errors}");
    }
    assert!(!program.exists());
    fs::remove_dir_all(&work).unwrap();
}

/// BINARY (n) with fewer bytes than its picture needs, the point UDT046 (HRLHLHPDF40Q): compile refuses it as `run` does,
/// with the code, by default and at `unguaranteed`, as no value is recorded, and makes nothing (T0463).
#[test]
fn binary_with_fewer_bytes_than_its_picture_is_refused_udt046_hrlhlhpdf40q() {
    let options = match native::options() {
        Ok(o) => o,
        Err(why) => return eprintln!("Skipped: {why}."),
    };
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("udt046-{}", std::process::id()));
    fs::create_dir_all(&work).unwrap();
    let source = work.join("udt046.cbl");
    let lines = ["IDENTIFICATION DIVISION.", "PROGRAM-ID. T.", "DATA DIVISION.", "WORKING-STORAGE SECTION.", "01 N PIC 9(3) BINARY(1).",
        "PROCEDURE DIVISION.", "    MOVE 1 TO N DISPLAY N", "    STOP RUN."];
    fs::write(&source, lines.iter().map(|l| format!("       {l}\n")).collect::<String>()).unwrap();
    let program = work.join("udt046");
    for level in [&[][..], &["--unspecified", "unguaranteed"]] {
        let o = cobaltite().arg("compile").args(options).args(["--dialect", "MF"]).args(level).arg(&source).arg("-o").arg(&program).output().unwrap();
        assert_eq!(o.status.code(), Some(1), "{level:?}: {}", shown(&o));
        let errors = String::from_utf8_lossy(&o.stderr);
        assert!(errors.contains("not supported: N has USAGE BINARY(1), with fewer bytes than its picture needs"), "{level:?}: {errors}");
        assert!(errors.contains("(UDT046 unspecified.data.binary-bytes-fewer-than-picture-mf, unknown:"), "{level:?}: {errors}");
        assert!(!program.exists());
    }
    fs::remove_dir_all(&work).unwrap();
}

/// The omitted-argument condition (HRLHLHPDF60L) and the instance-of condition (HRLHLHPDF60M), which `run` executes, are
/// not compiled yet: refused with their pages, and nothing is made.
#[test]
fn omitted_and_instance_of_are_not_supported_hrlhlhpdf60l_hrlhlhpdf60m() {
    let options = match native::options() {
        Ok(o) => o,
        Err(why) => return eprintln!("Skipped: {why}."),
    };
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("t0426-{}", std::process::id()));
    fs::create_dir_all(&work).unwrap();
    let omitted = ["IDENTIFICATION DIVISION.", "PROGRAM-ID. OM1.", "PROCEDURE DIVISION.", "    CALL \"OM2\" USING OMITTED", "    STOP RUN.",
        "END PROGRAM OM1.", "IDENTIFICATION DIVISION.", "PROGRAM-ID. OM2.", "DATA DIVISION.", "LINKAGE SECTION.", "01 X PIC X.",
        "PROCEDURE DIVISION USING X.", "    IF X IS OMITTED DISPLAY \"O\" END-IF", "    GOBACK.", "END PROGRAM OM2."];
    let instance = ["IDENTIFICATION DIVISION.", "PROGRAM-ID. IO1.", "ENVIRONMENT DIVISION.", "OBJECT SECTION.", "CLASS-CONTROL.",
        "    Base IS CLASS \"base\".", "DATA DIVISION.", "WORKING-STORAGE SECTION.", "01 O OBJECT REFERENCE.", "PROCEDURE DIVISION.",
        "    IF O IS INSTANCE OF Base DISPLAY \"Y\" END-IF", "    STOP RUN."];
    let cases: [(&str, &[&str], &str); 2] = [
        ("omitted", &omitted, "not supported when compiling: the omitted-argument condition (HRLHLHPDF60L)"),
        ("instance", &instance, "not supported when compiling: the instance-of condition (HRLHLHPDF60M)"),
    ];
    for (name, lines, expected) in cases {
        let source = work.join(format!("{name}.cbl"));
        fs::write(&source, lines.iter().map(|l| format!("       {l}\n")).collect::<String>()).unwrap();
        let program = work.join(name);
        let o = cobaltite().arg("compile").args(options).args(["--dialect", "MF"]).arg(&source).arg("-o").arg(&program).output().unwrap();
        assert_eq!(o.status.code(), Some(1), "{}", shown(&o));
        let errors = String::from_utf8_lossy(&o.stderr);
        assert!(errors.contains(expected), "{errors}");
        assert!(!program.exists());
    }
    fs::remove_dir_all(&work).unwrap();
}

/// A formal parameter passed on while it is omitted (HRLHLHPDF60L, general rule 1c): compiled programs do what `run`
/// does. With Micro Focus the program which is called finds it omitted, BY REFERENCE, BY CONTENT and BY VALUE, and the
/// copy is not made. With GnuCOBOL that is the point UCA001: refused by default where the CALL passes it, in both; with
/// UCA001 accepted, compiling is refused, as compiled programs cannot give its warning yet.
#[test]
fn omitted_parameter_passed_on_as_run_does_hrlhlhpdf60l_uca001() {
    let options = match native::options() {
        Ok(o) => o,
        Err(why) => return eprintln!("Skipped: {why}."),
    };
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("t0426-on-{}", std::process::id()));
    fs::create_dir_all(&work).unwrap();
    let called = ["IDENTIFICATION DIVISION.", "PROGRAM-ID. S.", "DATA DIVISION.", "LINKAGE SECTION.", "01 X PIC X.", "PROCEDURE DIVISION USING X.",
        "    IF ADDRESS OF X = NULL DISPLAY \"X-O\"", "    ELSE DISPLAY \"X-P \" X END-IF", "    GOBACK.", "END PROGRAM S.",
        "IDENTIFICATION DIVISION.", "PROGRAM-ID. V.", "DATA DIVISION.", "LINKAGE SECTION.", "01 X PIC X.", "PROCEDURE DIVISION USING BY VALUE X.",
        "    DISPLAY \"V\"", "    GOBACK.", "END PROGRAM V."];
    let source = |relay: &[&str], called: &[&str]| {
        let mut lines = vec!["IDENTIFICATION DIVISION.", "PROGRAM-ID. M.", "DATA DIVISION.", "WORKING-STORAGE SECTION.", "01 A PIC X VALUE \"A\".",
            "PROCEDURE DIVISION.", "    CALL \"P\" USING A", "    CALL \"P\" USING OMITTED", "    STOP RUN.", "END PROGRAM M.",
            "IDENTIFICATION DIVISION.", "PROGRAM-ID. P.", "DATA DIVISION.", "LINKAGE SECTION.", "01 X PIC X.", "PROCEDURE DIVISION USING X.",
            "    DISPLAY \"P\""];
        lines.extend(relay);
        lines.extend(["    GOBACK.", "END PROGRAM P."]);
        lines.extend(called);
        lines.iter().map(|l| format!("       {l}\n")).collect::<String>()
    };
    let both = |name: &str, text: String, args: &[&str]| {
        let file = work.join(format!("{name}.cbl"));
        fs::write(&file, text).unwrap();
        let ran = cobaltite().arg("run").args(args).arg(&file).output().unwrap();
        let program = work.join(name);
        let made = cobaltite().arg("compile").args(options).args(args).arg(&file).arg("-o").arg(&program).output().unwrap();
        assert!(made.status.success(), "{}", shown(&made));
        let compiled = Command::new(&program).output().unwrap();
        (ran, compiled)
    };
    let mf = ["    CALL \"S\" USING X", "    CALL \"S\" USING BY CONTENT X", "    CALL \"V\" USING BY VALUE X"];
    let (ran, compiled) = both("mf", source(&mf, &called), &["--dialect", "MF"]);
    assert_eq!(String::from_utf8_lossy(&ran.stdout), "P\nX-P A\nX-P A\nV\nP\nX-O\nX-O\nV\n", "{}", shown(&ran));
    assert_eq!((compiled.status.code(), compiled.stdout.clone()), (ran.status.code(), ran.stdout.clone()), "{}", shown(&compiled));
    // GnuCOBOL, by default: UCA001 refuses where the CALL passes it, after what was displayed, in both.
    let gc = ["    CALL \"S\" USING X"];
    // V, whose parameter BY VALUE is PIC X, is for Micro Focus only (cobc wants COMP-5, COMP-1 or COMP-2).
    let (ran, compiled) = both("gc", source(&gc, &called[..9]), &["--dialect", "GC"]);
    let point = "X is a formal parameter which is omitted, passed on BY REFERENCE in a CALL, which no document of GnuCOBOL tells";
    for o in [&ran, &compiled] {
        assert_eq!((o.status.success(), String::from_utf8_lossy(&o.stdout).into_owned()), (false, "P\nX-P A\nP\n".to_string()), "{}", shown(o));
        let errors = String::from_utf8_lossy(&o.stderr);
        assert!(errors.contains(point) && errors.contains("UCA001 unspecified.calls.omitted-parameter-passed-on-gc"), "{errors}");
    }
    // With UCA001 accepted `run` passes it on, with a warning, which compiled programs cannot give: not compiled.
    let file = work.join("gc.cbl");
    let program = work.join("gc-measured");
    let o = cobaltite().arg("compile").args(options).args(["--dialect", "GC", "--unspecified", "UCA001=measured"]).arg(&file).arg("-o").arg(&program).output().unwrap();
    assert_eq!(o.status.code(), Some(1), "{}", shown(&o));
    let errors = String::from_utf8_lossy(&o.stderr);
    assert!(errors.contains("not supported when compiling: ") && errors.contains("UCA001 is accepted, which compiled programs do not follow yet"), "{errors}");
    assert!(!program.exists());
    fs::remove_dir_all(&work).unwrap();
}

/// SET ADDRESS of a formal parameter which is then passed on: compiled programs do what `run` does. GnuCOBOL passes the
/// address the parameter has now (cobc 3.2, measured 2026-12-25): omitted and then given one, that storage; there and set
/// to NULL, a null address. Micro Focus refuses an omitted parameter which SET ADDRESS gave an address where the CALL
/// passes it, as HRLHLHPDF60L (general rule 1c) tells only of its condition.
#[test]
fn set_address_of_omitted_parameter_passed_on_as_run_does_hrlhlhpdf60l() {
    let options = match native::options() {
        Ok(o) => o,
        Err(why) => return eprintln!("Skipped: {why}."),
    };
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("t0426-set-{}", std::process::id()));
    fs::create_dir_all(&work).unwrap();
    let source = |call: &str, set: &str| {
        let lines = ["IDENTIFICATION DIVISION.", "PROGRAM-ID. M.", "DATA DIVISION.", "WORKING-STORAGE SECTION.", "01 A PIC X VALUE \"A\".",
            "PROCEDURE DIVISION.", call, "    STOP RUN.", "END PROGRAM M.",
            "IDENTIFICATION DIVISION.", "PROGRAM-ID. P.", "DATA DIVISION.", "WORKING-STORAGE SECTION.", "01 W PIC X VALUE \"W\".",
            "LINKAGE SECTION.", "01 X PIC X.", "PROCEDURE DIVISION USING X.", "    DISPLAY \"P\"", set, "    CALL \"S\" USING X", "    GOBACK.",
            "END PROGRAM P.",
            "IDENTIFICATION DIVISION.", "PROGRAM-ID. S.", "DATA DIVISION.", "LINKAGE SECTION.", "01 X PIC X.", "PROCEDURE DIVISION USING X.",
            "    IF ADDRESS OF X = NULL DISPLAY \"X-O\"", "    ELSE DISPLAY \"X-P \" X END-IF", "    GOBACK.", "END PROGRAM S."];
        lines.iter().map(|l| format!("       {l}\n")).collect::<String>()
    };
    let cases = [
        ("given-gc", "GC", "    CALL \"P\" USING OMITTED", "    SET ADDRESS OF X TO ADDRESS OF W", "P\nX-P W\n", true),
        ("nulled-gc", "GC", "    CALL \"P\" USING A", "    SET ADDRESS OF X TO NULL", "P\nX-O\n", true),
        ("given-mf", "MF", "    CALL \"P\" USING OMITTED", "    SET ADDRESS OF X TO ADDRESS OF W", "P\n", false),
    ];
    for (name, dialect, call, set, out, ok) in cases {
        let file = work.join(format!("{name}.cbl"));
        fs::write(&file, source(call, set)).unwrap();
        let ran = cobaltite().arg("run").args(["--dialect", dialect]).arg(&file).output().unwrap();
        let program = work.join(name);
        let made = cobaltite().arg("compile").args(options).args(["--dialect", dialect]).arg(&file).arg("-o").arg(&program).output().unwrap();
        assert!(made.status.success(), "{}", shown(&made));
        let compiled = Command::new(&program).output().unwrap();
        for o in [&ran, &compiled] {
            assert_eq!((o.status.success(), String::from_utf8_lossy(&o.stdout).into_owned()), (ok, out.to_string()), "{name}: {}", shown(o));
            if !ok {
                let errors = String::from_utf8_lossy(&o.stderr);
                assert!(errors.contains("not supported: X, a formal parameter which was omitted and then given an address by SET ADDRESS"), "{errors}");
            }
        }
    }
    fs::remove_dir_all(&work).unwrap();
}

/// COMP of Micro Focus without a value (HRCDRHCDIR1Z) and SWITCH-TYPE"2" (HRCDRHCDIR6V): `run` refuses a number which
/// does not fit a binary item, and a switch read after the program which set it ended, when they happen, which compiled
/// code does not check, so a program with COMP, and SET of a switch with SWITCH-TYPE"2" in a run of more than one
/// program, are refused (T0216).
#[test]
fn comp_and_iso_switches_are_not_supported() {
    let options = match native::options() {
        Ok(o) => o,
        Err(why) => return eprintln!("Skipped: {why}."),
    };
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("t0216-{}", std::process::id()));
    fs::create_dir_all(&work).unwrap();
    let cases: [(&str, &[&str], &str); 4] = [
        (
            "COMP",
            &["IDENTIFICATION DIVISION.", "PROGRAM-ID. CP.", "DATA DIVISION.", "WORKING-STORAGE SECTION.", "01 B PIC 99 COMP.",
              "PROCEDURE DIVISION.", "    ADD 1 TO B", "    STOP RUN."],
            "not supported when compiling: CP with the directive COMP without a value, as compiled code does not refuse a store of a number which does not fit a binary item (HRCDRHCDIR1Z)",
        ),
        (
            "SWITCH-TYPE\"2\"",
            &["IDENTIFICATION DIVISION.", "PROGRAM-ID. SW1.", "ENVIRONMENT DIVISION.", "CONFIGURATION SECTION.",
              "SPECIAL-NAMES. SWITCH-1 IS S1 ON IS S1-ON.", "PROCEDURE DIVISION.", "    SET S1 TO ON", "    CALL \"SW2\"",
              "    STOP RUN.", "END PROGRAM SW1.", "IDENTIFICATION DIVISION.", "PROGRAM-ID. SW2.", "PROCEDURE DIVISION.",
              "    EXIT PROGRAM.", "END PROGRAM SW2."],
            "not supported when compiling: SET of a switch where the programs share them as ISO 2002 has it (SWITCH-TYPE\"2\" of Micro Focus)",
        ),
        // STICKY-LINKAGE"2" (HRCDRHCDIR6S): a link kept to a copy BY CONTENT, which the interpreter refuses.
        (
            "STICKY-LINKAGE\"2\"",
            &["IDENTIFICATION DIVISION.", "PROGRAM-ID. SL1.", "DATA DIVISION.", "WORKING-STORAGE SECTION.", "01 PARAM PIC X VALUE \"a\".",
              "PROCEDURE DIVISION.", "    CALL \"SL2\" USING BY CONTENT PARAM", "    CALL \"SL2\"", "    STOP RUN.", "END PROGRAM SL1.",
              "IDENTIFICATION DIVISION.", "PROGRAM-ID. SL2.", "DATA DIVISION.", "LINKAGE SECTION.", "01 LINK-1 PIC X.",
              "PROCEDURE DIVISION USING LINK-1.", "    DISPLAY LINK-1", "    EXIT PROGRAM.", "END PROGRAM SL2."],
            "not supported when compiling: SL2 with STICKY-LINKAGE\"2\" which is called with copies (BY CONTENT or of literals)",
        ),
        // STICKY-LINKAGE"1" (HRCDRHCDIR6S): the same with an ENTRY, which leaves the link of the parameter of the header.
        (
            "STICKY-LINKAGE\"1\"",
            &["IDENTIFICATION DIVISION.", "PROGRAM-ID. SL3.", "DATA DIVISION.", "WORKING-STORAGE SECTION.", "01 PARAM PIC X VALUE \"a\".",
              "PROCEDURE DIVISION.", "    CALL \"SL4\" USING BY CONTENT PARAM", "    CALL \"ENT\"", "    STOP RUN.", "END PROGRAM SL3.",
              "IDENTIFICATION DIVISION.", "PROGRAM-ID. SL4.", "DATA DIVISION.", "LINKAGE SECTION.", "01 LINK-1 PIC X.",
              "PROCEDURE DIVISION USING LINK-1.", "    DISPLAY LINK-1", "    EXIT PROGRAM.", "    ENTRY \"ENT\"", "    DISPLAY LINK-1",
              "    EXIT PROGRAM.", "END PROGRAM SL4."],
            "not supported when compiling: SL4 with STICKY-LINKAGE\"1\" which is called with copies (BY CONTENT or of literals)",
        ),
    ];
    for (i, (set, lines, expected)) in cases.iter().enumerate() {
        let source = work.join(format!("t0216-{i}.cbl"));
        let text = format!("      $SET {set}\n") + &lines.iter().map(|l| format!("       {l}\n")).collect::<String>();
        fs::write(&source, text).unwrap();
        let program = work.join(format!("t0216-{i}"));
        let o = cobaltite().arg("compile").args(options).args(["--dialect", "MF"]).arg(&source).arg("-o").arg(&program).output().unwrap();
        assert_eq!(o.status.code(), Some(1), "{set}: {}", shown(&o));
        let errors = String::from_utf8_lossy(&o.stderr);
        assert!(errors.contains(expected), "{set}: {errors}");
        assert!(!program.exists());
    }
    fs::remove_dir_all(&work).unwrap();
}

/// Pro*COBOL: an item in a table of tables is no host variable (Programmer's Guide 10.2, 7-16; Database Error Messages 10.2, PCB-00240),
/// an element of it neither (7-3), nor the table with it and the group around that (4-17, 7-16). `run`, `compile` and `java` refuse
/// each before anything runs, with a remedy which is allowed. PHV-315, 373, 408 and 409 of design/cases/procobol-host-variables.tsv.
#[test]
fn a_table_of_tables_is_no_host_table() {
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("host-table-of-tables-{}", std::process::id()));
    fs::create_dir_all(&work).unwrap();
    for (host, told) in [
        ("O", ":O, as it is an item of the table R, which has a table or a group in it, or is in a table, and so is no host variable either"),
        ("O(1)", "the host variable :O(1) has a subscript or is a part of an item, which Pro*COBOL takes only in a block of PL/SQL (Programmer's Guide 10.2, 7-3); MOVE it to an item without OCCURS"),
        ("O(1, 1)", "the host variable :O(1, 1) has a subscript or is a part of an item, which Pro*COBOL takes only in a block of PL/SQL (Programmer's Guide 10.2, 7-3); MOVE it to an item without OCCURS"),
        ("R", "not supported: :R, as it has groups in it, or a table in a table: a table of groups has no table and no group in it (Pro*COBOL Programmer's Guide 10.2, 7-16); use a table for each item"),
        ("T", "write the items, and MOVE those of a table which has a table or a group in it to a table which is in no other"),
    ] {
        let source = work.join("a.cbl");
        let lines = [
            "IDENTIFICATION DIVISION.", "PROGRAM-ID. A.", "DATA DIVISION.", "WORKING-STORAGE SECTION.", "EXEC SQL INCLUDE SQLCA END-EXEC.",
            "01 T.", " 02 R OCCURS 2.", "  03 O PIC X OCCURS 3.", "PROCEDURE DIVISION.", "    DISPLAY \"BEFORE\"",
            &format!("    EXEC SQL INSERT INTO TT VALUES (:{host}) END-EXEC"), "    STOP RUN.",
        ];
        fs::write(&source, lines.iter().map(|l| format!("       {l}\n")).collect::<String>()).unwrap();
        let refuses = |command: &str, more: &[&str]| {
            let o = cobaltite().arg(command).args(["--dialect", "MF", "--sql", "oracle"]).args(more).arg("a.cbl").current_dir(&work).output().unwrap();
            assert!(!o.status.success() && !String::from_utf8_lossy(&o.stdout).contains("BEFORE"), "{command} {host}: {}", shown(&o));
            assert!(String::from_utf8_lossy(&o.stderr).contains(told), "{command} {host}: {}", shown(&o));
        };
        refuses("run", &[]);
        refuses("java", &["-o", "java"]);
        if let Ok(options) = native::options() {
            let options: Vec<&str> = options.iter().map(String::as_str).chain(["-o", "program"]).collect();
            refuses("compile", &options);
        }
    }
    fs::remove_dir_all(&work).unwrap();
}

/// A host variable or an indicator with a subscript is refused before anything runs, by `run`, `compile` and `java`: "subscripting is not
/// allowed in SQL statements" of OpenESQL (iwu1742952492283 of Visual COBOL 12.0), and Db2 has none either (SC27-8845-02, p. 290).
/// OES-060 and OES-061 of design/cases/opentp1-openesql.tsv.
#[test]
fn a_subscript_in_sql_is_refused_iwu1742952492283() {
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("sql-subscript-{}", std::process::id()));
    fs::create_dir_all(&work).unwrap();
    for (sql, statement, told) in [
        ("openesql", "EXECUTE S1 USING :T(2)", "as the host variable :T(2) has a subscript or is a part of an item, and in OpenESQL \"subscripting is not allowed in SQL statements\""),
        ("openesql", "INSERT INTO TT VALUES (:A:T(2))", "as the host variable :T(2) has a subscript"),
        ("db2", "INSERT INTO TT VALUES (:T(2))", "as the host variable :T(2) has a subscript or is a part of an item, and no precompiler which it can be for takes that"),
    ] {
        let source = work.join("a.cbl");
        let lines = [
            "IDENTIFICATION DIVISION.", "PROGRAM-ID. A.", "DATA DIVISION.", "WORKING-STORAGE SECTION.", "01 SQLCODE PIC S9(9) COMP-5.", "01 A PIC S9(4) COMP-5.",
            "01 TT.", " 02 T PIC S9(4) COMP-5 OCCURS 2.", "PROCEDURE DIVISION.", "    DISPLAY \"BEFORE\"", &format!("    EXEC SQL {statement} END-EXEC"), "    STOP RUN.",
        ];
        fs::write(&source, lines.iter().map(|l| format!("       {l}\n")).collect::<String>()).unwrap();
        let refuses = |command: &str, more: &[&str]| {
            let o = cobaltite().arg(command).args(["--dialect", "MF", "--sql", sql]).args(more).arg("a.cbl").current_dir(&work).output().unwrap();
            assert!(!o.status.success() && !String::from_utf8_lossy(&o.stdout).contains("BEFORE"), "{command} {statement}: {}", shown(&o));
            assert!(String::from_utf8_lossy(&o.stderr).contains(told), "{command} {statement}: {}", shown(&o));
        };
        refuses("run", &[]);
        refuses("java", &["-o", "java"]);
        if let Ok(options) = native::options() {
            let options: Vec<&str> = options.iter().map(String::as_str).chain(["-o", "program"]).collect();
            refuses("compile", &options);
        }
    }
    fs::remove_dir_all(&work).unwrap();
}

/// A word which is not a way behind the parameter of EXECSP before another parameter is refused once,
/// as CALL's is, in run, Java, compile and check: no "not understood" beside it (dbesql.htm of Net Express 5.1;
/// gmc1742952483983 of Visual COBOL 12.0). Row OES-091.
#[test]
fn an_unknown_word_before_another_parameter_of_execsp_is_refused_dbesql() {
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("execsp-unknown-{}", std::process::id()));
    fs::create_dir_all(&work).unwrap();
    for (statement, told) in [
        ("EXECSP P :N:IB FOO, :N:IA", "not supported: FOO behind :N:IB in EXECSP P :N:IB FOO, :N:IA, as the words there are IN, INPUT, INOUT, OUT and OUTPUT, one of them (dbesql.htm of Net Express 5.1); correct it, or leave it out"),
        ("EXECSP P :N:IB CURSOR, :N:IA", "not supported: CURSOR behind :N:IB in EXECSP P :N:IB CURSOR, :N:IA, as the words there are IN, INPUT, INOUT, OUT and OUTPUT, one of them (dbesql.htm of Net Express 5.1); correct it, or leave it out"),
        ("EXECSP P :N:IB IN OUT, :N:IA", "not supported: OUT behind :N:IB IN in EXECSP P :N:IB IN OUT, :N:IA, as the words there are IN, INPUT, INOUT, OUT and OUTPUT, one of them (dbesql.htm of Net Express 5.1); correct it, or leave it out"),
    ] {
        let source = work.join("a.cbl");
        let lines = [
            "IDENTIFICATION DIVISION.", "PROGRAM-ID. A.", "DATA DIVISION.", "WORKING-STORAGE SECTION.", "01 SQLCODE PIC S9(9) COMP-5.", "01 N PIC S9(4) COMP-5.", "01 IA PIC S9(4) COMP-5.", "01 IB PIC S9(4) COMP-5.",
            "PROCEDURE DIVISION.", "    DISPLAY \"BEFORE\"", &format!("    EXEC SQL {statement} END-EXEC"), "    STOP RUN.",
        ];
        fs::write(&source, lines.iter().map(|l| format!("       {l}\n")).collect::<String>()).unwrap();
        let refuses = |command: &str, more: &[&str]| {
            let o = cobaltite().arg(command).args(["--dialect", "MF", "--sql", "openesql"]).args(more).arg("a.cbl").current_dir(&work).output().unwrap();
            let text = String::from_utf8_lossy(&o.stdout).into_owned() + &String::from_utf8_lossy(&o.stderr);
            assert!(!o.status.success() && !text.contains("BEFORE"), "{command} {statement}: {}", shown(&o));
            assert!(text.contains(told), "{command} {statement}: {}", shown(&o));
            assert_eq!(text.matches(told).count(), 1, "{command} {statement}: {}", shown(&o));
            assert!(!text.contains("not understood"), "{command} {statement}: {}", shown(&o));
        };
        refuses("run", &[]);
        refuses("java", &["-o", "java"]);
        refuses("check", &["--json", "--for", "run,compile,java"]);
        if let Ok(options) = native::options() {
            let options: Vec<&str> = options.iter().map(String::as_str).chain(["-o", "program"]).collect();
            refuses("compile", &options);
        }
    }
    fs::remove_dir_all(&work).unwrap();
}

/// IBM: a run in which a program takes the address of a LINKAGE item ("ADDRESS OF", p. 19 of the
/// Language Reference of 6.4) and a CALL passes an item of a record which READ can leave shorter
/// ("READ statement notes") BY REFERENCE is refused, as `run` refuses it
/// (`cobaltite_ir::undefined::refused_calls`).
#[test]
fn addresses_kept_of_passed_records_are_not_supported() {
    let options = match native::options() {
        Ok(o) => o,
        Err(why) => return eprintln!("Skipped: {why}."),
    };
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("address-kept-{}", std::process::id()));
    fs::create_dir_all(&work).unwrap();
    let source = work.join("kept.cbl");
    let lines = ["IDENTIFICATION DIVISION.", "PROGRAM-ID. KEPT1.", "ENVIRONMENT DIVISION.", "INPUT-OUTPUT SECTION.", "FILE-CONTROL.",
        "    SELECT F ASSIGN TO \"KEPT\" FILE STATUS IS S.", "DATA DIVISION.", "FILE SECTION.",
        "FD F RECORD VARYING FROM 1 TO 6 DEPENDING ON L.", "01 R PIC X(6).", "WORKING-STORAGE SECTION.", "01 S PIC XX.", "01 L PIC 9.",
        "PROCEDURE DIVISION.", "    CALL \"KEPT2\" USING R", "    STOP RUN.", "END PROGRAM KEPT1.",
        "IDENTIFICATION DIVISION.", "PROGRAM-ID. KEPT2.", "DATA DIVISION.", "WORKING-STORAGE SECTION.", "01 P USAGE POINTER.",
        "LINKAGE SECTION.", "01 K PIC X(3).", "PROCEDURE DIVISION USING K.", "    SET P TO ADDRESS OF K", "    GOBACK.", "END PROGRAM KEPT2."];
    fs::write(&source, lines.iter().map(|l| format!("       {l}\n")).collect::<String>()).unwrap();
    let program = work.join("kept");
    let o = cobaltite().arg("compile").args(options).args(["--dialect", "ibm"]).arg(&source).arg("-o").arg(&program).output().unwrap();
    assert_eq!(o.status.code(), Some(1), "{}", shown(&o));
    let errors = String::from_utf8_lossy(&o.stderr);
    let expected = "not supported when compiling: not supported: R is passed BY REFERENCE, and a program of the run takes the address of a LINKAGE item";
    assert!(errors.contains(expected), "{errors}");
    assert!(!program.exists());
    fs::remove_dir_all(&work).unwrap();
}

/// [MF] NOKEYCHECK (HRCDRHCDIR3Z): the compiled program refuses the READ which SORT USING does of a file whose record key is
/// another one, as READ and `run` do (tests/compile/nokeycheck-sort-mf.cbl), instead of ending with the 39 which only
/// KEYCHECK gives; the SORT of the file whose keys match is done first.
#[test]
fn sort_using_a_file_with_unchecked_keys_is_not_supported() {
    let options = match native::options() {
        Ok(o) => o,
        Err(why) => return eprintln!("Skipped: {why}."),
    };
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("nokeycheck-sort-{}", std::process::id()));
    fs::create_dir_all(&work).unwrap();
    let source = Path::new(PROGRAMS).join("nokeycheck-sort-mf.cbl");
    let program = work.join("nokeys");
    // The point URR055, refused at the default level and at the levels which would take a value, which it does not
    // record, with the text of the level asked: only the policy carried in the compiled metadata gives it.
    for (level, said) in [
        (&[][..], None),
        (&["--unspecified", "measured"][..], Some("measured was asked, but no source may be measured for MF; no level accepts it")),
        (&["--unspecified", "unguaranteed"][..], Some("unguaranteed was asked, but no choice is recorded; no level accepts it")),
    ] {
        let compiled = cobaltite().arg("compile").args(options).args(["--dialect", "MF"]).args(level).arg(&source).arg("-o").arg(&program).output().unwrap();
        assert!(compiled.status.success(), "{}", shown(&compiled));
        let executed = Command::new(&program).current_dir(&work).stdin(Stdio::null()).output().unwrap();
        let out = shown(&executed);
        assert!(String::from_utf8_lossy(&executed.stdout).starts_with("BBX\nAAX\nF1 SORTED\n"), "{out}");
        assert!(out.contains("of a record of the file F2 with NOKEYCHECK, which uses the record key without naming it"), "{out}");
        assert!(out.contains("URR055") && said.map_or(!out.contains(" was asked, but "), |s| out.contains(s)), "{level:?}: {out}");
        assert!(!out.contains("F2 SORTED") && !out.contains("status 39"), "{out}");
        assert_ne!(executed.status.code(), Some(0), "{out}");
    }
    fs::remove_dir_all(&work).unwrap();
}

/// SPZERO of Micro Focus (HRCDRHCDIR64): `run` takes spaces in numeric items of USAGE DISPLAY as zeros in the statements
/// compiled with it, which compiled code does not, so the program is refused (T0232).
#[test]
fn spzero_is_not_supported() {
    let options = match native::options() {
        Ok(o) => o,
        Err(why) => return eprintln!("Skipped: {why}."),
    };
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("spzero-{}", std::process::id()));
    fs::create_dir_all(&work).unwrap();
    let source = work.join("spzero.cbl");
    let lines = ["IDENTIFICATION DIVISION.", "PROGRAM-ID. SZ.", "DATA DIVISION.", "WORKING-STORAGE SECTION.", "01 N PIC 9(3).",
        "PROCEDURE DIVISION.", "    ADD 1 TO N", "    DISPLAY N", "    STOP RUN."];
    let text = "      $SET SPZERO\n".to_string() + &lines.iter().map(|l| format!("       {l}\n")).collect::<String>();
    fs::write(&source, text).unwrap();
    let program = work.join("spzero");
    let o = cobaltite().arg("compile").args(options).args(["--dialect", "MF"]).arg(&source).arg("-o").arg(&program).output().unwrap();
    assert_eq!(o.status.code(), Some(1), "{}", shown(&o));
    let errors = String::from_utf8_lossy(&o.stderr);
    assert!(errors.contains("not supported when compiling: SPZERO of Micro Focus, by which statements take spaces in numeric items of USAGE DISPLAY as zeros (HRCDRHCDIR64)"), "{errors}");
    assert!(!program.exists());
    fs::remove_dir_all(&work).unwrap();
}

/// A CALL which does not fit its call prototype, the point UCA030 (HRLHLHDPF602, HRLHLHCPRO01U905), is not compiled at the default and with
/// `measured`; with `unguaranteed` the program does what `run` does. What a CALL takes from its prototype in a compiled program is in
/// `call-prototypes-mf.cbl`.
#[test]
fn a_mismatch_with_a_prototype_is_not_compiled_uca030_hrlhlhdpf602() {
    let options = match native::options() {
        Ok(o) => o,
        Err(why) => return eprintln!("Skipped: {why}."),
    };
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("prototypes-{}", std::process::id()));
    fs::create_dir_all(&work).unwrap();
    let lines = ["PROGRAM-ID. S IS EXTERNAL.", "DATA DIVISION.", "LINKAGE SECTION.", "01 L PIC 9(4).", "PROCEDURE DIVISION USING L.", "END PROGRAM S.",
        "IDENTIFICATION DIVISION.", "PROGRAM-ID. M.", "DATA DIVISION.", "WORKING-STORAGE SECTION.", "01 X PIC X(4) VALUE \"0034\".",
        "PROCEDURE DIVISION.", "    DISPLAY \"start\"", "    CALL \"S\" USING X", "    STOP RUN.", "END PROGRAM M.",
        "IDENTIFICATION DIVISION.", "PROGRAM-ID. S.", "DATA DIVISION.", "LINKAGE SECTION.", "01 L PIC 9(4).", "PROCEDURE DIVISION USING L.", "    DISPLAY L", "    GOBACK.", "END PROGRAM S."];
    let (file, program) = (work.join("p.cbl"), work.join("p"));
    fs::write(&file, lines.iter().map(|l| format!("       {l}\n")).collect::<String>()).unwrap();
    let compile = |level: &str| cobaltite().arg("compile").args(options).args(["--dialect", "MF", "--unspecified", level]).arg(&file).arg("-o").arg(&program).output().unwrap();
    for level in ["refuse", "measured"] {
        let o = compile(level);
        let errors = String::from_utf8_lossy(&o.stderr);
        assert_eq!(o.status.code(), Some(1), "{level}: {}", shown(&o));
        assert!(errors.contains("the CALL of S does not fit its call prototype: X is not described as the parameter L") && errors.contains("(UCA030 unspecified.calls."), "{level}: {errors}");
        assert!(!program.exists(), "{level}");
    }
    let o = compile("UCA030=unguaranteed");
    assert_eq!(o.status.code(), Some(0), "{}", shown(&o));
    let ran = Command::new(&program).current_dir(&work).stdin(Stdio::null()).output().unwrap();
    assert_eq!((ran.status.code(), &*ran.stdout), (Some(0), &b"start\n0034\n"[..]), "{}", shown(&ran));
    fs::remove_dir_all(&work).unwrap();
}

/// The examples of docs/using/returning.md, the same in the three languages, show what its tables have: the subscript of the item after
/// RETURNING counts before the CALL (ANSI X3.23-1985, IV-18), and RETURN-CODE gets the number given back (HRLHLHPDF804).
#[test]
fn examples_of_the_guide_on_values_given_back_hrlhlhpdf804() {
    let pages = [include_str!("../../../docs/using/returning.md"), include_str!("../../../docs/zh/using/returning.md"), include_str!("../../../docs/ja/using/returning.md")];
    // Each source, and what the first row of the table after it shows.
    let examples = |page: &str| -> Vec<(String, String)> {
        let page = page.replace('\r', "");
        let blocks: Vec<&str> = page.split("```").collect();
        (1..blocks.len()).step_by(2).map(|i| (blocks[i].strip_prefix("cobol\n").unwrap().to_string(), blocks[i + 1].split("| --- | --- |\n").nth(1).unwrap().split('`').nth(1).unwrap().to_string())).collect()
    };
    let all = examples(pages[0]);
    // The last one ends with a message: `call_cases.rs` runs it.
    assert!(all.len() == 4 && all == examples(pages[1]) && all == examples(pages[2]), "{all:?}");
    let options = match native::options() {
        Ok(o) => o,
        Err(why) => return eprintln!("Skipped: {why}."),
    };
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("returning-guide-{}", std::process::id()));
    fs::create_dir_all(&work).unwrap();
    for (i, (source, expected)) in all[..3].iter().enumerate() {
        let (file, program) = (work.join(format!("e{i}.cbl")), work.join(format!("e{i}")));
        fs::write(&file, source).unwrap();
        let ran = cobaltite().args(["run", "--dialect", "MF"]).arg(&file).output().unwrap();
        let made = cobaltite().arg("compile").args(options).args(["--dialect", "MF"]).arg(&file).arg("-o").arg(&program).output().unwrap();
        assert!(made.status.success(), "{}", shown(&made));
        for o in [&ran, &Command::new(&program).output().unwrap()] {
            assert_eq!((o.status.code(), &*String::from_utf8_lossy(&o.stdout)), (Some(0), format!("{expected}\n").as_str()), "{}", shown(o));
        }
    }
    fs::remove_dir_all(&work).unwrap();
}

/// HRLHLHPDF804: after a CALL without GIVING, RETURN-CODE gets what the program gives back as by a MOVE. Characters which are no number, those
/// of a pointer or an address too, end the run with error 163, in `cobaltite run` and in a compiled program with the same words. With GIVING
/// of the CALL they are only copied. The numbers are in `compile/giving-moved-mf.cbl`.
#[test]
fn characters_given_back_to_return_code_need_a_number_hrlhlhpdf804() {
    let options = match native::options() {
        Ok(o) => o,
        Err(why) => return eprintln!("Skipped: {why}."),
    };
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("characters-given-{}", std::process::id()));
    fs::create_dir_all(&work).unwrap();
    let source = |call: &str, statement: &str| {
        let lines = ["IDENTIFICATION DIVISION.", "PROGRAM-ID. M.", "DATA DIVISION.", "WORKING-STORAGE SECTION.", "01 R PIC X(4).", "01 Q USAGE POINTER.", "PROCEDURE DIVISION.",
            "    DISPLAY \"start\"", &format!("    CALL \"S\" {call}"), "    DISPLAY \"back\"", "    MOVE 0 TO RETURN-CODE", "    STOP RUN.", "END PROGRAM M.",
            "IDENTIFICATION DIVISION.", "PROGRAM-ID. S.", "DATA DIVISION.", "WORKING-STORAGE SECTION.", "01 E PIC X(8) VALUE \"00120A00\".", "01 X PIC X(4) VALUE \"12  \".",
            "01 Z PIC XXBX VALUE \"12 3\".", "01 P USAGE POINTER.", "PROCEDURE DIVISION.", "    SET P TO NULL.", &format!("    {statement}."), "END PROGRAM S."];
        lines.iter().map(|l| format!("       {l}\n")).collect::<String>()
    };
    // The characters of an address are others in each run.
    let cases = [
        ("", "GOBACK GIVING E(4:4)", Some("E(4:4) does not have a valid number in it, but X\"32304130\" (error 163")),
        ("", "EXIT PROGRAM RETURNING E(4:4)", Some("E(4:4) does not have a valid number in it, but X\"32304130\" (error 163")),
        ("", "GOBACK GIVING X", Some("X does not have a valid number in it, but X\"31322020\" (error 163")),
        ("", "GOBACK GIVING Z", Some("Z does not have a valid number in it, but X\"31322033\" (error 163")),
        ("", "GOBACK GIVING P", Some("P does not have a valid number in it, but X\"00000000\" (error 163")),
        ("", "GOBACK GIVING ADDRESS OF X", Some("ADDRESS OF X does not have a valid number in it, but X\"")),
        ("GIVING R", "GOBACK GIVING E(4:4)", None),
        ("GIVING Q", "GOBACK GIVING P", None),
        // Only what is given back in this run counts.
        ("", "IF P = NULL GOBACK GIVING 7 ELSE GOBACK GIVING E(4:4) END-IF", None),
    ];
    let mut sources: Vec<_> = cases.iter().map(|(call, statement, expected)| (source(call, statement), *statement, *expected)).collect();
    // An object reference is no number either (calls-377).
    let object = "      $SET OOCTRL(+P)\n".to_string() + &source("", "GOBACK GIVING P").replace("01 P USAGE POINTER.", "01 P OBJECT REFERENCE.");
    sources.push((object, "GOBACK GIVING P, an object reference", Some("P does not have a valid number in it, but X\"00000000\" (error 163")));
    for (i, (text, statement, expected)) in sources.iter().enumerate() {
        let (file, program) = (work.join(format!("g{i}.cbl")), work.join(format!("g{i}")));
        fs::write(&file, text).unwrap();
        let o = cobaltite().arg("compile").args(options).args(["--dialect", "MF"]).arg(&file).arg("-o").arg(&program).output().unwrap();
        assert!(o.status.success(), "{statement}: {}", shown(&o));
        let compiled = Command::new(&program).stdin(Stdio::null()).output().unwrap();
        let run = cobaltite().args(["run", "--dialect", "MF"]).arg(&file).stdin(Stdio::null()).output().unwrap();
        for (way, o) in [("run", &run), ("compiled", &compiled)] {
            let (text, out) = (shown(o), String::from_utf8_lossy(&o.stdout));
            match expected {
                Some(message) => assert!(out == "start\n" && !o.status.success() && text.contains(message), "{way}: {statement}: {text}"),
                None => assert!(out == "start\nback\n" && o.status.success(), "{way}: {statement}: {text}"),
            }
        }
        assert_eq!(run.status.code(), compiled.status.code(), "{statement}");
    }
    fs::remove_dir_all(&work).unwrap();
}
