//! Pro*COBOL with an Oracle Database: each program in `tests/oracle` does the same with `run`
//! and compiled, both with the database, and with `run` and the answers of `<name>.toml`
//! instead of it; and that is `<name>.out`. `<name>.args` has more options. A program without
//! `<name>.toml` is of what only the database decides, and with answers it has to be refused.
//! With `<name>.interpreter` the interpreter of PL/SQL executes the blocks beside the database
//! too, `run` and compiled, and that is `<name>.out` as well. Translated to Java, each does the same
//! through JDBC, and sends the database what `run` sends it ([`in_java_with_the_database`]).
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
fn with_database(work: &Path, name: &str, interpreter: bool) -> PathBuf {
    let at = std::env::var("COBALTITE_ORACLE").expect("COBALTITE_ORACLE is the connect string of the database");
    let more = fs::read_to_string(Path::new(PROGRAMS).join(format!("{name}.database"))).unwrap_or_default();
    let (file, plsql) = if interpreter { ("interpreter", "plsql = \"interpreter\"\n") } else { ("database", "") };
    let path = work.join(format!("{name}-{file}.toml"));
    fs::write(&path, format!("format = 1\n{more}\n[database]\nkind = \"oracle\"\ndefault = \"{at}\"\n{plsql}")).unwrap();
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

/// The Oracle JDBC driver which the programs translated to Java run with: ojdbc11 from Maven Central,
/// under the Oracle Free Use Terms and Conditions (FUTC), the release of Oracle Free 23.26.4, which
/// the test downloads into the target folder and checks by its SHA-1 of Maven Central. Nothing of it
/// goes into the repository.
const OJDBC_VERSION: &str = "23.26.4.0.0";
const OJDBC_URL: &str = "https://repo1.maven.org/maven2/com/oracle/database/jdbc/ojdbc11/23.26.4.0.0/ojdbc11-23.26.4.0.0.jar";
const OJDBC_SHA1: &str = "109dbf464e05f2f1770ea05df582170f069c2d29";

/// The jar of [`OJDBC_URL`], downloaded once.
fn ojdbc() -> PathBuf {
    let jar = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("ojdbc11-{OJDBC_VERSION}.jar"));
    let sha1 = |p: &Path| {
        let o = Command::new("sha1sum").arg(p).output().expect("sha1sum is needed");
        String::from_utf8_lossy(&o.stdout).split_whitespace().next().unwrap_or_default().to_string()
    };
    if !jar.exists() || sha1(&jar) != OJDBC_SHA1 {
        let part = jar.with_extension("part");
        let got = Command::new("curl").args(["-fsSL", "-o"]).arg(&part).arg(OJDBC_URL).status().expect("curl is needed");
        assert!(got.success(), "{OJDBC_URL} could not be downloaded");
        assert_eq!(sha1(&part), OJDBC_SHA1, "{OJDBC_URL} is not the jar of Maven Central");
        fs::rename(&part, &jar).unwrap();
    }
    jar
}

/// What Java refuses of the programs, with why: the program, `translated`, `with the answers` or
/// `with the database`, and what the message has.
const REFUSED_IN_JAVA: &[(&str, &str, &str)] = &[
    // The non-ASCII data of these programs is not in the Java translation yet (docs/java.md).
    ("nls", "translated", "not supported in Java: characters other than ASCII in data"),
    ("varsend", "translated", "not supported in Java: characters other than ASCII in data"),
    // Its answers leave its blocks to the interpreter of PL/SQL, which is not in the Java runtime (#40).
    ("plsql", "with the answers", "as that interpreter is not in the Java runtime"),
    // TIMESTAMP and INTERVAL columns into characters: the JDBC driver writes them itself, not with the NLS
    // formats of the session as Oracle does for Pro*COBOL (Programmer's Guide 23, 4.12).
    ("datetime", "with the database", "not supported in Java: the column 2 of the type TIMESTAMP into characters"),
    // The JDBC driver gives NULL for an IN parameter of CALL, which keeps its value through OCI.
    ("call", "with the database", "not supported in Java: what CALL leaves in the bind variable 1"),
    // A CHARF host table, which Oracle refuses for a PL/SQL table of VARCHAR2 (Programmer's Guide 10.2,
    // 6-11, Table 6-1), but not as the JDBC driver binds it.
    ("calldemo-charf", "with the database", "not supported in Java: a host table of CHARF"),
    // A host table which a block only reads: the JDBC driver cannot give its elements back.
    ("calldemo", "with the database", "not supported in Java: what the block leaves in the host table of the bind variable 1"),
];

