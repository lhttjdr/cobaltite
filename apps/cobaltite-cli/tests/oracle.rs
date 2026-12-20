//! Pro*COBOL with an Oracle Database: each program in `tests/oracle` does the same with `run`
//! and compiled, both with the database, and with `run` and the answers of `<name>.toml`
//! instead of it; and that is `<name>.out`. `<name>.args` has more options. A program without
//! `<name>.toml` is of what only the database decides, and with answers it has to be refused.
//! With `<name>.interpreter` the interpreter of PL/SQL executes the blocks beside the database
//! too, `run` and compiled, and that is `<name>.out` as well.
//!
//! The database is that of COBALTITE_ORACLE, a connect string such as
//! `//localhost:1521/FREEPDB1`, with the user COBALTITE and the password COBALTITE, as
//! `tools/oracle-test.sh` makes it. Without it the tests are ignored; that script runs them.
//! They need the cargo feature `oracle`, and for compiling also clang, as `tests/native` tells.

#![cfg(feature = "oracle")]

mod native;

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const PROGRAMS: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/oracle");

fn cobaltite() -> Command {
    Command::new(env!("CARGO_BIN_EXE_cobaltite"))
}

fn shown(o: &Output) -> String {
    format!("exit {:?}\n--- out\n{}--- errors\n{}", o.status.code(), String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr))
}

fn names() -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(PROGRAMS).unwrap().flatten().filter_map(|e| e.file_name().to_str()?.strip_suffix(".cbl").map(String::from)).collect();
    names.sort();
    names
}

fn args(name: &str) -> Vec<String> {
    let text = fs::read_to_string(Path::new(PROGRAMS).join(format!("{name}.args"))).unwrap_or_default();
    text.split_whitespace().map(String::from).collect()
}

/// A description of the input which has the database, for the program `name`: with what
/// `<name>.database` has before `[database]`, such as `environment` with NLS_LANG; with
/// `plsql = "interpreter"` if `interpreter`, so that the interpreter of PL/SQL executes the blocks.
/// Its kind has the major version 23, which CONNECT checks the server has.
fn with_database(work: &Path, name: &str, interpreter: bool) -> PathBuf {
    let at = std::env::var("COBALTITE_ORACLE").expect("COBALTITE_ORACLE is the connect string of the database");
    let more = fs::read_to_string(Path::new(PROGRAMS).join(format!("{name}.database"))).unwrap_or_default();
    let (file, plsql) = if interpreter { ("interpreter", "plsql = \"interpreter\"\n") } else { ("database", "") };
    let path = work.join(format!("{name}-{file}.toml"));
    fs::write(&path, format!("format = 1\n{more}\n[database]\nkind = \"oracle:23\"\nconnect = \"{at}\"\n{plsql}")).unwrap();
    path
}

#[test]
#[ignore = "needs an Oracle database: set COBALTITE_ORACLE, see tools/oracle-test.sh"]
fn with_the_database_and_with_the_answers() {
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("oracle-{}", std::process::id()));
    fs::create_dir_all(&work).unwrap();
    let options = native::options().unwrap_or_else(|why| panic!("{why}"));
    let mut wrong = Vec::new();
    let names = names();
    for name in &names {
        let source = Path::new(PROGRAMS).join(format!("{name}.cbl"));
        let database = with_database(&work, name, false);
        let expected = fs::read_to_string(Path::new(PROGRAMS).join(format!("{name}.out"))).unwrap_or_default();
        let run = |input: &Path| cobaltite().arg("run").arg("--input").arg(input).args(args(name)).arg(&source).current_dir(&work).output().unwrap();
        let answers = Path::new(PROGRAMS).join(format!("{name}.toml"));
        // Without `<name>.toml` the program is of what only the database decides: with answers
        // it is refused.
        let only_with_the_database = !answers.exists();
        let answered = if only_with_the_database {
            let none = work.join(format!("{name}-answers.toml"));
            fs::write(&none, "format = 1\nother-sql = { sqlcode = 0, row-count = 0 }\n").unwrap();
            let o = run(&none);
            if o.status.success() || !String::from_utf8_lossy(&o.stderr).contains("not supported without a database") {
                wrong.push(format!("{name} without the database is not refused:\n{}", shown(&o)));
            }
            None
        } else {
            Some(run(&answers))
        };
        let ran = run(&database);
        let program = work.join(name);
        let compiled = cobaltite().arg("compile").args(options).args(args(name)).arg(&source).arg("-o").arg(&program).output().unwrap();
        if !compiled.status.success() {
            wrong.push(format!("{name}: not compiled\n{}", shown(&compiled)));
            continue;
        }
        let executed = Command::new(&program).env("COBALTITE_INPUT", &database).current_dir(&work).output().unwrap();
        // With `<name>.interpreter` the interpreter of PL/SQL executes the blocks beside the
        // database as well, and does what the database does.
        let (interpreted_run, interpreted_compiled) = match Path::new(PROGRAMS).join(format!("{name}.interpreter")).exists() {
            true => {
                let interpreter = with_database(&work, name, true);
                let compiled = Command::new(&program).env("COBALTITE_INPUT", &interpreter).current_dir(&work).output().unwrap();
                (Some(run(&interpreter)), Some(compiled))
            }
            false => (None, None),
        };
        let all = [
            ("with the answers", answered.as_ref()),
            ("run with the database", Some(&ran)),
            ("compiled with the database", Some(&executed)),
            ("run with the interpreter of PL/SQL beside the database", interpreted_run.as_ref()),
            ("compiled with the interpreter of PL/SQL beside the database", interpreted_compiled.as_ref()),
        ];
        for (how, o) in all.into_iter().filter_map(|(how, o)| Some((how, o?))) {
            let o = shown(o);
            if o != format!("exit Some(0)\n--- out\n{expected}--- errors\n") {
                wrong.push(format!("{name} {how}:\n{o}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{} of {} programs differ from what they should do:\n{}", wrong.len(), names.len(), wrong.join("\n\n"));
    fs::remove_dir_all(&work).unwrap();
}

const REFUSED: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/oracle-refused");

/// What is refused with the database, as the manual does not tell what it does: each program in
/// `tests/oracle-refused` ends with a message which has the text of `<name>.why` in it, with
/// `run` and compiled, with the options of `<name>.args` if there is one.
#[test]
#[ignore = "needs an Oracle database: set COBALTITE_ORACLE, see tools/oracle-test.sh"]
fn refused_with_the_database() {
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("oracle-refused-{}", std::process::id()));
    fs::create_dir_all(&work).unwrap();
    let options = native::options().unwrap_or_else(|why| panic!("{why}"));
    let mut names: Vec<String> = fs::read_dir(REFUSED).unwrap().flatten().filter_map(|e| e.file_name().to_str()?.strip_suffix(".cbl").map(String::from)).collect();
    names.sort();
    let mut wrong = Vec::new();
    for name in &names {
        let source = Path::new(REFUSED).join(format!("{name}.cbl"));
        let why = fs::read_to_string(Path::new(REFUSED).join(format!("{name}.why"))).unwrap();
        let why = why.trim();
        let database = with_database(&work, name, false);
        // `<name>.args` for the options which cannot be in the program, such as TYPE_CODE (G 10-9).
        let more: Vec<String> = fs::read_to_string(Path::new(REFUSED).join(format!("{name}.args"))).unwrap_or_default().split_whitespace().map(String::from).collect();
        let ran = cobaltite().arg("run").arg("--input").arg(&database).args(["--dialect", "ibm", "--sql", "oracle"]).args(&more).arg(&source).current_dir(&work).output().unwrap();
        let program = work.join(name);
        let compiled = cobaltite().arg("compile").args(options).args(["--dialect", "ibm", "--sql", "oracle"]).args(&more).arg(&source).arg("-o").arg(&program).output().unwrap();
        if !compiled.status.success() {
            wrong.push(format!("{name}: not compiled\n{}", shown(&compiled)));
            continue;
        }
        let executed = Command::new(&program).env("COBALTITE_INPUT", &database).current_dir(&work).output().unwrap();
        for (how, o) in [("run", &ran), ("compiled", &executed)] {
            if o.status.success() || !String::from_utf8_lossy(&o.stderr).contains(why) {
                wrong.push(format!("{name} {how} is not refused with \"{why}\":\n{}", shown(o)));
            }
        }
    }
    assert!(wrong.is_empty(), "{} of {} programs are not refused as they should be:\n{}", wrong.len(), names.len(), wrong.join("\n\n"));
    fs::remove_dir_all(&work).unwrap();
}