/// The log of the database with each ROWID, which is another one each time the tables are made
/// again, as `ROWID`: a string of JSON of 18 characters of base 64 (SQL Language Reference 23,
/// "ROWID Pseudocolumn"), or of `*` and base 64, as Oracle writes the universal ROWID of a row of an
/// index-organized table (SQL Language Reference 23, "UROWID Data Type").
fn without_rowids(log: &str) -> String {
    let mut out = String::with_capacity(log.len());
    let mut chars = log.chars();
    while let Some(c) = chars.next() {
        out.push(c);
        if c != '"' {
            continue;
        }
        let mut word = String::new();
        let mut escaped = false;
        for c in chars.by_ref() {
            if escaped {
                escaped = false;
            } else if c == '\\' {
                escaped = true;
            } else if c == '"' {
                break;
            }
            word.push(c);
        }
        let base64 = |s: &str| s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'+' || b == b'/');
        let is_rowid = (word.len() == 18 && base64(&word))
            || word.strip_prefix('*').is_some_and(|rest| !rest.is_empty() && base64(rest));
        out.push_str(if is_rowid { "ROWID" } else { &word });
        out.push('"');
    }
    out
}

/// The same programs translated to Java, whose runtime executes their statements through JDBC
/// (crates/cobaltite-java/src/CobolDatabase.java), with the Oracle JDBC driver of [`OJDBC_URL`]: each
/// does `<name>.out` with the database, and with the answers of `<name>.toml`, or without it is
/// refused with them. Where the JDBC driver does otherwise than ODPI-C, what Java does with the
/// database is `<name>.jdbc.out` (docs/java.md, "A database through JDBC"): the message of an error,
/// which JDBC writes "ORA-n: text\n\nhttps://..." where ODPI-C has "ORA-n: text\nHelp: https://...",
/// and the column of an error on the first line of a block of PL/SQL, which JDBC executes within one of
/// its own (`CobolDatabase.wrapped`). And what it asks of the database is what `run` asks of it through
/// ODPI-C: the texts, the values of the bind variables and the order, as both write them into their log
/// of the database (COBALTITE_DATABASE_LOG and cobaltite.database.log), with the ROWIDs, which are
/// other ones in each run. What Java refuses is [`REFUSED_IN_JAVA`]. Programs with `<name>.interpreter`
/// are run without the interpreter of PL/SQL, which is not in the Java runtime.
#[test]
#[ignore = "needs an Oracle database: set COBALTITE_ORACLE, see tools/oracle-test.sh"]
fn in_java_with_the_database() {
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("oracle-java-{}", std::process::id()));
    fs::create_dir_all(&work).unwrap();
    let jar = ojdbc();
    let separator = if cfg!(windows) { ";" } else { ":" };
    let mut wrong = Vec::new();
    let names = names();
    for (name, _, _) in REFUSED_IN_JAVA {
        assert!(names.iter().any(|n| n == name), "{name} of REFUSED_IN_JAVA is no program of tests/oracle");
    }
    let refused = |name: &str, how: &str| REFUSED_IN_JAVA.iter().find(|(n, h, _)| *n == name && *h == how).map(|(_, _, why)| *why);
    // A refusal as it should be, or what it should do.
    let check = |wrong: &mut Vec<String>, name: &str, how: &str, o: &Output, expected: &str| match refused(name, how) {
        Some(why) if o.status.success() || !String::from_utf8_lossy(&o.stderr).contains(why) => wrong.push(format!("{name} in Java {how} is not refused with \"{why}\":\n{}", shown(o))),
        Some(_) => {}
        None if shown(o) != format!("exit Some(0)\n--- out\n{expected}--- errors\n") => wrong.push(format!("{name} in Java {how}:\n{}", shown(o))),
        None => {}
    };
    for name in &names {
        let source = Path::new(PROGRAMS).join(format!("{name}.cbl"));
        let expected = fs::read_to_string(Path::new(PROGRAMS).join(format!("{name}.out"))).unwrap_or_default();
        let by_jdbc = fs::read_to_string(Path::new(PROGRAMS).join(format!("{name}.jdbc.out"))).ok();
        if by_jdbc.as_ref() == Some(&expected) {
            wrong.push(format!("{name}.jdbc.out is the same as {name}.out, and is not needed"));
        }
        let database = with_database(&work, name, false);
        let folder = work.join(format!("{name}-java"));
        let translated = cobaltite().arg("java").args(args(name)).arg(&source).arg("-o").arg(&folder).output().unwrap();
        if let Some(why) = refused(name, "translated") {
            if translated.status.success() || !String::from_utf8_lossy(&translated.stderr).contains(why) {
                wrong.push(format!("{name} is not refused in Java with \"{why}\":\n{}", shown(&translated)));
            }
            continue;
        }
        if !translated.status.success() {
            wrong.push(format!("{name}: not translated to Java\n{}", shown(&translated)));
            continue;
        }
        let sources: Vec<PathBuf> = fs::read_dir(&folder).unwrap().flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|e| e == "java")).collect();
        let main = sources.iter().find(|p| fs::read_to_string(p).unwrap().contains("public static void main(")).and_then(|p| p.file_stem()).map(|s| s.to_string_lossy().into_owned());
        let Some(main) = main else {
            wrong.push(format!("{name}: no class with main"));
            continue;
        };
        let made = Command::new("javac").args(["-encoding", "UTF-8", "-nowarn", "-d"]).arg(&folder).args(&sources).output().expect("javac has to be on the PATH");
        if !made.status.success() {
            wrong.push(format!("{name}: not compiled by javac\n{}", shown(&made)));
            continue;
        }
        let classpath = format!("{}{separator}{}", folder.display(), jar.display());
        let java = |input: &Path, log: Option<&Path>| {
            let mut c = Command::new("java");
            c.arg("-cp").arg(&classpath).arg(format!("-Dcobaltite.input={}", input.display()));
            if let Some(log) = log {
                c.arg(format!("-Dcobaltite.database.log={}", log.display()));
            }
            c.arg(&main).current_dir(&work).env_remove("COBALTITE_INPUT").output().unwrap()
        };
        let answers = Path::new(PROGRAMS).join(format!("{name}.toml"));
        if answers.exists() {
            check(&mut wrong, name, "with the answers", &java(&answers, None), &expected);
        } else {
            let none = work.join(format!("{name}-answers.toml"));
            fs::write(&none, "format = 1\nother-sql = { sqlcode = 0, row-count = 0 }\n").unwrap();
            let o = java(&none, None);
            if o.status.success() || !String::from_utf8_lossy(&o.stderr).contains("not supported without a database") {
                wrong.push(format!("{name} in Java without the database is not refused:\n{}", shown(&o)));
            }
        }
        let (ours, theirs) = (work.join(format!("{name}-odpi.log")), work.join(format!("{name}-jdbc.log")));
        let _ = (fs::remove_file(&ours), fs::remove_file(&theirs));
        let ran = cobaltite().arg("run").arg("--input").arg(&database).args(args(name)).arg(&source).current_dir(&work).env("COBALTITE_DATABASE_LOG", &ours).output().unwrap();
        let o = java(&database, Some(&theirs));
        check(&mut wrong, name, "with the database", &o, by_jdbc.as_deref().unwrap_or(&expected));
        let (sent, sent_by_java) = (fs::read_to_string(&ours).unwrap_or_default(), fs::read_to_string(&theirs).unwrap_or_default());
        let (sent, sent_by_java) = (without_rowids(&sent), without_rowids(&sent_by_java));
        // What a refused program sent is what it sent before it was refused.
        let compared = match refused(name, "with the database") {
            Some(_) => sent.lines().take(sent_by_java.lines().count()).eq(sent_by_java.lines()),
            None => sent == sent_by_java,
        };
        if ran.status.success() && !compared {
            let first = sent.lines().zip(sent_by_java.lines()).position(|(a, b)| a != b).unwrap_or_else(|| sent.lines().count().min(sent_by_java.lines().count()));
            let line = |t: &str| t.lines().nth(first).unwrap_or("(nothing)").to_string();
            wrong.push(format!("{name}: Java sends the database otherwise than ODPI-C, first in line {}:\n  ODPI-C {}\n  JDBC   {}", first + 1, line(&sent), line(&sent_by_java)));
        }
    }
    assert!(wrong.is_empty(), "{} of {} programs differ in Java:\n{}", wrong.len(), names.len(), wrong.join("\n\n"));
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
