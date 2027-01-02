//! Pro*COBOL with an Oracle Database: each program in `tests/oracle` does the same with `run`
//! and compiled, both with the database, and with `run` and the answers of `<name>.toml`
//! instead of it; and that is `<name>.out`. `<name>.args` has more options, and `<name>.err` what
//! `run` writes to standard error besides, if anything. A program without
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

mod jdbc;
mod native;
mod oracle_home;
mod parallel;
mod statements;

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::Mutex;

use jdbc::ojdbc;
use oracle_home::cobaltite;

const PROGRAMS: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/oracle");

fn shown(o: &Output) -> String {
    format!("exit {:?}\n--- out\n{}--- errors\n{}", o.status.code(), String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr))
}

fn names() -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(PROGRAMS).unwrap().flatten().filter_map(|e| e.file_name().to_str()?.strip_suffix(".cbl").map(String::from)).collect();
    names.sort();
    assert!(names.len() >= 140, "only {} programs in {PROGRAMS}", names.len());
    names
}

/// The tests which run the programs of `tests/oracle` make and drop the same tables (CBL_...) as
/// user COBALTITE, and `loop` and `tables` print the name of the schema in an error of the
/// database (COBALTITE.CBL_EMP_PK): they keep that user, and the tests which run the same
/// programs do not run at the same time. The other tests round them use other tables, or SCOTT,
/// and can.
static COBALTITE_PROGRAM_TABLES: Mutex<()> = Mutex::new(());

/// The programs together, where two of them make or use the same object of the database, and
/// alone otherwise. Every object the programs of `tests/oracle` make is named `CBL_...`, which
/// is what tells: two programs which have such a name in common do not run at the same time, as
/// they would drop each other's table.
fn programs_which_share_objects(folder: &Path, names: &[String]) -> Vec<Vec<String>> {
    fn root(parent: &mut [usize], mut i: usize) -> usize {
        while parent[i] != i {
            parent[i] = parent[parent[i]];
            i = parent[i];
        }
        i
    }
    let mut parent: Vec<usize> = (0..names.len()).collect();
    let mut first_by_object: BTreeMap<String, usize> = BTreeMap::new();
    for (i, name) in names.iter().enumerate() {
        for object in objects_named(&program_text(&folder.join(format!("{name}.cbl")))) {
            match first_by_object.get(&object) {
                Some(&j) => {
                    let (a, b) = (root(&mut parent, i), root(&mut parent, j));
                    parent[a] = b;
                }
                None => {
                    first_by_object.insert(object, i);
                }
            }
        }
    }
    let mut groups: BTreeMap<usize, Vec<String>> = BTreeMap::new();
    for (i, name) in names.iter().enumerate() {
        groups.entry(root(&mut parent, i)).or_default().push(name.clone());
    }
    let mut groups: Vec<Vec<String>> = groups.into_values().collect();
    // In the order of their first program.
    groups.sort_by_key(|g| names.iter().position(|n| n == &g[0]).unwrap_or(usize::MAX));
    groups
}

/// The text of a program, with U+FFFD where it is not UTF-8: some programs are in Shift_JIS, and
/// `read_to_string` gives an error for them, so that programs_which_share_objects saw no object
/// in them before.
fn program_text(path: &Path) -> String {
    String::from_utf8_lossy(&fs::read(path).unwrap()).into_owned()
}

/// The objects `CBL_...` which a text names, in capitals.
fn objects_named(text: &str) -> std::collections::BTreeSet<String> {
    text.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_')).map(str::to_ascii_uppercase).filter(|w| w.len() > "CBL_".len() && w.starts_with("CBL_")).collect()
}

/// `refused_with_the_database` does not hold [`COBALTITE_PROGRAM_TABLES`], so it runs at the same
/// time as the tests which run the programs of `tests/oracle` and the programs in this file: a
/// program of `tests/oracle-refused` has none of their objects. When one had (T0520: the table of
/// samecharset-table-interpreter was that of samecharset-table, which drops it), the other could
/// drop it between INSERT and SELECT, and the program ran to its end instead of being refused.
/// Needs no database.
#[test]
fn refused_programs_share_no_object_with_the_others() {
    let mut others = objects_named(&fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/oracle.rs")).unwrap());
    for name in names() {
        others.extend(objects_named(&program_text(&Path::new(PROGRAMS).join(format!("{name}.cbl")))));
    }
    let mut shared = Vec::new();
    for e in fs::read_dir(REFUSED).unwrap().flatten().filter(|e| e.path().extension().is_some_and(|x| x == "cbl")) {
        shared.extend(objects_named(&program_text(&e.path())).intersection(&others).map(|o| format!("{} names {o}", e.file_name().to_string_lossy())));
    }
    assert!(shared.is_empty(), "programs of tests/oracle-refused share objects with tests which run at the same time:\n{}", shared.join("\n"));
}

/// Does `work` for every program of the folder: the programs which share objects one after
/// another, the groups at the same time (up to `parallel::jobs()` threads), and gives what was
/// said about each program, in the order of `names`.
fn about_each_program(folder: &Path, names: &[String], work: impl Fn(&str) -> Vec<String> + Sync) -> Vec<String> {
    let groups = programs_which_share_objects(folder, names);
    let done: Vec<Vec<(String, Vec<String>)>> =
        parallel::each(&groups, || (), |_, group| group.iter().map(|name| (name.clone(), work(name))).collect());
    let mut said: BTreeMap<String, Vec<String>> = done.into_iter().flatten().collect();
    let mut all = Vec::new();
    for name in names {
        all.extend(said.remove(name).unwrap_or_default());
    }
    all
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
    // `<name>.database` beside the program, in `tests/oracle` or in `tests/oracle-refused`.
    let more = [PROGRAMS, REFUSED].iter().find_map(|dir| fs::read_to_string(Path::new(dir).join(format!("{name}.database"))).ok()).unwrap_or_default();
    let (file, plsql) = if interpreter { ("interpreter", "plsql = \"interpreter\"\n") } else { ("database", "") };
    let path = work.join(format!("{name}-{file}.toml"));
    fs::write(&path, format!("format = 1\n{more}\n[database]\nkind = \"oracle:23\"\nconnect = \"{at}\"\n{plsql}")).unwrap();
    path
}

/// What `run` writes to standard error with the program `name`, and the warnings of it, which compiled programs and Java write too.
fn notes_of(name: &str) -> (String, String) {
    let notes = fs::read_to_string(Path::new(PROGRAMS).join(format!("{name}.err"))).unwrap_or_default().replace("\r\n", "\n");
    let warnings = notes.lines().filter(|l| l.starts_with("warning: ")).map(|l| format!("{l}\n")).collect();
    (notes, warnings)
}

/// What `with_the_database_and_with_the_answers` says of the program `name`, if anything.
fn with_the_database_one(name: &str, work: &Path, options: &[String]) -> Vec<String> {
    let mut wrong = Vec::new();
    let source = Path::new(PROGRAMS).join(format!("{name}.cbl"));
    let database = with_database(work, name, false);
    let expected = fs::read_to_string(Path::new(PROGRAMS).join(format!("{name}.out"))).unwrap_or_default();
    let run = |input: &Path| cobaltite().arg("run").arg("--input").arg(input).args(args(name)).arg(&source).current_dir(work).output().unwrap();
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
        return wrong;
    }
    let executed = Command::new(&program).env("COBALTITE_INPUT", &database).current_dir(work).output().unwrap();
    // With `<name>.interpreter` the interpreter of PL/SQL executes the blocks beside the
    // database as well, and does what the database does.
    let (interpreted_run, interpreted_compiled) = match Path::new(PROGRAMS).join(format!("{name}.interpreter")).exists() {
        true => {
            let interpreter = with_database(work, name, true);
            let compiled = Command::new(&program).env("COBALTITE_INPUT", &interpreter).current_dir(work).output().unwrap();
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
    // With `<name>.err` that is what `run` writes to standard error besides, such as the note of
    // the rules which are only assumed; compiled programs write its warnings only.
    let (notes, warnings) = notes_of(name);
    for (how, o) in all.into_iter().filter_map(|(how, o)| Some((how, o?))) {
        let o = shown(o);
        let errors = if how.starts_with("compiled") { &warnings } else { &notes };
        if o != format!("exit Some(0)\n--- out\n{expected}--- errors\n{errors}") {
            wrong.push(format!("{name} {how}:\n{o}"));
        }
    }
    wrong
}

#[test]
#[ignore = "needs an Oracle database: set COBALTITE_ORACLE, see tools/oracle-test.sh"]
fn with_the_database_and_with_the_answers() {
    let _serially = COBALTITE_PROGRAM_TABLES.lock().unwrap_or_else(|e| e.into_inner());
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("oracle-{}", std::process::id()));
    fs::create_dir_all(&work).unwrap();
    let options = native::options().unwrap_or_else(|why| panic!("{why}"));
    let names = names();
    // A program at a time before; now the programs which share no table at once, each with its
    // own files, and the messages in the order of the names as before.
    let wrong = about_each_program(Path::new(PROGRAMS), &names, |name| with_the_database_one(name, &work, options));
    assert!(wrong.is_empty(), "{} of {} programs differ from what they should do:\n{}", wrong.len(), names.len(), wrong.join("\n\n"));
    fs::remove_dir_all(&work).unwrap();
}

/// What Java refuses of the programs, with why: the program, `translated`, `with the answers` or
/// `with the database`, and what the message has.
const REFUSED_IN_JAVA: &[(&str, &str, &str)] = &[
    // Its answers leave its blocks to the interpreter of PL/SQL, plsql = "interpreter", which is not in the Java runtime (T0007).
    ("plsql", "with the answers", "as the interpreter of PL/SQL is not in the Java runtime"),
    // The same.
    ("stored", "with the answers", "as the interpreter of PL/SQL is not in the Java runtime"),
    // Its SQL is in the stored subprograms and packages, which the interpreter keeps: not in Java with the answers.
    ("storedsql", "with the answers", "as the interpreter of PL/SQL is not in the Java runtime"),
    // Its overloads are of the interpreter of PL/SQL: not in Java with the answers.
    ("overload", "with the answers", "as the interpreter of PL/SQL is not in the Java runtime"),
    // The same.
    ("hosttab", "with the answers", "as the interpreter of PL/SQL is not in the Java runtime"),
    // TIMESTAMP and INTERVAL columns into characters: the JDBC driver writes them itself, not with the NLS
    // formats of the session as Oracle does for Pro*COBOL (Programmer's Guide 23, 4.12).
    ("datetime", "with the database", "not supported in Java: the column 2 of the type TIMESTAMP into characters"),
    // A CHARF host table as the argument of a routine, which Oracle refuses for a PL/SQL table of VARCHAR2 (Programmer's Guide 10.2,
    // 6-11, Table 6-1), but not as the JDBC driver binds it.
    ("calldemo-charf", "with the database", "not supported in Java: a host table of CHARF"),
    // Host tables of locators of LOBs are not in the Java runtime yet (docs/translation/java.md).
    ("lobtab", "with the database", "host tables of locators of LOBs"),
    // NCHAR and NVARCHAR2 in DESCRIBE OUTPUT: JDBC gives no size in bytes for OCTET_LENGTH (docs/translation/java.md).
    ("ansinat", "with the database", "whose OCTET_LENGTH in bytes"),
    // A CHARF of more than 32766 characters, which the JDBC driver does not take by setFixedCHAR (ORA-17157,
    // `the_text_binds_of_the_jdbc_driver_ora_17157`), refused before it is bound; with the answers Java does what run does
    // (docs/translation/java.md, T0544, T0551).
    ("indminus2-long", "with the database", "not supported in Java yet: the CHARF text of the bind variable 1 has 32768 characters"),
    // CALL "SQLROWIDGET" after DELETE: OCI gives the ROWID of the last row deleted (OCI_ATTR_ROWID); the JDBC
    // driver gives no key for DELETE (docs/translation/java.md, "A database through JDBC").
    ("rowidget-delete", "with the database", "as the JDBC driver gives the ROWID only after INSERT ... VALUES and UPDATE"),
    // The default runtime context of CALL "SQLROWIDGET", 0 BY VALUE or a null address (G 10.2, 4-27):
    // `CobolSql.sqllib` is not told how an argument is passed yet.
    ("rowidget-default", "translated", "CALL \"SQLROWIDGET\" with the runtime context BY VALUE"),
    // At a database of the set of NLS_LANG, ODPI-C gives the bytes of a CLOB, the JDBC driver only its characters
    // (getString, and LOB READ): U+FFFD, which TO_CLOB made of X'FF', is refused (GUID-372A5104,
    // docs/evidence/sql.md#jdbc-bytes).
    ("samecharset-clob", "with the database", "so that the bytes are not known"),
    ("samecharset-lobread", "with the database", "so that the bytes are not known"),
    // The same for the elements of a PL/SQL table which a block gives back: OCI gives their bytes, the JDBC
    // driver their characters (getPlsqlIndexTable), and U+FFFD of X'FF' is refused (`tableTexts`).
    ("samecharset-table", "with the database", "so that the bytes are not known"),
    // LOB WRITE sends the bytes of the buffer (12.2, 4-33), X'FF' too, but the JDBC driver takes a CLOB only as characters
    // (Clob.setString, GUID-CFA6BCB6): refused where the bytes are no characters (T0323).
    ("samecharset-lobwrite", "with the database", "which the JDBC driver takes only as characters"),
    // A first byte of JA16SJIS alone (X'82' in PIC X(1)), which Oracle makes NULL (measured through OCI, T0335): Java sends characters,
    // and refuses these as the interpreter of PL/SQL does (`CobolSql.sjisLeadWithoutTrail`, T0337). sjisend, sjislead and sjispad pass.
    ("sjiscut", "with the database", "is a first byte of a character alone, which Oracle converts to no character"),
    // A static CALL whose OUT parameter goes into a CHARF host variable: `run` binds it as a CHAR of its bytes (Pro*COBOL Programmer's Guide
    // 19c, 4.1.2.2 GUID-C6E97CC3, 6.1.3.2 GUID-EDB24807; T0387), for which the JDBC driver has no bind (`CobolDatabase.refuseCharfGiven`).
    // A block has it in a CHAR of its own.
    ("call-charf", "with the database", "not supported in Java yet: the CHARF host variable of the bind variable 1, to which CALL may give a value"),
];

/// The same programs translated to Java, whose runtime executes their statements through JDBC
/// (crates/cobaltite-java/src/CobolDatabase.java), with the Oracle JDBC driver of [`jdbc::OJDBC_URL`]: each
/// does `<name>.out` with the database, and with the answers of `<name>.toml`, or without it is
/// refused with them. Where the JDBC driver does otherwise than ODPI-C, what Java does with the
/// database is `<name>.jdbc.out` (docs/translation/java.md, "A database through JDBC"): the message of an error,
/// which JDBC writes "ORA-n: text\n\nhttps://..." where ODPI-C has "ORA-n: text\nHelp: https://...",
/// and the column of an error on the first line of a block of PL/SQL, which JDBC executes within one of
/// its own (`CobolDatabase.wrapped`). And what it asks of the database is what `run` asks of it through
/// ODPI-C: the texts, the values of the bind variables and the order, as both write them into their log
/// of the database (COBALTITE_DATABASE_LOG and cobaltite.database.log), with the ROWIDs, which are
/// other ones in each run. What Java refuses is [`REFUSED_IN_JAVA`]. Programs with `<name>.interpreter`
/// are run without the interpreter of PL/SQL, which is not in the Java runtime.
/// What Java refuses of the program `name`, `translated` or `with the database`, if anything.
fn refused_in_java(name: &str, how: &str) -> Option<&'static str> {
    REFUSED_IN_JAVA.iter().find(|(n, h, _)| *n == name && *h == how).map(|(_, _, why)| *why)
}

/// What `in_java_with_the_database` says of the program `name`, if anything.
fn in_java_one(name: &str, work: &Path, jar: &Path, separator: &str) -> Vec<String> {
    let mut wrong = Vec::new();
    let source = Path::new(PROGRAMS).join(format!("{name}.cbl"));
    let expected = fs::read_to_string(Path::new(PROGRAMS).join(format!("{name}.out"))).unwrap_or_default();
    let by_jdbc = fs::read_to_string(Path::new(PROGRAMS).join(format!("{name}.jdbc.out"))).ok();
    if by_jdbc.as_ref() == Some(&expected) {
        wrong.push(format!("{name}.jdbc.out is the same as {name}.out, and is not needed"));
    }
    let database = with_database(work, name, false);
    let folder = work.join(format!("{name}-java"));
    let translated = cobaltite().arg("java").args(args(name)).arg(&source).arg("-o").arg(&folder).output().unwrap();
    if let Some(why) = refused_in_java(name, "translated") {
        if translated.status.success() || !String::from_utf8_lossy(&translated.stderr).contains(why) {
            wrong.push(format!("{name} is not refused in Java with \"{why}\":\n{}", shown(&translated)));
        }
        return wrong;
    }
    if !translated.status.success() {
        wrong.push(format!("{name}: not translated to Java\n{}", shown(&translated)));
        return wrong;
    }
    let sources: Vec<PathBuf> = fs::read_dir(&folder).unwrap().flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|e| e == "java")).collect();
    let main = sources.iter().find(|p| fs::read_to_string(p).unwrap().contains("public static void main(")).and_then(|p| p.file_stem()).map(|s| s.to_string_lossy().into_owned());
    let Some(main) = main else {
        wrong.push(format!("{name}: no class with main"));
        return wrong;
    };
    let made = Command::new("javac").args(["-J-XX:-UsePerfData", "-encoding", "UTF-8", "-nowarn", "-d"]).arg(&folder).args(&sources).output().expect("javac has to be on the PATH");
    if !made.status.success() {
        wrong.push(format!("{name}: not compiled by javac\n{}", shown(&made)));
        return wrong;
    }
    let classpath = format!("{}{separator}{}", folder.display(), jar.display());
    let java = |input: &Path, log: Option<&Path>| {
        let mut c = Command::new("java");
        c.arg("-XX:-UsePerfData").arg("-cp").arg(&classpath).arg(format!("-Dcobaltite.input={}", input.display()));
        if let Some(log) = log {
            c.arg(format!("-Dcobaltite.database.log={}", log.display()));
        }
        c.arg(&main).current_dir(work).env_remove("COBALTITE_INPUT").output().unwrap()
    };
    // A refusal as it should be, or what it should do.
    let check = |wrong: &mut Vec<String>, name: &str, how: &str, o: &Output, expected: &str| match refused_in_java(name, how) {
        Some(why) if o.status.success() || !String::from_utf8_lossy(&o.stderr).contains(why) => wrong.push(format!("{name} in Java {how} is not refused with \"{why}\":\n{}", shown(o))),
        Some(_) => {}
        None if shown(o) != format!("exit Some(0)\n--- out\n{expected}--- errors\n{}", notes_of(name).1) => wrong.push(format!("{name} in Java {how}:\n{}", shown(o))),
        None => {}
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
    let ran = cobaltite().arg("run").arg("--input").arg(&database).args(args(name)).arg(&source).current_dir(work).env("COBALTITE_DATABASE_LOG", &ours).output().unwrap();
    let o = java(&database, Some(&theirs));
    check(&mut wrong, name, "with the database", &o, by_jdbc.as_deref().unwrap_or(&expected));
    let (sent, sent_by_java) = (fs::read_to_string(&ours).unwrap_or_default(), fs::read_to_string(&theirs).unwrap_or_default());
    let (sent, sent_by_java) = (jdbc::without_rowids(&sent), jdbc::without_rowids(&sent_by_java));
    // What a refused program sent is what it sent before it was refused.
    let compared = match refused_in_java(name, "with the database") {
        Some(_) => sent.lines().take(sent_by_java.lines().count()).eq(sent_by_java.lines()),
        None => sent == sent_by_java,
    };
    if ran.status.success() && !compared {
        let first = sent.lines().zip(sent_by_java.lines()).position(|(a, b)| a != b).unwrap_or_else(|| sent.lines().count().min(sent_by_java.lines().count()));
        let line = |t: &str| t.lines().nth(first).unwrap_or("(nothing)").to_string();
        wrong.push(format!("{name}: Java sends the database otherwise than ODPI-C, first in line {}:\n  ODPI-C {}\n  JDBC   {}", first + 1, line(&sent), line(&sent_by_java)));
    }
    wrong
}

#[test]
#[ignore = "needs an Oracle database: set COBALTITE_ORACLE, see tools/oracle-test.sh"]
fn in_java_with_the_database() {
    let _serially = COBALTITE_PROGRAM_TABLES.lock().unwrap_or_else(|e| e.into_inner());
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("oracle-java-{}", std::process::id()));
    fs::create_dir_all(&work).unwrap();
    let jar = ojdbc();
    let separator = if cfg!(windows) { ";" } else { ":" };
    let names = names();
    for (name, _, _) in REFUSED_IN_JAVA {
        assert!(names.iter().any(|n| n == name), "{name} of REFUSED_IN_JAVA is no program of tests/oracle");
    }
    // A program at a time before; now the programs which share no table at once, each with its
    // own files, and the messages in the order of the names as before.
    let wrong = about_each_program(Path::new(PROGRAMS), &names, |name| in_java_one(name, &work, &jar, separator));
    assert!(wrong.is_empty(), "{} of {} programs differ in Java:\n{}", wrong.len(), names.len(), wrong.join("\n\n"));
    fs::remove_dir_all(&work).unwrap();
}

const REFUSED: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/oracle-refused");

/// What is refused with the database, as the manual does not tell what it does: each program in
/// `tests/oracle-refused` ends with a message which has the text of `<name>.why` in it, with
/// `run` and compiled, with the options of `<name>.args` if there is one, and with
/// `plsql = "interpreter"` if there is `<name>.interpreter`.
/// What `refused_with_the_database` says of the program `name`, if anything.
fn refused_one(name: &str, work: &Path, options: &[String]) -> Vec<String> {
    let mut wrong = Vec::new();
    let source = Path::new(REFUSED).join(format!("{name}.cbl"));
    let why = fs::read_to_string(Path::new(REFUSED).join(format!("{name}.why"))).unwrap();
    let why = why.trim();
    let database = with_database(work, name, Path::new(REFUSED).join(format!("{name}.interpreter")).exists());
    // `<name>.args` for the options which cannot be in the program, such as TYPE_CODE (G 10-9).
    let more: Vec<String> = fs::read_to_string(Path::new(REFUSED).join(format!("{name}.args"))).unwrap_or_default().split_whitespace().map(String::from).collect();
    if REFUSED_BEFORE_THE_RUN.contains(&name) {
        let command = |command: &str| {
            let mut c = cobaltite();
            c.arg(command).args(["--dialect", "ibm", "--sql", "oracle"]).args(&more).current_dir(work);
            c
        };
        for (how, o) in [
            ("run", command("run").arg("--input").arg(&database).arg(&source).output().unwrap()),
            ("compile", command("compile").args(options).arg(&source).arg("-o").arg(work.join(name)).output().unwrap()),
            ("java", command("java").arg(&source).arg("-o").arg(work.join(format!("{name}-java"))).output().unwrap()),
        ] {
            if o.status.success() || !o.stdout.is_empty() || !String::from_utf8_lossy(&o.stderr).contains(why) {
                wrong.push(format!("{name}: {how} does not refuse it with \"{why}\":\n{}", shown(&o)));
            }
        }
        return wrong;
    }
    let ran = cobaltite().arg("run").arg("--input").arg(&database).args(["--dialect", "ibm", "--sql", "oracle"]).args(&more).arg(&source).current_dir(work).output().unwrap();
    let program = work.join(name);
    let compiled = cobaltite().arg("compile").args(options).args(["--dialect", "ibm", "--sql", "oracle"]).args(&more).arg(&source).arg("-o").arg(&program).output().unwrap();
    if !compiled.status.success() {
        wrong.push(format!("{name}: not compiled\n{}", shown(&compiled)));
        return wrong;
    }
    let executed = Command::new(&program).env("COBALTITE_INPUT", &database).current_dir(work).output().unwrap();
    let in_java = REFUSED_ALSO_IN_JAVA.contains(&name).then(|| refused_in_java_one(name, &source, &more, &database, work));
    if let Some(Err(why)) = &in_java {
        wrong.push(format!("{name} in Java: {why}"));
    }
    let in_java = in_java.and_then(Result::ok);
    for (how, o) in [("run", Some(&ran)), ("compiled", Some(&executed)), ("in Java", in_java.as_ref())] {
        let Some(o) = o else { continue };
        if o.status.success() || !String::from_utf8_lossy(&o.stderr).contains(why) {
            wrong.push(format!("{name} {how} is not refused with \"{why}\":\n{}", shown(o)));
        }
    }
    wrong
}

/// The programs of `tests/oracle-refused` which `run`, `compile` and `java` refuse when they read them: a form of the host variables
/// which the Programmer's Guide 10.2 does not allow (4-13, 4-16, 7-3, 7-13).
const REFUSED_BEFORE_THE_RUN: &[&str] = &["phv019", "phv039", "phv040", "phv129", "phv131"];

/// The programs of `tests/oracle-refused` which are refused in Java as well, through JDBC, as the
/// Java runtime has the same rule (`CobolSql.java`).
const REFUSED_ALSO_IN_JAVA: &[&str] = &[
    "columns-fewer",
    "fetch-after-no-number",
    "fetch-after-too-large",
    "lob-write-first-twice",
    "lob-write-next-no-first",
    "lob-write-next-offset",
    "long-comp1",
    "long-comp2",
    "long-number",
    "long-picx",
    "long-second",
    "long-second-row",
    "long-sqlda-decimal",
    "long-varchar",
    "long-varnum",
    "negative-unsigned",
    "picn-clob",
    "picn-descriptor-char",
    "picn-descriptor-mixed",
    "picn-fetch-mixed",
    "picn-longraw",
    "picn-table-block",
    "picn-variable",
    "picn-variable-clob",
    "picn-variable-mixed",
    "raw-block",
    "raw-block-longer",
    "raw-block-rest",
    "raw-block-shorter",
    "raw-descriptor-mixed",
    "raw-fetch-mixed",
    "raw-shorter",
    "raw-shorter-text",
    "raw-table-block",
    "raw-variable-later",
    "raw-variable-mixed",
    "sqltext-other-set",
    "sqlwarn-group-insert",
    "sqlwarn-no-where",
    "sqlwarn-release-8",
    "text-block-warned",
    "text-number-double",
    "text-number-form",
    "text-number-message",
    "text-number-type",
    "twocodes",
    "twocodes2",
    "unsafe-null-exit",
    "unsafe-null-picx",
    "varraw-rest",
];

/// The program translated to Java and run with the database: what it did, or why it did not run.
fn refused_in_java_one(name: &str, source: &Path, args: &[String], database: &Path, work: &Path) -> Result<Output, String> {
    java_one_logged(name, source, args, database, work, None)
}

/// [`refused_in_java_one`], with the log of the database (`cobaltite.database.log`) into `log`.
fn java_one_logged(name: &str, source: &Path, args: &[String], database: &Path, work: &Path, log: Option<&Path>) -> Result<Output, String> {
    java_one_with(name, source, args, database, work, log, &[ojdbc()])
}

/// `java_one_logged` with the jars `jars` of the driver.
fn java_one_with(name: &str, source: &Path, args: &[String], database: &Path, work: &Path, log: Option<&Path>, jars: &[PathBuf]) -> Result<Output, String> {
    java_command(name, source, args, database, work, log, jars).map(|mut java| java.output().unwrap())
}

/// The command which runs the translated program.
fn java_command(name: &str, source: &Path, args: &[String], database: &Path, work: &Path, log: Option<&Path>, jars: &[PathBuf]) -> Result<Command, String> {
    let folder = work.join(format!("{name}-java"));
    let translated = cobaltite().arg("java").args(["--dialect", "ibm", "--sql", "oracle"]).args(args).arg(source).arg("-o").arg(&folder).output().unwrap();
    if !translated.status.success() {
        return Err(format!("not translated\n{}", shown(&translated)));
    }
    let sources: Vec<PathBuf> = fs::read_dir(&folder).unwrap().flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|e| e == "java")).collect();
    // Each program has a main: the first of the source is started, as `run` does.
    let mains: Vec<String> = sources.iter().filter(|p| fs::read_to_string(p).unwrap().contains("public static void main(")).filter_map(|p| p.file_stem()).map(|s| s.to_string_lossy().into_owned()).collect();
    let plain = |s: &str| s.chars().filter(char::is_ascii_alphanumeric).collect::<String>().to_ascii_uppercase();
    let text = String::from_utf8_lossy(&fs::read(source).unwrap()).to_ascii_uppercase();
    let first = text.split_once("PROGRAM-ID.").and_then(|(_, rest)| rest.split_whitespace().next()).map(plain);
    let main = match &mains[..] {
        [] => return Err("no class with main".to_string()),
        [one] => one.clone(),
        several => several.iter().find(|m| Some(plain(m)) == first).cloned().ok_or_else(|| format!("which class is the first program, {first:?}, of {several:?}"))?,
    };
    let made = Command::new("javac").args(["-J-XX:-UsePerfData", "-encoding", "UTF-8", "-nowarn", "-d"]).arg(&folder).args(&sources).output().expect("javac has to be on the PATH");
    if !made.status.success() {
        return Err(format!("not compiled by javac\n{}", shown(&made)));
    }
    let separator = if cfg!(windows) { ";" } else { ":" };
    let classpath = std::iter::once(&folder).chain(jars).map(|p| p.display().to_string()).collect::<Vec<_>>().join(separator);
    let mut java = Command::new("java");
    java.arg("-XX:-UsePerfData").arg("-cp").arg(&classpath).arg(format!("-Dcobaltite.input={}", database.display()));
    if let Some(log) = log {
        java.arg(format!("-Dcobaltite.database.log={}", log.display()));
    }
    java.arg(&main).current_dir(work).env_remove("COBALTITE_INPUT");
    Ok(java)
}

/// USQ006 to USQ008 (T0380): LOB OPEN of a BFILE or a LOB which is open already, and READ or LOAD FROM
/// FILE of a BFILE which its locator did not open, which the Pro*COBOL Programmer's Guide 10.2 does
/// not settle (13-14, 13-16). With the database each is what Oracle Database Free does, which is the
/// measurement of `unspecified/sql.toml`: ORA-22289 for READ (FILEREAD) and LOAD (LOADFROMFILE), no
/// error for the second OPEN of a BFILE, which stays open until one CLOSE, and ORA-22293 for the
/// second OPEN of a CLOB, which stays open. With the answers each is refused by default, and
/// `measured` does the same as the database, `run` and Java alike, with a warning for each point.
/// The first line of SQLERRMC is shown: a block of DBMS_LOB adds the lines of ORA-06512 after it.
/// Then the errors which DBMS_LOB documents (T0471, T0481): ORA-21560 for LOAD and COPY of an amount of 0 and
/// ORA-22289 for FILE CLOSE ALL with no BFILE open (13-4; DBMS_LOB GUID-25F5EE35, GUID-092C14BA, GUID-027FBE8C).
#[test]
#[ignore = "needs an Oracle database: set COBALTITE_ORACLE, see tools/oracle-test.sh"]
fn lob_points_measured_usq006_usq007_usq008() {
    let _tables = COBALTITE_PROGRAM_TABLES.lock().unwrap_or_else(|e| e.into_inner());
    let at = std::env::var("COBALTITE_ORACLE").expect("COBALTITE_ORACLE is the connect string of the database");
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("oracle-lob-points-{}", std::process::id()));
    fs::create_dir_all(&work).unwrap();
    let data = [
        "01 SQLCA.",
        "   05 SQLCAID PIC X(8).",
        "   05 SQLCABC PIC S9(9) COMP-5.",
        "   05 SQLCODE PIC S9(9) COMP-5.",
        "   05 SQLERRM.",
        "      49 SQLERRML PIC S9(4) COMP-5.",
        "      49 SQLERRMC PIC X(70).",
        "   05 SQLERRP PIC X(8).",
        "   05 SQLERRD OCCURS 6 TIMES PIC S9(9) COMP-5.",
        "   05 SQLWARN PIC X(8).",
        "   05 SQLEXT PIC X(8).",
        "01 USR PIC X(10) VALUE \"COBALTITE\".",
        "01 PWD PIC X(10) VALUE \"COBALTITE\".",
        "01 DIR PIC X(20) VALUE \"CBL_LOB_DIR\".",
        "01 FNAME PIC X(20) VALUE \"image.gif\".",
        "01 BF SQL-BFILE.",
        "01 CL SQL-CLOB.",
        "01 BL SQL-BLOB.",
        "01 FNAME2 PIC X(20) VALUE \"nosuch.gif\".",
        "01 BF2 SQL-BFILE.",
        "01 CL2 SQL-CLOB.",
        "01 AMT PIC S9(9) COMP.",
        "01 N PIC S9(9) COMP.",
        "01 OFF PIC S9(9) COMP.",
        "01 SHOWN PIC -(8)9.",
        "01 BUF PIC X(10).",
        "01 MSG PIC X(70).",
    ];
    let procedure = [
        "EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.",
        "EXEC SQL DROP TABLE CBL_LP END-EXEC.",
        "EXEC SQL CREATE TABLE CBL_LP (K NUMBER(4), C CLOB, B BLOB)",
        "END-EXEC.",
        "EXEC SQL INSERT INTO CBL_LP VALUES (1, 'HELLO', EMPTY_BLOB())",
        "END-EXEC.",
        "EXEC SQL ALLOCATE :BF END-EXEC.",
        "EXEC SQL ALLOCATE :CL END-EXEC.",
        "EXEC SQL ALLOCATE :BL END-EXEC.",
        "EXEC SQL LOB FILE SET :BF DIRECTORY = :DIR, FILENAME = :FNAME",
        "END-EXEC.",
        "EXEC SQL SELECT C, B INTO :CL, :BL FROM CBL_LP WHERE K = 1",
        "  FOR UPDATE END-EXEC.",
        "MOVE 3 TO AMT. MOVE \"XXXXX\" TO BUF.",
        "EXEC SQL LOB READ :AMT FROM :BF INTO :BUF END-EXEC.",
        "PERFORM SHOW-CODE. MOVE AMT TO SHOWN. DISPLAY BUF SHOWN.",
        "EXEC SQL LOB LOAD :AMT FROM FILE :BF INTO :BL END-EXEC.",
        "PERFORM SHOW-CODE.",
        "MOVE 20 TO OFF.",
        "EXEC SQL LOB READ :AMT FROM :BF AT :OFF INTO :BUF END-EXEC.",
        "PERFORM SHOW-CODE. MOVE AMT TO SHOWN. DISPLAY BUF SHOWN.",
        "EXEC SQL LOB LOAD :AMT FROM FILE :BF AT :OFF INTO :BL",
        "  END-EXEC.",
        "PERFORM SHOW-CODE.",
        "EXEC SQL LOB OPEN :BF READ ONLY END-EXEC.",
        "EXEC SQL LOB OPEN :BF READ ONLY END-EXEC.",
        "PERFORM SHOW-CODE.",
        "EXEC SQL LOB DESCRIBE :BF GET ISOPEN INTO :N END-EXEC.",
        "MOVE N TO SHOWN. DISPLAY \"ISOPEN\" SHOWN.",
        "MOVE SPACES TO BUF.",
        "EXEC SQL LOB READ :AMT FROM :BF INTO :BUF END-EXEC.",
        "PERFORM SHOW-CODE. DISPLAY BUF.",
        "EXEC SQL LOB CLOSE :BF END-EXEC.",
        "EXEC SQL LOB DESCRIBE :BF GET ISOPEN INTO :N END-EXEC.",
        "MOVE N TO SHOWN. DISPLAY \"ISOPEN\" SHOWN.",
        "EXEC SQL LOB OPEN :CL READ WRITE END-EXEC.",
        "EXEC SQL LOB OPEN :CL READ ONLY END-EXEC.",
        "PERFORM SHOW-CODE.",
        "EXEC SQL LOB DESCRIBE :CL GET ISOPEN INTO :N END-EXEC.",
        "MOVE N TO SHOWN. DISPLAY \"ISOPEN\" SHOWN.",
        "EXEC SQL LOB CLOSE :CL END-EXEC.",
        "PERFORM SHOW-CODE.",
        "EXEC SQL ROLLBACK WORK END-EXEC.",
        "EXEC SQL DROP TABLE CBL_LP END-EXEC.",
        "EXEC SQL COMMIT WORK RELEASE END-EXEC.",
        "STOP RUN.",
        "SHOW-CODE.",
        "    MOVE SQLCODE TO SHOWN. MOVE SPACES TO MSG.",
        "    IF SQLCODE NOT = 0",
        "        UNSTRING SQLERRMC(1:SQLERRML) DELIMITED BY X\"0A\"",
        "            INTO MSG",
        "        END-UNSTRING",
        "    END-IF.",
        "    DISPLAY \"SQLCODE\" SHOWN \" \" MSG.",
    ];
    let source = format!(
        "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. LOBPOINTS.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n{}\n       PROCEDURE DIVISION.\n{}\n",
        data.map(|l| format!("       {l}")).join("\n"),
        procedure.map(|l| format!("           {l}")).join("\n")
    );
    assert!(source.lines().all(|l| l.len() <= 72), "{source}");
    let program = work.join("lobpoints.cbl");
    fs::write(&program, source).unwrap();
    let database = work.join("database.toml");
    fs::write(&database, format!("format = 1\nenvironment = {{ NLS_LANG = \"AMERICAN_AMERICA.AL32UTF8\" }}\n[database]\nkind = \"oracle:23\"\nconnect = \"{at}\"\n")).unwrap();
    // What Oracle Database Free gave, as answers: the BFILE which tools/oracle-db.sh makes, HELLO.
    let answers = work.join("answers.toml");
    let toml = "format = 1\nenvironment = { NLS_LANG = \"AMERICAN_AMERICA.AL32UTF8\" }\nother-sql = { sqlcode = 0 }\n\
        [[bfiles]]\ndirectory = \"CBL_LOB_DIR\"\nfilename = \"image.gif\"\ncontent = \"HELLO\"\n\
        [[sql]]\nstatement = \"SELECT C, B INTO :CL, :BL FROM CBL_LP WHERE K = 1 FOR UPDATE\"\nrows = [[\"HELLO\", \"\"]]\n";
    fs::write(&answers, toml).unwrap();
    let options = ["--dialect", "ibm", "--sql", "oracle"];
    let run = |input: &Path, level: Option<&str>| {
        let mut c = cobaltite();
        c.arg("run").args(options);
        if let Some(level) = level {
            c.args(["--unspecified", level]);
        }
        c.arg("--input").arg(input).arg(&program).current_dir(&work).output().unwrap()
    };
    let line = |code: i32, message: &str| format!("SQLCODE{code:>9} {message:<70}\n");
    let expected = [
        line(-22289, "ORA-22289: cannot perform FILEREAD operation on an unopened file or LO"),
        format!("XXXXX     {:>9}\n", 3),
        line(-22289, "ORA-22289: cannot perform LOADFROMFILE operation on an unopened file o"),
        // After the end of the unopened BFILE too.
        line(-22289, "ORA-22289: cannot perform FILEREAD operation on an unopened file or LO"),
        format!("XXXXX     {:>9}\n", 3),
        line(-22289, "ORA-22289: cannot perform LOADFROMFILE operation on an unopened file o"),
        line(0, ""),
        format!("ISOPEN{:>9}\n", 1),
        line(0, ""),
        "HEL       \n".to_string(),
        format!("ISOPEN{:>9}\n", 0),
        line(-22293, "ORA-22293: LOB already opened in the same transaction"),
        format!("ISOPEN{:>9}\n", 1),
        line(0, ""),
    ]
    .concat();
    let with_database = run(&database, None);
    assert_eq!(shown(&with_database), format!("exit Some(0)\n--- out\n{expected}--- errors\n"), "with the database");
    // The answers: refused by default at the first point, before the READ.
    let refused = run(&answers, None);
    let errors = String::from_utf8_lossy(&refused.stderr).into_owned();
    assert!(refused.stdout.is_empty() && errors.contains("USQ008 unspecified.sql.bfile-not-opened, unknown: ") && errors.contains("accepts it with measured"), "{}", shown(&refused));
    assert_ne!(refused.status.code(), Some(0), "{}", shown(&refused));
    // With `measured` as the database, and a warning for each point, after what the program wrote.
    let notice = |code: &str| {
        let mut policy = cobaltite_rules::unspecified::Policy::default();
        policy.take(&format!("{code}=measured")).unwrap();
        match cobaltite_rules::unspecified::registry().decide(code, &policy) {
            cobaltite_rules::unspecified::Decision::Accept { notice, .. } => notice.text,
            d => panic!("{code}: {d:?}"),
        }
    };
    let warnings = format!("warning: {} (reached 4 times)\nwarning: {} (reached 1 times)\nwarning: {} (reached 1 times)\n", notice("USQ008"), notice("USQ006"), notice("USQ007"));
    let measured = run(&answers, Some("USQ=measured"));
    assert_eq!(shown(&measured), format!("exit Some(0)\n--- out\n{expected}--- errors\n{warnings}"), "with the answers at measured");
    // Java: the same with the answers and with the database (JDBC).
    let args = ["--unspecified".to_string(), "USQ=measured".to_string()];
    let java = java_one_logged("lobpoints", &program, &args, &answers, &work, None).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(shown(&java), format!("exit Some(0)\n--- out\n{expected}--- errors\n{warnings}"), "in Java with the answers at measured");
    let java = java_one_logged("lobpoints", &program, &args, &database, &work, None).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(shown(&java), format!("exit Some(0)\n--- out\n{expected}--- errors\n"), "in Java with the database");
    // The errors which DBMS_LOB documents for the equivalents of LOAD FROM FILE and FILE CLOSE ALL (Pro*COBOL
    // Programmer's Guide 10.2, 13-4, Table 13-1; PL/SQL Packages and Types Reference 19, DBMS_LOB, LOADFROMFILE
    // GUID-25F5EE35, FILECLOSEALL GUID-027FBE8C; T0471): LOAD of an amount of 0 gives ORA-21560, from the BFILE
    // opened or not, and loads nothing; FILE CLOSE ALL in a session in which no BFILE was opened gives ORA-22289,
    // and none after one was, also when none is open then. The answers do the same
    // by default, as no point is decided, and the program runs to its end, which drops the table.
    let cut = procedure.iter().position(|l| l.starts_with("  FOR UPDATE")).unwrap() + 1;
    let tail = procedure.iter().position(|l| l.starts_with("EXEC SQL ROLLBACK")).unwrap();
    let errors = [
        "MOVE 0 TO AMT.",
        "EXEC SQL LOB LOAD :AMT FROM FILE :BF INTO :BL END-EXEC.",
        "PERFORM SHOW-CODE.",
        "EXEC SQL LOB FILE CLOSE ALL END-EXEC.",
        "PERFORM SHOW-CODE.",
        "EXEC SQL LOB OPEN :BF READ ONLY END-EXEC.",
        "EXEC SQL LOB LOAD :AMT FROM FILE :BF INTO :BL END-EXEC.",
        "PERFORM SHOW-CODE.",
        "EXEC SQL LOB DESCRIBE :BL GET LENGTH INTO :N END-EXEC.",
        "MOVE N TO SHOWN. DISPLAY \"LENGTH\" SHOWN.",
        "EXEC SQL LOB FILE CLOSE ALL END-EXEC.",
        "PERFORM SHOW-CODE.",
        "EXEC SQL LOB DESCRIBE :BF GET ISOPEN INTO :N END-EXEC.",
        "MOVE N TO SHOWN. DISPLAY \"ISOPEN\" SHOWN.",
        "EXEC SQL LOB FILE CLOSE ALL END-EXEC.",
        "PERFORM SHOW-CODE.",
        // COPY and LOAD of an amount of 0 (T0481): ORA-21560 of DBMS_LOB.COPY too (GUID-092C14BA), also
        // into a LOB opened READ ONLY, and of a file which does not exist; nothing is copied.
        "EXEC SQL ALLOCATE :CL2 END-EXEC.",
        "EXEC SQL SELECT C INTO :CL2 FROM CBL_LP WHERE K = 1",
        "END-EXEC.",
        "EXEC SQL LOB COPY :AMT FROM :CL2 TO :CL END-EXEC.",
        "PERFORM SHOW-CODE.",
        "EXEC SQL LOB OPEN :CL READ ONLY END-EXEC.",
        "EXEC SQL LOB COPY :AMT FROM :CL2 TO :CL END-EXEC.",
        "PERFORM SHOW-CODE.",
        "EXEC SQL LOB CLOSE :CL END-EXEC.",
        "EXEC SQL LOB OPEN :BL READ ONLY END-EXEC.",
        "EXEC SQL LOB LOAD :AMT FROM FILE :BF INTO :BL END-EXEC.",
        "PERFORM SHOW-CODE.",
        "EXEC SQL LOB CLOSE :BL END-EXEC.",
        "EXEC SQL LOB COPY :AMT FROM :CL TO :CL2 END-EXEC.",
        "PERFORM SHOW-CODE.",
        "EXEC SQL ALLOCATE :BF2 END-EXEC.",
        "EXEC SQL LOB FILE SET :BF2 DIRECTORY = :DIR,",
        "  FILENAME = :FNAME2 END-EXEC.",
        "EXEC SQL LOB LOAD :AMT FROM FILE :BF2 INTO :BL END-EXEC.",
        "PERFORM SHOW-CODE.",
        "EXEC SQL LOB DESCRIBE :CL GET LENGTH INTO :N END-EXEC.",
        "MOVE N TO SHOWN. DISPLAY \"LENGTH\" SHOWN.",
    ];
    let lines: Vec<String> = procedure[..cut].iter().chain(errors.iter()).chain(procedure[tail..].iter()).map(|l| format!("           {l}")).collect();
    let source = format!(
        "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. LOBERRORS.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n{}\n       PROCEDURE DIVISION.\n{}\n",
        data.map(|l| format!("       {l}")).join("\n"),
        lines.join("\n")
    );
    assert!(source.lines().all(|l| l.len() <= 72), "{source}");
    let errors_program = work.join("loberrors.cbl");
    fs::write(&errors_program, source).unwrap();
    let zero = line(-21560, "ORA-21560: argument at position 3 is null, invalid, or out of range");
    let none_open = line(-22289, "ORA-22289: cannot perform FILECLOSEALL operation on an unopened file o");
    let copied = [zero.clone(), zero.clone(), zero.clone(), zero.clone(), zero.clone(), format!("LENGTH{:>9}\n", 5)].concat();
    let expected = [zero.clone(), none_open, zero, format!("LENGTH{:>9}\n", 0), line(0, ""), format!("ISOPEN{:>9}\n", 0), line(0, ""), copied].concat();
    let ended = format!("exit Some(0)\n--- out\n{expected}--- errors\n");
    // The answers of LOBERRORS have the CLOB of CL2 too.
    let errors_answers = work.join("loberrors.toml");
    fs::write(&errors_answers, format!("{toml}[[sql]]\nstatement = \"SELECT C INTO :CL2 FROM CBL_LP WHERE K = 1\"\nrows = [[\"HELLO\"]]\n")).unwrap();
    for input in [&database, &errors_answers] {
        // With COPY as a word of the block and not a statement.
        let o = cobaltite().arg("run").args(options).arg("--preprocess").arg("--input").arg(input).arg(&errors_program).current_dir(&work).output().unwrap();
        assert!(!String::from_utf8_lossy(&o.stderr).contains("COPY"), "{}", String::from_utf8_lossy(&o.stderr));
        assert_eq!(shown(&o), ended, "run with {}", input.display());
        let java = java_one_logged("loberrors", &errors_program, &["--preprocess".to_string()], input, &work, None).unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(shown(&java), ended, "in Java with {}", input.display());
    }
    let _ = fs::remove_dir_all(&work);
}

/// PHC-121: LOB COPY in a member of EXEC SQL INCLUDE, and in blocks where REPLACE writes the amount or the word COPY (USR013 accepted): 3 of the
/// characters of "abcdef" are copied (Pro*COBOL Programmer's Guide 26, 13.4.4), by `run` and in Java, and what stands behind the block is done.
#[test]
#[ignore = "needs an Oracle database: set COBALTITE_ORACLE, see tools/oracle-test.sh"]
fn lob_copy_beside_include_and_replace_13_4_4() {
    let _tables = COBALTITE_PROGRAM_TABLES.lock().unwrap_or_else(|e| e.into_inner());
    let at = std::env::var("COBALTITE_ORACLE").expect("COBALTITE_ORACLE is the connect string of the database");
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("oracle-lob-copy-{}", std::process::id()));
    fs::create_dir_all(&work).unwrap();
    let database = work.join("database.toml");
    fs::write(&database, format!("format = 1\nenvironment = {{ NLS_LANG = \"AMERICAN_AMERICA.AL32UTF8\" }}\n[database]\nkind = \"oracle:23\"\nconnect = \"{at}\"\n")).unwrap();
    fs::write(work.join("LOBM.cpy"), "           EXEC SQL LOB COPY :AMT FROM :A-CLOB TO :B-CLOB\n           END-EXEC.\n").unwrap();
    fs::write(work.join("SHOW.cpy"), "           DISPLAY \"SHOWN\".\n").unwrap();
    let blocks = [
        ("lobmember", vec!["EXEC SQL INCLUDE LOBM.cpy END-EXEC."], false),
        ("lobamount", vec!["REPLACE ==AMOUNT-X== BY ==AMT==.", "EXEC SQL LOB COPY :AMOUNT-X FROM :A-CLOB TO :B-CLOB", "END-EXEC.", "REPLACE OFF."], true),
        ("lobword", vec!["REPLACE ==DUPL== BY ==COPY==.", "EXEC SQL LOB DUPL :AMT FROM :A-CLOB TO :B-CLOB", "END-EXEC.", "REPLACE OFF."], true),
    ];
    for (name, block, is_point) in blocks {
        let mut statements = vec![
            "EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.",
            "EXEC SQL DROP TABLE CBL_LC END-EXEC.",
            "EXEC SQL CREATE TABLE CBL_LC (A CLOB, B CLOB) END-EXEC.",
            "EXEC SQL INSERT INTO CBL_LC VALUES ('abcdef', EMPTY_CLOB())",
            "END-EXEC.",
            "EXEC SQL ALLOCATE :A-CLOB END-EXEC.",
            "EXEC SQL ALLOCATE :B-CLOB END-EXEC.",
            "EXEC SQL SELECT A, B INTO :A-CLOB, :B-CLOB FROM CBL_LC",
            "  FOR UPDATE END-EXEC.",
        ];
        statements.extend(block);
        statements.extend([
            "DISPLAY \"SQLCODE \" SQLCODE.",
            "COPY SHOW.",
            "MOVE 10 TO AMT.",
            "EXEC SQL LOB READ :AMT FROM :B-CLOB INTO :BUF END-EXEC.",
            "DISPLAY \"[\" BUF \"]\".",
            "EXEC SQL ROLLBACK WORK END-EXEC.",
            "EXEC SQL DROP TABLE CBL_LC END-EXEC.",
            "EXEC SQL COMMIT WORK RELEASE END-EXEC.",
            "STOP RUN.",
        ]);
        let source = format!(
            "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. {name}.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n           EXEC SQL INCLUDE SQLCA END-EXEC.\n       01 USR PIC X(10) VALUE \"COBALTITE\".\n       \
             01 PWD PIC X(10) VALUE \"COBALTITE\".\n       01 A-CLOB SQL-CLOB.\n       01 B-CLOB SQL-CLOB.\n       01 AMT PIC S9(9) COMP VALUE 3.\n       01 BUF PIC X(10) VALUE SPACES.\n       PROCEDURE DIVISION.\n{}",
            statements.iter().map(|l| format!("           {l}\n")).collect::<String>()
        );
        assert!(source.lines().all(|l| l.len() <= 72), "{source}");
        let program = work.join(format!("{name}.cbl"));
        fs::write(&program, source).unwrap();
        let mut args = vec!["--preprocess".to_string(), "-I".to_string(), work.display().to_string()];
        if is_point {
            args.extend(["--unspecified".to_string(), "USR013=unguaranteed".to_string()]);
        }
        let run = cobaltite().arg("run").args(["--dialect", "ibm", "--sql", "oracle"]).args(&args).arg("--input").arg(&database).arg(&program).current_dir(&work).output().unwrap();
        let java = java_one_logged(name, &program, &args, &database, &work, None).unwrap_or_else(|e| panic!("{name}: {e}"));
        for (way, o) in [("run", run), ("java", java)] {
            let out = String::from_utf8_lossy(&o.stdout).replace('\r', "");
            let lines: Vec<&str> = out.lines().collect();
            let [code, "SHOWN", "[abc       ]"] = lines[..] else { panic!("{name} {way}: {}", shown(&o)) };
            assert!(o.status.success() && code.trim_start_matches("SQLCODE").trim().trim_start_matches('+').chars().all(|c| c == '0'), "{name} {way}: {}", shown(&o));
            assert!(!String::from_utf8_lossy(&o.stderr).contains("Could not parse"), "{name} {way}: {}", shown(&o));
        }
    }
    let _ = fs::remove_dir_all(&work);
}

/// USQ060 and USQ061 (T0508): LOB COPY and LOAD FROM FILE of more than 0 into a LOB opened READ ONLY
/// and into a row which the statement which got it did not lock, errors which neither the Pro*COBOL
/// Programmer's Guide 10.2 (13-5, 13-15) nor DBMS_LOB names (OPEN GUID-28A86576, Operational Notes
/// GUID-04F68159). Oracle Database Free gives ORA-22294 and ORA-22920, the mode first, and ORA-22289
/// of a BFILE which is not open before either; the LOBs are unchanged. With the answers each is
/// refused by default, and `measured` does the same as the database, `run` and Java alike, with a
/// warning for each point.
#[test]
#[ignore = "needs an Oracle database: set COBALTITE_ORACLE, see tools/oracle-test.sh"]
fn lob_points_measured_usq060_usq061() {
    let _tables = COBALTITE_PROGRAM_TABLES.lock().unwrap_or_else(|e| e.into_inner());
    let at = std::env::var("COBALTITE_ORACLE").expect("COBALTITE_ORACLE is the connect string of the database");
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("oracle-lob-read-only-{}", std::process::id()));
    fs::create_dir_all(&work).unwrap();
    let data = [
        "01 SQLCA.",
        "   05 SQLCAID PIC X(8).",
        "   05 SQLCABC PIC S9(9) COMP-5.",
        "   05 SQLCODE PIC S9(9) COMP-5.",
        "   05 SQLERRM.",
        "      49 SQLERRML PIC S9(4) COMP-5.",
        "      49 SQLERRMC PIC X(70).",
        "   05 SQLERRP PIC X(8).",
        "   05 SQLERRD OCCURS 6 TIMES PIC S9(9) COMP-5.",
        "   05 SQLWARN PIC X(8).",
        "   05 SQLEXT PIC X(8).",
        "01 USR PIC X(10) VALUE \"COBALTITE\".",
        "01 PWD PIC X(10) VALUE \"COBALTITE\".",
        "01 DIR PIC X(20) VALUE \"CBL_LOB_DIR\".",
        "01 FNAME PIC X(20) VALUE \"image.gif\".",
        "01 BF SQL-BFILE.",
        "01 CL SQL-CLOB.",
        "01 BL SQL-BLOB.",
        "01 CL2 SQL-CLOB.",
        "01 BL2 SQL-BLOB.",
        "01 TL SQL-CLOB.",
        "01 AMT PIC S9(9) COMP.",
        "01 N PIC S9(9) COMP.",
        "01 SHOWN PIC -(8)9.",
        "01 MSG PIC X(70).",
    ];
    let procedure = [
        "EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.",
        "EXEC SQL DROP TABLE CBL_LR END-EXEC.",
        "EXEC SQL CREATE TABLE CBL_LR (K NUMBER(4), C CLOB, B BLOB)",
        "END-EXEC.",
        "EXEC SQL INSERT INTO CBL_LR VALUES (1, 'HELLO', EMPTY_BLOB())",
        "END-EXEC.",
        "EXEC SQL INSERT INTO CBL_LR VALUES (2, 'WORLD', EMPTY_BLOB())",
        "END-EXEC.",
        "EXEC SQL COMMIT WORK END-EXEC.",
        "EXEC SQL ALLOCATE :BF END-EXEC.",
        "EXEC SQL ALLOCATE :CL END-EXEC.",
        "EXEC SQL ALLOCATE :BL END-EXEC.",
        "EXEC SQL ALLOCATE :CL2 END-EXEC.",
        "EXEC SQL ALLOCATE :BL2 END-EXEC.",
        "EXEC SQL LOB FILE SET :BF DIRECTORY = :DIR, FILENAME = :FNAME",
        "END-EXEC.",
        // First no statement of the transaction locks a row: the
        // answers know then that the row of CL2 is not locked.
        "EXEC SQL SELECT C, B INTO :CL, :BL FROM CBL_LR WHERE K = 1",
        "END-EXEC.",
        "EXEC SQL SELECT C, B INTO :CL2, :BL2 FROM CBL_LR WHERE K = 2",
        "END-EXEC.",
        "MOVE 2 TO AMT.",
        "EXEC SQL LOB COPY :AMT FROM :CL TO :CL2 END-EXEC.",
        "PERFORM SHOW-CODE.",
        "EXEC SQL LOB OPEN :CL2 READ ONLY END-EXEC.",
        "EXEC SQL LOB COPY :AMT FROM :CL TO :CL2 END-EXEC.",
        "PERFORM SHOW-CODE.",
        "EXEC SQL LOB CLOSE :CL2 END-EXEC.",
        "EXEC SQL LOB OPEN :BF READ ONLY END-EXEC.",
        "EXEC SQL LOB LOAD :AMT FROM FILE :BF INTO :BL2 END-EXEC.",
        "PERFORM SHOW-CODE.",
        "EXEC SQL SELECT C, B INTO :CL, :BL FROM CBL_LR WHERE K = 1",
        "  FOR UPDATE END-EXEC.",
        "EXEC SQL LOB OPEN :CL READ ONLY END-EXEC.",
        "EXEC SQL LOB COPY :AMT FROM :CL2 TO :CL END-EXEC.",
        "PERFORM SHOW-CODE.",
        "EXEC SQL LOB DESCRIBE :CL GET ISOPEN INTO :N END-EXEC.",
        "MOVE N TO SHOWN. DISPLAY \"ISOPEN\" SHOWN.",
        "EXEC SQL LOB CLOSE :CL END-EXEC.",
        "EXEC SQL LOB OPEN :BL READ ONLY END-EXEC.",
        "EXEC SQL LOB LOAD :AMT FROM FILE :BF INTO :BL END-EXEC.",
        "PERFORM SHOW-CODE.",
        "EXEC SQL LOB CLOSE :BF END-EXEC.",
        "EXEC SQL LOB LOAD :AMT FROM FILE :BF INTO :BL END-EXEC.",
        "PERFORM SHOW-CODE.",
        "EXEC SQL LOB CLOSE :BL END-EXEC.",
        "EXEC SQL ALLOCATE :TL END-EXEC.",
        "EXEC SQL LOB CREATE TEMPORARY :TL END-EXEC.",
        "EXEC SQL LOB OPEN :TL READ ONLY END-EXEC.",
        "EXEC SQL LOB COPY :AMT FROM :CL TO :TL END-EXEC.",
        "PERFORM SHOW-CODE.",
        "EXEC SQL LOB CLOSE :TL END-EXEC.",
        "EXEC SQL LOB FREE TEMPORARY :TL END-EXEC.",
        "EXEC SQL LOB DESCRIBE :CL GET LENGTH INTO :N END-EXEC.",
        "MOVE N TO SHOWN. DISPLAY \"LENGTH\" SHOWN.",
        "EXEC SQL LOB DESCRIBE :CL2 GET LENGTH INTO :N END-EXEC.",
        "MOVE N TO SHOWN. DISPLAY \"LENGTH\" SHOWN.",
        "EXEC SQL LOB DESCRIBE :BL GET LENGTH INTO :N END-EXEC.",
        "MOVE N TO SHOWN. DISPLAY \"LENGTH\" SHOWN.",
        "EXEC SQL LOB DESCRIBE :BL2 GET LENGTH INTO :N END-EXEC.",
        "MOVE N TO SHOWN. DISPLAY \"LENGTH\" SHOWN.",
        "EXEC SQL ROLLBACK WORK END-EXEC.",
        "EXEC SQL DROP TABLE CBL_LR END-EXEC.",
        "EXEC SQL COMMIT WORK RELEASE END-EXEC.",
        "STOP RUN.",
        "SHOW-CODE.",
        "    MOVE SQLCODE TO SHOWN. MOVE SPACES TO MSG.",
        "    IF SQLCODE NOT = 0",
        "        UNSTRING SQLERRMC(1:SQLERRML) DELIMITED BY X\"0A\"",
        "            INTO MSG",
        "        END-UNSTRING",
        "    END-IF.",
        "    DISPLAY \"SQLCODE\" SHOWN \" \" MSG.",
    ];
    let source = format!(
        "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. LOBREADONLY.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n{}\n       PROCEDURE DIVISION.\n{}\n",
        data.map(|l| format!("       {l}")).join("\n"),
        procedure.map(|l| format!("           {l}")).join("\n")
    );
    assert!(source.lines().all(|l| l.len() <= 72), "{source}");
    let program = work.join("lobreadonly.cbl");
    fs::write(&program, source).unwrap();
    let database = work.join("database.toml");
    fs::write(&database, format!("format = 1\nenvironment = {{ NLS_LANG = \"AMERICAN_AMERICA.AL32UTF8\" }}\n[database]\nkind = \"oracle:23\"\nconnect = \"{at}\"\n")).unwrap();
    // What Oracle Database Free gave, as answers: the BFILE which tools/oracle-db.sh makes, HELLO.
    let answers = work.join("answers.toml");
    let toml = "format = 1\nenvironment = { NLS_LANG = \"AMERICAN_AMERICA.AL32UTF8\" }\nother-sql = { sqlcode = 0 }\n\
        [[bfiles]]\ndirectory = \"CBL_LOB_DIR\"\nfilename = \"image.gif\"\ncontent = \"HELLO\"\n\
        [[sql]]\nstatement = \"SELECT C, B INTO :CL, :BL FROM CBL_LR WHERE K = 1\"\nrows = [[\"HELLO\", \"\"]]\n\
        [[sql]]\nstatement = \"SELECT C, B INTO :CL, :BL FROM CBL_LR WHERE K = 1 FOR UPDATE\"\nrows = [[\"HELLO\", \"\"]]\n\
        [[sql]]\nstatement = \"SELECT C, B INTO :CL2, :BL2 FROM CBL_LR WHERE K = 2\"\nrows = [[\"WORLD\", \"\"]]\n";
    fs::write(&answers, toml).unwrap();
    let options = ["--dialect", "ibm", "--sql", "oracle"];
    let run = |input: &Path, level: Option<&str>| {
        let mut c = cobaltite();
        c.arg("run").args(options);
        if let Some(level) = level {
            c.args(["--unspecified", level]);
        }
        c.arg("--input").arg(input).arg(&program).current_dir(&work).output().unwrap()
    };
    let line = |code: i32, message: &str| format!("SQLCODE{code:>9} {message:<70}\n");
    let read_only = line(-22294, "ORA-22294: cannot update a LOB opened in read-only mode");
    let not_locked = line(-22920, "ORA-22920: row containing the LOB value is not locked prior to update");
    let expected = [
        not_locked.clone(),
        // Opened READ ONLY and not locked: the mode first.
        read_only.clone(),
        not_locked,
        read_only.clone(),
        format!("ISOPEN{:>9}\n", 1),
        read_only,
        // A BFILE which is not open: ORA-22289 before the mode.
        line(-22289, "ORA-22289: cannot perform LOADFROMFILE operation on an unopened file o"),
        // A temporary LOB opened READ ONLY: ORA-24823 (USQ062).
        line(-24823, "ORA-24823: The write operation is not allowed for read-only LOB"),
        format!("LENGTH{:>9}\n", 5),
        format!("LENGTH{:>9}\n", 5),
        format!("LENGTH{:>9}\n", 0),
        format!("LENGTH{:>9}\n", 0),
    ]
    .concat();
    let with_database = run(&database, None);
    assert_eq!(shown(&with_database), format!("exit Some(0)\n--- out\n{expected}--- errors\n"), "with the database");
    // The answers: refused by default at the first point, before the program shows anything.
    let refused = run(&answers, None);
    let errors = String::from_utf8_lossy(&refused.stderr).into_owned();
    assert!(refused.stdout.is_empty() && errors.contains("USQ061 unspecified.sql.lob-row-not-locked, unknown: ") && errors.contains("accepts it with measured"), "{}", shown(&refused));
    assert_ne!(refused.status.code(), Some(0), "{}", shown(&refused));
    // With `measured` as the database, and a warning for each point, after what the program wrote.
    let notice = |code: &str| {
        let mut policy = cobaltite_rules::unspecified::Policy::default();
        policy.take(&format!("{code}=measured")).unwrap();
        match cobaltite_rules::unspecified::registry().decide(code, &policy) {
            cobaltite_rules::unspecified::Decision::Accept { notice, .. } => notice.text,
            d => panic!("{code}: {d:?}"),
        }
    };
    let warnings = format!("warning: {} (reached 2 times)\nwarning: {} (reached 3 times)\nwarning: {} (reached 1 times)\nwarning: {} (reached 1 times)\n", notice("USQ061"), notice("USQ060"), notice("USQ008"), notice("USQ062"));
    let measured = run(&answers, Some("USQ=measured"));
    assert_eq!(shown(&measured), format!("exit Some(0)\n--- out\n{expected}--- errors\n{warnings}"), "with the answers at measured");
    // Java: the same with the answers and with the database (JDBC).
    let args = ["--unspecified".to_string(), "USQ=measured".to_string()];
    let java = java_one_logged("lobreadonly", &program, &args, &answers, &work, None).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(shown(&java), format!("exit Some(0)\n--- out\n{expected}--- errors\n{warnings}"), "in Java with the answers at measured");
    let java = java_one_logged("lobreadonly", &program, &[], &answers, &work, None).unwrap_or_else(|e| panic!("{e}"));
    assert!(java.stdout.is_empty() && String::from_utf8_lossy(&java.stderr).contains("USQ061 unspecified.sql.lob-row-not-locked, unknown: "), "in Java with the answers: {}", shown(&java));
    let java = java_one_logged("lobreadonly", &program, &[], &database, &work, None).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(shown(&java), format!("exit Some(0)\n--- out\n{expected}--- errors\n"), "in Java with the database");
    let _ = fs::remove_dir_all(&work);
}

/// LOB OPEN READ WRITE of a LOB of a table whose row is not locked (T0523): ORA-22292, which the Database
/// Error Messages give for an OPEN READ WRITE "before a transaction was started" (19, 84-11; 10.2, 14-43), with
/// no transaction, after SAVEPOINT, which locks no row, and when the LOB is open READ ONLY already, before
/// ORA-22293; a temporary LOB and a LOB whose row FOR UPDATE locked open READ WRITE. The answers do the same
/// by default, as no point stands for it, `run` and Java alike.
#[test]
#[ignore = "needs an Oracle database: set COBALTITE_ORACLE, see tools/oracle-test.sh"]
fn lob_open_read_write_without_transaction_84_11() {
    let _tables = COBALTITE_PROGRAM_TABLES.lock().unwrap_or_else(|e| e.into_inner());
    let at = std::env::var("COBALTITE_ORACLE").expect("COBALTITE_ORACLE is the connect string of the database");
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("oracle-lob-open-write-{}", std::process::id()));
    fs::create_dir_all(&work).unwrap();
    let data = [
        "01 SQLCA.",
        "   05 SQLCAID PIC X(8).",
        "   05 SQLCABC PIC S9(9) COMP-5.",
        "   05 SQLCODE PIC S9(9) COMP-5.",
        "   05 SQLERRM.",
        "      49 SQLERRML PIC S9(4) COMP-5.",
        "      49 SQLERRMC PIC X(70).",
        "   05 SQLERRP PIC X(8).",
        "   05 SQLERRD OCCURS 6 TIMES PIC S9(9) COMP-5.",
        "   05 SQLWARN PIC X(8).",
        "   05 SQLEXT PIC X(8).",
        "01 USR PIC X(10) VALUE \"COBALTITE\".",
        "01 PWD PIC X(10) VALUE \"COBALTITE\".",
        "01 CL SQL-CLOB.",
        "01 CL2 SQL-CLOB.",
        "01 TL SQL-CLOB.",
        "01 N PIC S9(9) COMP.",
        "01 SHOWN PIC -(8)9.",
        "01 MSG PIC X(70).",
    ];
    let procedure = [
        "EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.",
        "EXEC SQL DROP TABLE CBL_LW END-EXEC.",
        "EXEC SQL CREATE TABLE CBL_LW (K NUMBER(4), C CLOB) END-EXEC.",
        "EXEC SQL INSERT INTO CBL_LW VALUES (1, 'HELLO') END-EXEC.",
        "EXEC SQL INSERT INTO CBL_LW VALUES (2, 'WORLD') END-EXEC.",
        "EXEC SQL COMMIT WORK END-EXEC.",
        "EXEC SQL ALLOCATE :CL END-EXEC.",
        "EXEC SQL ALLOCATE :CL2 END-EXEC.",
        "EXEC SQL ALLOCATE :TL END-EXEC.",
        "EXEC SQL SELECT C INTO :CL FROM CBL_LW WHERE K = 1",
        "END-EXEC.",
        "EXEC SQL LOB OPEN :CL READ WRITE END-EXEC.",
        "PERFORM SHOW-CODE.",
        "EXEC SQL SAVEPOINT S1 END-EXEC.",
        "EXEC SQL LOB OPEN :CL READ WRITE END-EXEC.",
        "PERFORM SHOW-CODE.",
        "EXEC SQL LOB OPEN :CL READ ONLY END-EXEC.",
        "EXEC SQL LOB OPEN :CL READ WRITE END-EXEC.",
        "PERFORM SHOW-CODE.",
        "EXEC SQL LOB DESCRIBE :CL GET ISOPEN INTO :N END-EXEC.",
        "MOVE N TO SHOWN. DISPLAY \"ISOPEN\" SHOWN.",
        "EXEC SQL LOB CLOSE :CL END-EXEC.",
        "EXEC SQL LOB CREATE TEMPORARY :TL END-EXEC.",
        "EXEC SQL LOB OPEN :TL READ WRITE END-EXEC.",
        "PERFORM SHOW-CODE.",
        "EXEC SQL LOB DESCRIBE :TL GET ISOPEN INTO :N END-EXEC.",
        "MOVE N TO SHOWN. DISPLAY \"ISOPEN\" SHOWN.",
        "EXEC SQL LOB CLOSE :TL END-EXEC.",
        "EXEC SQL LOB FREE TEMPORARY :TL END-EXEC.",
        "EXEC SQL SELECT C INTO :CL2 FROM CBL_LW WHERE K = 2",
        "  FOR UPDATE END-EXEC.",
        "EXEC SQL LOB OPEN :CL2 READ WRITE END-EXEC.",
        "PERFORM SHOW-CODE.",
        "EXEC SQL LOB CLOSE :CL2 END-EXEC.",
        "EXEC SQL ROLLBACK WORK END-EXEC.",
        "EXEC SQL DROP TABLE CBL_LW END-EXEC.",
        "EXEC SQL COMMIT WORK RELEASE END-EXEC.",
        "STOP RUN.",
        "SHOW-CODE.",
        "    MOVE SQLCODE TO SHOWN. MOVE SPACES TO MSG.",
        "    IF SQLCODE NOT = 0",
        "        UNSTRING SQLERRMC(1:SQLERRML) DELIMITED BY X\"0A\"",
        "            INTO MSG",
        "        END-UNSTRING",
        "    END-IF.",
        "    DISPLAY \"SQLCODE\" SHOWN \" \" MSG.",
    ];
    let source = format!(
        "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. LOBOPENWRITE.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n{}\n       PROCEDURE DIVISION.\n{}\n",
        data.map(|l| format!("       {l}")).join("\n"),
        procedure.map(|l| format!("           {l}")).join("\n")
    );
    assert!(source.lines().all(|l| l.len() <= 72), "{source}");
    let program = work.join("lobopenwrite.cbl");
    fs::write(&program, source).unwrap();
    let database = work.join("database.toml");
    fs::write(&database, format!("format = 1\nenvironment = {{ NLS_LANG = \"AMERICAN_AMERICA.AL32UTF8\" }}\n[database]\nkind = \"oracle:23\"\nconnect = \"{at}\"\n")).unwrap();
    let answers = work.join("answers.toml");
    let toml = "format = 1\nenvironment = { NLS_LANG = \"AMERICAN_AMERICA.AL32UTF8\" }\nother-sql = { sqlcode = 0 }\n\
        [[sql]]\nstatement = \"SELECT C INTO :CL FROM CBL_LW WHERE K = 1\"\nrows = [[\"HELLO\"]]\n\
        [[sql]]\nstatement = \"SELECT C INTO :CL2 FROM CBL_LW WHERE K = 2 FOR UPDATE\"\nrows = [[\"WORLD\"]]\n";
    fs::write(&answers, toml).unwrap();
    let line = |code: i32, message: &str| format!("SQLCODE{code:>9} {message:<70}\n");
    let no_transaction = line(-22292, "ORA-22292: cannot open a LOB in read/write mode without a transaction");
    let expected = [
        no_transaction.clone(),
        // After SAVEPOINT, and opened READ ONLY already: ORA-22292 before ORA-22293, and it stays open.
        no_transaction.clone(),
        no_transaction,
        format!("ISOPEN{:>9}\n", 1),
        // A temporary LOB, with no transaction; a LOB whose row FOR UPDATE locked.
        line(0, ""),
        format!("ISOPEN{:>9}\n", 1),
        line(0, ""),
    ]
    .concat();
    let ended = format!("exit Some(0)\n--- out\n{expected}--- errors\n");
    for input in [&database, &answers] {
        let o = cobaltite().args(["run", "--dialect", "ibm", "--sql", "oracle", "--input"]).arg(input).arg(&program).current_dir(&work).output().unwrap();
        assert_eq!(shown(&o), ended, "run with {}", input.display());
        let java = java_one_logged("lobopenwrite", &program, &[], input, &work, None).unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(shown(&java), ended, "in Java with {}", input.display());
    }
    let _ = fs::remove_dir_all(&work);
}

/// LOB COPY and LOAD FROM FILE from an offset after the end of the source (T0524): ORA-22994, which the Database
/// Error Messages give for "a LOB COPY or LOB LOADFROMFILE" whose source offset "is beyond the end of the source
/// LOB" (19, 84-38), where the guide says only that reaching the end is no error (10.2, 13-10, 13-14). COPY from
/// the offset 1 of an empty source copies nothing and writes no fillers; COPY and LOAD from the last character or
/// byte copy it, with fillers before it; LOAD gives ORA-22994 before ORA-22294 of a LOB opened READ ONLY. The
/// answers do the same by default, as no point stands for it, `run` and Java alike.
#[test]
#[ignore = "needs an Oracle database: set COBALTITE_ORACLE, see tools/oracle-test.sh"]
fn lob_copy_and_load_after_the_end_84_38() {
    let _tables = COBALTITE_PROGRAM_TABLES.lock().unwrap_or_else(|e| e.into_inner());
    let at = std::env::var("COBALTITE_ORACLE").expect("COBALTITE_ORACLE is the connect string of the database");
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("oracle-lob-after-end-{}", std::process::id()));
    fs::create_dir_all(&work).unwrap();
    let data = [
        "01 SQLCA.",
        "   05 SQLCAID PIC X(8).",
        "   05 SQLCABC PIC S9(9) COMP-5.",
        "   05 SQLCODE PIC S9(9) COMP-5.",
        "   05 SQLERRM.",
        "      49 SQLERRML PIC S9(4) COMP-5.",
        "      49 SQLERRMC PIC X(70).",
        "   05 SQLERRP PIC X(8).",
        "   05 SQLERRD OCCURS 6 TIMES PIC S9(9) COMP-5.",
        "   05 SQLWARN PIC X(8).",
        "   05 SQLEXT PIC X(8).",
        "01 USR PIC X(10) VALUE \"COBALTITE\".",
        "01 PWD PIC X(10) VALUE \"COBALTITE\".",
        "01 DIR PIC X(20) VALUE \"CBL_LOB_DIR\".",
        "01 FNAME PIC X(20) VALUE \"image.gif\".",
        "01 BF SQL-BFILE.",
        "01 CL SQL-CLOB.",
        "01 BL SQL-BLOB.",
        "01 CL2 SQL-CLOB.",
        "01 CL3 SQL-CLOB.",
        "01 AMT PIC S9(9) COMP.",
        "01 OFF PIC S9(9) COMP.",
        "01 OFF2 PIC S9(9) COMP.",
        "01 N PIC S9(9) COMP.",
        "01 SHOWN PIC -(8)9.",
        "01 MSG PIC X(70).",
    ];
    let procedure = [
        "EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.",
        "EXEC SQL DROP TABLE CBL_LA END-EXEC.",
        "EXEC SQL CREATE TABLE CBL_LA (K NUMBER(4), C CLOB, B BLOB)",
        "END-EXEC.",
        "EXEC SQL INSERT INTO CBL_LA VALUES (1, 'HELLO', EMPTY_BLOB())",
        "END-EXEC.",
        "EXEC SQL INSERT INTO CBL_LA VALUES (2, 'WORLD', EMPTY_BLOB())",
        "END-EXEC.",
        "EXEC SQL INSERT INTO CBL_LA VALUES (3, EMPTY_CLOB(),",
        "  EMPTY_BLOB()) END-EXEC.",
        "EXEC SQL COMMIT WORK END-EXEC.",
        "EXEC SQL ALLOCATE :BF END-EXEC.",
        "EXEC SQL ALLOCATE :CL END-EXEC.",
        "EXEC SQL ALLOCATE :BL END-EXEC.",
        "EXEC SQL ALLOCATE :CL2 END-EXEC.",
        "EXEC SQL ALLOCATE :CL3 END-EXEC.",
        "EXEC SQL LOB FILE SET :BF DIRECTORY = :DIR, FILENAME = :FNAME",
        "END-EXEC.",
        "EXEC SQL SELECT C, B INTO :CL, :BL FROM CBL_LA WHERE K = 1",
        "  FOR UPDATE END-EXEC.",
        "EXEC SQL SELECT C INTO :CL2 FROM CBL_LA WHERE K = 2 END-EXEC.",
        "EXEC SQL SELECT C INTO :CL3 FROM CBL_LA WHERE K = 3 END-EXEC.",
        "MOVE 2 TO AMT. MOVE 6 TO OFF. MOVE 10 TO OFF2.",
        "EXEC SQL LOB COPY :AMT FROM :CL2 AT :OFF TO :CL AT :OFF2",
        "END-EXEC.",
        "PERFORM SHOW-CODE.",
        "MOVE 20 TO OFF.",
        "EXEC SQL LOB COPY :AMT FROM :CL2 AT :OFF TO :CL AT :OFF2",
        "END-EXEC.",
        "PERFORM SHOW-CODE.",
        "MOVE 1 TO OFF.",
        "EXEC SQL LOB COPY :AMT FROM :CL3 AT :OFF TO :CL AT :OFF2",
        "END-EXEC.",
        "PERFORM SHOW-CODE.",
        "MOVE 2 TO OFF.",
        "EXEC SQL LOB COPY :AMT FROM :CL3 AT :OFF TO :CL AT :OFF2",
        "END-EXEC.",
        "PERFORM SHOW-CODE.",
        "EXEC SQL LOB DESCRIBE :CL GET LENGTH INTO :N END-EXEC.",
        "MOVE N TO SHOWN. DISPLAY \"LENGTH\" SHOWN.",
        "MOVE 5 TO OFF.",
        "EXEC SQL LOB COPY :AMT FROM :CL2 AT :OFF TO :CL AT :OFF2",
        "END-EXEC.",
        "PERFORM SHOW-CODE.",
        "EXEC SQL LOB DESCRIBE :CL GET LENGTH INTO :N END-EXEC.",
        "MOVE N TO SHOWN. DISPLAY \"LENGTH\" SHOWN.",
        "EXEC SQL LOB OPEN :BF READ ONLY END-EXEC.",
        "MOVE 6 TO OFF. MOVE 1 TO OFF2.",
        "EXEC SQL LOB LOAD :AMT FROM FILE :BF AT :OFF",
        "  INTO :BL AT :OFF2",
        "END-EXEC.",
        "PERFORM SHOW-CODE.",
        "EXEC SQL LOB OPEN :BL READ ONLY END-EXEC.",
        "EXEC SQL LOB LOAD :AMT FROM FILE :BF AT :OFF",
        "  INTO :BL AT :OFF2",
        "END-EXEC.",
        "PERFORM SHOW-CODE.",
        "EXEC SQL LOB CLOSE :BL END-EXEC.",
        "MOVE 5 TO OFF. MOVE 3 TO OFF2.",
        "EXEC SQL LOB LOAD :AMT FROM FILE :BF AT :OFF",
        "  INTO :BL AT :OFF2",
        "END-EXEC.",
        "PERFORM SHOW-CODE.",
        "EXEC SQL LOB CLOSE :BF END-EXEC.",
        "EXEC SQL LOB DESCRIBE :BL GET LENGTH INTO :N END-EXEC.",
        "MOVE N TO SHOWN. DISPLAY \"LENGTH\" SHOWN.",
        "EXEC SQL ROLLBACK WORK END-EXEC.",
        "EXEC SQL DROP TABLE CBL_LA END-EXEC.",
        "EXEC SQL COMMIT WORK RELEASE END-EXEC.",
        "STOP RUN.",
        "SHOW-CODE.",
        "    MOVE SQLCODE TO SHOWN. MOVE SPACES TO MSG.",
        "    IF SQLCODE NOT = 0",
        "        UNSTRING SQLERRMC(1:SQLERRML) DELIMITED BY X\"0A\"",
        "            INTO MSG",
        "        END-UNSTRING",
        "    END-IF.",
        "    DISPLAY \"SQLCODE\" SHOWN \" \" MSG.",
    ];
    let source = format!(
        "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. LOBAFTEREND.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n{}\n       PROCEDURE DIVISION.\n{}\n",
        data.map(|l| format!("       {l}")).join("\n"),
        procedure.map(|l| format!("           {l}")).join("\n")
    );
    assert!(source.lines().all(|l| l.len() <= 72), "{source}");
    let program = work.join("lobafterend.cbl");
    fs::write(&program, source).unwrap();
    let database = work.join("database.toml");
    fs::write(&database, format!("format = 1\nenvironment = {{ NLS_LANG = \"AMERICAN_AMERICA.AL32UTF8\" }}\n[database]\nkind = \"oracle:23\"\nconnect = \"{at}\"\n")).unwrap();
    // What Oracle Database Free gave, as answers: the BFILE which tools/oracle-db.sh makes, HELLO.
    let answers = work.join("answers.toml");
    let toml = "format = 1\nenvironment = { NLS_LANG = \"AMERICAN_AMERICA.AL32UTF8\" }\nother-sql = { sqlcode = 0 }\n\
        [[bfiles]]\ndirectory = \"CBL_LOB_DIR\"\nfilename = \"image.gif\"\ncontent = \"HELLO\"\n\
        [[sql]]\nstatement = \"SELECT C, B INTO :CL, :BL FROM CBL_LA WHERE K = 1 FOR UPDATE\"\nrows = [[\"HELLO\", \"\"]]\n\
        [[sql]]\nstatement = \"SELECT C INTO :CL2 FROM CBL_LA WHERE K = 2\"\nrows = [[\"WORLD\"]]\n\
        [[sql]]\nstatement = \"SELECT C INTO :CL3 FROM CBL_LA WHERE K = 3\"\nrows = [[\"\"]]\n";
    fs::write(&answers, toml).unwrap();
    let line = |code: i32, message: &str| format!("SQLCODE{code:>9} {message:<70}\n");
    let beyond = line(-22994, "ORA-22994: source offset is beyond the end of the source LOB");
    let expected = [
        beyond.clone(),
        beyond.clone(),
        // The offset 1 of an empty source: nothing copied, no fillers.
        line(0, ""),
        beyond.clone(),
        format!("LENGTH{:>9}\n", 5),
        // The last character, D, at the offset 10, after four spaces.
        line(0, ""),
        format!("LENGTH{:>9}\n", 10),
        beyond.clone(),
        // Into a LOB opened READ ONLY: ORA-22994 first.
        beyond,
        // The last byte, O, at the offset 3, after two zero bytes.
        line(0, ""),
        format!("LENGTH{:>9}\n", 3),
    ]
    .concat();
    let ended = format!("exit Some(0)\n--- out\n{expected}--- errors\n");
    for input in [&database, &answers] {
        let o = cobaltite().args(["run", "--dialect", "ibm", "--sql", "oracle", "--input"]).arg(input).arg(&program).current_dir(&work).output().unwrap();
        assert_eq!(shown(&o), ended, "run with {}", input.display());
        let java = java_one_logged("lobafterend", &program, &[], input, &work, None).unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(shown(&java), ended, "in Java with {}", input.display());
    }
    let _ = fs::remove_dir_all(&work);
}

#[test]
#[ignore = "needs an Oracle database: set COBALTITE_ORACLE, see tools/oracle-test.sh"]
fn refused_with_the_database() {
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("oracle-refused-{}", std::process::id()));
    fs::create_dir_all(&work).unwrap();
    let options = native::options().unwrap_or_else(|why| panic!("{why}"));
    let mut names: Vec<String> = fs::read_dir(REFUSED).unwrap().flatten().filter_map(|e| e.file_name().to_str()?.strip_suffix(".cbl").map(String::from)).collect();
    names.sort();
    assert!(names.len() >= 66, "only {} programs in {REFUSED}", names.len());
    for name in REFUSED_BEFORE_THE_RUN {
        assert!(names.iter().any(|n| n == name), "{name} of REFUSED_BEFORE_THE_RUN is no program of tests/oracle-refused");
    }
    // A program at a time before; now the programs which share no table at once, each with its
    // own files, and the messages in the order of the names as before.
    let wrong = about_each_program(Path::new(REFUSED), &names, |name| refused_one(name, &work, options));
    assert!(wrong.is_empty(), "{} of {} programs are not refused as they should be:\n{}", wrong.len(), names.len(), wrong.join("\n\n"));
    fs::remove_dir_all(&work).unwrap();
}

/// The programs of the rows with the state `defect` in design/cases/procobol-host-variables.tsv: `<id>.out` is what the
/// program should show, or `<id>.why` what the message which should refuse it has, both from the page of the row.
const DEFECTS: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/oracle-defects");

/// Whether the program `name` of `folder` does what its `.out` or `.why` says with `run`, compiled and in Java; else
/// what it does.
fn does_what_the_page_says(folder: &Path, name: &str, work: &Path, options: &[String]) -> Result<(), String> {
    let source = folder.join(format!("{name}.cbl"));
    let read = |extension: &str| fs::read_to_string(folder.join(format!("{name}.{extension}"))).ok();
    let (out, why) = (read("out"), read("why"));
    let right = |o: &Output| match &why {
        Some(why) => !o.status.success() && String::from_utf8_lossy(&o.stderr).contains(why.trim()),
        None => o.status.success() && Some(String::from_utf8_lossy(&o.stdout).into_owned()) == out,
    };
    let more: Vec<String> = read("args").unwrap_or_default().split_whitespace().map(String::from).collect();
    let database = with_database(work, name, false);
    let ran = cobaltite().arg("run").arg("--input").arg(&database).args(&more).arg(&source).current_dir(work).output().unwrap();
    let program = work.join(name);
    let mut compiled = cobaltite().arg("compile").args(options).args(&more).arg(&source).arg("-o").arg(&program).output().unwrap();
    if compiled.status.success() {
        compiled = Command::new(&program).env("COBALTITE_INPUT", &database).current_dir(work).output().unwrap();
    }
    for (how, o) in [("run", &ran), ("compiled", &compiled)] {
        if !right(o) {
            return Err(format!("{name} {how}:\n{}", shown(o)));
        }
    }
    match refused_in_java_one(name, &source, &more, &database, work) {
        Ok(o) if right(&o) => Ok(()),
        Ok(o) => Err(format!("{name} in Java:\n{}", shown(&o))),
        Err(e) if why.as_ref().is_some_and(|w| e.contains(w.trim())) => Ok(()),
        Err(e) => Err(format!("{name} in Java: {e}")),
    }
}

/// A row with the state `defect` is still one: when its program does what the page says, the row gets the state `ok`,
/// and the program goes to `tests/oracle` or `tests/oracle-refused`. That each such row has its program and each
/// program its row: `tests/design_cases.rs` of cobaltite-rules.
#[test]
#[ignore = "needs an Oracle database: set COBALTITE_ORACLE, see tools/oracle-test.sh"]
fn defects_with_the_database() {
    let _serially = COBALTITE_PROGRAM_TABLES.lock().unwrap_or_else(|e| e.into_inner());
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("oracle-defects-{}", std::process::id()));
    fs::create_dir_all(&work).unwrap();
    let options = native::options().unwrap_or_else(|why| panic!("{why}"));
    // One which is right, so that a database which does not answer is not taken for defects.
    does_what_the_page_says(Path::new(PROGRAMS), "hostnum", &work, options).unwrap_or_else(|e| panic!("{e}"));
    let mut names: Vec<String> = fs::read_dir(DEFECTS).unwrap().flatten().filter_map(|e| e.file_name().to_str()?.strip_suffix(".cbl").map(String::from)).collect();
    names.sort();
    let right = about_each_program(Path::new(DEFECTS), &names, |name| match does_what_the_page_says(Path::new(DEFECTS), name, &work, options) {
        Ok(()) => vec![name.to_uppercase()],
        Err(how) => {
            println!("{how}");
            Vec::new()
        }
    });
    assert!(right.is_empty(), "no defects any more: {}: give their rows in design/cases/procobol-host-variables.tsv the state `ok` and move their programs to tests/oracle or tests/oracle-refused", right.join(", "));
    fs::remove_dir_all(&work).unwrap();
}

/// The sample programs of the Pro*COBOL Programmer's Guide 12.1 in Japanese, an HTML page each
/// chapter, in `reference/` (reference/README.md). Their text is Oracle's, so it is not in the
/// repository: the test takes them from the guide, with the tables DEPT and EMP and their rows
/// ("DEPT表およびEMP表のサンプル", pco02prc.htm) and the packages of CALLDEMO.SQL and SAMPLE11.SQL
/// (pco06pls.htm), and `tests/oracle-samples` has what each does here.
const GUIDE: &str = "reference/oracle/pro-cobol-12.1-programmers-guide-ja";
const SAMPLES: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/oracle-samples");

/// The sample programs which this test runs, by their PROGRAM-ID, with the names of their files in
/// `tests/oracle-samples`: `<name>.out` what the program displays, `<name>.in` what is typed at the
/// terminal, `<name>.args` options other than `--dialect ibm --sql oracle --preprocess` (the last for
/// the SQLCA and ORACA of `EXEC SQL INCLUDE`, which are built in).
const SAMPLE_PROGRAMS: [(&str, &str); 12] = [
    ("QUERY", "sample1"),
    ("CURSOR-OPS", "sample2"),
    ("HOST-TABLES", "sample3"),
    ("DTY-EQUIV", "sample4"),
    ("DYNSQL1", "sample6"),
    ("DYNSQL2", "sample7"),
    ("DYNSQL3", "sample8"),
    ("CALL-STORED-PROC", "sample9"),
    ("DYNSQL4", "sample10"),
    ("CURSOR-VARIABLES", "sample11"),
    ("ANSIDYNSQL4", "sample12"),
    ("TABLE-OF-GROUP-ITEMS", "sample14"),
];

/// Where the guide is: COBALTITE_PROCOBOL_GUIDE, `reference/` of this checkout, or that of the
/// main one, as a worktree of git has none; or why it is not there.
fn guide() -> Result<PathBuf, String> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut candidates: Vec<PathBuf> = std::env::var_os("COBALTITE_PROCOBOL_GUIDE").map(PathBuf::from).into_iter().collect();
    candidates.push(root.join(GUIDE));
    if let Ok(o) = Command::new("git").args(["rev-parse", "--path-format=absolute", "--git-common-dir"]).current_dir(&root).output() {
        if let Some(main) = Path::new(String::from_utf8_lossy(&o.stdout).trim()).parent().filter(|_| o.status.success()) {
            candidates.push(main.join(GUIDE));
        }
    }
    match candidates.iter().find(|c| c.join("pco02prc.htm").is_file()) {
        Some(found) => Ok(found.clone()),
        None => Err(format!(
            "the Pro*COBOL Programmer's Guide 12.1 in Japanese (reference/README.md) is not at {}; COBALTITE_PROCOBOL_GUIDE can tell where it is",
            candidates.iter().map(|c| c.display().to_string()).collect::<Vec<_>>().join(", ")
        )),
    }
}

/// The texts of the `<pre>` elements of a page of the guide, without their tags.
fn pre_texts(page: &Path) -> Vec<String> {
    let html = fs::read_to_string(page).unwrap().replace('\r', "");
    let mut texts = Vec::new();
    let mut rest = html.as_str();
    while let Some(at) = rest.find("<pre") {
        let after = &rest[at..];
        let (Some(open), Some(close)) = (after.find('>'), after.find("</pre>")) else { break };
        let mut text = String::new();
        let mut in_tag = false;
        for c in after[open + 1..close].chars() {
            match c {
                '<' => in_tag = true,
                '>' if in_tag => in_tag = false,
                _ if !in_tag => text.push(c),
                _ => {}
            }
        }
        let text = text.replace("&lt;", "<").replace("&gt;", ">").replace("&quot;", "\"").replace("&#39;", "'").replace("&nbsp;", " ").replace("&amp;", "&");
        texts.push(text.strip_prefix('\n').unwrap_or(&text).to_string());
        rest = &after[close + "</pre>".len()..];
    }
    texts
}

/// The sample programs in the pages of the guide, by the names of their files.
fn sample_programs(guide: &Path) -> Vec<(&'static str, String)> {
    let mut pages: Vec<PathBuf> = fs::read_dir(guide).unwrap().flatten().map(|e| e.path()).filter(|p| p.file_name().unwrap().to_string_lossy().starts_with("pco") && p.extension().is_some_and(|e| e == "htm")).collect();
    pages.sort();
    let mut found = Vec::new();
    for page in pages {
        for text in pre_texts(&page) {
            let Some(at) = text.find("PROGRAM-ID.") else { continue };
            let id: String = text[at + "PROGRAM-ID.".len()..].trim_start().chars().take_while(|c| c.is_ascii_alphanumeric() || *c == '-').collect();
            if let Some((_, name)) = SAMPLE_PROGRAMS.iter().find(|(i, _)| *i == id) {
                // The guide sets the first comment lines of Samples 1 and 4 without the six
                // columns of the sequence area, so that `*` is in column 1 (pco02prc.htm,
                // pco04dat.htm): they are comments as in the other samples, in column 7.
                let lines: Vec<String> = text.lines().map(|l| if l.starts_with('*') { format!("      {l}") } else { l.to_string() }).collect();
                found.push((*name, lines.join("\n") + "\n"));
            }
        }
    }
    found
}

/// The statements which make the tables DEPT and EMP with their rows, and the packages of the
/// samples, as the guide has them; a statement which Oracle refuses, as DROP of what is not there,
/// is left.
fn sample_schema(guide: &Path) -> Vec<String> {
    // What the samples left is removed first: the tables they make, as IMAGE of Sample 4.
    let mut statements = vec!["BEGIN FOR t IN (SELECT table_name FROM user_tables) LOOP EXECUTE IMMEDIATE 'DROP TABLE \"' || t.table_name || '\" CASCADE CONSTRAINTS PURGE'; END LOOP; END;".to_string()];
    let concepts = pre_texts(&guide.join("pco02prc.htm"));
    let tables = concepts.iter().find(|t| t.contains("CREATE TABLE DEPT")).expect("the definitions of DEPT and EMP");
    statements.extend(tables.split(';').map(str::trim).filter(|s| !s.is_empty()).map(String::from));
    let rows = concepts.iter().find(|t| t.trim_start().starts_with("DEPTNO")).expect("the rows of DEPT and EMP");
    let mut counted = Vec::new();
    for listing in rows.split("\n\n").filter(|l| !l.trim().is_empty()) {
        let lines: Vec<&str> = listing.lines().collect();
        // The columns are where the dashes under their names are.
        let mut extents = Vec::new();
        let mut start = None;
        for (i, c) in lines[1].char_indices().chain([(lines[1].len(), ' ')]) {
            match (c, start) {
                ('-', None) => start = Some(i),
                (' ', Some(s)) => {
                    extents.push((s, i));
                    start = None;
                }
                _ => {}
            }
        }
        let cell = |line: &str, (s, e): (usize, usize), last: bool| line.get(s..if last { line.len() } else { e.min(line.len()) }).unwrap_or("").trim().to_string();
        let names: Vec<String> = extents.iter().enumerate().map(|(i, x)| cell(lines[0], *x, i + 1 == extents.len())).collect();
        let table = if names.contains(&"DNAME".to_string()) { "DEPT" } else { "EMP" };
        let mut count = 0;
        for line in lines[2..].iter().filter(|l| !l.trim().is_empty()) {
            let values: Vec<String> = extents
                .iter()
                .enumerate()
                .map(|(i, x)| {
                    let v = cell(line, *x, i + 1 == extents.len());
                    if v.is_empty() {
                        "NULL".to_string()
                    } else if names[i] == "HIREDATE" {
                        format!("TO_DATE('{v}', 'DD-MON-RR', 'NLS_DATE_LANGUAGE=AMERICAN')")
                    } else if v.chars().all(|c| c.is_ascii_digit() || c == '.') {
                        v
                    } else {
                        format!("'{v}'")
                    }
                })
                .collect();
            statements.push(format!("INSERT INTO {table} ({}) VALUES ({})", names.join(", "), values.join(", ")));
            count += 1;
        }
        counted.push((table, count));
    }
    // The rows of the guide: 4 departments and 14 employees.
    assert_eq!(counted, [("DEPT", 4), ("EMP", 14)], "the rows of DEPT and EMP in the guide");
    // CALLDEMO.SQL of Sample 9 and SAMPLE11.SQL, each unit ended by a line `/`, as SQL*Plus takes
    // them; SAMPLE11.SQL begins with CONNECT of SQL*Plus.
    for text in pre_texts(&guide.join("pco06pls.htm")).iter().filter(|t| t.contains("CREATE OR REPLACE PACKAGE calldemo") || t.contains("CREATE OR REPLACE PACKAGE emp_demo_pkg")) {
        let mut unit = String::new();
        for line in text.lines().filter(|l| !l.starts_with("CONNECT ")) {
            if line.trim() == "/" {
                statements.push(std::mem::take(&mut unit).trim().to_string());
            } else {
                unit.push_str(line);
                unit.push('\n');
            }
        }
    }
    statements
}

/// Makes the tables and packages of the samples again, as user SCOTT, which tools/oracle-db.sh
/// makes.
fn make_sample_schema(at: &str, statements: &[String]) {
    use cobaltite_description::sql::database::Database;
    let mut db = cobaltite_description::sql::Oracle::new(at.to_string(), None);
    db.connect("SCOTT", "TIGER", None).unwrap_or_else(|e| panic!("SCOTT/TIGER, which tools/oracle-db.sh makes: {e:?}"));
    for s in statements {
        db.execute(&s.as_str().into(), &mut []).unwrap_or_else(|e| panic!("{s}: {e:?}"));
    }
    db.commit().unwrap();
    db.disconnect().unwrap();
}

/// What the command does, given what is typed at the terminal.
fn typed_at(command: &mut Command, typed: &[u8]) -> Output {
    use std::io::Write;
    use std::process::Stdio;
    let mut child = command.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
    child.stdin.take().unwrap().write_all(typed).unwrap();
    child.wait_with_output().unwrap()
}

/// The sample programs of the guide, with `run`, each after the tables are made again: each
/// displays what `tests/oracle-samples/<name>.out` has. Without the guide it fails.
/// `<program>-<case>` is another input of the program. Sample Programs 10 and 12 take any statement
/// (Pro*COBOL Programmer's Guide 10.2, 11-34, 10-22): with an INSERT, UPDATE, DELETE or CREATE TABLE, OPEN
/// executes it (11-22), DESCRIBE finds no select-list items (11-25), and SQLERRD(3) has the rows; these cases
/// run compiled and in Java too.
#[test]
#[ignore = "needs an Oracle database: set COBALTITE_ORACLE, see tools/oracle-test.sh"]
fn samples_of_the_guide() {
    let guide = guide().unwrap_or_else(|why| panic!("{why}"));
    let expected: Vec<String> = fs::read_dir(SAMPLES).unwrap().flatten().filter_map(|e| e.file_name().to_str()?.strip_suffix(".out").map(String::from)).collect();
    let without: Vec<&str> = SAMPLE_PROGRAMS.iter().map(|(_, n)| *n).filter(|n| !expected.iter().any(|e| e.split('-').next() == Some(*n))).collect();
    assert!(without.is_empty(), "programs of SAMPLE_PROGRAMS without a .out in {SAMPLES}: {without:?}");
    let at = std::env::var("COBALTITE_ORACLE").expect("COBALTITE_ORACLE is the connect string of the database");
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("oracle-samples-{}", std::process::id()));
    fs::create_dir_all(&work).unwrap();
    let schema = sample_schema(&guide);
    let programs = sample_programs(&guide);
    let mut names: Vec<String> = fs::read_dir(SAMPLES).unwrap().flatten().filter_map(|e| e.file_name().to_str()?.strip_suffix(".out").map(String::from)).collect();
    names.sort();
    let native = native::options().unwrap_or_else(|why| panic!("{why}"));
    let mut wrong = Vec::new();
    for name in &names {
        let program = name.split('-').next().unwrap();
        let Some((_, text)) = programs.iter().find(|(n, _)| *n == program) else {
            wrong.push(format!("{name} is not in the guide at {}", guide.display()));
            continue;
        };
        let source = work.join(format!("{name}.cbl"));
        fs::write(&source, text).unwrap();
        let more: Vec<String> = fs::read_to_string(Path::new(SAMPLES).join(format!("{program}.args"))).unwrap_or_default().split_whitespace().map(String::from).collect();
        // What is typed at the terminal: ACCEPT takes the lines of the standard input.
        let typed = fs::read(Path::new(SAMPLES).join(format!("{name}.in"))).unwrap_or_default();
        let accept = if typed.is_empty() { "" } else { "accept = \"standard-input\"\n" };
        let database = work.join(format!("{name}.toml"));
        fs::write(&database, format!("format = 1\n{accept}[database]\nkind = \"oracle\"\nconnect = \"{at}\"\n")).unwrap();
        let mut run = cobaltite();
        run.arg("run").arg("--input").arg(&database).args(["--dialect", "ibm", "--sql", "oracle", "--preprocess"]).args(&more).arg(&source).current_dir(&work);
        make_sample_schema(&at, &schema);
        let o = typed_at(&mut run, &typed);
        let expected = fs::read_to_string(Path::new(SAMPLES).join(format!("{name}.out"))).unwrap();
        let got = shown(&o);
        if std::env::var_os("COBALTITE_WRITE_SAMPLES").is_some() {
            fs::write(Path::new(SAMPLES).join(format!("{name}.out")), String::from_utf8_lossy(&o.stdout).as_ref()).unwrap();
        }
        if got != format!("exit Some(0)\n--- out\n{expected}--- errors\n") {
            wrong.push(format!("{name}:\n{got}"));
        }
        if program == name {
            continue;
        }
        let more: Vec<String> = std::iter::once("--preprocess".to_string()).chain(more).collect();
        let compiled = work.join(name);
        let made = cobaltite().arg("compile").args(native).args(["--dialect", "ibm", "--sql", "oracle"]).args(&more).arg(&source).arg("-o").arg(&compiled).output().unwrap();
        // A program translated to Java reads the terminal for ACCEPT and takes no `accept`.
        let database_of_java = work.join(format!("{name}-java.toml"));
        fs::write(&database_of_java, format!("format = 1\n[database]\nkind = \"oracle\"\nconnect = \"{at}\"\n")).unwrap();
        let mut others = Vec::new();
        match made.status.success() {
            true => {
                let mut command = Command::new(&compiled);
                command.env("COBALTITE_INPUT", &database).current_dir(&work);
                others.push(("compiled", Ok(command)));
            }
            false => others.push(("compiled", Err(shown(&made)))),
        }
        others.push(("java", java_command(name, &source, &more, &database_of_java, &work, None, &[ojdbc()])));
        for (how, command) in others {
            make_sample_schema(&at, &schema);
            let got = command.map(|mut c| shown(&typed_at(&mut c, &typed))).unwrap_or_else(|why| why);
            if got != format!("exit Some(0)\n--- out\n{expected}--- errors\n") {
                wrong.push(format!("{name} {how}:\n{got}"));
            }
        }
    }
    println!("{} sample programs of the guide at {}", names.len(), guide.display());
    assert!(!names.is_empty());
    assert!(wrong.is_empty(), "{} of {} sample programs differ from what they should do:\n{}", wrong.len(), names.len(), wrong.join("\n\n"));
    fs::remove_dir_all(&work).unwrap();
}

/// CSTOP of COBSQL "forces COBSQL to load the stop run module that performs a rollback if the application
/// terminates abnormally" (kzt1742952534548), and Oracle rolls back what a program which "terminates unusually"
/// did not commit (Pro*COBOL Developer's Guide 26, 3.5, 3.6, 3.9). So on Windows (CSTOP "is not available on UNIX")
/// CSTOP is taken and changes nothing, as each way of running a program does that rollback: a COBSQL program with
/// CSTOP inserts a row and then ends with a
/// run-time error (OPEN of a file which is not there, no FILE STATUS), with a refusal (a text beyond the
/// range of a NUMBER for a number, as `text-number-form` of `tests/oracle-refused`), or with STOP RUN and no COMMIT,
/// `run`, compiled and in Java (JDBC). After each a session of its own finds no row, and can lock the table at
/// once, so the transaction is over; after a COMMIT and the same error the row is there.
#[test]
#[ignore = "needs an Oracle database: set COBALTITE_ORACLE, see tools/oracle-test.sh"]
fn cstop_abnormal_end_rolls_back_kzt1742952534548() {
    use cobaltite_description::sql::database::Database;
    let at = std::env::var("COBALTITE_ORACLE").expect("COBALTITE_ORACLE is the connect string of the database");
    let options = native::options().unwrap_or_else(|why| panic!("{why}"));
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("oracle-cstop-{}", std::process::id()));
    fs::create_dir_all(&work).unwrap();
    let mut db = cobaltite_description::sql::Oracle::new(at.clone(), None);
    db.connect("COBALTITE", "COBALTITE", None).unwrap_or_else(|e| panic!("COBALTITE/COBALTITE, which tools/oracle-db.sh makes: {e:?}"));
    let _ = db.execute(&"DROP TABLE CBL_CSTOP".into(), &mut []);
    db.execute(&"CREATE TABLE CBL_CSTOP (N NUMBER(4) PRIMARY KEY)".into(), &mut []).unwrap();
    db.commit().unwrap();
    let database = work.join("database.toml");
    let environment = "format = 1\nenvironment = { NLS_LANG = \"AMERICAN_AMERICA.AL32UTF8\" }\n";
    let at_database = format!("[database]\nkind = \"oracle:23\"\nconnect = \"{at}\"\n");
    // Each way of running takes the place of the file from `[files]`: without it the OPEN would be refused, as the
    // description does not place the file (docs/using/input/README.md), in Java too (T0479).
    fs::write(&database, format!("{environment}[files]\n\"cbl-cstop-absent.dat\" = \"cbl-cstop-absent.dat\"\n{at_database}")).unwrap();
    // CSTOP "is not available on UNIX" (kzt1742952534548): the rules tell Windows.
    let windows = work.join("windows.toml");
    fs::write(&windows, "format = 1\nname = 'windows'\nextends = ['MF']\nplatform = 'windows'\n").unwrap();
    let windows_rules = windows.display().to_string();
    let reading = ["--dialect", "mf", "--sql", "oracle", "--preprocess", "--rules", windows_rules.as_str()];
    let program = |name: &str, ending: &[&str]| {
        let id = format!("PROGRAM-ID. {name}.");
        let lines = [
            "IDENTIFICATION DIVISION.",
            id.as_str(),
            "ENVIRONMENT DIVISION.",
            "INPUT-OUTPUT SECTION.",
            "FILE-CONTROL.",
            "    SELECT ABSENT-FILE ASSIGN TO \"cbl-cstop-absent.dat\"",
            "        ORGANIZATION LINE SEQUENTIAL.",
            "DATA DIVISION.",
            "FILE SECTION.",
            "FD ABSENT-FILE.",
            "01 ABSENT-LINE PIC X(10).",
            "WORKING-STORAGE SECTION.",
            "    EXEC SQL INCLUDE SQLCA END-EXEC.",
            "01 USR PIC X(10) VALUE \"COBALTITE\".",
            "01 PWD PIC X(10) VALUE \"COBALTITE\".",
            "01 NUM PIC S9(4).",
            "PROCEDURE DIVISION.",
            "    EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.",
            "    EXEC SQL INSERT INTO CBL_CSTOP VALUES (1) END-EXEC.",
            "    IF SQLCODE = 0",
            "        DISPLAY \"INSERTED\"",
            "    END-IF.",
        ];
        let body: String = lines.iter().chain(ending).chain(&["    STOP RUN."]).map(|l| format!("       {l}\n")).collect();
        let path = work.join(format!("{}.cbl", name.to_ascii_lowercase()));
        fs::write(&path, format!("      $SET P(cobsql) CSTOP END-C ENDP\n{body}")).unwrap();
        path
    };
    let open = "    OPEN INPUT ABSENT-FILE.";
    let not_known = ["    EXEC SQL SELECT '1E126' INTO :NUM FROM DUAL END-EXEC."];
    // The name, how it ends, what standard error has, and whether the row is kept. A run-time error has 32 by the platform of the rules,
    // Windows (emrunt, 4.2.6 of Server Express 2.0).
    let endings: [(&str, Vec<&str>, Option<i32>, &str, u64); 4] = [
        ("CSTOPERR", vec![open], Some(32), "status 35", 0),
        ("CSTOPREF", not_known.to_vec(), Some(3), "beyond the range of a NUMBER", 0),
        ("CSTOPRUN", vec![], Some(0), "", 0),
        ("CSTOPCOM", vec!["    EXEC SQL COMMIT END-EXEC.", open], Some(32), "status 35", 1),
    ];
    let mut wrong = Vec::new();
    for (name, ending, code, error, kept) in &endings {
        let source = program(name, ending);
        let compiled = work.join(name.to_ascii_lowercase());
        let made = cobaltite().arg("compile").args(options).args(reading).arg(&source).arg("-o").arg(&compiled).output().unwrap();
        assert!(made.status.success(), "{name}: not compiled\n{}", shown(&made));
        let ways: [(&str, Box<dyn Fn() -> Output + '_>); 3] = [
            ("run", Box::new(|| cobaltite().arg("run").arg("--input").arg(&database).args(reading).arg(&source).current_dir(&work).output().unwrap())),
            ("compiled", Box::new(|| Command::new(&compiled).env("COBALTITE_INPUT", &database).current_dir(&work).output().unwrap())),
            (
                "in Java",
                Box::new(|| {
                    let more: Vec<String> = ["--dialect", "mf", "--preprocess", "--rules"].map(String::from).into_iter().chain([windows.display().to_string()]).collect();
                    java_one_logged(name, &source, &more, &database, &work, None).unwrap_or_else(|e| panic!("{name}: {e}"))
                }),
            ),
        ];
        for (how, way) in &ways {
            let o = way();
            let errors = String::from_utf8_lossy(&o.stderr).into_owned();
            if o.status.code() != *code || String::from_utf8_lossy(&o.stdout) != "INSERTED\n" || !errors.contains(error) {
                wrong.push(format!("{name} {how}:\n{}", shown(&o)));
            }
            // The transaction of the program is over at once: the table can be locked, which a row lock of an
            // open transaction would stop with ORA-00054. The server ends the session when its connection
            // closes, which may take a moment after the process has ended.
            let locked = (0..40).any(|_| {
                let done = db.execute(&"LOCK TABLE CBL_CSTOP IN EXCLUSIVE MODE NOWAIT".into(), &mut []).is_ok();
                if !done {
                    std::thread::sleep(std::time::Duration::from_millis(250));
                }
                done
            });
            let found = db.execute(&"DELETE FROM CBL_CSTOP".into(), &mut []).unwrap();
            db.commit().unwrap();
            if !locked || found != *kept {
                wrong.push(format!("{name} {how}: the table could {}be locked, and {found} rows were kept, not {kept}", if locked { "" } else { "not " }));
            }
        }
    }
    db.execute(&"DROP TABLE CBL_CSTOP".into(), &mut []).unwrap();
    db.commit().unwrap();
    db.disconnect().unwrap();
    assert!(wrong.is_empty(), "{}", wrong.join("\n\n"));
    let _ = fs::remove_dir_all(&work);
}

/// USQ056 with the database: `plsql = "interpreter"`, NLS_LANG in US7ASCII at this database in
/// AL32UTF8, a block which inserts a row and gives a text bind variable a value of 8192 bytes, one
/// more than the bind of the client. Oracle Database Free 23.26.4 gives it back cut to 8191 bytes
/// without an error (OCI Programmer's Guide 19c, GUID-2A4C92CD; T0455). By default the run is
/// refused after the block, and the row which the block inserted is not kept, as for every refusal
/// (Pro*COBOL Developer's Guide 26, 3.5, 3.6: what a program which ends unusually did not commit is
/// rolled back); with `measured` the value is cut as Oracle does, and the program commits the row. TXT, a
/// PIC X with PICX=VARCHAR2, is a text bind (Pro*COBOL Programmer's Guide 10.2, 14-25).
#[test]
#[ignore = "needs an Oracle database: set COBALTITE_ORACLE, see tools/oracle-test.sh"]
fn a_text_bind_cut_by_the_interpreter_usq056() {
    use cobaltite_description::sql::database::Database;
    let at = std::env::var("COBALTITE_ORACLE").expect("COBALTITE_ORACLE is the connect string of the database");
    let mut db = cobaltite_description::sql::Oracle::new(at.clone(), None);
    db.connect("COBALTITE", "COBALTITE", None).unwrap_or_else(|e| panic!("COBALTITE/COBALTITE, which tools/oracle-db.sh makes: {e:?}"));
    let _ = db.execute(&"DROP TABLE CBL_USQ056".into(), &mut []);
    db.execute(&"CREATE TABLE CBL_USQ056 (N NUMBER(4))".into(), &mut []).unwrap();
    db.commit().unwrap();
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("oracle-usq056-{}", std::process::id()));
    fs::create_dir_all(&work).unwrap();
    let lines = [
        "IDENTIFICATION DIVISION.",
        "PROGRAM-ID. USQ056.",
        "DATA DIVISION.",
        "WORKING-STORAGE SECTION.",
        "01 SQLCA.",
        "   05 SQLCAID PIC X(8).",
        "   05 SQLCABC PIC S9(9) COMP-5.",
        "   05 SQLCODE PIC S9(9) COMP-5.",
        "   05 SQLERRM.",
        "      49 SQLERRML PIC S9(4) COMP-5.",
        "      49 SQLERRMC PIC X(70).",
        "   05 SQLERRP PIC X(8).",
        "   05 SQLERRD OCCURS 6 TIMES PIC S9(9) COMP-5.",
        "   05 SQLWARN PIC X(8).",
        "   05 SQLEXT PIC X(8).",
        "01 USR PIC X(10) VALUE \"COBALTITE\".",
        "01 PWD PIC X(10) VALUE \"COBALTITE\".",
        "01 TXT PIC X(8191).",
        "PROCEDURE DIVISION.",
        "    EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.",
        "    EXEC SQL EXECUTE BEGIN INSERT INTO CBL_USQ056 VALUES (1);",
        "    :TXT := RPAD('a', 8192, 'b'); END;",
        "    END-EXEC.",
        "    DISPLAY \"GIVEN \" TXT(8189:3) \"|\".",
        "    EXEC SQL COMMIT WORK RELEASE END-EXEC.",
        "    STOP RUN.",
    ];
    let source = work.join("usq056.cbl");
    fs::write(&source, lines.map(|l| format!("       {l}\n")).concat()).unwrap();
    let database = work.join("database.toml");
    fs::write(&database, format!("format = 1\nenvironment = {{ NLS_LANG = \"AMERICAN_AMERICA.US7ASCII\" }}\n\n[database]\nkind = \"oracle:23\"\nconnect = \"{at}\"\nplsql = \"interpreter\"\n")).unwrap();
    let run = |level: Option<&str>| {
        let mut c = cobaltite();
        c.args(["run", "--dialect", "ibm", "--sql", "oracle", "--precompiler-option", "PICX=VARCHAR2"]);
        if let Some(level) = level {
            c.args(["--unspecified", level]);
        }
        c.arg("--input").arg(&database).arg(&source).current_dir(&work).output().unwrap()
    };
    // The rows kept, once the session of the program is over (the table can be locked).
    let mut kept = || {
        let locked = (0..40).any(|_| {
            let done = db.execute(&"LOCK TABLE CBL_USQ056 IN EXCLUSIVE MODE NOWAIT".into(), &mut []).is_ok();
            if !done {
                std::thread::sleep(std::time::Duration::from_millis(250));
            }
            done
        });
        assert!(locked, "the transaction of the program is still open");
        let found = db.execute(&"DELETE FROM CBL_USQ056".into(), &mut []).unwrap();
        db.commit().unwrap();
        found
    };
    let refused = run(None);
    let errors = String::from_utf8_lossy(&refused.stderr).into_owned();
    assert!(refused.stdout.is_empty() && !refused.status.success(), "{}", shown(&refused));
    assert!(errors.contains("a value of 8192 bytes") && errors.contains("USQ056 unspecified.sql.block-text-bind-cut"), "{}", shown(&refused));
    assert_eq!(kept(), 0);
    let measured = run(Some("USQ056=measured"));
    assert_eq!(String::from_utf8_lossy(&measured.stdout), "GIVEN bbb|\n", "{}", shown(&measured));
    assert!(measured.status.success() && String::from_utf8_lossy(&measured.stderr).contains("USQ056"), "{}", shown(&measured));
    assert_eq!(kept(), 1);
    db.execute(&"DROP TABLE CBL_USQ056".into(), &mut []).unwrap();
    db.commit().unwrap();
    db.disconnect().unwrap();
    let _ = fs::remove_dir_all(&work);
}

/// USQ056 with `plsql = "database"` (T0506): NLS_LANG in US7ASCII at this database in AL32UTF8, a
/// block which inserts a row and gives a text bind variable a value. Oracle Database Free 23.26.4
/// binds it through OCI as 8191 characters of NLS_LANG, 8191 bytes, and gives a longer value back
/// cut to them without an error (OCI Programmer's Guide 19c, GUID-2A4C92CD; T0455), so that a value
/// which comes back with more than 8190 bytes (the bytes of the bind less one character) may be one
/// cut, which Cobaltite cannot tell:
/// - 8192 bytes, cut to 8191 by Oracle: refused by default after the block, and the row which it
///   inserted is not kept (Pro*COBOL Developer's Guide 26, 3.5, 3.6); with `measured` the value is
///   the one Oracle cut, with the notice, and the row is committed.
/// - 8191 bytes, not cut but as long as a cut one: the same.
/// - 8190 bytes: no point, the value as it is.
///
/// The same for a block which also has a host table (bound as a PL/SQL table, G 6-10), and for a CALL
/// of a procedure with an IN OUT VARCHAR2. Java, whose JDBC driver gives the whole value, cuts it as
/// OCI does and decides the same way (`Jdbc.cutGiven`, `usq056After`). A CALL whose procedure gives
/// more than the 24573 bytes which PL/SQL has for the bind through OCI ends in run with DPI-1037
/// and ORA-01406 of ODPI-C, which run refuses saying so (T0533, `Oracle::failed_block`), and Java refuses it with the same message. TXT, two items of level 49 with VARCHAR=YES, is a
/// VARCHAR host variable, a text bind (Pro*COBOL Programmer's Guide 10.2, 4-21, 14-31), which sends
/// the one character of its length, so that the value is also the point USQ096 (T0634), which is accepted here: a PIC X(9000) would send its 9000 bytes, more than the bind of
/// the client.
#[test]
#[ignore = "needs an Oracle database: set COBALTITE_ORACLE, see tools/oracle-test.sh"]
fn a_text_bind_cut_usq056_with_the_database_t0506() {
    use cobaltite_description::sql::database::Database;
    let at = std::env::var("COBALTITE_ORACLE").expect("COBALTITE_ORACLE is the connect string of the database");
    let mut db = cobaltite_description::sql::Oracle::new(at.clone(), None);
    db.connect("COBALTITE", "COBALTITE", None).unwrap_or_else(|e| panic!("COBALTITE/COBALTITE, which tools/oracle-db.sh makes: {e:?}"));
    let _ = db.execute(&"DROP TABLE CBL_T0506".into(), &mut []);
    db.execute(&"CREATE TABLE CBL_T0506 (N NUMBER(4))".into(), &mut []).unwrap();
    db.execute(&"CREATE OR REPLACE PROCEDURE CBL_T0506P(N IN NUMBER, T IN OUT VARCHAR2) AS BEGIN INSERT INTO CBL_T0506 VALUES (1); T := RPAD('a', N, 'b'); END;".into(), &mut []).unwrap();
    db.commit().unwrap();
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("oracle-t0506-{}", std::process::id()));
    fs::create_dir_all(&work).unwrap();
    // `how`: "block", "table" (a block with a host table too) or "call".
    let program = |n: usize, how: &str| {
        let statement: Vec<String> = match how {
            "call" => vec![format!("    EXEC SQL CALL CBL_T0506P({n}, :TXT) END-EXEC.")],
            _ => {
                let mut lines = vec!["    EXEC SQL EXECUTE BEGIN INSERT INTO CBL_T0506 VALUES (1);".to_string()];
                if how == "table" {
                    lines.push("    :NUMS(1) := 7;".to_string());
                }
                lines.extend([format!("    :TXT := RPAD('a', {n}, 'b'); END;"), "    END-EXEC.".to_string()]);
                lines
            }
        };
        let mut lines: Vec<String> = [
            "IDENTIFICATION DIVISION.",
            "PROGRAM-ID. T0506.",
            "DATA DIVISION.",
            "WORKING-STORAGE SECTION.",
            "01 SQLCA.",
            "   05 SQLCAID PIC X(8).",
            "   05 SQLCABC PIC S9(9) COMP-5.",
            "   05 SQLCODE PIC S9(9) COMP-5.",
            "   05 SQLERRM.",
            "      49 SQLERRML PIC S9(4) COMP-5.",
            "      49 SQLERRMC PIC X(70).",
            "   05 SQLERRP PIC X(8).",
            "   05 SQLERRD OCCURS 6 TIMES PIC S9(9) COMP-5.",
            "   05 SQLWARN PIC X(8).",
            "   05 SQLEXT PIC X(8).",
            "01 USR PIC X(10) VALUE \"COBALTITE\".",
            "01 PWD PIC X(10) VALUE \"COBALTITE\".",
            "01 NUMS PIC S9(4) COMP-5 OCCURS 2 VALUE 0.",
            "01 TXT.",
            "   49 TXT-LEN PIC S9(4) COMP-5 VALUE 1.",
            "   49 TXT-ARR PIC X(9000) VALUE \"x\".",
            "PROCEDURE DIVISION.",
            "    EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.",
            "    DISPLAY \"BEFORE\".",
        ]
        .map(String::from)
        .to_vec();
        lines.extend(statement);
        lines.extend(["    DISPLAY \"GIVEN \" TXT-ARR(8190:3) \"|\".", "    EXEC SQL COMMIT WORK RELEASE END-EXEC.", "    STOP RUN."].map(String::from));
        let source = work.join(format!("t0506-{how}-{n}.cbl"));
        fs::write(&source, lines.iter().map(|l| format!("       {l}\n")).collect::<String>()).unwrap();
        source
    };
    let database = work.join("database.toml");
    fs::write(&database, format!("format = 1\nenvironment = {{ NLS_LANG = \"AMERICAN_AMERICA.US7ASCII\" }}\n\n[database]\nkind = \"oracle:23\"\nconnect = \"{at}\"\nplsql = \"database\"\n")).unwrap();
    // `run`, or Java with `java` true, at the default level or at `level`.
    let way = |source: &Path, java: bool, level: Option<&str>| {
        if java {
            let mut args = ["--precompiler-option", "VARCHAR=YES", "--unspecified", "USQ096=unguaranteed"].map(String::from).to_vec();
            if let Some(level) = level {
                args.extend(["--unspecified".to_string(), level.to_string()]);
            }
            let name = format!("{}-{}", source.file_stem().unwrap().to_string_lossy(), level.is_some());
            return java_one_logged(&name, source, &args, &database, &work, None).unwrap_or_else(|e| panic!("{name}: {e}"));
        }
        let mut c = cobaltite();
        c.args(["run", "--dialect", "ibm", "--sql", "oracle", "--precompiler-option", "VARCHAR=YES", "--unspecified", "USQ096=unguaranteed"]);
        if let Some(level) = level {
            c.args(["--unspecified", level]);
        }
        c.arg("--input").arg(&database).arg(source).current_dir(&work).output().unwrap()
    };
    // The rows kept, once the session of the program is over (the table can be locked).
    let mut kept = || {
        let locked = (0..40).any(|_| {
            let done = db.execute(&"LOCK TABLE CBL_T0506 IN EXCLUSIVE MODE NOWAIT".into(), &mut []).is_ok();
            if !done {
                std::thread::sleep(std::time::Duration::from_millis(250));
            }
            done
        });
        assert!(locked, "the transaction of the program is still open");
        let found = db.execute(&"DELETE FROM CBL_T0506".into(), &mut []).unwrap();
        db.commit().unwrap();
        found
    };
    let mut wrong = Vec::new();
    let cases = [(8192, "block"), (8191, "block"), (8192, "table"), (8192, "call")];
    for (n, how) in cases {
        let source = program(n, how);
        for java in [false, true] {
            let label = format!("{how} {n}{}", if java { " in Java" } else { "" });
            let refused = way(&source, java, None);
            let errors = String::from_utf8_lossy(&refused.stderr).into_owned();
            if String::from_utf8_lossy(&refused.stdout) != "BEFORE\n"
                || refused.status.success()
                || !errors.contains("a value which came back with 8191 bytes")
                || !errors.contains("USQ056 unspecified.sql.block-text-bind-cut")
            {
                wrong.push(format!("{label} refused:\n{}", shown(&refused)));
            }
            if kept() != 0 {
                wrong.push(format!("{label} refused: the row was kept"));
            }
            let measured = way(&source, java, Some("USQ056=measured"));
            if String::from_utf8_lossy(&measured.stdout) != "BEFORE\nGIVEN bb |\n" || !measured.status.success() || !String::from_utf8_lossy(&measured.stderr).contains("USQ056") {
                wrong.push(format!("{label} measured:\n{}", shown(&measured)));
            }
            if kept() != 1 {
                wrong.push(format!("{label} measured: the row was not kept"));
            }
        }
    }
    let source = program(8190, "block");
    for java in [false, true] {
        let o = way(&source, java, None);
        if String::from_utf8_lossy(&o.stdout) != "BEFORE\nGIVEN b  |\n" || !o.status.success() || String::from_utf8_lossy(&o.stderr).contains("USQ056") {
            wrong.push(format!("block 8190 {java}:\n{}", shown(&o)));
        }
        if kept() != 1 {
            wrong.push(format!("block 8190 {java}: the row was not kept"));
        }
    }
    // More than PL/SQL has for the bind: ODPI-C gives DPI-1037 with ORA-01406, which run refuses saying so (T0533); Java the same, at
    // the default level and at another (the refusal is no point of the policy).
    let source = program(30000, "call");
    let given = "not supported with a database yet: the block or CALL gave a text bind variable a value of more than the 24573 bytes which \
                 PL/SQL has for the bind with which Cobaltite sends a text, a VARCHAR2 of 8191 characters of US7ASCII, at a database in another \
                 character set, which the Oracle client does not give back (DPI-1037 with ORA-01406)";
    for level in [None, Some("unguaranteed")] {
        for java in [false, true] {
            let o = way(&source, java, level);
            if String::from_utf8_lossy(&o.stdout) != "BEFORE\n" || o.status.success() || (!java && o.status.code() != Some(3)) || !String::from_utf8_lossy(&o.stderr).contains(given) {
                wrong.push(format!("call 30000 {level:?} java {java}:\n{}", shown(&o)));
            }
            if kept() != 0 {
                wrong.push(format!("call 30000 {level:?} java {java}: a row was kept"));
            }
        }
    }
    db.execute(&"DROP PROCEDURE CBL_T0506P".into(), &mut []).unwrap();
    db.execute(&"DROP TABLE CBL_T0506".into(), &mut []).unwrap();
    db.commit().unwrap();
    db.disconnect().unwrap();
    assert!(wrong.is_empty(), "{}", wrong.join("\n\n"));
    let _ = fs::remove_dir_all(&work);
}

/// T0551: a text bind is sized to its value (OCI Programmer's Guide 19c, GUID-2A4C92CD leaves the size of a
/// bind to the program; Pro*COBOL reads the length field of a VARCHAR and uses that many characters, Pro*COBOL
/// Programmer's Guide 10.2, 4-21), so a text longer than the 8191 characters of NLS_LANG which Cobaltite binds a shorter
/// one with (8191 bytes in US7ASCII), which T0533 refused, goes to the database, and what is left is what
/// Oracle itself says: in a block of PL/SQL (also one which gives the text back, and one with a host table,
/// G 6-10), in SQL (INSERT, also into a CLOB), in INSERT ... RETURNING ... INTO (G 5-7), in OPEN of a cursor,
/// and in an INSERT of a host table (a batch of rows), in run and in Java, which print the same; and for a PIC N host
/// variable of more than the 32764 bytes of UTF-8 of the national bind (Pro*COBOL Developer's Guide 26, 14.8.5) in run.
/// A text of more than 32767 bytes (a LONG of OCI) in a block, which PL/SQL takes, a PIC N of more than 32764 bytes of
/// UTF-8, which the JDBC driver sends as an NCLOB, and one of more than 16383 characters, which it sends as a LONG (T0605),
/// Java refuses before the statement is sent. TXT is a PIC X with PICX=VARCHAR2, a text bind of all its bytes (G 4-34 to 4-37); TXTS a
/// host table of them (G 7-2); NTXT a PIC N. Each case prints SQLCODE after the statement and the rows and
/// the longest value which the table then has. An OPEN which ORA-01461 ends leaves its cursor not open, so the FETCH
/// after it is the point USQ077 (T0552, G 5-11, E-10), refused by default and ORA-01001 with `unguaranteed`.
/// The cases which both print have one statement text for all lengths of a statement, whose cursor Oracle can share: they are
/// executed with the lengths ascending (`up`) and, where a statement has more than one, descending (`down`), and give the same,
/// which is also what a text of its own for each gave (measured, T0605). A number of the process, the pass, and run or Java, of
/// no effect in the statement, makes the texts, so that no earlier execution left their cursors.
#[test]
#[ignore = "needs an Oracle database: set COBALTITE_ORACLE, see tools/oracle-test.sh"]
fn a_text_bind_sized_to_its_value_guid_2a4c92cd() {
    use cobaltite_description::sql::database::Database;
    let at = std::env::var("COBALTITE_ORACLE").expect("COBALTITE_ORACLE is the connect string of the database");
    let mut db = cobaltite_description::sql::Oracle::new(at.clone(), None);
    db.connect("COBALTITE", "COBALTITE", None).unwrap_or_else(|e| panic!("COBALTITE/COBALTITE, which tools/oracle-db.sh makes: {e:?}"));
    let _ = db.execute(&"DROP TABLE CBL_T0551".into(), &mut []);
    db.execute(&"CREATE TABLE CBL_T0551 (N NUMBER(6), C CLOB)".into(), &mut []).unwrap();
    db.commit().unwrap();
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("oracle-t0551-{}", std::process::id()));
    fs::create_dir_all(&work).unwrap();
    // The program with the statement `how` and values of `n` characters; `tag`, a number, makes the text of the statement and changes nothing else.
    let program_tagged = |n: usize, how: &str, tag: &str| {
        let statement: Vec<&str> = match how {
            "block" => vec!["    EXEC SQL EXECUTE BEGIN", "    INSERT INTO CBL_T0551 (N) VALUES (LENGTH(:TXT)); END;", "    END-EXEC."],
            "give" => vec!["    EXEC SQL EXECUTE BEGIN :TXT := UPPER(:TXT);", "    INSERT INTO CBL_T0551 (N) VALUES (LENGTH(:TXT)); END;", "    END-EXEC.", "    DISPLAY \"GIVEN \" TXT(1:2) TXT(LENGTH OF TXT - 1:2)."],
            "blocktable" => vec!["    EXEC SQL EXECUTE BEGIN :NUMS(1) := 7;", "    INSERT INTO CBL_T0551 (N) VALUES (LENGTH(:TXT)); END;", "    END-EXEC."],
            "insert" => vec!["    EXEC SQL INSERT INTO CBL_T0551 (N)", "    VALUES (LENGTH(:TXT)) END-EXEC."],
            "clob" => vec!["    EXEC SQL INSERT INTO CBL_T0551 (C)", "    VALUES (:TXT) END-EXEC."],
            "returning" => vec!["    EXEC SQL INSERT INTO CBL_T0551 (N) VALUES (LENGTH(:TXT))", "    RETURNING N INTO :N END-EXEC.", "    DISPLAY \"RETURNED \" N."],
            "table" => vec!["    EXEC SQL INSERT INTO CBL_T0551 (N) VALUES (LENGTH(:TXTS))", "    END-EXEC."],
            "national" => vec!["    EXEC SQL INSERT INTO CBL_T0551 (N)", "    VALUES (LENGTH(:NTXT)) END-EXEC."],
            "nblock" => vec!["    EXEC SQL EXECUTE BEGIN", "    INSERT INTO CBL_T0551 (N) VALUES (LENGTH(:NTXT)); END;", "    END-EXEC."],
            "ntable" => vec!["    EXEC SQL INSERT INTO CBL_T0551 (N) VALUES (LENGTH(:NTXTS))", "    END-EXEC."],
            "nreturning" => vec!["    EXEC SQL INSERT INTO CBL_T0551 (N) VALUES (LENGTH(:NTXT))", "    RETURNING N INTO :N END-EXEC.", "    DISPLAY \"RETURNED \" N."],
            "nopen" => vec![
                "    EXEC SQL DECLARE C2 CURSOR FOR",
                "    SELECT LENGTH(:NTXT) FROM DUAL END-EXEC.",
                "    EXEC SQL OPEN C2 END-EXEC.",
                "    EXEC SQL FETCH C2 INTO :N END-EXEC.",
                "    DISPLAY \"FETCHED \" N.",
            ],
            _ => vec![
                "    EXEC SQL DECLARE C1 CURSOR FOR",
                "    SELECT LENGTH(:TXT) FROM DUAL END-EXEC.",
                "    EXEC SQL OPEN C1 END-EXEC.",
                "    EXEC SQL FETCH C1 INTO :N END-EXEC.",
                "    DISPLAY \"FETCHED \" N.",
            ],
        };
        let mut lines: Vec<String> = [
            "IDENTIFICATION DIVISION.",
            "PROGRAM-ID. T0551.",
            "DATA DIVISION.",
            "WORKING-STORAGE SECTION.",
            "01 SQLCA.",
            "   05 SQLCAID PIC X(8).",
            "   05 SQLCABC PIC S9(9) COMP-5.",
            "   05 SQLCODE PIC S9(9) COMP-5.",
            "   05 SQLERRM.",
            "      49 SQLERRML PIC S9(4) COMP-5.",
            "      49 SQLERRMC PIC X(70).",
            "   05 SQLERRP PIC X(8).",
            "   05 SQLERRD OCCURS 6 TIMES PIC S9(9) COMP-5.",
            "   05 SQLWARN PIC X(8).",
            "   05 SQLEXT PIC X(8).",
            "01 USR PIC X(9) VALUE \"COBALTITE\".",
            "01 PWD PIC X(9) VALUE \"COBALTITE\".",
            "01 N PIC S9(6) COMP-5 VALUE 0.",
            "01 K PIC S9(6) COMP-5 VALUE 0.",
            "01 CODE PIC -9(9).",
            "01 NUMS PIC S9(4) COMP-5 OCCURS 2 VALUE 0.",
        ]
        .map(String::from)
        .to_vec();
        lines.push(format!("01 TXT PIC X({n}) VALUE ALL \"a\"."));
        lines.push(format!("01 TXTS PIC X({n}) OCCURS 2 VALUE ALL \"a\"."));
        lines.push(format!("01 NTXT PIC N({n}) VALUE ALL N\"a\"."));
        lines.push(format!("01 NTXTS PIC N({n}) OCCURS 2 VALUE ALL N\"a\"."));
        lines.extend(["PROCEDURE DIVISION.", "    EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.", "    DISPLAY \"BEFORE\"."].map(String::from));
        // The LENGTH (or the N of the row with a CLOB, which stays null) with the tag, on a line of its own, as the lines end in column 72.
        for l in &statement {
            let l = l.replace("CBL_T0551 (C)", "CBL_T0551 (N, C)").replace("VALUES (:TXT)", &format!("VALUES (NULL + {tag}, :TXT)"));
            let text = ["TXTS", "NTXTS", "TXT", "NTXT"].iter().fold(l, |l, v| l.replace(&format!("LENGTH(:{v})"), &format!("LENGTH(:{v})\n           + 0 * {tag}")));
            lines.push(text);
        }
        lines.extend(
            [
                "    MOVE SQLCODE TO CODE.",
                "    DISPLAY \"AFTER \" CODE.",
                "    EXEC SQL SELECT NVL(MAX(GREATEST(NVL(N, 0),",
                "    NVL(DBMS_LOB.GETLENGTH(C), 0))), -1), COUNT(*)",
                "    INTO :N, :K FROM CBL_T0551 END-EXEC.",
                "    DISPLAY \"ROWS \" K \" LONGEST \" N.",
                "    EXEC SQL COMMIT WORK RELEASE END-EXEC.",
                "    STOP RUN.",
            ]
            .map(String::from),
        );
        let source = work.join(format!("t0551-{how}-{n}-{tag}.cbl"));
        fs::write(&source, lines.iter().map(|l| format!("       {l}\n")).collect::<String>()).unwrap();
        source
    };
    // A text of this process, so that no earlier run of the test left its cursors.
    let program = |n: usize, how: &str| program_tagged(n, how, &format!("{}3", std::process::id()));
    let database = work.join("database.toml");
    fs::write(&database, format!("format = 1\nenvironment = {{ NLS_LANG = \"AMERICAN_AMERICA.US7ASCII\", NLS_NCHAR = \"AL16UTF16\" }}\n\n[database]\nkind = \"oracle:23\"\nconnect = \"{at}\"\nplsql = \"database\"\n")).unwrap();
    let options = ["--precompiler-option", "PICX=VARCHAR2"];
    let way = |source: &Path, java: bool, level: Option<&str>| {
        let mut args: Vec<String> = options.iter().map(|o| o.to_string()).collect();
        if let Some(level) = level {
            args.extend(["--unspecified".to_string(), level.to_string()]);
        }
        if java {
            let name = format!("{}-{}", source.file_stem().unwrap().to_string_lossy(), level.is_some());
            return java_one_logged(&name, source, &args, &database, &work, None).unwrap_or_else(|e| panic!("{name}: {e}"));
        }
        let mut c = cobaltite();
        c.args(["run", "--dialect", "ibm", "--sql", "oracle"]).args(&args);
        c.arg("--input").arg(&database).arg(source).current_dir(&work).output().unwrap()
    };
    // What the program prints after BEFORE: the lines of the statement, SQLCODE, and the rows of the table with the longest value
    // (-1, shown as 000000000J, for none).
    let printed = |lines: &[&str], code: &str, rows: usize, longest: Option<usize>| {
        let longest = longest.map_or("000000000J".to_string(), |n| format!("{n:010}"));
        let mut out = String::from("BEFORE\n");
        for l in lines {
            out.push_str(l);
            out.push('\n');
        }
        out.push_str(&format!("AFTER {code}\nROWS {rows:010} LONGEST {longest}\n"));
        format!("exit Some(0)\n--- out\n{out}--- errors\n")
    };
    let ok = " 000000000";
    let long = "-000001461";
    // ORA-01460 (unimplemented or unreasonable conversion requested): a block with a national text of more than 16383 characters.
    let short = "-000001460";
    // ORA-01461 (can bind a LONG value only for insert into a LONG column): SQL takes a text of more than 32767 bytes as a LONG.
    let cases: Vec<(&str, usize, String)> = vec![
        ("block", 8191, printed(&[], ok, 1, Some(8191))),
        ("block", 9000, printed(&[], ok, 1, Some(9000))),
        ("block", 32767, printed(&[], ok, 1, Some(32767))),
        ("give", 9000, printed(&["GIVEN AAAA"], ok, 1, Some(9000))),
        ("blocktable", 9000, printed(&[], ok, 1, Some(9000))),
        ("insert", 9000, printed(&[], ok, 1, Some(9000))),
        ("insert", 32767, printed(&[], ok, 1, Some(32767))),
        ("insert", 40000, printed(&[], long, 0, None)),
        ("clob", 9000, printed(&[], ok, 1, Some(9000))),
        ("clob", 40000, printed(&[], ok, 1, Some(40000))),
        ("returning", 9000, printed(&["RETURNED 0000009000"], ok, 1, Some(9000))),
        ("returning", 40000, printed(&["RETURNED 0000000000"], long, 0, None)),
        // OPEN of 40000 ends with ORA-01460 and leaves the cursor not open (below, after the cases which Java refuses).
        ("open", 9000, printed(&["FETCHED 0000009000"], ok, 0, None)),
        ("table", 9000, printed(&[], ok, 2, Some(9000))),
        ("table", 40000, printed(&[], long, 0, None)),
    ];
    let mut wrong = Vec::new();
    // The rows which the program left, deleted.
    let mut clear = || {
        let n = db.execute(&"DELETE FROM CBL_T0551".into(), &mut []).unwrap();
        db.commit().unwrap();
        n
    };
    // The lengths of each statement are ascending in `cases`. `run` and Java have texts of their own, so that neither uses the
    // cursors which the other left.
    for pass in ["up", "down"] {
        for java in [false, true] {
            for at in 0..cases.len() {
                let (how, n, expected) = &cases[if pass == "down" { cases.len() - 1 - at } else { at }];
                if pass == "down" && cases.iter().filter(|(h, ..)| h == how).count() == 1 {
                    continue;
                }
                let source = program_tagged(*n, how, &format!("{}{}{}", std::process::id(), u8::from(java), if pass == "up" { 1 } else { 2 }));
                let o = way(&source, java, None);
                if shown(&o) != *expected {
                    wrong.push(format!("{how} {n} {pass} java {java}:\n{}", shown(&o)));
                }
                clear();
            }
        }
    }
    // A block of PL/SQL takes a text of more than 32767 bytes, which run sends as a LONG, as it is; run takes a PIC N of more than
    // 32764 bytes of UTF-8 so too, which SQL refuses as a LONG and a block takes. Java refuses them before the statement is sent
    // (`Jdbc.sendable`), at the default level and at another (no point of the policy).
    let block_text = |at: usize, n: usize| {
        format!(
            "not supported in Java yet: the value of the text bind variable {at} of a block of PL/SQL or CALL has {n} bytes, more than the 32767 of a \
             VARCHAR2 of PL/SQL, so that run sends it as a LONG (T0551)"
        )
    };
    let national = "not supported in Java yet: the value of the national bind variable 1 has 33000 bytes of UTF-8, more than the 32764 of an NVARCHAR2 \
                    of 8191 characters, so that run sends it as a LONG (T0551)";
    let utf16 = |n: usize| {
        format!(
            "not supported in Java yet: the value of the national bind variable 1 has {n} UTF-16 code units, more than the 16383 of 32767 bytes \
             of AL16UTF16, which run sends as an NVARCHAR2 that Oracle refuses (ORA-01460 or ORA-01461), while the JDBC driver sends it as a LONG, \
             whose result depends on whether Oracle shares the cursor of the statement (T0605)"
        )
    };
    let java_refused = [
        ("block", 40000, Some(printed(&[], ok, 1, Some(40000))), block_text(1, 40000)),
        ("give", 40000, Some(printed(&["GIVEN AAAA"], ok, 1, Some(40000))), block_text(1, 40000)),
        ("national", 33000, Some(printed(&[], long, 0, None)), national.to_string()),
        ("nblock", 33000, Some(printed(&[], ok, 1, Some(33000))), national.to_string()),
        // A block with a host table goes to `executeBlock` of Java on its own, not through `execute`.
        ("blocktable", 40000, Some(printed(&[], ok, 1, Some(40000))), block_text(2, 40000)),
        // The host table (a batch of rows, `executeMany`), RETURNING and OPEN of Java; what run does with the OPEN is below.
        ("ntable", 33000, Some(printed(&[], long, 0, None)), national.to_string()),
        ("nreturning", 33000, Some(printed(&["RETURNED 0000000000"], long, 0, None)), national.to_string()),
        ("nopen", 33000, None, national.to_string()),
        // 32764 bytes of UTF-8 still go as an NVARCHAR2 of 8191 characters in run, more than the 32767 bytes of AL16UTF16 in the
        // database, which SQL refuses (ORA-01461); the JDBC driver sends them as a LONG, whose result depends on the cursor (T0605).
        ("national", 32764, Some(printed(&[], long, 0, None)), utf16(32764)),
        ("nblock", 16384, Some(printed(&[], short, 0, None)), utf16(16384)),
        ("ntable", 16384, Some(printed(&[], long, 0, None)), utf16(16384)),
        ("nreturning", 16384, Some(printed(&["RETURNED 0000000000"], long, 0, None)), utf16(16384)),
        ("nopen", 16384, None, utf16(16384)),
    ];
    for (how, n, expected, refusal) in &java_refused {
        let source = program(*n, how);
        if let Some(expected) = expected {
            let o = way(&source, false, None);
            if shown(&o) != *expected {
                wrong.push(format!("{how} {n}:\n{}", shown(&o)));
            }
            clear();
        }
        for level in [None, Some("unguaranteed")] {
            let o = way(&source, true, level);
            if String::from_utf8_lossy(&o.stdout) != "BEFORE\n" || o.status.success() || !String::from_utf8_lossy(&o.stderr).contains(refusal.as_str()) {
                wrong.push(format!("{how} {n} {level:?} in Java:\n{}", shown(&o)));
            }
            if clear() != 0 {
                wrong.push(format!("{how} {n} {level:?} in Java: a row was kept"));
            }
        }
    }
    // OPEN of a cursor with a text of more than 32767 bytes (C1), or in run with a PIC N of more than 32764 bytes of UTF-8 (C2,
    // which Java refuses above), ends with ORA-01460, by the row fetched ahead (PREFETCH, 14-26), and leaves the cursor not open. The FETCH
    // which follows is then the point USQ077 (T0552; Pro*COBOL Programmer's Guide 10.2, 5-11, E-10: a program cannot fetch from
    // a closed cursor), refused by default when it is reached, in run and in Java; with `USQ077=unguaranteed` it ends with
    // ORA-01001 "invalid cursor" (Oracle Database Error Messages 19, 72-13), with a warning, and no row is kept.
    let failed_open = [("open", 40000, "C1", true), ("nopen", 33000, "C2", false)];
    for (how, n, cursor, in_java) in failed_open {
        let source = program(n, how);
        let place = format!("FETCH {cursor} INTO :N, as the cursor {cursor} is not open: its OPEN, which fetches rows ahead and has their errors, ended with ORA-01460");
        for java in [false, true] {
            if java && !in_java {
                continue;
            }
            let o = way(&source, java, None);
            let errors = String::from_utf8_lossy(&o.stderr);
            if String::from_utf8_lossy(&o.stdout) != "BEFORE\n" || o.status.success() || !errors.contains(&place) || !errors.contains("USQ077 unspecified.sql.closed-cursor-statement") {
                wrong.push(format!("{how} {n} java {java}:\n{}", shown(&o)));
            }
            if clear() != 0 {
                wrong.push(format!("{how} {n} java {java}: a row was kept"));
            }
            let o = way(&source, java, Some("USQ077=unguaranteed"));
            let fetched = "BEFORE\nFETCHED 0000000000\nAFTER -000001001\nROWS 0000000000 LONGEST 000000000J\n";
            if String::from_utf8_lossy(&o.stdout) != fetched || !o.status.success() || !String::from_utf8_lossy(&o.stderr).contains("USQ077") {
                wrong.push(format!("{how} {n} USQ077=unguaranteed java {java}:\n{}", shown(&o)));
            }
            clear();
        }
    }
    db.execute(&"DROP TABLE CBL_T0551".into(), &mut []).unwrap();
    db.commit().unwrap();
    db.disconnect().unwrap();
    assert!(wrong.is_empty(), "{}", wrong.join("\n\n"));
    let _ = fs::remove_dir_all(&work);
}

/// The program text of the T0535 tests: `data` and `statements` after the SQLCA, the logon and CONNECT.
fn t0535_program(id: &str, data: &[&str], statements: &[String]) -> String {
    let mut lines: Vec<String> = [
        "IDENTIFICATION DIVISION.",
        "DATA DIVISION.",
        "WORKING-STORAGE SECTION.",
        "01 SQLCA.",
        "   05 SQLCAID PIC X(8).",
        "   05 SQLCABC PIC S9(9) COMP-5.",
        "   05 SQLCODE PIC S9(9) COMP-5.",
        "   05 SQLERRM.",
        "      49 SQLERRML PIC S9(4) COMP-5.",
        "      49 SQLERRMC PIC X(70).",
        "   05 SQLERRP PIC X(8).",
        "   05 SQLERRD OCCURS 6 TIMES PIC S9(9) COMP-5.",
        "   05 SQLWARN PIC X(8).",
        "   05 SQLEXT PIC X(8).",
        "01 USR PIC X(9) VALUE \"COBALTITE\".",
        "01 PWD PIC X(9) VALUE \"COBALTITE\".",
    ]
    .map(String::from)
    .to_vec();
    lines.insert(1, format!("PROGRAM-ID. {id}."));
    lines.extend(data.iter().map(|l| l.to_string()));
    lines.extend(["PROCEDURE DIVISION.", "    EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.", "    DISPLAY \"BEFORE\"."].map(String::from));
    lines.extend(statements.iter().cloned());
    lines.extend(["    EXEC SQL COMMIT WORK RELEASE END-EXEC.", "    STOP RUN."].map(String::from));
    lines.iter().map(|l| format!("       {l}\n")).collect()
}

/// A program of a test with many, for `parallel::each`: what is wrong with it, or None.
type Job<'a> = Box<dyn Fn() -> Option<String> + Send + Sync + 'a>;

/// `run`, or Java with `java` true, of `source` with the precompiler options `options`, at the default
/// level or at `level` (T0535 tests).
fn t0535_way(source: &Path, options: &[&str], java: bool, level: Option<&str>, database: &Path, work: &Path) -> Output {
    let mut args: Vec<String> = options.iter().flat_map(|o| ["--precompiler-option".to_string(), o.to_string()]).collect();
    if let Some(level) = level {
        args.extend(["--unspecified".to_string(), level.to_string()]);
    }
    if java {
        let name = format!("{}-{}", source.file_stem().unwrap().to_string_lossy(), level.unwrap_or("default").replace('=', "-"));
        return java_one_logged(&name, source, &args, database, work, None).unwrap_or_else(|e| panic!("{name}: {e}"));
    }
    cobaltite().args(["run", "--dialect", "ibm", "--sql", "oracle"]).args(&args).arg("--input").arg(database).arg(source).current_dir(work).output().unwrap()
}

/// UPL001: a parameter OUT CHAR has the length of its argument, a VARCHAR2 (docs/evidence/plsql.md, plsql-char-parameters). A PIC X(5) with
/// PICX=VARCHAR2 is bound with at least 8191 characters, so that the block gives it a longer value, which is cut (Pro*COBOL Programmer's
/// Guide 26, 6.1.3.2). With an indicator it is refused, as the length would be that of the bind. A VARCHAR2(5) of the block gives the five
/// characters. The database, in run and in Java, and the interpreter with `measured` do the same.
#[test]
#[ignore = "needs an Oracle database: set COBALTITE_ORACLE, see tools/oracle-test.sh"]
fn a_char_parameter_out_for_a_host_variable_upl001() {
    let at = std::env::var("COBALTITE_ORACLE").expect("COBALTITE_ORACLE is the connect string of the database");
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("oracle-upl001-{}", std::process::id()));
    fs::create_dir_all(&work).unwrap();
    let mut wrong = Vec::new();
    for (name, block, runs) in [
        ("host", ["PROCEDURE GIVE(X OUT CHAR) IS", "BEGIN X := 'AB'; END;", "BEGIN GIVE(:NAME); END;"], true),
        ("indicator", ["PROCEDURE GIVE(X OUT CHAR) IS", "BEGIN X := 'AB'; END;", "BEGIN GIVE(:NAME:I); END;"], false),
        ("local", ["C VARCHAR2(5); PROCEDURE GIVE(X OUT CHAR) IS", "BEGIN X := 'AB'; END;", "BEGIN GIVE(C); :NAME := C; END;"], true),
    ] {
        let mut statements = vec!["    EXEC SQL EXECUTE DECLARE".to_string()];
        statements.extend(block.map(|l| format!("    {l}")));
        statements.extend(["    END-EXEC.", "    DISPLAY \"[\" NAME \"]\"."].map(String::from));
        let source = work.join(format!("upl001-{name}.cbl"));
        fs::write(&source, t0535_program("UPL001", &["01 NAME PIC X(5) VALUE \"xyz\".", "01 I PIC S9(4) COMP VALUE 0."], &statements)).unwrap();
        for (way, java, plsql) in [("run", false, "database"), ("java", true, "database"), ("interpreter", false, "interpreter")] {
            let database = work.join(format!("{plsql}.toml"));
            fs::write(&database, format!("format = 1\n\n[database]\nkind = \"oracle:23\"\nconnect = \"{at}\"\nplsql = \"{plsql}\"\n")).unwrap();
            let o = t0535_way(&source, &["PICX=VARCHAR2"], java, Some("UPL001=measured"), &database, &work);
            let (out, errors) = (String::from_utf8_lossy(&o.stdout).into_owned(), String::from_utf8_lossy(&o.stderr).into_owned());
            let right = if runs {
                o.status.success() && out == "BEFORE\n[AB   ]\n" && errors.contains("UPL001") == (plsql == "interpreter")
            } else {
                !o.status.success() && out == "BEFORE\n" && errors.contains("the block or CALL gives :NAME, which has 5") && errors.contains("with only blanks after what fits")
            };
            if !right {
                wrong.push(format!("{name} {way}:\n{}", shown(&o)));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n\n"));
    let _ = fs::remove_dir_all(&work);
}

/// USQ056 for the elements of a host table (T0535): where NLS_LANG is not the database character set (US7ASCII at a
/// database in AL32UTF8), a block which gives an element of a host table of VARCHAR2 (PIC X(8000) with PICX=VARCHAR2, bound
/// as a PL/SQL table, Pro*COBOL Programmer's Guide 10.2, 6-10; 4-34 to 4-37) more than the 8000 characters of NLS_LANG
/// of the PL/SQL table of the client gets it back cut to 8000 bytes, without an error (measured on Oracle Database Free
/// 23.26.4, `host_tables_and_national_binds_in_each_character_set_t0535`; OCI Programmer's Guide 19c, GUID-2A4C92CD
/// leaves the size open). 8001 bytes: refused by default after the block, before the element gets a value, and the row
/// of the block is not kept; with `USQ056=measured` the 8000 bytes, with the notice, and the row kept. 7999 bytes run.
/// Run and Java (`Jdbc.cutGivenElements`) alike.
#[test]
#[ignore = "needs an Oracle database: set COBALTITE_ORACLE, see tools/oracle-test.sh"]
fn a_text_bind_cut_in_a_host_table_usq056_t0535() {
    use cobaltite_description::sql::database::Database;
    let at = std::env::var("COBALTITE_ORACLE").expect("COBALTITE_ORACLE is the connect string of the database");
    let mut db = cobaltite_description::sql::Oracle::new(at.clone(), None);
    db.connect("COBALTITE", "COBALTITE", None).unwrap_or_else(|e| panic!("COBALTITE/COBALTITE, which tools/oracle-db.sh makes: {e:?}"));
    let _ = db.execute(&"DROP TABLE CBL_T0535".into(), &mut []);
    db.execute(&"CREATE TABLE CBL_T0535 (N NUMBER(4))".into(), &mut []).unwrap();
    db.commit().unwrap();
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("oracle-t0535t-{}", std::process::id()));
    fs::create_dir_all(&work).unwrap();
    let database = work.join("database.toml");
    fs::write(&database, format!("format = 1\nenvironment = {{ NLS_LANG = \"AMERICAN_AMERICA.US7ASCII\" }}\n\n[database]\nkind = \"oracle:23\"\nconnect = \"{at}\"\nplsql = \"database\"\n")).unwrap();
    let program = |n: usize| {
        let statements = [
            "    EXEC SQL EXECUTE BEGIN INSERT INTO CBL_T0535 VALUES (1);".to_string(),
            format!("    :TXTS(1) := RPAD('a', {n}, 'b'); END;"),
            "    END-EXEC.".to_string(),
            "    DISPLAY \"GIVEN \" TXTS(1)(7999:2) \"|\".".to_string(),
        ];
        let source = work.join(format!("t0535t-{n}.cbl"));
        fs::write(&source, t0535_program("T0535T", &["01 TXTS PIC X(8000) OCCURS 2 VALUE \"x\"."], &statements)).unwrap();
        source
    };
    let mut kept = || {
        let n = db.execute(&"DELETE FROM CBL_T0535".into(), &mut []).unwrap();
        db.commit().unwrap();
        n
    };
    let options = ["PICX=VARCHAR2"];
    let mut wrong = Vec::new();
    let source = program(8001);
    for java in [false, true] {
        let refused = t0535_way(&source, &options, java, None, &database, &work);
        let errors = String::from_utf8_lossy(&refused.stderr).into_owned();
        if String::from_utf8_lossy(&refused.stdout) != "BEFORE\n" || refused.status.success() || !errors.contains("a value which came back with 8000 bytes") || !errors.contains("USQ056") {
            wrong.push(format!("8001 java {java} refused:\n{}", shown(&refused)));
        }
        if kept() != 0 {
            wrong.push(format!("8001 java {java} refused: the row was kept"));
        }
        let measured = t0535_way(&source, &options, java, Some("USQ056=measured"), &database, &work);
        if String::from_utf8_lossy(&measured.stdout) != "BEFORE\nGIVEN bb|\n" || !measured.status.success() || !String::from_utf8_lossy(&measured.stderr).contains("USQ056") {
            wrong.push(format!("8001 java {java} measured:\n{}", shown(&measured)));
        }
        if kept() != 1 {
            wrong.push(format!("8001 java {java} measured: the row was not kept"));
        }
    }
    let source = program(7999);
    for java in [false, true] {
        let o = t0535_way(&source, &options, java, None, &database, &work);
        if shown(&o) != "exit Some(0)\n--- out\nBEFORE\nGIVEN b |\n--- errors\n" {
            wrong.push(format!("7999 java {java}:\n{}", shown(&o)));
        }
        if kept() != 1 {
            wrong.push(format!("7999 java {java}: the row was not kept"));
        }
    }
    db.execute(&"DROP TABLE CBL_T0535".into(), &mut []).unwrap();
    db.commit().unwrap();
    db.disconnect().unwrap();
    assert!(wrong.is_empty(), "{}", wrong.join("\n\n"));
    let _ = fs::remove_dir_all(&work);
}

/// T0569: the elements of a host table of VARCHAR2 in a block of PL/SQL (Pro*COBOL Programmer's Guide 10.2, 6-10 to 6-13; PICX=VARCHAR2,
/// 4-34 to 4-37) go with the size which the longest of them and their declared length (4-7, 4-8) need, as the OCI Programmer's Guide
/// 19c, GUID-2A4C92CD leaves the size of a bind to the program: 8000 characters of NLS_LANG, else 32767 bytes, the most
/// of a VARCHAR2 of PL/SQL (PL/SQL Language Reference 19, "VARCHAR2 Data Type"). Before, an element of more than the bytes of 8000
/// characters ended run with DPI-1019. Each program has two elements of a PIC X(n), gives the length of the first and gets n bytes
/// into the second; `run` and Java have to show the same, at databases in AL32UTF8 and JA16SJIS. An element or a CHARF of more
/// than 32767 bytes is refused before the block, at the default
/// level and with `unguaranteed` (a limit of the client, no point of the policy).
///
/// "over", a PIC X(10) which gets 9000 bytes: both get the whole value and cut it to the ten of the element (26, 6.1.3.2). At the database in AL32UTF8 the JDBC driver binds the table, which it takes only once in a
/// block (ORA-17041): there a second program has it as an argument of a package, in `run` too. The driver does not take elements of 32767
/// bytes (`the_elements_of_a_plsql_table_of_the_jdbc_driver_t0569`), which Java alone refuses.
#[test]
#[ignore = "needs an Oracle database: set COBALTITE_ORACLE, see tools/oracle-test.sh"]
fn an_element_of_a_host_table_sized_to_it_t0569() {
    use cobaltite_description::sql::database::Database;
    let mut databases = vec![("AL32UTF8", std::env::var("COBALTITE_ORACLE").expect("COBALTITE_ORACLE is the connect string of the database"))];
    match std::env::var("COBALTITE_ORACLE_JA16SJIS") {
        Ok(at) => databases.push(("JA16SJIS", at)),
        Err(_) => eprintln!("Skipped: no database in JA16SJIS (COBALTITE_ORACLE_JA16SJIS), see tools/oracle-db.sh"),
    }
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("oracle-t0569-{}", std::process::id()));
    fs::create_dir_all(&work).unwrap();
    // The length of the first element, and M bytes into the second.
    let mut db = cobaltite_description::sql::Oracle::new(databases[0].1.clone(), None);
    db.connect("COBALTITE", "COBALTITE", None).unwrap_or_else(|e| panic!("COBALTITE/COBALTITE, which tools/oracle-db.sh makes: {e:?}"));
    db.execute(&"CREATE OR REPLACE PACKAGE CBL_T0569K AS TYPE T IS TABLE OF VARCHAR2(32767) INDEX BY BINARY_INTEGER; PROCEDURE P(N OUT NUMBER, A IN OUT T, M NUMBER); END;".into(), &mut []).unwrap();
    db.execute(
        &"CREATE OR REPLACE PACKAGE BODY CBL_T0569K AS PROCEDURE P(N OUT NUMBER, A IN OUT T, M NUMBER) AS BEGIN N := LENGTHB(A(1)); \
          IF M > 0 THEN A(2) := RPAD('c', M, 'd'); END IF; END; END;"
            .into(),
        &mut [],
    )
    .unwrap();
    // The database, NLS_LANG, the bytes of an element, and what is expected: "both" (the second element gets n bytes), "in" (it is only
    // read), "over" (the block gives more than the host variable has), "java" and "charf-java" (Java alone refuses), "refused" (both) or "charf".
    let cases = [
        ("AL32UTF8", "US7ASCII", 8000, "in"),
        ("AL32UTF8", "US7ASCII", 8001, "both"),
        ("AL32UTF8", "US7ASCII", 32766, "both"),
        ("AL32UTF8", "US7ASCII", 32767, "java"),
        ("AL32UTF8", "US7ASCII", 32768, "refused"),
        ("AL32UTF8", "AL32UTF8", 10, "over"),
        ("AL32UTF8", "AL32UTF8", 8001, "both"),
        ("AL32UTF8", "AL32UTF8", 32001, "both"),
        ("AL32UTF8", "AL32UTF8", 32764, "both"),
        ("AL32UTF8", "AL32UTF8", 32766, "both"),
        ("AL32UTF8", "AL32UTF8", 32767, "java"),
        ("AL32UTF8", "AL32UTF8", 32768, "refused"),
        // A CHARF is a CHAR of its bytes (6.6 GUID-F737A34F).
        ("AL32UTF8", "AL32UTF8", 32768, "charf"),
        ("AL32UTF8", "AL32UTF8", 32767, "charf-java"),
        ("AL32UTF8", "JA16SJIS", 16001, "both"),
        ("AL32UTF8", "JA16SJIS", 32764, "both"),
        ("JA16SJIS", "JA16SJIS", 10000, "both"),
        ("JA16SJIS", "JA16SJIS", 16001, "both"),
        ("JA16SJIS", "JA16SJIS", 32766, "both"),
        ("JA16SJIS", "JA16SJIS", 32767, "both"),
        ("JA16SJIS", "JA16SJIS", 32768, "refused"),
    ];
    let jars = [jdbc::ojdbc(), jdbc::orai18n()];
    let mut wrong = Vec::new();
    for (at, set, n, how) in cases {
        let Some((_, connect)) = databases.iter().find(|(name, _)| *name == at) else { continue };
        let name = format!("t0569-{at}-{set}-{n}");
        let database = work.join(format!("{name}.toml"));
        fs::write(&database, format!("format = 1\nenvironment = {{ NLS_LANG = \"AMERICAN_AMERICA.{set}\" }}\n\n[database]\nkind = \"oracle:23\"\nconnect = \"{connect}\"\nplsql = \"database\"\n")).unwrap();
        let gives = match how {
            "in" | "java" => 0,
            "over" => 9000,
            _ => n,
        };
        let block = |whole: bool| match (whole, gives) {
            (true, _) => format!("CBL_T0569K.P(:N, :ELEM, {gives}); END;"),
            (false, 0) => ":N := LENGTHB(:ELEM(1)); END;".to_string(),
            (false, _) => format!(":N := LENGTHB(:ELEM(1));\n           :ELEM(2) := RPAD('c', {gives}, 'd'); END;"),
        };
        let statements = |whole: bool| [
            "    EXEC SQL EXECUTE BEGIN".to_string(),
            format!("    {}", block(whole)),
            "    END-EXEC.".to_string(),
            "    MOVE SQLCODE TO CODE. MOVE N TO SHOWN.".to_string(),
            "    DISPLAY CODE SHOWN \" \" ELEM(1)(1:1) \" \" ELEM(2)(1:1)".to_string(),
            format!("    ELEM(2)({n}:1) \"|\"."),
        ];
        let element = format!("01 ELEM PIC X({n}) OCCURS 2 VALUE ALL \"a\".");
        let programs = |whole: bool| {
            let source = work.join(format!("{name}{}.cbl", if whole { "-whole" } else { "" }));
            fs::write(&source, t0535_program("T0569", &[&element, "01 N PIC S9(9) COMP-5 VALUE 0.", "01 SHOWN PIC -9(9).", "01 CODE PIC -9(9)."], &statements(whole))).unwrap();
            source
        };
        let by_elements = programs(false);
        // The program for Java, which `run` does too.
        let source = if at == "AL32UTF8" { programs(true) } else { by_elements.clone() };
        let option = if how.starts_with("charf") { "PICX=CHARF" } else { "PICX=VARCHAR2" };
        let java = |level: Option<&str>| {
            let mut args = vec!["--precompiler-option".to_string(), option.to_string()];
            args.extend(level.iter().flat_map(|l| ["--unspecified".to_string(), l.to_string()]));
            java_one_with(&format!("{name}-{}", level.is_some()), &source, &args, &database, &work, None, if at == "JA16SJIS" { &jars } else { &jars[..1] }).unwrap_or_else(|e| panic!("{name}: {e}"))
        };
        let runs = if at == "AL32UTF8" { vec![&by_elements, &source] } else { vec![&source] };
        let printed = |last: &str| format!("exit Some(0)\n--- out\nBEFORE\n 000000000 {n:09} a {last}|\n--- errors\n");
        let both = format!(
            "not supported with a database yet: the element 1 of the host table of the bind variable 2 of a block of PL/SQL has {n} bytes, more than the 32767 of \
             an element of a PL/SQL table of VARCHAR2 or CHAR (PL/SQL Language Reference 19, \"VARCHAR2 Data Type\")"
        );
        let alone = match how {
            "java" | "charf-java" => format!("not supported in Java yet: the element 1 of the host table of the bind variable 2 of a block of PL/SQL has {n} bytes, more than the 32766"),
            _ => both.clone(),
        };
        let mut refuses = |way: &str, o: &Output, refusal: &str| {
            if String::from_utf8_lossy(&o.stdout) != "BEFORE\n" || o.status.success() || !String::from_utf8_lossy(&o.stderr).contains(refusal) {
                wrong.push(format!("{name} {how} {way} does not refuse:\n{}", shown(o)));
            }
        };
        if matches!(how, "refused" | "charf") {
            for level in [None, Some("unguaranteed")] {
                for source in &runs {
                    refuses("run", &t0535_way(source, &[option], false, level, &database, &work), &both);
                }
            }
        }
        if matches!(how, "refused" | "charf" | "java" | "charf-java") {
            for level in [None, Some("unguaranteed")] {
                refuses("java", &java(level), &alone);
            }
        }
        let mut over = Vec::new();
        if how == "over" {
            // The first and the last of its bytes.
            for level in [None, Some("unguaranteed")] {
                let ran = runs.iter().map(|source| ("run", t0535_way(source, &[option], false, level, &database, &work)));
                for (way, o) in ran.chain([("java", java(level))]) {
                    if shown(&o) != printed("cd") {
                        over.push(format!("{name} {how} {way} {level:?}, not {:?}:\n{}", printed("cd"), shown(&o)));
                    }
                }
            }
        }
        if matches!(how, "refused" | "charf" | "charf-java" | "over") {
            wrong.append(&mut over);
            continue;
        }
        // As an argument IN OUT the elements come back with exactly the bytes of the bind, which may be cut (USQ056).
        let whole = runs.len() > 1 && gives == 0 && set != at;
        if whole {
            let refusal = format!("a block of PL/SQL gave a text bind variable a value which came back with {n} bytes");
            refuses("run", &t0535_way(&source, &[option], false, None, &database, &work), &refusal);
            if how == "in" {
                refuses("java", &java(None), &refusal);
            }
        }
        let expected = printed(if gives == 0 { "aa" } else { "cd" });
        for source in if whole { &runs[..1] } else { &runs[..] } {
            let ran = shown(&t0535_way(source, &[option], false, None, &database, &work));
            if expected != ran {
                wrong.push(format!("{} {how} run, expected\n{expected}\n{ran}", source.display()));
            }
        }
        if !whole && how != "java" {
            let translated = shown(&java(None));
            if translated != expected {
                wrong.push(format!("{name} {how} java, expected\n{expected}\n{translated}"));
            }
        }
    }
    db.execute(&"DROP PACKAGE CBL_T0569K".into(), &mut []).unwrap();
    db.disconnect().unwrap();
    assert!(wrong.is_empty(), "{}", wrong.join("\n\n"));
    let _ = fs::remove_dir_all(&work);
}

/// T0569: which length of an element setPlsqlIndexTable and registerIndexTableOutParameter of the Oracle JDBC driver take (JDBC
/// Developer's Guide 23, 4.7: "the size is limited to the size in PL/SQL that is 32767 characters"), and whether it counts characters
/// or bytes: each line has that length, the characters of the element, and the length which the block read, and gave back. The runtime
/// asks for at most 32766 (`DRIVER_ELEMENT`), which is what is asserted; the other lines tell whether more can be done.
#[test]
#[ignore = "needs an Oracle database: set COBALTITE_ORACLE, see tools/oracle-test.sh"]
fn the_elements_of_a_plsql_table_of_the_jdbc_driver_t0569() {
    let at = std::env::var("COBALTITE_ORACLE").expect("COBALTITE_ORACLE is the connect string of the database");
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("oracle-jdbctable-{}", std::process::id()));
    fs::create_dir_all(&work).unwrap();
    let probe = r#"import java.sql.*;
import oracle.jdbc.*;

public class JdbcTable {
    @SuppressWarnings("deprecation")
    static String tried(Connection c, int length, String v) {
        String sql = "DECLARE TYPE T IS TABLE OF VARCHAR2(32767) INDEX BY BINARY_INTEGER; V T; BEGIN V := ?; ? := LENGTHB(V(1)); V(2) := V(1); ? := V; END;";
        try (CallableStatement s = c.prepareCall(sql)) {
            OracleCallableStatement p = (OracleCallableStatement) s;
            p.setPlsqlIndexTable(1, new String[] {v, "x"}, 2, 2, Types.VARCHAR, length);
            p.registerOutParameter(2, Types.NUMERIC);
            p.registerIndexTableOutParameter(3, 2, Types.VARCHAR, length);
            p.execute();
            Object[] back = (Object[]) p.getPlsqlIndexTable(3);
            return p.getLong(2) + " " + back[1].toString().length();
        } catch (SQLException e) {
            return "ORA-" + e.getErrorCode();
        } catch (RuntimeException e) {
            return e.getClass().getSimpleName();
        }
    }

    public static void main(String[] a) throws Exception {
        try (Connection c = DriverManager.getConnection("jdbc:oracle:thin:@" + a[0], a[1], a[2])) {
            for (int length : new int[] {8000, 32766, 32767}) {
                for (int n : new int[] {8000, 8001, 32766, 32767}) {
                    System.out.println(length + " a " + n + " " + tried(c, length, "a".repeat(n)));
                }
                for (int n : new int[] {2667, 8000, 10922}) {
                    System.out.println(length + " kana " + n + " " + tried(c, length, "\u30A2".repeat(n)));
                }
            }
        }
    }
}
"#;
    fs::write(work.join("JdbcTable.java"), probe).unwrap();
    let made = Command::new("javac").args(["-J-XX:-UsePerfData", "-encoding", "UTF-8", "-nowarn", "-cp"]).arg(ojdbc()).arg("-d").arg(&work).arg(work.join("JdbcTable.java")).output().expect("javac has to be on the PATH");
    assert!(made.status.success(), "{}", shown(&made));
    let separator = if cfg!(windows) { ";" } else { ":" };
    let classpath = format!("{}{separator}{}", work.display(), ojdbc().display());
    let ran = shown(&Command::new("java").arg("-XX:-UsePerfData").arg("-cp").arg(&classpath).args(["JdbcTable", &at, "COBALTITE", "COBALTITE"]).output().unwrap());
    println!("{ran}");
    for line in ["32766 a 8001 8001 8001", "32766 a 32766 32766 32766", "32766 kana 10922 32766 10922"] {
        assert!(ran.lines().any(|l| l == line), "no line {line}\n{ran}");
    }
    let _ = fs::remove_dir_all(&work);
}

/// USQ068 (T0535): a block which gives a national bind variable (PIC N, UTF-16, Pro*COBOL Developer's Guide 26,
/// 14.8.5; bound as an NVARCHAR2 of 8191 characters in the UTF-8 of the connection) more than those 32764 bytes of
/// UTF-8 gets it back cut to whole characters without an error, in every character set, here with NLS_LANG in AL32UTF8
/// and NLS_NCHAR in AL16UTF16 at a database in AL32UTF8 (measured on Oracle Database Free 23.26.4: 10922 characters U+30A2 come back as 10921,
/// `host_tables_and_national_binds_in_each_character_set_t0535`; OCI Programmer's Guide 19c, GUID-2A4C92CD leaves the
/// size open). Refused by default after the block, before NAT gets a value, and the row of the block is not kept; with
/// `USQ068=measured` the value as Oracle gave it (the 10922nd character is not U+30A2), with the notice, and the row
/// kept. 11000 characters of ASCII run (11000 bytes of UTF-8). Run and Java (`Jdbc.nationalGiven`) alike. NAT is
/// filled with "a" first, so that what goes in has 11000 bytes of UTF-8. 16383 characters U+30A2 with NLS_LANG in
/// AL32UTF8, US7ASCII, UTF8 and JA16SJIS: refused by both by default, with the same message; measured, 10921 come back in
/// run, the whole characters within 32764 bytes, as Java cuts them. With NLS_LANG in JA16EUC, which is not measured, Java,
/// whose driver gives the whole value, refuses after the block ("not supported in Java yet"), the row not kept.
#[test]
#[ignore = "needs an Oracle database: set COBALTITE_ORACLE, see tools/oracle-test.sh"]
fn a_national_bind_cut_usq068_with_the_database_t0535() {
    use cobaltite_description::sql::database::Database;
    let at = std::env::var("COBALTITE_ORACLE").expect("COBALTITE_ORACLE is the connect string of the database");
    let mut db = cobaltite_description::sql::Oracle::new(at.clone(), None);
    db.connect("COBALTITE", "COBALTITE", None).unwrap_or_else(|e| panic!("COBALTITE/COBALTITE, which tools/oracle-db.sh makes: {e:?}"));
    let _ = db.execute(&"DROP TABLE CBL_T0535N".into(), &mut []);
    db.execute(&"CREATE TABLE CBL_T0535N (N NUMBER(4))".into(), &mut []).unwrap();
    db.commit().unwrap();
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("oracle-t0535n-{}", std::process::id()));
    fs::create_dir_all(&work).unwrap();
    let description = |set: &str| {
        let database = work.join(format!("database-{set}.toml"));
        fs::write(&database, format!("format = 1\nenvironment = {{ NLS_LANG = \"AMERICAN_AMERICA.{set}\", NLS_NCHAR = \"AL16UTF16\" }}\n\n[database]\nkind = \"oracle:23\"\nconnect = \"{at}\"\nplsql = \"database\"\n")).unwrap();
        database
    };
    let database = description("AL32UTF8");
    // `n` characters: U+30A2 where `wide`, else "a".
    let program = |n: usize, wide: bool| {
        let value = if wide { "V := V || UNISTR('\\30A2');" } else { "V := V || N'a';" };
        let statements = [
            "    MOVE ALL X\"0061\" TO NAT-HEX.".to_string(),
            "    EXEC SQL EXECUTE DECLARE V NVARCHAR2(32767);".to_string(),
            format!("    BEGIN FOR I IN 1..{n} LOOP"),
            format!("    {value} END LOOP;"),
            "    INSERT INTO CBL_T0535N VALUES (1); :NAT := V; END;".to_string(),
            "    END-EXEC.".to_string(),
            "    IF NAT-HEX(21843:2) = X\"30A2\" DISPLAY \"WHOLE\"".to_string(),
            "    ELSE IF NAT-HEX(21841:2) = X\"30A2\" DISPLAY \"CUT\"".to_string(),
            "    ELSE DISPLAY \"OTHER\" END-IF END-IF.".to_string(),
        ];
        let source = work.join(format!("t0535n-{n}-{wide}.cbl"));
        fs::write(&source, t0535_program("T0535N", &["01 NAT PIC N(11000).", "01 NAT-HEX REDEFINES NAT PIC X(22000)."], &statements)).unwrap();
        source
    };
    let mut kept = || {
        let n = db.execute(&"DELETE FROM CBL_T0535N".into(), &mut []).unwrap();
        db.commit().unwrap();
        n
    };
    let mut wrong = Vec::new();
    let usq068 = "not supported: a block of PL/SQL gave a national bind variable a value which came back with more than 32760 bytes of UTF-8";
    let source = program(10922, true);
    for java in [false, true] {
        let refused = t0535_way(&source, &[], java, None, &database, &work);
        let errors = String::from_utf8_lossy(&refused.stderr).into_owned();
        if String::from_utf8_lossy(&refused.stdout) != "BEFORE\n" || refused.status.success() || !errors.contains(usq068) || !errors.contains("USQ068 unspecified.sql.block-national-bind-cut") {
            wrong.push(format!("wide java {java} refused:\n{}", shown(&refused)));
        }
        if kept() != 0 {
            wrong.push(format!("wide java {java} refused: the row was kept"));
        }
        let measured = t0535_way(&source, &[], java, Some("USQ068=measured"), &database, &work);
        if String::from_utf8_lossy(&measured.stdout) != "BEFORE\nCUT\n" || !measured.status.success() || !String::from_utf8_lossy(&measured.stderr).contains("USQ068") {
            wrong.push(format!("wide java {java} measured:\n{}", shown(&measured)));
        }
        if kept() != 1 {
            wrong.push(format!("wide java {java} measured: the row was not kept"));
        }
    }
    // 16383 characters U+30A2 in each set of NLS_LANG: where Java cuts as OCI does (`NATIONAL_CUT_SETS`) both give 10921
    // ("CUT"); in JA16EUC, not measured, run takes what OCI gives and Java refuses.
    let source = program(16383, true);
    for set in ["AL32UTF8", "US7ASCII", "UTF8", "JA16SJIS", "JA16EUC"] {
        let measured_set = set != "JA16EUC";
        let at_set = description(set);
        for java in [false, true] {
            let refused = t0535_way(&source, &[], java, None, &at_set, &work);
            let errors = String::from_utf8_lossy(&refused.stderr).into_owned();
            if String::from_utf8_lossy(&refused.stdout) != "BEFORE\n" || refused.status.success() || !errors.contains(usq068) || !errors.contains("USQ068 unspecified.sql.block-national-bind-cut") {
                wrong.push(format!("{set} java {java} refused:\n{}", shown(&refused)));
            }
            if kept() != 0 {
                wrong.push(format!("{set} java {java} refused: the row was kept"));
            }
            let measured = t0535_way(&source, &[], java, Some("USQ068=measured"), &at_set, &work);
            let out = String::from_utf8_lossy(&measured.stdout).into_owned();
            let errors = String::from_utf8_lossy(&measured.stderr).into_owned();
            let right = if java && !measured_set {
                out == "BEFORE\n" && !measured.status.success()
                    && errors.contains("not supported in Java yet: a block of PL/SQL gave a national bind variable a value of more than 32760 bytes of UTF-8")
            } else if measured_set {
                out == "BEFORE\nCUT\n" && measured.status.success() && errors.contains("USQ068")
            } else {
                out.starts_with("BEFORE\n") && measured.status.success() && errors.contains("USQ068")
            };
            if !right {
                wrong.push(format!("{set} java {java} measured:\n{}", shown(&measured)));
            }
            if kept() != u64::from(!java || measured_set) {
                wrong.push(format!("{set} java {java} measured: rows kept wrong"));
            }
        }
    }
    let source = program(11000, false);
    for java in [false, true] {
        let o = t0535_way(&source, &[], java, None, &database, &work);
        if shown(&o) != "exit Some(0)\n--- out\nBEFORE\nOTHER\n--- errors\n" {
            wrong.push(format!("ascii java {java}:\n{}", shown(&o)));
        }
        if kept() != 1 {
            wrong.push(format!("ascii java {java}: the row was not kept"));
        }
    }
    db.execute(&"DROP TABLE CBL_T0535N".into(), &mut []).unwrap();
    db.commit().unwrap();
    db.disconnect().unwrap();
    assert!(wrong.is_empty(), "{}", wrong.join("\n\n"));
    let _ = fs::remove_dir_all(&work);
}

/// T0534: where NLS_LANG is the database character set (unset, at a database in AL32UTF8), PL/SQL has the 32764 bytes
/// of the bind of the client for a text bind variable through OCI (`text_bind` of interpreted.rs; measured on Oracle
/// Database Free 23.26.4, T0455; OCI Programmer's Guide 19c, GUID-2A4C92CD leaves the size open), so that a block gives
/// it 20000 characters of ASCII, and 32765 are ORA-06502. Java sizes the local variable of a text in its wrapped block
/// so (`Jdbc.textType`, VARCHAR2(32764 BYTE)), not as 8191 characters: both give the same. TXT is a VARCHAR host variable
/// (Pro*COBOL Programmer's Guide 10.2, 4-21, 14-31).
#[test]
#[ignore = "needs an Oracle database: set COBALTITE_ORACLE, see tools/oracle-test.sh"]
fn a_text_bind_of_32764_bytes_in_the_same_set_in_java_t0534() {
    let at = std::env::var("COBALTITE_ORACLE").expect("COBALTITE_ORACLE is the connect string of the database");
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("oracle-t0534-{}", std::process::id()));
    fs::create_dir_all(&work).unwrap();
    let database = work.join("database.toml");
    fs::write(&database, format!("format = 1\n\n[database]\nkind = \"oracle:23\"\nconnect = \"{at}\"\nplsql = \"database\"\n")).unwrap();
    let program = |n: usize| {
        let statements = [
            format!("    EXEC SQL EXECUTE BEGIN :TXT := RPAD('a', {n}, 'b');"),
            "    END; END-EXEC.".to_string(),
            "    DISPLAY \"CODE \" SQLCODE.".to_string(),
            "    DISPLAY \"GIVEN \" TXT-ARR(19999:3) \"|\".".to_string(),
        ];
        let data = ["01 TXT.", "   49 TXT-LEN PIC S9(4) COMP-5 VALUE 1.", "   49 TXT-ARR PIC X(32765) VALUE \"x\"."];
        let source = work.join(format!("t0534-{n}.cbl"));
        fs::write(&source, t0535_program("T0534", &data, &statements)).unwrap();
        source
    };
    let mut wrong = Vec::new();
    for (n, given) in [(20000, "GIVEN bb |"), (32765, "")] {
        let source = program(n);
        // The length field is 1 before the block: the point USQ096 (T0634), accepted here.
        let o = t0535_way(&source, &["VARCHAR=YES"], false, Some("USQ096=unguaranteed"), &database, &work);
        let java = t0535_way(&source, &["VARCHAR=YES"], true, Some("USQ096=unguaranteed"), &database, &work);
        if !given.is_empty() && !String::from_utf8_lossy(&o.stdout).contains(given) || given.is_empty() && !String::from_utf8_lossy(&o.stdout).contains("CODE 000000650K") {
            wrong.push(format!("{n} run:\n{}", shown(&o)));
        }
        if shown(&o) != shown(&java) {
            wrong.push(format!("{n}: run and Java differ:\n{}\n\n{}", shown(&o), shown(&java)));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n\n"));
    let _ = fs::remove_dir_all(&work);
}

/// `lint.sql.host-length` with the database of `--input` (docs/using/lint.md): the character host
/// variables of SELECT ... INTO are compared with CHAR_LENGTH of the VARCHAR2 and CHAR columns of
/// ALL_TAB_COLUMNS; a wrong password is a mistake of the environment, exit code 3.
#[test]
#[ignore = "needs an Oracle database: set COBALTITE_ORACLE, see tools/oracle-test.sh"]
fn host_length_with_the_database() {
    use cobaltite_description::sql::database::Database;
    let at = std::env::var("COBALTITE_ORACLE").expect("COBALTITE_ORACLE is the connect string of the database");
    let mut db = cobaltite_description::sql::Oracle::new(at.clone(), None);
    db.connect("COBALTITE", "COBALTITE", None).unwrap_or_else(|e| panic!("COBALTITE/COBALTITE, which tools/oracle-db.sh makes: {e:?}"));
    let _ = db.execute(&"DROP TABLE LINT_HOSTS".into(), &mut []);
    db.execute(&"CREATE TABLE LINT_HOSTS (NAME VARCHAR2(20), CODE CHAR(5), AMOUNT NUMBER(10))".into(), &mut []).unwrap();
    db.commit().unwrap();
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("oracle-lint-host-{}", std::process::id()));
    fs::create_dir_all(&work).unwrap();
    let desc = work.join("db.toml");
    fs::write(&desc, format!("format = 1\n[database]\nkind = \"oracle:23\"\nconnect = \"{at}\"\n")).unwrap();
    let program = work.join("hostlen.cbl");
    fs::write(&program, "IDENTIFICATION DIVISION.\nPROGRAM-ID. HOSTLEN.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 A PIC X(10).\n01 B PIC X(4).\n01 N PIC 9(5).\nPROCEDURE DIVISION.\n    EXEC SQL WHENEVER SQLERROR GOTO SQL-ERR END-EXEC.\n    EXEC SQL SELECT NAME, CODE, AMOUNT INTO :A, :B, :N FROM LINT_HOSTS WHERE 1 = 0 END-EXEC.\n    EXEC SQL SELECT NAME INTO :A FROM COBALTITE.LINT_HOSTS WHERE 1 = 0 END-EXEC.\n    EXEC SQL SELECT NAME INTO :A FROM SYS.LINT_HOSTS WHERE 1 = 0 END-EXEC.\n    STOP RUN.\nSQL-ERR.\n    STOP RUN.\n").unwrap();
    let run = |password: &str| {
        cobaltite()
            .current_dir(&work)
            .args(["lint", "--format", "FREE", "--sql", "oracle", "--input"])
            .arg(&desc)
            .arg(&program)
            .env("COBALTITE_DATABASE_USER", "COBALTITE")
            .env("COBALTITE_DATABASE_PASSWORD", password)
            .output()
            .unwrap()
    };
    // A mistake of the credentials is a mistake of the environment: exit code 3.
    let wrong = run("NOT-THE-PASSWORD");
    let errors = String::from_utf8_lossy(&wrong.stderr).into_owned();
    assert_eq!(wrong.status.code(), Some(3), "{errors}");
    assert!(errors.contains("ORA-01017") || errors.contains("ORA-"), "{errors}");
    let out = run("COBALTITE");
    let text = String::from_utf8_lossy(&out.stdout).into_owned();
    let errors = String::from_utf8_lossy(&out.stderr).into_owned();
    assert_eq!((errors.as_str(), out.status.code()), ("", Some(1)), "{text}{errors}");
    let ours: Vec<&str> = text.lines().filter(|l| l.contains("[SQL006]")).collect();
    // The third with the owner in the program; SYS has no such table.
    assert_eq!(ours.len(), 3, "{text}");
    assert!(ours[2].contains("host variable A has 10 characters, shorter than column COBALTITE.LINT_HOSTS.NAME: VARCHAR2 of 20 characters"), "{text}");
    assert!(ours[0].contains("host variable A has 10 characters, shorter than column LINT_HOSTS.NAME: VARCHAR2 of 20 characters"), "{text}");
    assert!(ours[1].contains("host variable B has 4 characters, shorter than column LINT_HOSTS.CODE: CHAR of 5 characters"), "{text}");
    db.execute(&"DROP TABLE LINT_HOSTS".into(), &mut []).unwrap();
    db.commit().unwrap();
    db.disconnect().unwrap();
    let _ = fs::remove_dir_all(&work);
}

/// The text of dynamic SQL in a host variable goes to the database with its bytes, in the
/// character set of NLS_LANG (Pro*COBOL Programmer's Guide 12.2, 4-33): X'8790' of the NEC row 13
/// as it is, not as X'81E0', the code of U+2252 which Oracle reads it as. The AL32UTF8 database of
/// tools/oracle-db.sh converts it to U+2252 (Database Globalization Support Guide 19,
/// GUID-372A5104), which comes back as X'81E0'; a database of JA16SJIS keeps it (T0293). The
/// interpreter of PL/SQL beside the database has the character, which goes to the database in
/// UTF-8, and does the same. The prepared SELECT keeps its codes until OPEN sends it (its own bytes
/// `= '` X'8790' in the log, T0290 review F1). A text with both X'8790' and X'81E0' is executed
/// at this database of another set, which converts both to U+2252 (T0290 review F2): the
/// characters go, as X'81E0'.
#[test]
#[ignore = "needs an Oracle database: set COBALTITE_ORACLE, see tools/oracle-test.sh"]
fn dynamic_text_with_its_codes_guid_372a5104() {
    use cobaltite_description::sql::database::Database;
    let at = std::env::var("COBALTITE_ORACLE").expect("COBALTITE_ORACLE is the connect string of the database");
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("oracle-dyncodes-{}", std::process::id()));
    fs::create_dir_all(&work).unwrap();
    let program = work.join("dyncodes.cbl");
    // In the format FIXED, the default of Pro*COBOL (FORMAT=ANSI, 10.2, 14-16).
    let data = [
        "01 SQLCA.",
        "   05 SQLCAID PIC X(8).",
        "   05 SQLCABC PIC S9(9) COMP-5.",
        "   05 SQLCODE PIC S9(9) COMP-5.",
        "   05 SQLERRM.",
        "      49 SQLERRML PIC S9(4) COMP-5.",
        "      49 SQLERRMC PIC X(70).",
        "   05 SQLERRP PIC X(8).",
        "   05 SQLERRD OCCURS 6 TIMES PIC S9(9) COMP-5.",
        "   05 SQLWARN PIC X(8).",
        "   05 SQLEXT PIC X(8).",
        "01 USR PIC X(10) VALUE \"COBALTITE\".",
        "01 PWD PIC X(10) VALUE \"COBALTITE\".",
        "01 STMT PIC X(80).",
        "01 BACK PIC X(20).",
        "01 K PIC 9(4).",
        "01 SHOWN PIC -(8)9.",
    ];
    // The table is dropped before, by the test.
    let procedure = [
        "EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.",
        "EXEC SQL CREATE TABLE CBL_DYNCODES",
        "  (K NUMBER(4), NAME VARCHAR2(20)) END-EXEC.",
        "MOVE SPACES TO STMT.",
        "STRING \"INSERT INTO CBL_DYNCODES VALUES (1, '\"",
        "  X'8790' \"')\" DELIMITED BY SIZE INTO STMT.",
        "EXEC SQL EXECUTE IMMEDIATE :STMT END-EXEC.",
        "MOVE SQLCODE TO SHOWN. DISPLAY \"INSERT \" SHOWN.",
        "MOVE SPACES TO STMT.",
        "STRING \"INSERT INTO CBL_DYNCODES VALUES (2, '\"",
        "  X'879081E0' \"')\" DELIMITED BY SIZE INTO STMT.",
        "EXEC SQL EXECUTE IMMEDIATE :STMT END-EXEC.",
        "MOVE SQLCODE TO SHOWN. DISPLAY \"TWO \" SHOWN.",
        "EXEC SQL SELECT ASCIISTR(NAME) INTO :BACK",
        "  FROM CBL_DYNCODES WHERE K = 1 END-EXEC.",
        "DISPLAY \"STORED \" BACK.",
        "EXEC SQL SELECT NAME INTO :BACK",
        "  FROM CBL_DYNCODES WHERE K = 1 END-EXEC.",
        "IF BACK = X'81E0' DISPLAY \"BACK AS X'81E0'\" END-IF.",
        "MOVE SPACES TO STMT.",
        "STRING \"SELECT K FROM CBL_DYNCODES WHERE NAME = '\"",
        "  X'8790' \"'\" DELIMITED BY SIZE INTO STMT.",
        "EXEC SQL PREPARE S FROM :STMT END-EXEC.",
        "EXEC SQL DECLARE C CURSOR FOR S END-EXEC.",
        "EXEC SQL OPEN C END-EXEC.",
        "EXEC SQL FETCH C INTO :K END-EXEC.",
        "MOVE SQLCODE TO SHOWN. DISPLAY \"FOUND \" K SHOWN.",
        "EXEC SQL CLOSE C END-EXEC.",
        "EXEC SQL DROP TABLE CBL_DYNCODES END-EXEC.",
        "EXEC SQL COMMIT WORK RELEASE END-EXEC.",
        "STOP RUN.",
    ];
    let source = format!(
        "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. DYNCODES.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n{}\n       PROCEDURE DIVISION.\n{}\n",
        data.map(|l| format!("       {l}")).join("\n"),
        procedure.map(|l| format!("           {l}")).join("\n")
    );
    assert!(source.lines().all(|l| l.len() <= 72), "{source}");
    fs::write(&program, source).unwrap();
    let near = ("27879027", "3D2027879027", "2781E081E027");
    let utf8 = ("27E2899227", "3D2027E2899227", "27E28992E2899227");
    for (how, plsql, (sent, selected, two)) in [("database", "", near), ("interpreter", "plsql = \"interpreter\"\n", utf8)] {
        let input = work.join(format!("{how}.toml"));
        let environment = "environment = { NLS_LANG = \"JAPANESE_JAPAN.JA16SJIS\" }";
        fs::write(&input, format!("format = 1\n{environment}\n[database]\nkind = \"oracle:23\"\nconnect = \"{at}\"\n{plsql}")).unwrap();
        let log = work.join(format!("{how}.log"));
        let _ = fs::remove_file(&log);
        let _serially = COBALTITE_PROGRAM_TABLES.lock().unwrap_or_else(|e| e.into_inner());
        let mut db = cobaltite_description::sql::Oracle::new(at.clone(), None);
        db.connect("COBALTITE", "COBALTITE", None).unwrap_or_else(|e| panic!("COBALTITE/COBALTITE, which tools/oracle-db.sh makes: {e:?}"));
        let _ = db.execute(&"DROP TABLE CBL_DYNCODES".into(), &mut []);
        db.disconnect().unwrap();
        let o = cobaltite()
            .args(["run", "--dialect", "ibm", "--sql", "oracle", "--encoding", "Shift_JIS", "--input"])
            .arg(&input)
            .arg(&program)
            .current_dir(&work)
            .env("COBALTITE_DATABASE_LOG", &log)
            .output()
            .unwrap();
        let expected = format!("INSERT {0:>9}\nTWO {0:>9}\nSTORED {1:<20}\nBACK AS X'81E0'\nFOUND 0001{0:>9}\n", 0, "\\2252");
        assert_eq!(shown(&o), format!("exit Some(0)\n--- out\n{expected}--- errors\n"), "{how}");
        let log = fs::read_to_string(&log).unwrap();
        for bytes in [sent, selected, two] {
            assert!(log.contains(bytes), "{how}: {bytes} not in {log}");
        }
    }
    let _ = fs::remove_dir_all(&work);
}

/// The text of a static statement goes to the database with the codes which the source has
/// (T0279): Pro*COBOL sends the bytes of the source in the character set of NLS_LANG (Pro*COBOL
/// Programmer's Guide 12.2, 4-33), here X'8790' of the NEC row 13 for U+2252 in a source in
/// Shift_JIS, in INSERT, a SELECT and the query of a cursor which OPEN sends. The AL32UTF8 database
/// of tools/oracle-db.sh converts each code to U+2252 (Database Globalization Support Guide 19,
/// GUID-372A5104), which comes back as X'81E0'. Two codes of one character in one statement are
/// executed at this database of another set, as the characters. The interpreter of PL/SQL has the
/// characters, which go in UTF-8. Java does what `run` does with the database.
#[test]
#[ignore = "needs an Oracle database: set COBALTITE_ORACLE, see tools/oracle-test.sh"]
fn static_text_with_the_codes_of_the_source_guid_372a5104() {
    use cobaltite_description::sql::database::Database;
    let at = std::env::var("COBALTITE_ORACLE").expect("COBALTITE_ORACLE is the connect string of the database");
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("oracle-stcodes-{}", std::process::id()));
    fs::create_dir_all(&work).unwrap();
    let program = work.join("stcodes.cbl");
    let data = [
        "01 SQLCA.",
        "   05 SQLCAID PIC X(8).",
        "   05 SQLCABC PIC S9(9) COMP-5.",
        "   05 SQLCODE PIC S9(9) COMP-5.",
        "   05 SQLERRM.",
        "      49 SQLERRML PIC S9(4) COMP-5.",
        "      49 SQLERRMC PIC X(70).",
        "   05 SQLERRP PIC X(8).",
        "   05 SQLERRD OCCURS 6 TIMES PIC S9(9) COMP-5.",
        "   05 SQLWARN PIC X(8).",
        "   05 SQLEXT PIC X(8).",
        "01 USR PIC X(10) VALUE \"COBALTITE\".",
        "01 PWD PIC X(10) VALUE \"COBALTITE\".",
        "01 BACK PIC X(20).",
        "01 K PIC 9(4).",
        "01 SHOWN PIC -(8)9.",
    ];
    // `@N` is X'8790', `@J` X'81E0'.
    let procedure = [
        "EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.",
        "EXEC SQL CREATE TABLE CBL_STCODES",
        "  (K NUMBER(4), NAME VARCHAR2(20)) END-EXEC.",
        "EXEC SQL INSERT INTO CBL_STCODES VALUES (1, '@N')",
        "  END-EXEC.",
        "MOVE SQLCODE TO SHOWN. DISPLAY \"INSERT \" SHOWN.",
        "EXEC SQL INSERT INTO CBL_STCODES VALUES (2, '@N@J')",
        "  END-EXEC.",
        "MOVE SQLCODE TO SHOWN. DISPLAY \"TWO \" SHOWN.",
        "EXEC SQL SELECT K INTO :K FROM CBL_STCODES",
        "  WHERE NAME = '@N' END-EXEC.",
        "MOVE SQLCODE TO SHOWN. DISPLAY \"SELECTED \" K SHOWN.",
        "EXEC SQL SELECT ASCIISTR(NAME) INTO :BACK",
        "  FROM CBL_STCODES WHERE K = 1 END-EXEC.",
        "DISPLAY \"STORED \" BACK.",
        "EXEC SQL DECLARE C CURSOR FOR SELECT K FROM CBL_STCODES",
        "  WHERE NAME LIKE '@N' END-EXEC.",
        "EXEC SQL OPEN C END-EXEC.",
        "EXEC SQL FETCH C INTO :K END-EXEC.",
        "MOVE SQLCODE TO SHOWN. DISPLAY \"FOUND \" K SHOWN.",
        "EXEC SQL CLOSE C END-EXEC.",
        "EXEC SQL DROP TABLE CBL_STCODES END-EXEC.",
        "EXEC SQL COMMIT WORK RELEASE END-EXEC.",
        "STOP RUN.",
    ];
    let source = format!(
        "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. STCODES.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n{}\n       PROCEDURE DIVISION.\n{}\n",
        data.map(|l| format!("       {l}")).join("\n"),
        procedure.map(|l| format!("           {l}")).join("\n")
    );
    assert!(source.lines().all(|l| l.len() <= 72), "{source}");
    let bytes = source.replace("@N", "\u{1}N").replace("@J", "\u{1}J").into_bytes();
    let mut shift_jis = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        match (bytes[i], bytes.get(i + 1)) {
            (1, Some(b'N')) => shift_jis.extend_from_slice(b"\x87\x90"),
            (1, Some(b'J')) => shift_jis.extend_from_slice(b"\x81\xE0"),
            (b, _) => {
                shift_jis.push(b);
                i += 1;
                continue;
            }
        }
        i += 2;
    }
    fs::write(&program, shift_jis).unwrap();
    let near = ("2C2027879027", "3D2027879027", "4B452027879027", "2781E081E027");
    let utf8 = ("2C2027E2899227", "3D2027E2899227", "4B452027E2899227", "27E28992E2899227");
    for (how, plsql, (inserted, selected, opened, two)) in [("database", "", near), ("interpreter", "plsql = \"interpreter\"\n", utf8)] {
        let input = work.join(format!("{how}.toml"));
        let environment = "environment = { NLS_LANG = \"JAPANESE_JAPAN.JA16SJIS\" }";
        fs::write(&input, format!("format = 1\n{environment}\n[database]\nkind = \"oracle:23\"\nconnect = \"{at}\"\n{plsql}")).unwrap();
        let log = work.join(format!("{how}.log"));
        let _ = fs::remove_file(&log);
        let _serially = COBALTITE_PROGRAM_TABLES.lock().unwrap_or_else(|e| e.into_inner());
        let mut db = cobaltite_description::sql::Oracle::new(at.clone(), None);
        db.connect("COBALTITE", "COBALTITE", None).unwrap_or_else(|e| panic!("COBALTITE/COBALTITE, which tools/oracle-db.sh makes: {e:?}"));
        let _ = db.execute(&"DROP TABLE CBL_STCODES".into(), &mut []);
        db.disconnect().unwrap();
        let o = cobaltite()
            .args(["run", "--dialect", "ibm", "--sql", "oracle", "--encoding", "Shift_JIS", "--input"])
            .arg(&input)
            .arg(&program)
            .current_dir(&work)
            .env("COBALTITE_DATABASE_LOG", &log)
            .output()
            .unwrap();
        let expected = format!("INSERT {0:>9}\nTWO {0:>9}\nSELECTED 0001{0:>9}\nSTORED {1:<20}\nFOUND 0001{0:>9}\n", 0, "\\2252");
        assert_eq!(shown(&o), format!("exit Some(0)\n--- out\n{expected}--- errors\n"), "{how}");
        let log = fs::read_to_string(&log).unwrap();
        for bytes in [inserted, selected, opened, two] {
            assert!(log.contains(bytes), "{how}: {bytes} not in {log}");
        }
        // Java at the same database: it keeps the codes of the text and gives JDBC the characters
        // (`CobolSql.Codes`), which this database of another set has then as well, so it stores
        // U+2252 too, and asks the database what run asks.
        if how == "database" {
            let mut db = cobaltite_description::sql::Oracle::new(at.clone(), None);
            db.connect("COBALTITE", "COBALTITE", None).unwrap_or_else(|e| panic!("COBALTITE/COBALTITE, which tools/oracle-db.sh makes: {e:?}"));
            let _ = db.execute(&"DROP TABLE CBL_STCODES".into(), &mut []);
            db.disconnect().unwrap();
            let theirs = work.join("java.log");
            let java = java_one_logged("stcodes", &program, &["--encoding".into(), "Shift_JIS".into()], &input, &work, Some(&theirs)).unwrap_or_else(|why| panic!("{why}"));
            assert_eq!(shown(&java), format!("exit Some(0)\n--- out\n{expected}--- errors\n"), "Java");
            assert_eq!(fs::read_to_string(&theirs).unwrap(), log, "the log of Java and that of run");
        }
    }
    let _ = fs::remove_dir_all(&work);
}

/// A text of dynamic SQL with a code other than the one the character set of NLS_LANG gives its
/// character, here X'8790' of the NEC row 13 for U+2252, at a database of another character set
/// (AL32UTF8), which converts the code to its character (GUID-372A5104), as
/// `static_text_with_the_codes_of_the_source_guid_372a5104` measures for static text: both store
/// U+2252, which ASCIISTR shows as `\2252`. Pro*COBOL sends the bytes
/// (Pro*COBOL Programmer's Guide 12.2, 4-33), as `run` does; Java keeps the code (`CobolSql.Codes`,
/// T0271 S4a) and gives JDBC the character, which the database has then as well, so both run it.
/// At a database of the set of NLS_LANG Java refuses it, as JDBC does not send the code
/// (`codesKept`). Both write the same log of the database: the text with X'8790' (Java with the
/// codes of the text), and the bind variable NM with the bytes X'8790' of the host variable, as
/// Rust's `Chars` (Java's `Bind.sent`, T0292).
#[test]
#[ignore = "needs an Oracle database: set COBALTITE_ORACLE, see tools/oracle-test.sh"]
fn dynamic_text_with_other_codes_in_java_guid_372a5104() {
    let at = std::env::var("COBALTITE_ORACLE").expect("COBALTITE_ORACLE is the connect string of the database");
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("oracle-jdyncodes-{}", std::process::id()));
    fs::create_dir_all(&work).unwrap();
    let program = work.join("jdyncodes.cbl");
    let data = [
        "01 SQLCA.",
        "   05 SQLCAID PIC X(8).",
        "   05 SQLCABC PIC S9(9) COMP-5.",
        "   05 SQLCODE PIC S9(9) COMP-5.",
        "   05 SQLERRM.",
        "      49 SQLERRML PIC S9(4) COMP-5.",
        "      49 SQLERRMC PIC X(70).",
        "   05 SQLERRP PIC X(8).",
        "   05 SQLERRD OCCURS 6 TIMES PIC S9(9) COMP-5.",
        "   05 SQLWARN PIC X(8).",
        "   05 SQLEXT PIC X(8).",
        "01 USR PIC X(10) VALUE \"COBALTITE\".",
        "01 PWD PIC X(10) VALUE \"COBALTITE\".",
        "01 STMT PIC X(80).",
        "01 SHOWN PIC -(8)9.",
        "01 NM PIC X(4).",
        "01 K PIC 9(4).",
        "01 BACK PIC X(10).",
    ];
    let procedure = [
        "EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.",
        "EXEC SQL CREATE TABLE CBL_JDYNCODES (T VARCHAR2(10))",
        "  END-EXEC.",
        "MOVE SPACES TO STMT.",
        "STRING \"INSERT INTO CBL_JDYNCODES VALUES ('\" X'8790'",
        "  \"')\" DELIMITED BY SIZE INTO STMT.",
        "EXEC SQL EXECUTE IMMEDIATE :STMT END-EXEC.",
        "MOVE SQLCODE TO SHOWN. DISPLAY \"DONE \" SHOWN.",
        "EXEC SQL SELECT ASCIISTR(T) INTO :BACK FROM CBL_JDYNCODES",
        "  END-EXEC.",
        "DISPLAY \"STORED \" BACK.",
        "MOVE X'8790' TO NM.",
        "EXEC SQL SELECT 1 INTO :K FROM DUAL",
        "  WHERE :NM IS NOT NULL END-EXEC.",
        "DISPLAY \"BOUND \" K.",
        "EXEC SQL DROP TABLE CBL_JDYNCODES END-EXEC.",
        "EXEC SQL COMMIT WORK RELEASE END-EXEC.",
        "STOP RUN.",
    ];
    let source = format!(
        "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. JDYNCODE.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n{}\n       PROCEDURE DIVISION.\n{}\n",
        data.map(|l| format!("       {l}")).join("\n"),
        procedure.map(|l| format!("           {l}")).join("\n")
    );
    assert!(source.lines().all(|l| l.len() <= 72), "{source}");
    fs::write(&program, source).unwrap();
    let input = work.join("database.toml");
    fs::write(&input, format!("format = 1\nenvironment = {{ NLS_LANG = \"JAPANESE_JAPAN.JA16SJIS\" }}\n[database]\nkind = \"oracle:23\"\nconnect = \"{at}\"\n")).unwrap();
    let drop = || {
        use cobaltite_description::sql::database::Database;
        let mut db = cobaltite_description::sql::Oracle::new(at.clone(), None);
        db.connect("COBALTITE", "COBALTITE", None).unwrap_or_else(|e| panic!("COBALTITE/COBALTITE, which tools/oracle-db.sh makes: {e:?}"));
        let _ = db.execute(&"DROP TABLE CBL_JDYNCODES".into(), &mut []);
        db.disconnect().unwrap();
    };
    let _serially = COBALTITE_PROGRAM_TABLES.lock().unwrap_or_else(|e| e.into_inner());
    let (ours, theirs) = (work.join("run.log"), work.join("java.log"));
    drop();
    let ran = cobaltite().args(["run", "--dialect", "ibm", "--sql", "oracle", "--input"]).arg(&input).arg(&program).current_dir(&work).env("COBALTITE_DATABASE_LOG", &ours).output().unwrap();
    // The database has the character U+2252 of the code X'8790', as ASCIISTR shows.
    let expected = format!("exit Some(0)\n--- out\nDONE {:>9}\nSTORED \\2252     \nBOUND 0001\n--- errors\n", 0);
    assert_eq!(shown(&ran), expected);
    drop();
    let java = java_one_logged("jdyncodes", &program, &[], &input, &work, Some(&theirs)).unwrap_or_else(|why| panic!("{why}"));
    assert_eq!(shown(&java), expected);
    let (ours, theirs) = (fs::read_to_string(&ours).unwrap(), fs::read_to_string(&theirs).unwrap());
    assert!(ours.contains("8790"), "{ours}");
    assert_eq!(theirs, ours, "the log of Java and that of run");
    let _ = fs::remove_dir_all(&work);
}

/// What the Oracle JDBC driver does with the bytes of a CHAR or VARCHAR2 value (T0292, T0271 S4b),
/// measured with the AL32UTF8 database of tools/oracle-db.sh and the ojdbc11 of [`jdbc::OJDBC_URL`]. The
/// JDBC Developer's Guide (19 and 23, 4.4.3 "Class oracle.sql.CHAR", GUID-CFA6BCB6, in `reference/oracle/`) says that
/// all character data goes through UCS2 and that oracle.sql.CHAR "does not prevent conversions";
/// but an oracle.sql.CHAR in the character set of the database is sent with its bytes as they are,
/// even bytes which are no character of it (X'8790' in AL32UTF8), and getBytes and getCHAR give
/// the bytes which the column has, while getString gives U+FFFD for them. setBytes binds a RAW,
/// which the database converts to hexadecimal characters. These are the ways by which Java could
/// keep the bytes at a database of the character set of NLS_LANG (GUID-372A5104): Java sends the
/// bytes of host variables as such a CHAR (T0292) and gets texts of CHAR data by getBytes (T0314,
/// tests/oracle/samecharset-bytes.cbl); only the text of a statement goes as a String (`codesKept`).
#[test]
#[ignore = "needs an Oracle database: set COBALTITE_ORACLE, see tools/oracle-test.sh"]
fn jdbc_keeps_the_bytes_of_the_set_of_the_database() {
    let at = std::env::var("COBALTITE_ORACLE").expect("COBALTITE_ORACLE is the connect string of the database");
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("oracle-jdbcbytes-{}", std::process::id()));
    fs::create_dir_all(&work).unwrap();
    let probe = r#"import java.sql.*;
import oracle.jdbc.*;
import oracle.sql.*;

public class JdbcBytes {
    static String hex(byte[] b) {
        if (b == null) return "null";
        StringBuilder s = new StringBuilder();
        for (byte x : b) s.append(String.format("%02X", x));
        return s.toString();
    }

    static String one(Connection c, String sql) throws SQLException {
        try (Statement s = c.createStatement(); ResultSet r = s.executeQuery(sql)) {
            r.next();
            return r.getString(1);
        }
    }

    public static void main(String[] a) throws Exception {
        Connection c = DriverManager.getConnection("jdbc:oracle:thin:@" + a[0], a[1], a[2]);
        System.out.println("set " + one(c, "SELECT value FROM nls_database_parameters WHERE parameter = 'NLS_CHARACTERSET'"));
        try (Statement s = c.createStatement()) {
            try { s.execute("DROP TABLE CBL_JDBCBYTES"); } catch (SQLException e) { }
            s.execute("CREATE TABLE CBL_JDBCBYTES (K NUMBER, V VARCHAR2(20))");
        }
        CharacterSet set = CharacterSet.make(CharacterSet.AL32UTF8_CHARSET);
        byte[][] sent = {{(byte) 0x87, (byte) 0x90}, {(byte) 0xE2, (byte) 0x89, (byte) 0x92}};
        for (int k = 0; k < sent.length; k++) {
            try (PreparedStatement p = c.prepareStatement("INSERT INTO CBL_JDBCBYTES VALUES (?, ?)")) {
                p.setInt(1, k);
                ((OraclePreparedStatement) p).setCHAR(2, new CHAR(sent[k], set));
                p.execute();
            }
        }
        try (PreparedStatement p = c.prepareStatement("INSERT INTO CBL_JDBCBYTES VALUES (?, ?)")) {
            p.setInt(1, 2);
            p.setBytes(2, sent[0]);
            p.execute();
        }
        // A CHAR of another set needs orai18n.jar, which is not on the class path: ORA-17056; Java makes a CHAR only in AL32UTF8 (`CobolDatabase.DRIVER_KEEPS`), so never one of these.
        try (PreparedStatement p = c.prepareStatement("INSERT INTO CBL_JDBCBYTES VALUES (?, ?)")) {
            p.setInt(1, 3);
            ((OraclePreparedStatement) p).setCHAR(2, new CHAR(sent[0], CharacterSet.make(CharacterSet.JA16SJIS_CHARSET)));
            p.execute();
            System.out.println("JA16SJIS CHAR bound");
        } catch (SQLException e) {
            System.out.println("JA16SJIS CHAR ORA-" + e.getErrorCode());
        }
        try (Statement s = c.createStatement(); ResultSet r = s.executeQuery("SELECT K, DUMP(V, 16), V, V, V FROM CBL_JDBCBYTES ORDER BY K")) {
            while (r.next()) {
                StringBuilder chars = new StringBuilder();
                r.getString(5).codePoints().forEach(cp -> chars.append(String.format(" U+%04X", cp)));
                System.out.println(r.getInt(1) + " " + r.getString(2) + " getBytes " + hex(r.getBytes(3)) + " getCHAR "
                        + hex(((OracleResultSet) r).getCHAR(4).getBytes()) + " getString" + chars);
            }
        }
        try (Statement s = c.createStatement()) {
            s.execute("DROP TABLE CBL_JDBCBYTES");
        }
        c.close();
    }
}
"#;
    fs::write(work.join("JdbcBytes.java"), probe).unwrap();
    let made = Command::new("javac").args(["-J-XX:-UsePerfData", "-encoding", "UTF-8", "-nowarn", "-cp"]).arg(ojdbc()).arg("-d").arg(&work).arg(work.join("JdbcBytes.java")).output().expect("javac has to be on the PATH");
    assert!(made.status.success(), "{}", shown(&made));
    let separator = if cfg!(windows) { ";" } else { ":" };
    let classpath = format!("{}{separator}{}", work.display(), ojdbc().display());
    let ran = Command::new("java").arg("-XX:-UsePerfData").arg("-cp").arg(&classpath).args(["JdbcBytes", &at, "COBALTITE", "COBALTITE"]).output().unwrap();
    let expected = [
        "set AL32UTF8",
        "JA16SJIS CHAR ORA-17056",
        "0 Typ=1 Len=2: 87,90 getBytes 8790 getCHAR 8790 getString U+FFFD U+FFFD",
        "1 Typ=1 Len=3: e2,89,92 getBytes E28992 getCHAR E28992 getString U+2252",
        "2 Typ=1 Len=4: 38,37,39,30 getBytes 38373930 getCHAR 38373930 getString U+0038 U+0037 U+0039 U+0030",
    ];
    assert_eq!(shown(&ran), format!("exit Some(0)\n--- out\n{}\n--- errors\n", expected.join("\n")));
    let _ = fs::remove_dir_all(&work);
}

/// A host variable whose bytes are not ASCII, at a database of the character set of NLS_LANG
/// (AL32UTF8 on both sides): Java binds the bytes of the host variable as an oracle.sql.CHAR in the
/// set of the database (`Bind.sent`, `setChars`, T0292), which the driver sends as they are
/// (JDBC Developer's Guide 19, 4.4.3, GUID-CFA6BCB6, and `jdbc_keeps_the_bytes_of_the_set_of_the_database`),
/// as ODPI-C sends them (GUID-372A5104). Both store X'E28992' with the three blanks of PIC X(6), which
/// PICX=CHARF, the default, keeps (Pro*COBOL Programmer's Guide 10.2, 4-23, 14-25; T0352), and write the same log. The bytes
/// which JA16SJIS reads as another code of their character (X'8790') are T0293's, with a database
/// in JA16SJIS.
#[test]
#[ignore = "needs an Oracle database: set COBALTITE_ORACLE, see tools/oracle-test.sh"]
fn host_bytes_in_java_at_the_set_of_the_database_guid_372a5104() {
    let at = std::env::var("COBALTITE_ORACLE").expect("COBALTITE_ORACLE is the connect string of the database");
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("oracle-jhostbytes-{}", std::process::id()));
    fs::create_dir_all(&work).unwrap();
    let program = work.join("jhostbytes.cbl");
    let data = [
        "01 SQLCA.",
        "   05 SQLCAID PIC X(8).",
        "   05 SQLCABC PIC S9(9) COMP-5.",
        "   05 SQLCODE PIC S9(9) COMP-5.",
        "   05 SQLERRM.",
        "      49 SQLERRML PIC S9(4) COMP-5.",
        "      49 SQLERRMC PIC X(70).",
        "   05 SQLERRP PIC X(8).",
        "   05 SQLERRD OCCURS 6 TIMES PIC S9(9) COMP-5.",
        "   05 SQLWARN PIC X(8).",
        "   05 SQLEXT PIC X(8).",
        "01 USR PIC X(10) VALUE \"COBALTITE\".",
        "01 PWD PIC X(10) VALUE \"COBALTITE\".",
        "01 SHOWN PIC -(8)9.",
        "01 NM PIC X(6).",
        "01 STORED PIC X(12).",
    ];
    // The table is dropped before, by the test.
    let procedure = [
        "EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.",
        "EXEC SQL CREATE TABLE CBL_JHOSTBYTES (T VARCHAR2(10))",
        "  END-EXEC.",
        "MOVE X'E28992' TO NM.",
        "EXEC SQL INSERT INTO CBL_JHOSTBYTES VALUES (:NM) END-EXEC.",
        "MOVE SQLCODE TO SHOWN. DISPLAY \"INSERT \" SHOWN.",
        "EXEC SQL SELECT RAWTOHEX(UTL_RAW.CAST_TO_RAW(T))",
        "  INTO :STORED FROM CBL_JHOSTBYTES END-EXEC.",
        "DISPLAY \"STORED \" STORED.",
        "EXEC SQL DROP TABLE CBL_JHOSTBYTES END-EXEC.",
        "EXEC SQL COMMIT WORK RELEASE END-EXEC.",
        "STOP RUN.",
    ];
    let source = format!(
        "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. JHOSTBYT.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n{}\n       PROCEDURE DIVISION.\n{}\n",
        data.map(|l| format!("       {l}")).join("\n"),
        procedure.map(|l| format!("           {l}")).join("\n")
    );
    assert!(source.lines().all(|l| l.len() <= 72), "{source}");
    fs::write(&program, source).unwrap();
    let input = work.join("database.toml");
    fs::write(&input, format!("format = 1\nenvironment = {{ NLS_LANG = \"AMERICAN_AMERICA.AL32UTF8\" }}\n[database]\nkind = \"oracle:23\"\nconnect = \"{at}\"\n")).unwrap();
    let drop = || {
        use cobaltite_description::sql::database::Database;
        let mut db = cobaltite_description::sql::Oracle::new(at.clone(), None);
        db.connect("COBALTITE", "COBALTITE", None).unwrap_or_else(|e| panic!("COBALTITE/COBALTITE, which tools/oracle-db.sh makes: {e:?}"));
        let _ = db.execute(&"DROP TABLE CBL_JHOSTBYTES".into(), &mut []);
        db.disconnect().unwrap();
    };
    let _serially = COBALTITE_PROGRAM_TABLES.lock().unwrap_or_else(|e| e.into_inner());
    let expected = format!("exit Some(0)\n--- out\nINSERT {:>9}\nSTORED E28992202020\n--- errors\n", 0);
    let (ours, theirs) = (work.join("run.log"), work.join("java.log"));
    drop();
    let ran = cobaltite().args(["run", "--dialect", "ibm", "--sql", "oracle", "--input"]).arg(&input).arg(&program).current_dir(&work).env("COBALTITE_DATABASE_LOG", &ours).output().unwrap();
    assert_eq!(shown(&ran), expected);
    drop();
    let java = java_one_logged("jhostbytes", &program, &[], &input, &work, Some(&theirs)).unwrap_or_else(|why| panic!("{why}"));
    assert_eq!(shown(&java), expected);
    let (ours, theirs) = (fs::read_to_string(&ours).unwrap(), fs::read_to_string(&theirs).unwrap());
    assert!(ours.contains("[\"bytes\",\"E28992"), "{ours}");
    assert_eq!(theirs, ours, "the log of Java and that of run");
    let _ = fs::remove_dir_all(&work);
}

/// A host table of CHARF in a block of PL/SQL is bound as a CHAR of the bytes of its element, and a
/// CHARF host variable as a CHAR of its bytes (Pro*COBOL Programmer's Guide 19c, 4.1.2.2
/// GUID-C6E97CC3, 6.6 GUID-F737A34F; T0387): a shorter value which the block gives one comes back blank-padded to the element (PL/SQL Language
/// Reference 19c, "How Blank-Padding Works"). A longer one is USQ051, which no manual settles (6.1.3.2
/// GUID-EDB24807; OCI Programmer's Guide 19c, GUID-2A4C92CD), measured on Oracle Database Free
/// 23.26.4 with the AL32UTF8 database of tools/oracle-db.sh:
/// - without NLS_LANG, in the character set of the database, it ends with ORA-06502: refused after
///   the block by default, the SQLCODE -6502 of the database with `measured`, with the notice;
/// - with NLS_LANG in JA16SJIS it comes back cut to the bytes of the element with no sign of it:
///   refused by default before the first block runs, cut with `measured`, with the notice.
/// Java has both in a CHAR and a table of CHAR of these bytes in the block and does the same, but refuses the block with NLS_LANG in JA16SJIS
/// with `measured` too, as it has them in the character set of the database, where the size of the bind of OCI is not known.
#[test]
#[ignore = "needs an Oracle database: set COBALTITE_ORACLE, see tools/oracle-test.sh"]
fn a_longer_value_for_a_charf_table_in_a_block_usq051() {
    let at = std::env::var("COBALTITE_ORACLE").expect("COBALTITE_ORACLE is the connect string of the database");
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("oracle-usq051-{}", std::process::id()));
    fs::create_dir_all(&work).unwrap();
    let program = work.join("usq051.cbl");
    let data = [
        "01 SQLCA.",
        "   05 SQLCAID PIC X(8).",
        "   05 SQLCABC PIC S9(9) COMP-5.",
        "   05 SQLCODE PIC S9(9) COMP-5.",
        "   05 SQLERRM.",
        "      49 SQLERRML PIC S9(4) COMP-5.",
        "      49 SQLERRMC PIC X(70).",
        "   05 SQLERRP PIC X(8).",
        "   05 SQLERRD OCCURS 6 TIMES PIC S9(9) COMP-5.",
        "   05 SQLWARN PIC X(8).",
        "   05 SQLEXT PIC X(8).",
        "01 USR PIC X(10) VALUE \"COBALTITE\".",
        "01 PWD PIC X(10) VALUE \"COBALTITE\".",
        "01 SHOWN PIC -(8)9.",
        "01 ELEM PIC X(4) OCCURS 2 TIMES.",
        "01 NM PIC X(4).",
    ];
    let procedure = [
        "EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.",
        "MOVE \"AB\" TO ELEM(1). MOVE \"CD\" TO ELEM(2).",
        "EXEC SQL EXECUTE BEGIN :ELEM(1) := 'Z';",
        "  @ END;",
        "END-EXEC.",
        "MOVE SQLCODE TO SHOWN.",
        "DISPLAY \"SHORT\" SHOWN \" [\" ELEM(1) \"][\" ELEM(2) \"]\".",
        "MOVE \"AB\" TO NM.",
        "EXEC SQL EXECUTE BEGIN :NM := 'Q';",
        "  @ END;",
        "END-EXEC.",
        "MOVE SQLCODE TO SHOWN. DISPLAY \"ONE\" SHOWN \" [\" NM \"]\".",
        "EXEC SQL EXECUTE BEGIN :ELEM(1) := 'ABCDEF';",
        "  @ END;",
        "END-EXEC.",
        "MOVE SQLCODE TO SHOWN.",
        "DISPLAY \"LONG\" SHOWN \" [\" ELEM(1) \"][\" ELEM(2) \"]\".",
        "EXEC SQL EXECUTE BEGIN :NM := 'ABCDEF';",
        "  @ END;",
        "END-EXEC.",
        "MOVE SQLCODE TO SHOWN. DISPLAY \"ONELONG\" SHOWN \" [\" NM \"]\".",
        "EXEC SQL COMMIT WORK RELEASE END-EXEC.",
        "STOP RUN.",
    ];
    let source = format!(
        "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. USQ051.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n{}\n       PROCEDURE DIVISION.\n{}\n",
        data.map(|l| format!("       {l}")).join("\n"),
        procedure.map(|l| format!("           {l}")).join("\n")
    );
    // Oracle shares the cursor of a block between sessions with the size of each bind which the session
    // that parsed it gave PL/SQL, so a session of the other character set would get ORA-06502 "host bind
    // array too small" for the table even with a shorter value (measured, T0387): the blocks of the runs
    // with NLS_LANG in JA16SJIS differ by one more NULL;, and from those other tests run.
    let run = |java: bool, nls_lang: Option<&str>, level: Option<&str>| {
        let source = source.replace('@', if nls_lang.is_some() { "NULL; NULL;" } else { "NULL;" });
        assert!(source.lines().all(|l| l.len() <= 72), "{source}");
        fs::write(&program, source).unwrap();
        let input = work.join("database.toml");
        let environment = nls_lang.map_or(String::new(), |n| format!("environment = {{ NLS_LANG = \"{n}\" }}\n"));
        fs::write(&input, format!("format = 1\n{environment}[database]\nkind = \"oracle:23\"\nconnect = \"{at}\"\n")).unwrap();
        if java {
            return t0535_way(&program, &[], true, level, &input, &work);
        }
        let mut c = cobaltite();
        c.args(["run", "--dialect", "ibm", "--sql", "oracle"]);
        if let Some(level) = level {
            c.args(["--unspecified", level]);
        }
        c.arg("--input").arg(&input).arg(&program).current_dir(&work).output().unwrap()
    };
    let point = "USQ051 unspecified.sql.block-charf-longer, unknown: ";
    let short = format!("SHORT{:>9} [Z   ][CD  ]\nONE{:>9} [Q   ]\n", 0, 0);
    for java in [false, true] {
        // In the character set of the database: ORA-06502.
        let refused = run(java, None, None);
        let (out, errors) = (String::from_utf8_lossy(&refused.stdout).into_owned(), String::from_utf8_lossy(&refused.stderr).into_owned());
        assert_eq!(out, short, "{}", shown(&refused));
        assert!(errors.contains("ended with ORA-06502") && errors.contains(point) && errors.contains("--unspecified USQ051=<level> accepts it with measured"), "{}", shown(&refused));
        assert_ne!(refused.status.code(), Some(0), "{}", shown(&refused));
        let measured = run(java, None, Some("USQ051=measured"));
        let (out, errors) = (String::from_utf8_lossy(&measured.stdout).into_owned(), String::from_utf8_lossy(&measured.stderr).into_owned());
        assert_eq!(out, format!("{short}LONG{:>9} [Z   ][CD  ]\nONELONG{:>9} [Q   ]\n", -6502, -6502), "{}", shown(&measured));
        assert!(errors.contains(point) && errors.contains("the value oracle measured on Oracle Database Free 23.26.4 is used"), "{}", shown(&measured));
        assert_eq!(measured.status.code(), Some(0), "{}", shown(&measured));
        // NLS_LANG in another character set: cut with no sign of it, so refused before the first block.
        let sjis = Some("JAPANESE_JAPAN.JA16SJIS");
        let refused = run(java, sjis, None);
        let (out, errors) = (String::from_utf8_lossy(&refused.stdout).into_owned(), String::from_utf8_lossy(&refused.stderr).into_owned());
        assert_eq!(out, "", "{}", shown(&refused));
        assert!(errors.contains("with NLS_LANG in another character set than the database") && errors.contains(point), "{}", shown(&refused));
        assert_ne!(refused.status.code(), Some(0), "{}", shown(&refused));
        let measured = run(java, sjis, Some("USQ051=measured"));
        if java {
            assert_eq!(String::from_utf8_lossy(&measured.stdout), "", "{}", shown(&measured));
            assert!(String::from_utf8_lossy(&measured.stderr).contains("not supported in Java yet: the CHARF host table of the bind variable 1 of a block of PL/SQL, to which the block may give a value"), "{}", shown(&measured));
            assert_ne!(measured.status.code(), Some(0), "{}", shown(&measured));
            continue;
        }
        let (out, errors) = (String::from_utf8_lossy(&measured.stdout).into_owned(), String::from_utf8_lossy(&measured.stderr).into_owned());
        assert_eq!(out, format!("{short}LONG{:>9} [ABCD][CD  ]\nONELONG{:>9} [ABCD]\n", 0, 0), "{}", shown(&measured));
        assert!(errors.contains(point) && errors.contains("measured on Oracle Database Free 23.26.4"), "{}", shown(&measured));
        assert_eq!(measured.status.code(), Some(0), "{}", shown(&measured));
    }
    let _ = fs::remove_dir_all(&work);
}

/// A program of the tests of USQ051 at each place which refuses it (to_database.rs, `executed_call`,
/// `executed_block` and the loop of a block of dynamic SQL executed once for each element): the
/// SQLCA, USR, PWD, SHOWN, ELEM (PIC X(4) OCCURS 2), NM (PIC X(4)), STMT (PIC X(120)), then `data` and
/// `procedure`. `@` is where the runs with NLS_LANG in JA16SJIS make the text of a statement other
/// than that of the runs without it, as Oracle shares a cursor with the sizes of the binds of the
/// session which parsed it (T0387).
struct Usq051 {
    at: String,
    work: PathBuf,
    source: String,
    apart: (&'static str, &'static str),
}

impl Usq051 {
    fn new(name: &str, data: &[&str], procedure: &[&str], apart: (&'static str, &'static str)) -> Usq051 {
        let at = std::env::var("COBALTITE_ORACLE").expect("COBALTITE_ORACLE is the connect string of the database");
        let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("oracle-{name}-{}", std::process::id()));
        fs::create_dir_all(&work).unwrap();
        let common = [
            "01 SQLCA.",
            "   05 SQLCAID PIC X(8).",
            "   05 SQLCABC PIC S9(9) COMP-5.",
            "   05 SQLCODE PIC S9(9) COMP-5.",
            "   05 SQLERRM.",
            "      49 SQLERRML PIC S9(4) COMP-5.",
            "      49 SQLERRMC PIC X(70).",
            "   05 SQLERRP PIC X(8).",
            "   05 SQLERRD OCCURS 6 TIMES PIC S9(9) COMP-5.",
            "   05 SQLWARN PIC X(8).",
            "   05 SQLEXT PIC X(8).",
            "01 USR PIC X(10) VALUE \"COBALTITE\".",
            "01 PWD PIC X(10) VALUE \"COBALTITE\".",
            "01 SHOWN PIC -(8)9.",
            "01 ELEM PIC X(4) OCCURS 2 TIMES.",
            "01 NM PIC X(4).",
            "01 STMT PIC X(120).",
        ];
        let source = format!(
            "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. {}.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n{}\n       PROCEDURE DIVISION.\n{}\n",
            name.to_uppercase(),
            common.iter().chain(data).map(|l| format!("       {l}")).collect::<Vec<_>>().join("\n"),
            procedure.iter().map(|l| format!("           {l}")).collect::<Vec<_>>().join("\n")
        );
        Usq051 { at, work, source, apart }
    }

    /// `run` of the program with NLS_LANG `nls_lang` (none: in the character set of the database) and
    /// the level `level` of `--unspecified`.
    fn run(&self, nls_lang: Option<&str>, level: Option<&str>) -> Output {
        self.run_with(nls_lang, level, false)
    }

    /// [`Usq051::run`], with `plsql = "interpreter"` if `interpreter`: the interpreter of PL/SQL
    /// executes the blocks beside the database (T0391).
    fn run_with(&self, nls_lang: Option<&str>, level: Option<&str>, interpreter: bool) -> Output {
        let (program, input) = self.files(nls_lang, interpreter);
        let mut c = cobaltite();
        c.args(["run", "--dialect", "ibm", "--sql", "oracle"]);
        if let Some(level) = level {
            c.args(["--unspecified", level]);
        }
        c.arg("--input").arg(&input).arg(&program).current_dir(&self.work).output().unwrap()
    }

    /// [`Usq051::run`] of the program translated to Java.
    fn java(&self, nls_lang: Option<&str>, level: Option<&str>) -> Output {
        let (program, input) = self.files(nls_lang, false);
        t0535_way(&program, &[], true, level, &input, &self.work)
    }

    /// The program and the description of the database of [`Usq051::run_with`].
    fn files(&self, nls_lang: Option<&str>, interpreter: bool) -> (PathBuf, PathBuf) {
        let source = self.source.replace('@', if nls_lang.is_some_and(|n| n.ends_with("JA16SJIS")) { self.apart.1 } else { self.apart.0 });
        assert!(source.lines().all(|l| l.len() <= 72), "{source}");
        let program = self.work.join("usq051.cbl");
        fs::write(&program, source).unwrap();
        let input = self.work.join("database.toml");
        let environment = nls_lang.map_or(String::new(), |n| format!("environment = {{ NLS_LANG = \"{n}\" }}\n"));
        let plsql = if interpreter { "plsql = \"interpreter\"\n" } else { "" };
        fs::write(&input, format!("format = 1\n{environment}[database]\nkind = \"oracle:23\"\nconnect = \"{}\"\n{plsql}", self.at)).unwrap();
        (program, input)
    }

    /// The four runs: in the character set of the database, refused after the statement by default
    /// with `short` before, `short` and `same` with `measured`; with NLS_LANG in JA16SJIS refused
    /// before the first statement by default, `short` and `sjis` with `measured`.
    fn check(&self, short: &str, same: &str, sjis: &str) {
        let point = "USQ051 unspecified.sql.block-charf-longer, unknown: ";
        let out = |o: &Output| (String::from_utf8_lossy(&o.stdout).into_owned(), String::from_utf8_lossy(&o.stderr).into_owned());
        let refused = self.run(None, None);
        let (o, e) = out(&refused);
        assert_eq!(o, short, "{}", shown(&refused));
        assert!(e.contains("ended with ORA-06502 of a buffer or host bind array too small") && e.contains(point), "{}", shown(&refused));
        assert_ne!(refused.status.code(), Some(0), "{}", shown(&refused));
        let measured = self.run(None, Some("USQ051=measured"));
        let (o, e) = out(&measured);
        assert_eq!(o, format!("{short}{same}"), "{}", shown(&measured));
        assert!(e.contains(point) && e.contains("the value oracle measured on Oracle Database Free 23.26.4 is used"), "{}", shown(&measured));
        assert_eq!(measured.status.code(), Some(0), "{}", shown(&measured));
        let japanese = Some("JAPANESE_JAPAN.JA16SJIS");
        let refused = self.run(japanese, None);
        let (o, e) = out(&refused);
        assert_eq!(o, "", "{}", shown(&refused));
        assert!(e.contains("with NLS_LANG in another character set than the database") && e.contains(point), "{}", shown(&refused));
        assert_ne!(refused.status.code(), Some(0), "{}", shown(&refused));
        let measured = self.run(japanese, Some("USQ051=measured"));
        let (o, e) = out(&measured);
        assert_eq!(o, format!("{short}{sjis}"), "{}", shown(&measured));
        assert!(e.contains(point) && e.contains("measured on Oracle Database Free 23.26.4"), "{}", shown(&measured));
        assert_eq!(measured.status.code(), Some(0), "{}", shown(&measured));
    }

    /// Java does as [`Usq051::check`] says of run; with NLS_LANG in JA16SJIS it refuses the first block with `measured` too.
    fn check_java(&self, short: &str, same: &str) {
        let point = "USQ051 unspecified.sql.block-charf-longer, unknown: ";
        let japanese = Some("JAPANESE_JAPAN.JA16SJIS");
        let measured = Some("USQ051=measured");
        for (nls_lang, level, expected, texts) in [
            (None, None, short.to_string(), ["ended with ORA-06502 of a buffer or host bind array too small", point]),
            (None, measured, format!("{short}{same}"), ["the value oracle measured on Oracle Database Free 23.26.4 is used", point]),
            (japanese, None, String::new(), ["with NLS_LANG in another character set than the database", point]),
            (japanese, measured, String::new(), ["not supported in Java yet: the CHARF host ", "to which the block may give a value, with NLS_LANG in another character set than the database"]),
        ] {
            let o = self.java(nls_lang, level);
            assert_eq!(String::from_utf8_lossy(&o.stdout), expected, "{nls_lang:?} {level:?}: {}", shown(&o));
            assert!(texts.iter().all(|t| String::from_utf8_lossy(&o.stderr).contains(t)), "{nls_lang:?} {level:?}: {}", shown(&o));
            assert_eq!(o.status.success(), nls_lang.is_none() && level.is_some(), "{nls_lang:?} {level:?}: {}", shown(&o));
        }
    }
}

impl Drop for Usq051 {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.work);
    }
}

/// USQ051 at the CALL of a stored procedure with a CHARF host variable, which the procedure may give
/// a value (`executed_call` of a static CALL; Pro*COBOL Programmer's Guide 19c, 4.1.2.2 GUID-C6E97CC3,
/// 6.1.3.2 GUID-EDB24807): a shorter value comes back blank-padded, a longer one is the point, as in
/// `a_longer_value_for_a_charf_table_in_a_block_usq051`.
#[test]
#[ignore = "needs an Oracle database: set COBALTITE_ORACLE, see tools/oracle-test.sh"]
fn a_longer_value_by_call_usq051() {
    let p = Usq051::new(
        "usq051c",
        &[],
        &[
            "EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.",
            "STRING \"CREATE OR REPLACE PROCEDURE CBL_U51C(X OUT CHAR,\"",
            "  \" V VARCHAR2) IS BEGIN X := V; END;\"",
            "  DELIMITED BY SIZE INTO STMT.",
            "EXEC SQL EXECUTE IMMEDIATE :STMT END-EXEC.",
            "MOVE \"AB\" TO NM.",
            "EXEC SQL CALL CBL_U51C(:NM, 'Q' @) END-EXEC.",
            "MOVE SQLCODE TO SHOWN. DISPLAY \"ONE\" SHOWN \" [\" NM \"]\".",
            "EXEC SQL CALL CBL_U51C(:NM, 'ABCDEF' @) END-EXEC.",
            "MOVE SQLCODE TO SHOWN. DISPLAY \"ONELONG\" SHOWN \" [\" NM \"]\".",
            "EXEC SQL COMMIT WORK RELEASE END-EXEC.",
            "STOP RUN.",
        ],
        ("", "|| NULL"),
    );
    p.check(&format!("ONE{:>9} [Q   ]\n", 0), &format!("ONELONG{:>9} [Q   ]\n", -6502), &format!("ONELONG{:>9} [ABCD]\n", 0));
    // CALL binds the host variable as it is, and the JDBC driver has no CHAR bind of a size in bytes.
    let java = p.java(None, None);
    assert_eq!(String::from_utf8_lossy(&java.stdout), "", "{}", shown(&java));
    assert!(String::from_utf8_lossy(&java.stderr).contains("to which CALL may give a value"), "{}", shown(&java));
}

/// USQ051 at a database in JA16SJIS with NLS_LANG in that set, run and Java, where the elements of a CHARF table go into the block of Java as
/// hexadecimal characters (Pro*COBOL Programmer's Guide 19c, 4.1.2.2 GUID-C6E97CC3, 6.6 GUID-F737A34F): refused after the block by default,
/// and the SQLCODE with `measured`, for a host variable and an element.
#[test]
#[ignore = "needs an Oracle database: set COBALTITE_ORACLE, see tools/oracle-test.sh"]
fn a_longer_value_at_a_database_in_ja16sjis_usq051() {
    let Ok(at) = std::env::var("COBALTITE_ORACLE_JA16SJIS") else {
        eprintln!("Skipped: no database in JA16SJIS (COBALTITE_ORACLE_JA16SJIS), see tools/oracle-db.sh");
        return;
    };
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("oracle-usq051j-{}", std::process::id()));
    fs::create_dir_all(&work).unwrap();
    let database = work.join("database.toml");
    fs::write(&database, format!("format = 1\nenvironment = {{ NLS_LANG = \"AMERICAN_AMERICA.JA16SJIS\" }}\n[database]\nkind = \"oracle:23\"\nconnect = \"{at}\"\n")).unwrap();
    let data = ["01 TS.", "   05 E PIC X(4) OCCURS 2 VALUE \"AB\".", "01 NM PIC X(4) VALUE \"AB\".", "01 SHOWN PIC -9(6)."];
    let point = "USQ051 unspecified.sql.block-charf-longer, unknown: ";
    let jars = [jdbc::ojdbc(), jdbc::orai18n()];
    for (name, target) in [("scalar", ":NM"), ("element", ":E(1)")] {
        let statements = [
            format!("    EXEC SQL EXECUTE BEGIN {target} := 'Q'; END; END-EXEC."),
            "    DISPLAY NM \"|\" E(1) \"|\" E(2) \"|\".".to_string(),
            format!("    EXEC SQL EXECUTE BEGIN {target} := 'ABCDEF'; END; END-EXEC."),
            "    MOVE SQLCODE TO SHOWN.".to_string(),
            "    DISPLAY SHOWN \" \" NM \"|\" E(1) \"|\" E(2) \"|\".".to_string(),
        ];
        let source = work.join(format!("usq051j-{name}.cbl"));
        fs::write(&source, t0535_program("USQ051J", &data, &statements)).unwrap();
        let short = if name == "scalar" { "Q   |AB  |AB  |" } else { "AB  |Q   |AB  |" };
        for java in [false, true] {
            for level in [None, Some("USQ051=measured")] {
                let o = if java {
                    let args: Vec<String> = level.iter().flat_map(|l| ["--unspecified".to_string(), l.to_string()]).collect();
                    java_one_with(&format!("{name}-{}", level.is_some()), &source, &args, &database, &work, None, &jars).unwrap_or_else(|e| panic!("{name}: {e}"))
                } else {
                    t0535_way(&source, &[], false, level, &database, &work)
                };
                let (out, text) = if level.is_some() {
                    (format!("BEFORE\n{short}\n-006502 {short}\n"), "the value oracle measured on Oracle Database Free 23.26.4 is used")
                } else {
                    (format!("BEFORE\n{short}\n"), "ended with ORA-06502 of a buffer or host bind array too small")
                };
                let errors = String::from_utf8_lossy(&o.stderr);
                assert_eq!(String::from_utf8_lossy(&o.stdout), out, "{name} {level:?} java {java}: {}", shown(&o));
                assert!(errors.contains(point) && errors.contains(text), "{name} {level:?} java {java}: {}", shown(&o));
                assert_eq!(o.status.success(), level.is_some(), "{name} {level:?} java {java}: {}", shown(&o));
            }
        }
    }
    let _ = fs::remove_dir_all(&work);
}

/// The interpreter of PL/SQL beside the database (`plsql = "interpreter"`) binds a CHARF host
/// variable and an element of a CHARF host table in a block as the database path does, a CHAR of
/// the bytes of the item (Pro*COBOL Programmer's Guide 19c, 4.1.2.2 GUID-C6E97CC3, 6.6
/// GUID-F737A34F; T0387, T0391), and does what Oracle Database Free does with it: the value as it
/// came, a shorter one which the block gives padded, compared blank-padded, and a longer one
/// VALUE_ERROR at the assignment, which a handler of the block takes (case D, measured on Oracle
/// Database Free 23.26.4 2026-12-25 for an element too, whose ORA-06502 ending a block says "host bind array too small", ledger T0387-afcm.out). A
/// longer one which ends the block is USQ051 in both alike (6.1.3.2 GUID-EDB24807): refused after
/// the block by default, its SQLCODE with `measured`; with NLS_LANG in JA16SJIS refused before the
/// block by default, and with `measured`, where the database cuts it, the interpreter refuses, as
/// the size which Oracle gives PL/SQL then is in no manual (OCI Programmer's Guide 19c,
/// GUID-2A4C92CD).
#[test]
#[ignore = "needs an Oracle database: set COBALTITE_ORACLE, see tools/oracle-test.sh"]
fn the_interpreter_binds_a_charf_as_the_database_does_guid_c6e97cc3() {
    let out = |o: &Output| (String::from_utf8_lossy(&o.stdout).into_owned(), String::from_utf8_lossy(&o.stderr).into_owned());
    let lengths = ["01 L1 PIC 9 VALUE 0.", "01 L2 PIC 9 VALUE 0.", "01 L3 PIC 9 VALUE 0."];
    let p = Usq051::new(
        "t0391s",
        &lengths,
        &[
            "EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.",
            "MOVE \"AB\" TO NM ELEM(1). MOVE \"CD\" TO ELEM(2).",
            "EXEC SQL EXECUTE BEGIN :L1 := LENGTH(:NM); :NM := 'Q';",
            "  :L2 := LENGTH(:NM);",
            "  :L3 := CASE WHEN :NM = 'Q' THEN 1 ELSE 0 END;",
            "  @ END;",
            "END-EXEC.",
            "MOVE SQLCODE TO SHOWN.",
            "DISPLAY \"A\" SHOWN \" [\" NM \"] \" L1 L2 L3.",
            "EXEC SQL EXECUTE BEGIN :ELEM(2) := 'Z';",
            "  :L1 := LENGTH(:ELEM(2)); :L2 := LENGTH(:ELEM(1));",
            "  @ END;",
            "END-EXEC.",
            "MOVE SQLCODE TO SHOWN.",
            "DISPLAY \"B\" SHOWN \" [\" ELEM(1) \"][\" ELEM(2) \"] \" L1 L2.",
            "MOVE 0 TO L1.",
            "EXEC SQL EXECUTE BEGIN BEGIN :NM := 'ABCDEF';",
            "  EXCEPTION WHEN VALUE_ERROR THEN :L1 := 9; END;",
            "  @ END;",
            "END-EXEC.",
            "MOVE SQLCODE TO SHOWN.",
            "DISPLAY \"C\" SHOWN \" [\" NM \"] \" L1.",
            "MOVE 0 TO L1.",
            "EXEC SQL EXECUTE BEGIN BEGIN :ELEM(1) := 'ABCDEF';",
            "  EXCEPTION WHEN VALUE_ERROR THEN :L1 := 9; END;",
            "  @ END;",
            "END-EXEC.",
            "MOVE SQLCODE TO SHOWN.",
            "DISPLAY \"D\" SHOWN \" [\" ELEM(1) \"] \" L1.",
            "EXEC SQL COMMIT WORK RELEASE END-EXEC.",
            "STOP RUN.",
        ],
        ("NULL; NULL; NULL;", "NULL; NULL; NULL; NULL;"),
    );
    let expected = format!("A{:>9} [Q   ] 441\nB{:>9} [AB  ][Z   ] 44\nC{:>9} [Q   ] 9\nD{:>9} [AB  ] 9\n", 0, 0, 0, 0);
    for interpreter in [false, true] {
        let o = p.run_with(None, None, interpreter);
        assert_eq!(out(&o).0, expected, "interpreter {interpreter}: {}", shown(&o));
        assert_eq!(o.status.code(), Some(0), "interpreter {interpreter}: {}", shown(&o));
    }
    // Java has them in a CHAR and a table of CHAR of its own in the block, in which the value of "D", too long for a new element, leaves NULL.
    let java = p.java(None, None);
    let (java_out, java_errors) = out(&java);
    assert_eq!(java_out, expected[..expected.find("D ").unwrap()], "{}", shown(&java));
    assert!(!java.status.success() && java_errors.contains("the element 1 of the host table of the bind variable 1, which is NULL after a block of PL/SQL with an exception handler"), "{}", shown(&java));
    let q = Usq051::new(
        "t0391l",
        &[],
        &[
            "EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.",
            "MOVE \"AB\" TO NM ELEM(1). MOVE \"CD\" TO ELEM(2).",
            "EXEC SQL EXECUTE BEGIN :NM := 'ABCDEF';",
            "  @ END; END-EXEC.",
            "MOVE SQLCODE TO SHOWN. DISPLAY \"ONELONG\" SHOWN \" [\" NM \"]\".",
            "EXEC SQL EXECUTE BEGIN :ELEM(1) := 'ABCDEF';",
            "  @ END;",
            "END-EXEC.",
            "MOVE SQLCODE TO SHOWN.",
            "DISPLAY \"LONG\" SHOWN \" [\" ELEM(1) \"][\" ELEM(2) \"]\".",
            "EXEC SQL COMMIT WORK RELEASE END-EXEC.",
            "STOP RUN.",
        ],
        ("NULL; NULL; NULL;", "NULL; NULL; NULL; NULL;"),
    );
    let point = "USQ051 unspecified.sql.block-charf-longer, unknown: ";
    let japanese = Some("JAPANESE_JAPAN.JA16SJIS");
    for interpreter in [false, true] {
        let refused = q.run_with(None, None, interpreter);
        let (o, e) = out(&refused);
        assert_eq!(o, "", "interpreter {interpreter}: {}", shown(&refused));
        assert!(e.contains("ended with ORA-06502 of a buffer or host bind array too small") && e.contains(point), "interpreter {interpreter}: {}", shown(&refused));
        let measured = q.run_with(None, Some("USQ051=measured"), interpreter);
        let (o, _) = out(&measured);
        assert_eq!(o, format!("ONELONG{:>9} [AB  ]\nLONG{:>9} [AB  ][CD  ]\n", -6502, -6502), "interpreter {interpreter}: {}", shown(&measured));
        let refused = q.run_with(japanese, None, interpreter);
        let (o, e) = out(&refused);
        assert_eq!(o, "", "interpreter {interpreter}: {}", shown(&refused));
        assert!(e.contains("with NLS_LANG in another character set than the database") && e.contains(point), "interpreter {interpreter}: {}", shown(&refused));
    }
    let cut = q.run_with(japanese, Some("USQ051=measured"), false);
    assert_eq!(out(&cut).0, format!("ONELONG{:>9} [ABCD]\nLONG{:>9} [ABCD][CD  ]\n", 0, 0), "{}", shown(&cut));
    let refused = q.run_with(japanese, Some("USQ051=measured"), true);
    let (o, e) = out(&refused);
    assert_eq!(o, "", "{}", shown(&refused));
    assert!(e.contains("not supported yet in PL/SQL: a CHARF host variable or host table which the block may give a value, with NLS_LANG in JA16SJIS"), "{}", shown(&refused));
    assert_ne!(refused.status.code(), Some(0), "{}", shown(&refused));
}

/// USQ051 at a block of dynamic SQL with CHARF host variables (`executed_call` of EXECUTE ... USING;
/// Pro*COBOL Programmer's Guide 19c, 4.1.2.2 GUID-C6E97CC3, 6.1.3.2 GUID-EDB24807). Another ORA-06502,
/// of TO_NUMBER, is no USQ051: the program gets it in SQLCODE, at the default level too; and an
/// ORA-06502 in a language whose texts Cobaltite does not know, French, is refused, as it cannot tell
/// which it is (`too_small` of to_database.rs).
#[test]
#[ignore = "needs an Oracle database: set COBALTITE_ORACLE, see tools/oracle-test.sh"]
fn a_longer_value_by_dynamic_sql_usq051() {
    let p = Usq051::new(
        "usq051d",
        &["01 SRC PIC X(8)."],
        &[
            "EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.",
            "MOVE \"AB\" TO NM. MOVE \"Q\" TO SRC.",
            "MOVE \"BEGIN :A := RTRIM(:B); @ END;\" TO STMT.",
            "EXEC SQL PREPARE S FROM :STMT END-EXEC.",
            "EXEC SQL EXECUTE S USING :NM, :SRC END-EXEC.",
            "MOVE SQLCODE TO SHOWN. DISPLAY \"ONE\" SHOWN \" [\" NM \"]\".",
            "MOVE \"BEGIN :A := TO_NUMBER('X'); @ END;\" TO STMT.",
            "EXEC SQL PREPARE T FROM :STMT END-EXEC.",
            "EXEC SQL EXECUTE T USING :NM END-EXEC.",
            "MOVE SQLCODE TO SHOWN. DISPLAY \"NUMBER\" SHOWN \" [\" NM \"]\".",
            "MOVE \"ABCDEF\" TO SRC.",
            "EXEC SQL EXECUTE S USING :NM, :SRC END-EXEC.",
            "MOVE SQLCODE TO SHOWN. DISPLAY \"ONELONG\" SHOWN \" [\" NM \"]\".",
            "EXEC SQL COMMIT WORK RELEASE END-EXEC.",
            "STOP RUN.",
        ],
        ("NULL;", "NULL; NULL;"),
    );
    let short = format!("ONE{:>9} [Q   ]\nNUMBER{:>9} [Q   ]\n", 0, -6502);
    p.check(&short, &format!("ONELONG{:>9} [Q   ]\n", -6502), &format!("ONELONG{:>9} [ABCD]\n", 0));
    p.check_java(&short, &format!("ONELONG{:>9} [Q   ]\n", -6502));
    let french = p.run(Some("FRENCH_FRANCE.AL32UTF8"), None);
    let errors = String::from_utf8_lossy(&french.stderr);
    assert!(errors.contains("in a language whose texts of ORA-06502 Cobaltite does not know"), "{}", shown(&french));
    assert_ne!(french.status.code(), Some(0), "{}", shown(&french));
}

/// USQ051 at a block of dynamic SQL with a CHARF host table of ARRAYLEN ... EXECUTE (`executed_block`;
/// Pro*COBOL Programmer's Guide 19c, 6.6 GUID-F737A34F, 6.6.1 GUID-FD098D13, 6.1.3.2 GUID-EDB24807).
#[test]
#[ignore = "needs an Oracle database: set COBALTITE_ORACLE, see tools/oracle-test.sh"]
fn a_longer_value_by_dynamic_sql_with_arraylen_usq051() {
    let p = Usq051::new(
        "usq051a",
        &["01 SRC PIC X(8).", "01 DIM PIC S9(9) COMP VALUE 2.", "    EXEC SQL ARRAYLEN ELEM (DIM) EXECUTE END-EXEC."],
        &[
            "EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.",
            "MOVE \"AB\" TO ELEM(1). MOVE \"CD\" TO ELEM(2). MOVE \"Z\" TO SRC.",
            "MOVE \"BEGIN :A(1) := RTRIM(:B); @ END;\" TO STMT.",
            "EXEC SQL PREPARE S FROM :STMT END-EXEC.",
            "EXEC SQL EXECUTE S USING :ELEM, :SRC END-EXEC.",
            "MOVE SQLCODE TO SHOWN.",
            "DISPLAY \"SHORT\" SHOWN \" [\" ELEM(1) \"][\" ELEM(2) \"]\".",
            "MOVE \"ABCDEF\" TO SRC.",
            "EXEC SQL EXECUTE S USING :ELEM, :SRC END-EXEC.",
            "MOVE SQLCODE TO SHOWN.",
            "DISPLAY \"LONG\" SHOWN \" [\" ELEM(1) \"][\" ELEM(2) \"]\".",
            "EXEC SQL COMMIT WORK RELEASE END-EXEC.",
            "STOP RUN.",
        ],
        ("NULL;", "NULL; NULL;"),
    );
    p.check(&format!("SHORT{:>9} [Z   ][CD  ]\n", 0), &format!("LONG{:>9} [Z   ][CD  ]\n", -6502), &format!("LONG{:>9} [ABCD][CD  ]\n", 0));
    p.check_java(&format!("SHORT{:>9} [Z   ][CD  ]\n", 0), &format!("LONG{:>9} [Z   ][CD  ]\n", -6502));
}

/// USQ051 at a block of dynamic SQL with CHARF host tables without ARRAYLEN ... EXECUTE, which is
/// executed once for each element (Pro*COBOL Programmer's Guide 10.2, 6-13; 19c, 4.1.2.2
/// GUID-C6E97CC3, 6.1.3.2 GUID-EDB24807): the times before the longer value have set their elements.
#[test]
#[ignore = "needs an Oracle database: set COBALTITE_ORACLE, see tools/oracle-test.sh"]
fn a_longer_value_by_dynamic_sql_once_for_each_element_usq051() {
    let p = Usq051::new(
        "usq051e",
        &["01 SRC PIC X(8) OCCURS 2 TIMES."],
        &[
            "EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.",
            "MOVE \"AB\" TO ELEM(1). MOVE \"CD\" TO ELEM(2).",
            "MOVE \"Z\" TO SRC(1). MOVE \"Y\" TO SRC(2).",
            "MOVE \"BEGIN :A := RTRIM(:B); @ END;\" TO STMT.",
            "EXEC SQL PREPARE S FROM :STMT END-EXEC.",
            "EXEC SQL EXECUTE S USING :ELEM, :SRC END-EXEC.",
            "MOVE SQLCODE TO SHOWN.",
            "DISPLAY \"SHORT\" SHOWN \" [\" ELEM(1) \"][\" ELEM(2) \"]\".",
            "MOVE \"ABCDEF\" TO SRC(2).",
            "EXEC SQL EXECUTE S USING :ELEM, :SRC END-EXEC.",
            "MOVE SQLCODE TO SHOWN.",
            "DISPLAY \"LONG\" SHOWN \" [\" ELEM(1) \"][\" ELEM(2) \"]\".",
            "EXEC SQL COMMIT WORK RELEASE END-EXEC.",
            "STOP RUN.",
        ],
        ("NULL;", "NULL; NULL;"),
    );
    p.check(&format!("SHORT{:>9} [Z   ][Y   ]\n", 0), &format!("LONG{:>9} [Z   ][Y   ]\n", -6502), &format!("LONG{:>9} [Z   ][ABCD]\n", 0));
    p.check_java(&format!("SHORT{:>9} [Z   ][Y   ]\n", 0), &format!("LONG{:>9} [Z   ][Y   ]\n", -6502));
}

/// USQ067 (T0522): a statement after COMMIT WORK RELEASE, which logs off (Pro*COBOL Programmer's Guide 10.2, 3-11, 3-12),
/// and before CONNECT, with the database: refused by default before it is sent, in `run` and in Java (JDBC) alike;
/// with `unguaranteed` it ends with ORA-01012 "not logged on" (Oracle Database Error Messages 19, 72-15) without reaching
/// the database, and CONNECT logs on again, after which the query runs.
#[test]
#[ignore = "needs an Oracle database: set COBALTITE_ORACLE, see tools/oracle-test.sh"]
fn a_statement_after_release_usq067() {
    let at = std::env::var("COBALTITE_ORACLE").expect("COBALTITE_ORACLE is the connect string of the database");
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("oracle-usq067-{}", std::process::id()));
    fs::create_dir_all(&work).unwrap();
    let lines = [
        "IDENTIFICATION DIVISION.",
        "PROGRAM-ID. USQ067.",
        "DATA DIVISION.",
        "WORKING-STORAGE SECTION.",
        "01 SQLCA.",
        "   05 SQLCAID PIC X(8).",
        "   05 SQLCABC PIC S9(9) COMP-5.",
        "   05 SQLCODE PIC S9(9) COMP-5.",
        "   05 SQLERRM.",
        "      49 SQLERRML PIC S9(4) COMP-5.",
        "      49 SQLERRMC PIC X(70).",
        "   05 SQLERRP PIC X(8).",
        "   05 SQLERRD OCCURS 6 TIMES PIC S9(9) COMP-5.",
        "   05 SQLWARN PIC X(8).",
        "   05 SQLEXT PIC X(8).",
        "01 USR PIC X(10) VALUE \"COBALTITE\".",
        "01 PWD PIC X(10) VALUE \"COBALTITE\".",
        "01 N PIC S9(4) COMP-5.",
        "01 SHOWN PIC -(8)9.",
        "01 SHOWN2 PIC -(8)9.",
        "PROCEDURE DIVISION.",
        "    EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.",
        "    EXEC SQL COMMIT WORK RELEASE END-EXEC.",
        "    EXEC SQL SELECT 1 INTO :N FROM DUAL END-EXEC.",
        "    MOVE SQLCODE TO SHOWN.",
        "    DISPLAY \"AFTER\" SHOWN \" \" SQLERRMC(1:SQLERRML).",
        "    EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.",
        "    EXEC SQL SELECT 2 INTO :N FROM DUAL END-EXEC.",
        "    MOVE SQLCODE TO SHOWN. MOVE N TO SHOWN2.",
        "    DISPLAY \"AGAIN\" SHOWN SHOWN2.",
        "    EXEC SQL COMMIT WORK RELEASE END-EXEC.",
        "    STOP RUN.",
    ];
    let source = work.join("usq067.cbl");
    fs::write(&source, lines.map(|l| format!("       {l}\n")).concat()).unwrap();
    let database = work.join("database.toml");
    fs::write(&database, format!("format = 1\nenvironment = {{ NLS_LANG = \"AMERICAN_AMERICA.AL32UTF8\" }}\n\n[database]\nkind = \"oracle:23\"\nconnect = \"{at}\"\n")).unwrap();
    let run = |level: Option<&str>| {
        let mut c = cobaltite();
        c.args(["run", "--dialect", "ibm", "--sql", "oracle"]);
        if let Some(level) = level {
            c.args(["--unspecified", level]);
        }
        c.arg("--input").arg(&database).arg(&source).current_dir(&work).output().unwrap()
    };
    let refused = run(None);
    let errors = String::from_utf8_lossy(&refused.stderr).into_owned();
    assert!(refused.stdout.is_empty() && !refused.status.success(), "{}", shown(&refused));
    assert!(errors.contains("RELEASE logged off the database") && errors.contains("USQ067 unspecified.sql.statement-after-release"), "{}", shown(&refused));
    let expected = format!("AFTER{:>9} ORA-01012: not logged on\nAGAIN{:>9}{:>9}\n", -1012, 0, 2);
    let accepted = run(Some("USQ067=unguaranteed"));
    assert_eq!(String::from_utf8_lossy(&accepted.stdout), expected, "{}", shown(&accepted));
    assert!(accepted.status.success() && String::from_utf8_lossy(&accepted.stderr).contains("USQ067"), "{}", shown(&accepted));
    // Java with JDBC: the same.
    let java = java_one_logged("usq067", &source, &[], &database, &work, None).unwrap_or_else(|e| panic!("{e}"));
    assert!(java.stdout.is_empty() && String::from_utf8_lossy(&java.stderr).contains("USQ067 unspecified.sql.statement-after-release"), "in Java: {}", shown(&java));
    let args = ["--unspecified".to_string(), "USQ067=unguaranteed".to_string()];
    let java = java_one_logged("usq067-unguaranteed", &source, &args, &database, &work, None).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(String::from_utf8_lossy(&java.stdout), expected, "in Java: {}", shown(&java));
    assert!(java.status.success() && String::from_utf8_lossy(&java.stderr).contains("USQ067"), "in Java: {}", shown(&java));
    let _ = fs::remove_dir_all(&work);
}

/// T0538: COMMIT WORK RELEASE frees the cursors and the prepared statements of the session (Pro*COBOL Programmer's Guide
/// 10.2, 3-11, 3-12; prepare again after logging off and reconnecting, 9-10). With the database, after CONNECT a FETCH of a
/// cursor opened before RELEASE, and an OPEN of a cursor for a statement prepared before it, are refused before they are sent, at
/// the default level and at `unguaranteed`, in `run` and in Java (JDBC) alike; OPEN and PREPARE again run.
#[test]
#[ignore = "needs an Oracle database: set COBALTITE_ORACLE, see tools/oracle-test.sh"]
fn cursors_and_statements_after_release_and_connect() {
    let at = std::env::var("COBALTITE_ORACLE").expect("COBALTITE_ORACLE is the connect string of the database");
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("oracle-t0538-{}", std::process::id()));
    fs::create_dir_all(&work).unwrap();
    let program = |name: &str, after: &[&str]| {
        let mut lines = vec![
            "IDENTIFICATION DIVISION.".to_string(),
            format!("PROGRAM-ID. {name}."),
            "DATA DIVISION.".into(),
            "WORKING-STORAGE SECTION.".into(),
            "01 SQLCA.".into(),
            "   05 SQLCAID PIC X(8).".into(),
            "   05 SQLCABC PIC S9(9) COMP-5.".into(),
            "   05 SQLCODE PIC S9(9) COMP-5.".into(),
            "   05 SQLERRM.".into(),
            "      49 SQLERRML PIC S9(4) COMP-5.".into(),
            "      49 SQLERRMC PIC X(70).".into(),
            "   05 SQLERRP PIC X(8).".into(),
            "   05 SQLERRD OCCURS 6 TIMES PIC S9(9) COMP-5.".into(),
            "   05 SQLWARN PIC X(8).".into(),
            "   05 SQLEXT PIC X(8).".into(),
            "01 USR PIC X(10) VALUE \"COBALTITE\".".into(),
            "01 PWD PIC X(10) VALUE \"COBALTITE\".".into(),
            "01 Q PIC X(40) VALUE \"SELECT 7 FROM DUAL\".".into(),
            "01 N PIC S9(4) COMP-5.".into(),
            "01 SHOWN PIC -(8)9.".into(),
            "PROCEDURE DIVISION.".into(),
            "    EXEC SQL DECLARE C1 CURSOR FOR SELECT 5 FROM DUAL END-EXEC.".into(),
            "    EXEC SQL DECLARE C2 CURSOR FOR S2 END-EXEC.".into(),
            "    EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.".into(),
            "    EXEC SQL OPEN C1 END-EXEC.".into(),
            "    EXEC SQL PREPARE S2 FROM :Q END-EXEC.".into(),
            "    EXEC SQL COMMIT WORK RELEASE END-EXEC.".into(),
            "    EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.".into(),
        ];
        lines.extend(after.iter().map(|l| format!("    {l}")));
        lines.extend(["    EXEC SQL COMMIT WORK RELEASE END-EXEC.".to_string(), "    STOP RUN.".to_string()]);
        let source = work.join(format!("{}.cbl", name.to_lowercase()));
        fs::write(&source, lines.iter().map(|l| format!("       {l}\n")).collect::<String>()).unwrap();
        source
    };
    let database = work.join("database.toml");
    fs::write(&database, format!("format = 1\nenvironment = {{ NLS_LANG = \"AMERICAN_AMERICA.AL32UTF8\" }}\n\n[database]\nkind = \"oracle:23\"\nconnect = \"{at}\"\n")).unwrap();
    let run = |source: &PathBuf, level: Option<&str>| {
        let mut c = cobaltite();
        c.args(["run", "--dialect", "ibm", "--sql", "oracle"]);
        if let Some(level) = level {
            c.args(["--unspecified", level]);
        }
        c.arg("--input").arg(&database).arg(source).current_dir(&work).output().unwrap()
    };
    let freed = "before COMMIT or ROLLBACK ... RELEASE, which frees the cursors and the prepared statements of the database";
    for (name, statement, what) in [
        ("T0538F", "EXEC SQL FETCH C1 INTO :N END-EXEC.", "the cursor C1 was open"),
        ("T0538E", "EXEC SQL OPEN C2 END-EXEC.", "the statement S2 was prepared"),
    ] {
        let source = program(name, &[statement, "DISPLAY \"NOT REFUSED\"."]);
        for level in [None, Some("USQ=unguaranteed")] {
            let refused = run(&source, level);
            let errors = String::from_utf8_lossy(&refused.stderr).into_owned();
            assert!(refused.stdout.is_empty() && !refused.status.success(), "{level:?}: {}", shown(&refused));
            assert!(errors.contains(&format!("{what} {freed}")), "{level:?}: {}", shown(&refused));
        }
        let java = java_one_logged(&name.to_lowercase(), &source, &[], &database, &work, None).unwrap_or_else(|e| panic!("{e}"));
        assert!(java.stdout.is_empty() && String::from_utf8_lossy(&java.stderr).contains(&format!("{what} {freed}")), "in Java: {}", shown(&java));
    }
    // OPEN and PREPARE again: the new session runs them.
    let again = program(
        "T0538A",
        &[
            "EXEC SQL OPEN C1 END-EXEC.",
            "EXEC SQL FETCH C1 INTO :N END-EXEC.",
            "MOVE N TO SHOWN. DISPLAY \"C1\" SHOWN.",
            "EXEC SQL PREPARE S2 FROM :Q END-EXEC.",
            "EXEC SQL OPEN C2 END-EXEC.",
            "EXEC SQL FETCH C2 INTO :N END-EXEC.",
            "MOVE N TO SHOWN. DISPLAY \"C2\" SHOWN.",
        ],
    );
    let expected = format!("C1{:>9}\nC2{:>9}\n", 5, 7);
    let ran = run(&again, None);
    assert_eq!(String::from_utf8_lossy(&ran.stdout), expected, "{}", shown(&ran));
    let java = java_one_logged("t0538a", &again, &[], &database, &work, None).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(String::from_utf8_lossy(&java.stdout), expected, "in Java: {}", shown(&java));
}

/// T0558, with the database: CONNECT with AT after the user and the password, by a database name and by a host
/// variable, and USING the connect string (Pro*COBOL Programmer's Guide 19c, E.9 CONNECT, GUID-8E024106; 10.2, E-12,
/// 3-4). Each makes the connection of its name, at which the statements with that AT run; the default connection is
/// not made, so a statement without AT is not logged on (ORA-01012). `run` and Java (JDBC) alike.
#[test]
#[ignore = "needs an Oracle database: set COBALTITE_ORACLE, see tools/oracle-test.sh"]
fn connect_at_a_database_using_guid_8e024106() {
    let at = std::env::var("COBALTITE_ORACLE").expect("COBALTITE_ORACLE is the connect string of the database");
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("oracle-t0558-{}", std::process::id()));
    fs::create_dir_all(&work).unwrap();
    let lines = [
        "IDENTIFICATION DIVISION.".to_string(),
        "PROGRAM-ID. T0558.".into(),
        "DATA DIVISION.".into(),
        "WORKING-STORAGE SECTION.".into(),
        "01 SQLCA.".into(),
        "   05 SQLCAID PIC X(8).".into(),
        "   05 SQLCABC PIC S9(9) COMP-5.".into(),
        "   05 SQLCODE PIC S9(9) COMP-5.".into(),
        "   05 SQLERRM.".into(),
        "      49 SQLERRML PIC S9(4) COMP-5.".into(),
        "      49 SQLERRMC PIC X(70).".into(),
        "   05 SQLERRP PIC X(8).".into(),
        "   05 SQLERRD OCCURS 6 TIMES PIC S9(9) COMP-5.".into(),
        "   05 SQLWARN PIC X(8).".into(),
        "   05 SQLEXT PIC X(8).".into(),
        "01 USR PIC X(10) VALUE \"COBALTITE\".".into(),
        "01 PWD PIC X(10) VALUE \"COBALTITE\".".into(),
        "01 S PIC X(80)".into(),
        format!("    VALUE \"{at}\"."),
        "01 DBN PIC X(10) VALUE \"DB2\".".into(),
        "01 U PIC X(12).".into(),
        "01 SHOWN PIC -(8)9.".into(),
        "PROCEDURE DIVISION.".into(),
        "    EXEC SQL DECLARE DB1 DATABASE END-EXEC.".into(),
        "    EXEC SQL CONNECT :USR IDENTIFIED BY :PWD AT DB1".into(),
        "      USING :S END-EXEC.".into(),
        "    PERFORM SHOW-CODE.".into(),
        "    EXEC SQL AT DB1 SELECT USER INTO :U FROM DUAL END-EXEC.".into(),
        "    DISPLAY \"DB1 \" U.".into(),
        "    EXEC SQL CONNECT :USR IDENTIFIED BY :PWD AT :DBN".into(),
        "      USING :S END-EXEC.".into(),
        "    PERFORM SHOW-CODE.".into(),
        "    EXEC SQL AT :DBN SELECT USER INTO :U FROM DUAL END-EXEC.".into(),
        "    DISPLAY \"DB2 \" U.".into(),
        "    EXEC SQL SELECT USER INTO :U FROM DUAL END-EXEC.".into(),
        "    PERFORM SHOW-CODE.".into(),
        "    EXEC SQL AT DB1 COMMIT WORK RELEASE END-EXEC.".into(),
        "    EXEC SQL AT :DBN COMMIT WORK RELEASE END-EXEC.".into(),
        "    PERFORM SHOW-CODE.".into(),
        "    STOP RUN.".into(),
        "SHOW-CODE.".into(),
        "    MOVE SQLCODE TO SHOWN.".into(),
        "    DISPLAY \"SQLCODE\" SHOWN.".into(),
        "    IF SQLERRML > 0".into(),
        "      DISPLAY SQLERRMC(1:SQLERRML)".into(),
        "    END-IF.".into(),
    ];
    let text: String = lines.iter().map(|l| format!("       {l}\n")).collect();
    assert!(text.lines().all(|l| l.len() <= 72), "{text}");
    let source = work.join("t0558.cbl");
    fs::write(&source, text).unwrap();
    let database = work.join("database.toml");
    fs::write(&database, format!("format = 1\nenvironment = {{ NLS_LANG = \"AMERICAN_AMERICA.AL32UTF8\" }}\n\n[database]\nkind = \"oracle:23\"\nconnect = \"{at}\"\n")).unwrap();
    let code = |n: i32| format!("SQLCODE{n:>9}\n");
    let expected = [code(0), "DB1 COBALTITE   \n".into(), code(0), "DB2 COBALTITE   \n".into(), code(-1012), "ORA-01012: not logged on\n".into(), code(0)].concat();
    let ran = cobaltite().args(["run", "--dialect", "ibm", "--sql", "oracle"]).arg("--input").arg(&database).arg(&source).current_dir(&work).output().unwrap();
    assert_eq!(shown(&ran), format!("exit Some(0)\n--- out\n{expected}--- errors\n"), "run");
    let java = java_one_logged("t0558", &source, &[], &database, &work, None).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(shown(&java), format!("exit Some(0)\n--- out\n{expected}--- errors\n"), "in Java");
    let _ = fs::remove_dir_all(&work);
}

/// T0552, with the database: a FETCH of a cursor which CLOSE closed is the point USQ077, as a program cannot fetch from a
/// closed cursor (Pro*COBOL Programmer's Guide 10.2, 5-11, E-10) but no page says what the statement gives: refused by
/// default before anything is sent or shown, in `run` and in Java (JDBC) alike. With `unguaranteed` the FETCH ends with
/// ORA-01001 "invalid cursor" (Oracle Database Error Messages 19, 72-13), which Cobaltite gives without asking the
/// database. A CLOSE of the closed cursor ends with 0 with MODE=ORACLE (Error Messages 19, 154-2, SQL-02114: "A CLOSEd
/// cursor can be re-CLOSEd only when MODE={ORACLE|ANSI13}"), and the cursor opens again after them.
#[test]
#[ignore = "needs an Oracle database: set COBALTITE_ORACLE, see tools/oracle-test.sh"]
fn statements_on_a_closed_cursor_usq077() {
    let at = std::env::var("COBALTITE_ORACLE").expect("COBALTITE_ORACLE is the connect string of the database");
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("oracle-usq077-{}", std::process::id()));
    fs::create_dir_all(&work).unwrap();
    let lines = [
        "IDENTIFICATION DIVISION.",
        "PROGRAM-ID. USQ077.",
        "DATA DIVISION.",
        "WORKING-STORAGE SECTION.",
        "01 SQLCA.",
        "   05 SQLCAID PIC X(8).",
        "   05 SQLCABC PIC S9(9) COMP-5.",
        "   05 SQLCODE PIC S9(9) COMP-5.",
        "   05 SQLERRM.",
        "      49 SQLERRML PIC S9(4) COMP-5.",
        "      49 SQLERRMC PIC X(70).",
        "   05 SQLERRP PIC X(8).",
        "   05 SQLERRD OCCURS 6 TIMES PIC S9(9) COMP-5.",
        "   05 SQLWARN PIC X(8).",
        "   05 SQLEXT PIC X(8).",
        "01 USR PIC X(10) VALUE \"COBALTITE\".",
        "01 PWD PIC X(10) VALUE \"COBALTITE\".",
        "01 N PIC S9(4) COMP-5.",
        "01 SHOWN PIC -(8)9.",
        "PROCEDURE DIVISION.",
        "    EXEC SQL DECLARE C1 CURSOR FOR SELECT 5 FROM DUAL END-EXEC.",
        "    EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.",
        "    EXEC SQL OPEN C1 END-EXEC.",
        "    EXEC SQL CLOSE C1 END-EXEC.",
        "    EXEC SQL FETCH C1 INTO :N END-EXEC.",
        "    MOVE SQLCODE TO SHOWN.",
        "    DISPLAY \"FETCH\" SHOWN \" \" SQLERRMC(1:SQLERRML).",
        "    EXEC SQL CLOSE C1 END-EXEC.",
        "    MOVE SQLCODE TO SHOWN.",
        "    DISPLAY \"CLOSE\" SHOWN.",
        "    EXEC SQL OPEN C1 END-EXEC.",
        "    EXEC SQL FETCH C1 INTO :N END-EXEC.",
        "    MOVE N TO SHOWN.",
        "    DISPLAY \"AGAIN\" SHOWN.",
        "    EXEC SQL COMMIT WORK RELEASE END-EXEC.",
        "    STOP RUN.",
    ];
    let source = work.join("usq077.cbl");
    fs::write(&source, lines.map(|l| format!("       {l}\n")).concat()).unwrap();
    let database = work.join("database.toml");
    fs::write(&database, format!("format = 1\nenvironment = {{ NLS_LANG = \"AMERICAN_AMERICA.AL32UTF8\" }}\n\n[database]\nkind = \"oracle:23\"\nconnect = \"{at}\"\n")).unwrap();
    let run = |level: Option<&str>| {
        let mut c = cobaltite();
        c.args(["run", "--dialect", "ibm", "--sql", "oracle"]);
        if let Some(level) = level {
            c.args(["--unspecified", level]);
        }
        c.arg("--input").arg(&database).arg(&source).current_dir(&work).output().unwrap()
    };
    let place = "FETCH C1 INTO :N, as CLOSE closed the cursor C1: a program cannot fetch from a closed cursor";
    let refused = run(None);
    let errors = String::from_utf8_lossy(&refused.stderr).into_owned();
    assert!(refused.stdout.is_empty() && !refused.status.success(), "{}", shown(&refused));
    assert!(errors.contains(place) && errors.contains("USQ077 unspecified.sql.closed-cursor-statement"), "{}", shown(&refused));
    let expected = format!("FETCH{:>9} ORA-01001: invalid cursor\nCLOSE{:>9}\nAGAIN{:>9}\n", -1001, 0, 5);
    let accepted = run(Some("USQ077=unguaranteed"));
    assert_eq!(String::from_utf8_lossy(&accepted.stdout), expected, "{}", shown(&accepted));
    assert!(accepted.status.success() && String::from_utf8_lossy(&accepted.stderr).contains("USQ077"), "{}", shown(&accepted));
    // Java with JDBC: the same.
    let java = java_one_logged("usq077", &source, &[], &database, &work, None).unwrap_or_else(|e| panic!("{e}"));
    assert!(java.stdout.is_empty() && String::from_utf8_lossy(&java.stderr).contains(place), "in Java: {}", shown(&java));
    assert!(String::from_utf8_lossy(&java.stderr).contains("USQ077 unspecified.sql.closed-cursor-statement"), "in Java: {}", shown(&java));
    let args = ["--unspecified".to_string(), "USQ077=unguaranteed".to_string()];
    let java = java_one_logged("usq077-unguaranteed", &source, &args, &database, &work, None).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(String::from_utf8_lossy(&java.stdout), expected, "in Java: {}", shown(&java));
    assert!(java.status.success() && String::from_utf8_lossy(&java.stderr).contains("USQ077"), "in Java: {}", shown(&java));
    // The text of ORA-01001 is that of NLS_LANG in AMERICAN: with JAPANESE the FETCH is refused at `unguaranteed` too,
    // before anything is shown.
    let japanese = work.join("japanese.toml");
    fs::write(&japanese, format!("format = 1\nenvironment = {{ NLS_LANG = \"JAPANESE_JAPAN.JA16SJIS\" }}\n\n[database]\nkind = \"oracle:23\"\nconnect = \"{at}\"\n")).unwrap();
    let unknown = "(USQ077: the text of ORA-01001 is that of the Error Messages manual, \"ORA-01001: invalid cursor\"; its text in JAPANESE, which NLS_LANG asks for, is not known)";
    let mut c = cobaltite();
    c.args(["run", "--dialect", "ibm", "--sql", "oracle", "--unspecified", "USQ077=unguaranteed"]);
    let refused = c.arg("--input").arg(&japanese).arg(&source).current_dir(&work).output().unwrap();
    assert!(refused.stdout.is_empty() && !refused.status.success(), "{}", shown(&refused));
    assert!(String::from_utf8_lossy(&refused.stderr).contains(unknown), "{}", shown(&refused));
    let java = java_one_logged("usq077-japanese", &source, &args, &japanese, &work, None).unwrap_or_else(|e| panic!("{e}"));
    assert!(java.stdout.is_empty() && String::from_utf8_lossy(&java.stderr).contains(unknown), "in Java: {}", shown(&java));
    let _ = fs::remove_dir_all(&work);
}

/// T0559, with the database, at the default level: OPEN of an open cursor and CLOSE of a closed one, with MODE=ORACLE and
/// MODE=ANSI, in `run` and in Java (JDBC) alike.
/// - MODE=ORACLE: OPEN opens it again (Pro*COBOL Programmer's Guide 10.2, 14-22; Precompilers 1.8, Table 6-4, "no
///   error"), CLOSE of a closed cursor ends with 0 (Error Messages 19, 154-2).
/// - MODE=ANSI: OPEN of an open cursor is SQL-02117 (Error Messages 19, 154-3; Table 6-4: error -2117), and the cursor
///   goes on where it was; CLOSE of a cursor which CLOSE or COMMIT (CLOSE_ON_COMMIT=YES, 14-11) closed is SQL-02114
///   (154-2), SQLSTATE 24000 both (Table 8-4 on 8-24). The settled CLOSE after COMMIT closes the statement of the
///   database too, and the cursor opens again after it. The logs of what goes to the database show both, and run and
///   Java send the same.
#[test]
#[ignore = "needs an Oracle database: set COBALTITE_ORACLE, see tools/oracle-test.sh"]
fn open_of_an_open_cursor_and_close_of_a_closed_one_by_mode() {
    let at = std::env::var("COBALTITE_ORACLE").expect("COBALTITE_ORACLE is the connect string of the database");
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("oracle-t0559-{}", std::process::id()));
    fs::create_dir_all(&work).unwrap();
    let sqlca = "01 SQLCA.
   05 SQLCAID PIC X(8).
   05 SQLCABC PIC S9(9) COMP-5.
   05 SQLCODE PIC S9(9) COMP-5.
   05 SQLERRM.
      49 SQLERRML PIC S9(4) COMP-5.
      49 SQLERRMC PIC X(70).
   05 SQLERRP PIC X(8).
   05 SQLERRD OCCURS 6 TIMES PIC S9(9) COMP-5.
   05 SQLWARN PIC X(8).
   05 SQLEXT PIC X(8).
01 USR PIC X(10) VALUE \"COBALTITE\".
01 PWD PIC X(10) VALUE \"COBALTITE\".
01 N PIC S9(4) COMP-5.";
    // With MODE=ANSI the status variables and the host variables in the Declare Section (8-2, Table 8-5; 2-15), and
    // SQLSTATE is shown too.
    let section = "EXEC SQL BEGIN DECLARE SECTION END-EXEC.
01 SQLCODE PIC S9(9) COMP-5.
01 SQLSTATE PIC X(5).
01 USR PIC X(10) VALUE \"COBALTITE\".
01 PWD PIC X(10) VALUE \"COBALTITE\".
01 N PIC S9(4) COMP-5.
EXEC SQL END DECLARE SECTION END-EXEC.";
    let source = |name: &str, status: &str, state: &str| {
        let text = format!(
            "IDENTIFICATION DIVISION.
PROGRAM-ID. {name}.
DATA DIVISION.
WORKING-STORAGE SECTION.
{status}
01 SHOWN PIC -(8)9.
PROCEDURE DIVISION.
    EXEC SQL DECLARE C1 CURSOR FOR SELECT 5 FROM DUAL END-EXEC.
    EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
    EXEC SQL OPEN C1 END-EXEC.
    EXEC SQL OPEN C1 END-EXEC.
    MOVE SQLCODE TO SHOWN.
    DISPLAY \"OPEN\" SHOWN{state}.
    EXEC SQL FETCH C1 INTO :N END-EXEC.
    MOVE N TO SHOWN.
    DISPLAY \"FETCH\" SHOWN.
    EXEC SQL CLOSE C1 END-EXEC.
    EXEC SQL CLOSE C1 END-EXEC.
    MOVE SQLCODE TO SHOWN.
    DISPLAY \"CLOSE\" SHOWN{state}.
    EXEC SQL OPEN C1 END-EXEC.
    EXEC SQL COMMIT END-EXEC.
    EXEC SQL CLOSE C1 END-EXEC.
    MOVE SQLCODE TO SHOWN.
    DISPLAY \"COMMIT\" SHOWN{state}.
    EXEC SQL OPEN C1 END-EXEC.
    EXEC SQL FETCH C1 INTO :N END-EXEC.
    MOVE N TO SHOWN.
    DISPLAY \"AGAIN\" SHOWN.
    EXEC SQL COMMIT WORK RELEASE END-EXEC.
    STOP RUN."
        );
        let path = work.join(format!("{}.cbl", name.to_lowercase()));
        fs::write(&path, text.lines().map(|l| format!("       {l}\n")).collect::<String>()).unwrap();
        path
    };
    let database = work.join("database.toml");
    fs::write(&database, format!("format = 1\nenvironment = {{ NLS_LANG = \"AMERICAN_AMERICA.AL32UTF8\" }}\n\n[database]\nkind = \"oracle:23\"\nconnect = \"{at}\"\n")).unwrap();
    let oracle = format!("OPEN{:>9}\nFETCH{:>9}\nCLOSE{:>9}\nCOMMIT{:>9}\nAGAIN{:>9}\n", 0, 5, 0, 0, 5);
    let ansi = format!("OPEN{:>9} 24000\nFETCH{:>9}\nCLOSE{:>9} 24000\nCOMMIT{:>9} 24000\nAGAIN{:>9}\n", -2117, 5, -2114, -2114, 5);
    // What goes to the database for C1, from the logs (COBALTITE_DATABASE_LOG, cobaltite.database.log): each OPEN closes
    // the cursor of the database first (to_database.rs), a COMMIT is "commit".
    let sent = |log: &str| -> Vec<&'static str> {
        log.lines()
            .filter_map(|line| {
                let mut parts = line.trim_start_matches('[').splitn(3, ',').map(|p| p.trim().trim_end_matches(']').trim_matches('"'));
                let tag = parts.next()?;
                let of_c1 = parts.next().is_some_and(|cursor| cursor.ends_with(" C1"));
                match tag {
                    "commit" => Some("commit"),
                    "open" if of_c1 => Some("open"),
                    "close" if of_c1 => Some("close"),
                    "fetch" if of_c1 => Some("fetch"),
                    _ => None,
                }
            })
            .collect()
    };
    // MODE=ORACLE: the second OPEN closes and opens again; CLOSE again sends nothing; COMMIT keeps C1 open
    // (CLOSE_ON_COMMIT=NO), so the CLOSE after it is a CLOSE.
    let by_oracle = ["close", "open", "close", "open", "fetch", "close", "close", "open", "commit", "close", "close", "open", "fetch", "commit"];
    // MODE=ANSI: the second OPEN and CLOSE again send nothing; the settled CLOSE after COMMIT closes the statement of the
    // database before the next OPEN.
    let by_ansi = ["close", "open", "fetch", "close", "close", "open", "commit", "close", "close", "open", "fetch", "commit"];
    for (name, mode, status, state, expected, by) in [("T0559O", "MODE=ORACLE", sqlca, "", oracle, &by_oracle[..]), ("T0559A", "MODE=ANSI", section, " \" \" SQLSTATE", ansi, &by_ansi[..])] {
        let source = source(name, status, state);
        let (ours, theirs) = (work.join(format!("{name}-odpi.log")), work.join(format!("{name}-jdbc.log")));
        let ran = cobaltite()
            .args(["run", "--dialect", "ibm", "--sql", "oracle", "--precompiler-option", mode])
            .arg("--input")
            .arg(&database)
            .arg(&source)
            .current_dir(&work)
            .env("COBALTITE_DATABASE_LOG", &ours)
            .output()
            .unwrap();
        assert_eq!(String::from_utf8_lossy(&ran.stdout), expected, "{mode}: {}", shown(&ran));
        assert!(ran.status.success(), "{mode}: {}", shown(&ran));
        let args = ["--precompiler-option".to_string(), mode.to_string()];
        let java = java_one_logged(&name.to_lowercase(), &source, &args, &database, &work, Some(&theirs)).unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(String::from_utf8_lossy(&java.stdout), expected, "{mode} in Java: {}", shown(&java));
        let (log, java_log) = (fs::read_to_string(&ours).unwrap(), fs::read_to_string(&theirs).unwrap());
        assert_eq!(sent(&log), by, "{mode}: {log}");
        assert_eq!(log, java_log, "{mode}: what run and Java sent");
    }
    let _ = fs::remove_dir_all(&work);
}

/// T0575, with the database: a cursor which was open at COMMIT with MODE=ANSI14 and no CLOSE_ON_COMMIT is the point USQ080,
/// as chapter 3 closes it (Pro*COBOL Developer's Guide 26, 3.6, LNPCB-GUID-F6D78EC6; 3.7 of ROLLBACK, LNPCB-GUID-C323E4D2)
/// and Table 14-1 (LNPCB-GUID-B8F5D2F9) with 14.8.6 (LNPCB-GUID-839B1E64) keeps it open: its CLOSE is refused by default, in
/// `run` and in Java (JDBC) alike. With `unguaranteed`, and with CLOSE_ON_COMMIT=YES without a point, it is closed (SQL-02114);
/// with CLOSE_ON_COMMIT=NO it is open and CLOSE ends with 0. It opens again after each.
#[test]
#[ignore = "needs an Oracle database: set COBALTITE_ORACLE, see tools/oracle-test.sh"]
fn cursor_after_commit_with_mode_ansi14_usq080() {
    let at = std::env::var("COBALTITE_ORACLE").expect("COBALTITE_ORACLE is the connect string of the database");
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("oracle-usq080-{}", std::process::id()));
    fs::create_dir_all(&work).unwrap();
    let lines = [
        "IDENTIFICATION DIVISION.",
        "PROGRAM-ID. USQ080.",
        "DATA DIVISION.",
        "WORKING-STORAGE SECTION.",
        "EXEC SQL BEGIN DECLARE SECTION END-EXEC.",
        "01 SQLCODE PIC S9(9) COMP-5.",
        "01 USR PIC X(10) VALUE \"COBALTITE\".",
        "01 PWD PIC X(10) VALUE \"COBALTITE\".",
        "01 N PIC S9(4) COMP-5.",
        "EXEC SQL END DECLARE SECTION END-EXEC.",
        "01 SHOWN PIC -(8)9.",
        "PROCEDURE DIVISION.",
        "    EXEC SQL DECLARE C1 CURSOR FOR SELECT 5 FROM DUAL END-EXEC.",
        "    EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.",
        "    EXEC SQL OPEN C1 END-EXEC.",
        "    EXEC SQL COMMIT END-EXEC.",
        "    EXEC SQL CLOSE C1 END-EXEC.",
        "    MOVE SQLCODE TO SHOWN.",
        "    DISPLAY \"CLOSE\" SHOWN.",
        "    EXEC SQL OPEN C1 END-EXEC.",
        "    EXEC SQL FETCH C1 INTO :N END-EXEC.",
        "    MOVE N TO SHOWN.",
        "    DISPLAY \"AGAIN\" SHOWN.",
        "    EXEC SQL COMMIT WORK RELEASE END-EXEC.",
        "    STOP RUN.",
    ];
    let source = work.join("usq080.cbl");
    fs::write(&source, lines.map(|l| format!("       {l}\n")).concat()).unwrap();
    let database = work.join("database.toml");
    fs::write(&database, format!("format = 1\nenvironment = {{ NLS_LANG = \"AMERICAN_AMERICA.AL32UTF8\" }}\n\n[database]\nkind = \"oracle:23\"\nconnect = \"{at}\"\n")).unwrap();
    let closed = format!("CLOSE{:>9}\nAGAIN{:>9}\n", -2114, 5);
    let open = format!("CLOSE{:>9}\nAGAIN{:>9}\n", 0, 5);
    // The arguments, what is shown (`None`: refused), and whether the point gives its warning.
    let cases: [(&str, &[&str], Option<&str>, bool); 4] = [
        ("default", &[], None, true),
        ("unguaranteed", &["--unspecified", "USQ080=unguaranteed"], Some(closed.as_str()), true),
        ("yes", &["--precompiler-option", "CLOSE_ON_COMMIT=YES"], Some(closed.as_str()), false),
        ("no", &["--precompiler-option", "CLOSE_ON_COMMIT=NO"], Some(open.as_str()), false),
    ];
    let place = "CLOSE C1, as the pages disagree whether COMMIT closed the cursor C1 with MODE=ANSI14";
    for (name, given, expected, point) in cases {
        let args: Vec<String> = ["--precompiler-option", "MODE=ANSI14"].iter().chain(given).map(|a| a.to_string()).collect();
        let ran = cobaltite().args(["run", "--dialect", "ibm", "--sql", "oracle"]).args(&args).arg("--input").arg(&database).arg(&source).current_dir(&work).output().unwrap();
        let java = java_one_logged(&format!("usq080-{name}"), &source, &args, &database, &work, None).unwrap_or_else(|e| panic!("{e}"));
        for (how, o) in [("run", &ran), ("Java", &java)] {
            let errors = String::from_utf8_lossy(&o.stderr);
            assert_eq!(String::from_utf8_lossy(&o.stdout), expected.unwrap_or(""), "{name} {how}: {}", shown(o));
            assert_eq!(o.status.success(), expected.is_some(), "{name} {how}: {}", shown(o));
            assert_eq!(errors.contains(place), expected.is_none(), "{name} {how}: {}", shown(o));
            assert_eq!(errors.contains("USQ080 unspecified.sql.ansi14-close-on-commit"), point, "{name} {how}: {}", shown(o));
        }
    }
    let _ = fs::remove_dir_all(&work);
}

/// SQLERRD(5), the offset of a parse error, with the database (T0532): "If Oracle finds an error, an offset is stored in
/// the SQLCA variable SQLERRD(5) ... The first character occupies position zero", and 0 after a statement without a parse
/// error (Pro*COBOL Programmer's Guide 19, 8.3.3.4 "Parse Error Offset", p. 8-7 and 8-8). The offset which the database
/// gives (dpiErrorInfo.offset of ODPI-C; getErrorPosition of the JDBC driver) where the text went as the program has it:
/// ORA-00942 at the thirteenth character of a static DELETE, at the eighth of the text of EXECUTE IMMEDIATE. The point
/// USQ076 after CONNECT and COMMIT, which the guide does not say Oracle parses (10.2, 8-20), and after the DELETE with a
/// host variable, which went with a bind variable instead: refused by default at CONNECT, before anything is shown;
/// with `unguaranteed` the offset of the database, and 0 where it gave none, with the warning. `run` and Java alike.
#[test]
#[ignore = "needs an Oracle database: set COBALTITE_ORACLE, see tools/oracle-test.sh"]
fn parse_error_offset_in_sqlerrd5_8_3_3_4() {
    let at = std::env::var("COBALTITE_ORACLE").expect("COBALTITE_ORACLE is the connect string of the database");
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("oracle-sqlerrd5-{}", std::process::id()));
    fs::create_dir_all(&work).unwrap();
    let data = [
        "01 SQLCA.",
        "   05 SQLCAID PIC X(8).",
        "   05 SQLCABC PIC S9(9) COMP-5.",
        "   05 SQLCODE PIC S9(9) COMP-5.",
        "   05 SQLERRM.",
        "      49 SQLERRML PIC S9(4) COMP-5.",
        "      49 SQLERRMC PIC X(70).",
        "   05 SQLERRP PIC X(8).",
        "   05 SQLERRD OCCURS 6 TIMES PIC S9(9) COMP-5.",
        "   05 SQLWARN PIC X(8).",
        "   05 SQLEXT PIC X(8).",
        "01 USR PIC X(10) VALUE \"COBALTITE\".",
        "01 PWD PIC X(10) VALUE \"COBALTITE\".",
        "01 Q PIC X(33) VALUE \"UPDATE CBL_NOSUCH_T0532 SET A = 1\".",
        "01 N PIC S9(9) COMP VALUE 1.",
        "01 SHOWN PIC -(8)9.",
        "01 WHERE-AT PIC -(8)9.",
    ];
    let procedure = [
        "EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.",
        "EXEC SQL DELETE FROM CBL_NOSUCH_T0532 END-EXEC.",
        "PERFORM SHOW-OFFSET.",
        "EXEC SQL DELETE FROM CBL_NOSUCH_T0532 WHERE 1 = :N",
        "END-EXEC.",
        "PERFORM SHOW-OFFSET.",
        "EXEC SQL EXECUTE IMMEDIATE :Q END-EXEC.",
        "PERFORM SHOW-OFFSET.",
        "EXEC SQL SELECT 2 INTO :N FROM DUAL END-EXEC.",
        "PERFORM SHOW-OFFSET.",
        "EXEC SQL COMMIT WORK RELEASE END-EXEC.",
        "STOP RUN.",
        "SHOW-OFFSET.",
        "    MOVE SQLCODE TO SHOWN. MOVE SQLERRD(5) TO WHERE-AT.",
        "    DISPLAY \"SQLCODE\" SHOWN \" OFFSET\" WHERE-AT.",
    ];
    let source = format!(
        "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. SQLERRD5.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n{}\n       PROCEDURE DIVISION.\n{}\n",
        data.map(|l| format!("       {l}")).join("\n"),
        procedure.map(|l| format!("           {l}")).join("\n")
    );
    assert!(source.lines().all(|l| l.len() <= 72), "{source}");
    let program = work.join("sqlerrd5.cbl");
    fs::write(&program, source).unwrap();
    let database = work.join("database.toml");
    fs::write(&database, format!("format = 1\nenvironment = {{ NLS_LANG = \"AMERICAN_AMERICA.AL32UTF8\" }}\n[database]\nkind = \"oracle:23\"\nconnect = \"{at}\"\n")).unwrap();
    let options = ["--dialect", "ibm", "--sql", "oracle"];
    let run = |level: Option<&str>| {
        let mut c = cobaltite();
        c.arg("run").args(options);
        if let Some(level) = level {
            c.args(["--unspecified", level]);
        }
        c.arg("--input").arg(&database).arg(&program).current_dir(&work).output().unwrap()
    };
    let refusal = |level: Option<&str>| {
        let mut policy = cobaltite_rules::unspecified::Policy::default();
        if let Some(level) = level {
            policy.take(level).unwrap();
        }
        match cobaltite_rules::unspecified::registry().decide("USQ076", &policy) {
            cobaltite_rules::unspecified::Decision::Refuse(r) => r.text,
            d => panic!("USQ076: {d:?}"),
        }
    };
    // Refused, SQLERRD(5) is not known after CONNECT, which the program does not look at; the static DELETE sets it,
    // and the program ends where it looks at it after the DELETE whose host variable went as a bind variable.
    let place = "not supported: the program looks at SQLERRD(5) after DELETE FROM CBL_NOSUCH_T0532 WHERE 1 = :N, which failed with a parse \
                 error at the offset 12 of the text which Cobaltite gave the database";
    let line = |code: i32, offset: i32| format!("SQLCODE{code:>9} OFFSET{offset:>9}\n");
    for level in [None, Some("USQ076=measured")] {
        let refused = run(level);
        let errors = String::from_utf8_lossy(&refused.stderr).into_owned();
        assert!(refused.stdout == line(-942, 12).as_bytes() && errors.contains(place) && errors.contains(&refusal(level)), "{level:?}: {}", shown(&refused));
        assert_ne!(refused.status.code(), Some(0), "{}", shown(&refused));
    }
    let expected = [line(-942, 12), line(-942, 12), line(-942, 7), line(0, 0)].concat();
    let notice = {
        let mut policy = cobaltite_rules::unspecified::Policy::default();
        policy.take("USQ076=unguaranteed").unwrap();
        match cobaltite_rules::unspecified::registry().decide("USQ076", &policy) {
            cobaltite_rules::unspecified::Decision::Accept { notice, .. } => notice.text,
            d => panic!("USQ076: {d:?}"),
        }
    };
    // CONNECT, the DELETE with a bind variable, and COMMIT.
    let warned = format!("warning: {notice} (reached 3 times)\n");
    let accepted = run(Some("USQ076=unguaranteed"));
    assert_eq!(shown(&accepted), format!("exit Some(0)\n--- out\n{expected}--- errors\n{warned}"), "run");
    let java = java_one_logged("sqlerrd5", &program, &["--unspecified".to_string(), "USQ076=unguaranteed".to_string()], &database, &work, None).unwrap();
    assert_eq!(shown(&java), format!("exit Some(0)\n--- out\n{expected}--- errors\n{warned}"), "java");
    let refused = java_one_logged("sqlerrd5-refused", &program, &[], &database, &work, None).unwrap();
    let errors = String::from_utf8_lossy(&refused.stderr).into_owned();
    assert!(refused.stdout == line(-942, 12).as_bytes() && errors.contains(place) && errors.contains(&refusal(None)), "java: {}", shown(&refused));
    // A block which fails to compile: the database counts the offset in the block which went, BEGIN ... END;, not in the
    // statement EXECUTE ... END as the program has it, so USQ076 decides (`run`); Java wraps the block and refuses (not yet).
    let block = fs::read_to_string(&program).unwrap().replace(
        "           EXEC SQL EXECUTE IMMEDIATE :Q END-EXEC.\n",
        "           EXEC SQL EXECUTE BEGIN NULL X; END; END-EXEC.\n",
    );
    let blocked = work.join("sqlerrd5b.cbl");
    fs::write(&blocked, block).unwrap();
    let mut c = cobaltite();
    c.arg("run").args(options).args(["--unspecified", "USQ076=unguaranteed"]);
    let ran = c.arg("--input").arg(&database).arg(&blocked).current_dir(&work).output().unwrap();
    let out = String::from_utf8_lossy(&ran.stdout).into_owned();
    assert!(ran.status.code() == Some(0) && out.lines().nth(2).is_some_and(|l| l.starts_with("SQLCODE    -6550 OFFSET")), "run: {}", shown(&ran));
    // At the default level, without the DELETE with a bind variable, the program ends where it looks at SQLERRD(5) after
    // the block.
    let exact = fs::read_to_string(&blocked).unwrap().replace(
        "           EXEC SQL DELETE FROM CBL_NOSUCH_T0532 WHERE 1 = :N\n           END-EXEC.\n           PERFORM SHOW-OFFSET.\n",
        "",
    );
    let exactly = work.join("sqlerrd5e.cbl");
    fs::write(&exactly, exact).unwrap();
    let mut c = cobaltite();
    c.arg("run").args(options);
    let at_default = c.arg("--input").arg(&database).arg(&exactly).current_dir(&work).output().unwrap();
    let errors = String::from_utf8_lossy(&at_default.stderr).into_owned();
    let place = "not supported: the program looks at SQLERRD(5) after EXECUTE BEGIN NULL X; END, which failed with a parse error at the offset";
    assert!(at_default.stdout == line(-942, 12).as_bytes() && errors.contains(place) && errors.contains(&refusal(None)), "run at the default level: {}", shown(&at_default));
    assert_ne!(at_default.status.code(), Some(0), "{}", shown(&at_default));
    let java = java_one_logged("sqlerrd5b", &blocked, &["--unspecified".to_string(), "USQ076=unguaranteed".to_string()], &database, &work, None).unwrap();
    let errors = String::from_utf8_lossy(&java.stderr).into_owned();
    assert!(errors.contains("not supported in Java yet: the program looks at SQLERRD(5) after") && errors.contains("a block goes wrapped"), "java: {}", shown(&java));
}

/// An error for which the database gives no offset of a parse error: a host table (executeMany, whose offset is that
/// of a row) and a block run by the interpreter of PL/SQL. Pro*COBOL Programmer's Guide 19, 8.3.3.4, p. 8-7 counts the
/// offset in the statement only, so USQ076 decides. The statement is in a nested program; SQLERRD(5)
/// is not known after CONNECT and COMMIT of the outer one too (one SQLCA use for the source), whose warnings count.
#[test]
#[ignore = "needs COBALTITE_ORACLE"]
fn parse_error_offset_without_offset_8_3_3_4_usq076() {
    let at = std::env::var("COBALTITE_ORACLE").expect("COBALTITE_ORACLE is the connect string of the database");
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("oracle-sqlerrd5n-{}", std::process::id()));
    fs::create_dir_all(&work).unwrap();
    let sqlca = [
        "01 SQLCA.",
        "   05 SQLCAID PIC X(8).",
        "   05 SQLCABC PIC S9(9) COMP-5.",
        "   05 SQLCODE PIC S9(9) COMP-5.",
        "   05 SQLERRM.",
        "      49 SQLERRML PIC S9(4) COMP-5.",
        "      49 SQLERRMC PIC X(70).",
        "   05 SQLERRP PIC X(8).",
        "   05 SQLERRD OCCURS 6 TIMES PIC S9(9) COMP-5.",
        "   05 SQLWARN PIC X(8).",
        "   05 SQLEXT PIC X(8).",
    ];
    let program = |statement: &[&str]| {
        let lines: Vec<String> = [
            "IDENTIFICATION DIVISION.",
            "PROGRAM-ID. M.",
            "DATA DIVISION.",
            "WORKING-STORAGE SECTION.",
        ]
        .iter()
        .map(|l| l.to_string())
        .chain(sqlca.iter().map(|l| format!("    {l}")))
        .chain(
            [
                "    01 USR PIC X(10) VALUE \"COBALTITE\".",
                "    01 PWD PIC X(10) VALUE \"COBALTITE\".",
                "PROCEDURE DIVISION.",
                "    EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.",
                "    CALL \"INS\".",
                "    EXEC SQL COMMIT WORK RELEASE END-EXEC.",
                "    STOP RUN.",
                "IDENTIFICATION DIVISION.",
                "PROGRAM-ID. INS.",
                "DATA DIVISION.",
                "WORKING-STORAGE SECTION.",
            ]
            .iter()
            .map(|l| l.to_string()),
        )
        .chain(sqlca.iter().map(|l| format!("    {l}")))
        .chain(
            [
                "    01 HT.",
                "       05 T PIC S9(9) COMP OCCURS 3 TIMES.",
                "    01 SHOWN PIC -(8)9.",
                "    01 WHERE-AT PIC -(8)9.",
                "PROCEDURE DIVISION.",
                "    MOVE 1 TO T(1). MOVE 2 TO T(2). MOVE 3 TO T(3).",
            ]
            .iter()
            .map(|l| l.to_string()),
        )
        .chain(statement.iter().map(|l| format!("    {l}")))
        .chain(
            [
                "    MOVE SQLCODE TO SHOWN. MOVE SQLERRD(5) TO WHERE-AT.",
                "    DISPLAY \"SQLCODE\" SHOWN \" OFFSET\" WHERE-AT.",
                "    GOBACK.",
                "END PROGRAM INS.",
                "END PROGRAM M.",
            ]
            .iter()
            .map(|l| l.to_string()),
        )
        .map(|l| format!("       {l}"))
        .collect();
        let source = lines.join("\n") + "\n";
        assert!(source.lines().all(|l| l.len() <= 72), "{source}");
        source
    };
    let database = |plsql: &str| {
        format!("format = 1\nenvironment = {{ NLS_LANG = \"AMERICAN_AMERICA.AL32UTF8\" }}\n[database]\nkind = \"oracle:23\"\nconnect = \"{at}\"\n{plsql}")
    };
    let options = ["--dialect", "ibm", "--sql", "oracle"];
    let policy = |level: Option<&str>| {
        let mut policy = cobaltite_rules::unspecified::Policy::default();
        if let Some(level) = level {
            policy.take(level).unwrap();
        }
        cobaltite_rules::unspecified::registry().decide("USQ076", &policy)
    };
    let refusal = |level: Option<&str>| match policy(level) {
        cobaltite_rules::unspecified::Decision::Refuse(r) => r.text,
        d => panic!("USQ076: {d:?}"),
    };
    let notice = match policy(Some("USQ076=unguaranteed")) {
        cobaltite_rules::unspecified::Decision::Accept { notice, .. } => notice.text,
        d => panic!("USQ076: {d:?}"),
    };
    let cases: [(&str, &[&str], &str, i32, bool); 2] = [
        // A host table goes with executeMany, whose offset is not one in the statement.
        ("table", &["EXEC SQL INSERT INTO CBL_NOSUCH_T0532 VALUES (:T)", "END-EXEC."], "", -942, true),
        // The interpreter of PL/SQL gives the error of the block without an offset.
        (
            "block",
            &["EXEC SQL EXECUTE", "BEGIN RAISE_APPLICATION_ERROR(-20001, 'T0532'); END;", "END-EXEC."],
            "plsql = \"interpreter\"\n",
            -20001,
            false,
        ),
    ];
    let place = "which failed with an error for which the database gave no offset of a parse error";
    for (name, statement, plsql, code, java) in cases {
        let source = work.join(format!("{name}.cbl"));
        fs::write(&source, program(statement)).unwrap();
        let input = work.join(format!("{name}.toml"));
        fs::write(&input, database(plsql)).unwrap();
        let run = |level: Option<&str>| {
            let mut c = cobaltite();
            c.arg("run").args(options);
            if let Some(level) = level {
                c.args(["--unspecified", level]);
            }
            c.arg("--input").arg(&input).arg(&source).current_dir(&work).output().unwrap()
        };
        for level in [None, Some("USQ076=measured")] {
            let refused = run(level);
            let errors = String::from_utf8_lossy(&refused.stderr).into_owned();
            assert!(refused.stdout.is_empty() && errors.contains(place) && errors.contains(&refusal(level)), "{name} {level:?}: {}", shown(&refused));
            assert_ne!(refused.status.code(), Some(0), "{name}: {}", shown(&refused));
        }
        let expected = format!("exit Some(0)\n--- out\nSQLCODE{code:>9} OFFSET{:>9}\n--- errors\nwarning: {notice} (reached 3 times)\n", 0);
        assert_eq!(shown(&run(Some("USQ076=unguaranteed"))), expected, "{name}: run");
        if java {
            let accepted = java_one_logged(name, &source, &["--unspecified".to_string(), "USQ076=unguaranteed".to_string()], &input, &work, None).unwrap();
            assert_eq!(shown(&accepted), expected, "{name}: java");
            let refused = java_one_logged(&format!("{name}-refused"), &source, &[], &input, &work, None).unwrap();
            let errors = String::from_utf8_lossy(&refused.stderr).into_owned();
            assert!(refused.stdout.is_empty() && errors.contains(place) && errors.contains(&refusal(None)), "{name}: java: {}", shown(&refused));
        }
    }
}

/// T0551 with T0544: how the Oracle JDBC driver (ojdbc11 of `jdbc::ojdbc`) binds a long text, by each way Java could bind it, at
/// Oracle Database Free: setString, setCHAR (the bytes of AL32UTF8, `setChars`), setNString, setCharacterStream and setFixedCHAR (CHARF), for 32765 to
/// 40000 characters of ASCII, in SQL (LENGTH of the bind), into a LONG and a CLOB column, and in a block of PL/SQL. Each line is
/// the length, the way, and what each place gave: the length the database saw, or the code of the error (ORA-17157: "setString can
/// only process strings of less than 32766 characters", only by setFixedCHAR, above 32766). Java binds a text by setString or
/// setCHAR, and a CHARF outside PL/SQL by setFixedCHAR (`CobolDatabase.bind`), whose limit it refuses before sending.
/// Each statement has a text of its own (pid, length, way), so that each result is that of a first parse: a cursor Oracle shares
/// with an earlier execution of another length can give another result (measured: setNString of 32766 into the LONG, ORA-1401
/// after one of 32765 in some runs, 1 in others), and whether it is shared depends on the rest of the load on the database.
#[test]
#[ignore = "needs an Oracle database: set COBALTITE_ORACLE, see tools/oracle-test.sh"]
fn the_text_binds_of_the_jdbc_driver_ora_17157() {
    let at = std::env::var("COBALTITE_ORACLE").expect("COBALTITE_ORACLE is the connect string of the database");
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("oracle-jdbclong-{}", std::process::id()));
    fs::create_dir_all(&work).unwrap();
    let probe = r#"import java.sql.*;
import oracle.jdbc.*;
import oracle.sql.*;

public class JdbcLong {
    interface Way { void bind(PreparedStatement p, int i, String v) throws SQLException; }

    static String tried(Connection c, String sql, boolean call, Way w, String v, String read) {
        try (PreparedStatement p = call ? c.prepareCall(sql) : c.prepareStatement(sql)) {
            if (call) {
                ((CallableStatement) p).registerOutParameter(1, Types.NUMERIC);
                w.bind(p, 2, v);
                p.execute();
                return "" + ((CallableStatement) p).getLong(1);
            }
            w.bind(p, 1, v);
            if (read == null) {
                try (ResultSet r = p.executeQuery()) { r.next(); return "" + r.getLong(1); }
            }
            p.execute();
            try (Statement s = c.createStatement(); ResultSet r = s.executeQuery(read)) { r.next(); return "" + r.getLong(1); }
        } catch (SQLException e) {
            return "ORA-" + e.getErrorCode();
        } finally {
            try (Statement s = c.createStatement()) { s.execute("DELETE FROM CBL_JDBCLONG"); s.execute("DELETE FROM CBL_JDBCCLOB"); } catch (SQLException e) { }
        }
    }

    public static void main(String[] a) throws Exception {
        Connection c = DriverManager.getConnection("jdbc:oracle:thin:@" + a[0], a[1], a[2]);
        // The settings the limits depend on: the character sets of the database and MAX_STRING_SIZE.
        try (Statement s = c.createStatement(); ResultSet r = s.executeQuery("SELECT (SELECT VALUE FROM NLS_DATABASE_PARAMETERS WHERE PARAMETER = 'NLS_CHARACTERSET'),"
                + " (SELECT VALUE FROM NLS_DATABASE_PARAMETERS WHERE PARAMETER = 'NLS_NCHAR_CHARACTERSET'), (SELECT VALUE FROM V$PARAMETER WHERE NAME = 'max_string_size') FROM DUAL")) {
            r.next();
            System.out.println("database " + r.getString(1) + " " + r.getString(2) + " max_string_size " + r.getString(3));
        }
        try (Statement s = c.createStatement()) {
            try { s.execute("DROP TABLE CBL_JDBCLONG"); } catch (SQLException e) { }
            try { s.execute("DROP TABLE CBL_JDBCCLOB"); } catch (SQLException e) { }
            s.execute("CREATE TABLE CBL_JDBCLONG (L LONG)");
            s.execute("CREATE TABLE CBL_JDBCCLOB (C CLOB)");
        }
        CharacterSet set = CharacterSet.make(CharacterSet.AL32UTF8_CHARSET);
        String[] names = {"setString", "setCHAR", "setNString", "setCharacterStream", "setFixedCHAR"};
        Way[] ways = {
            (p, i, v) -> p.setString(i, v),
            (p, i, v) -> ((OraclePreparedStatement) p).setCHAR(i, new CHAR(v.getBytes(java.nio.charset.StandardCharsets.UTF_8), set)),
            (p, i, v) -> p.setNString(i, v),
            (p, i, v) -> p.setCharacterStream(i, new java.io.StringReader(v), v.length()),
            (p, i, v) -> ((OraclePreparedStatement) p).setFixedCHAR(i, v),
        };
        for (int n : new int[] {32765, 32766, 32767, 40000}) {
            String v = "a".repeat(n);
            for (int w = 0; w < ways.length; w++) {
                // A text of its own for each statement, so that each is parsed afresh: a cursor shared with an earlier
                // execution of another length gives what that one left (NVARCHAR 32766 into the LONG: ORA-1401 after a
                // 32765, 1 when new), and whether Oracle shares it depends on what else the database runs.
                String t = "/* JdbcLong " + ProcessHandle.current().pid() + " " + n + " " + names[w] + " */";
                System.out.println(n + " " + names[w]
                        + " sql " + tried(c, "SELECT " + t + " LENGTH(?) FROM DUAL", false, ways[w], v, null)
                        + " long " + tried(c, "INSERT " + t + " INTO CBL_JDBCLONG VALUES (?)", false, ways[w], v, "SELECT COUNT(*) FROM CBL_JDBCLONG")
                        + " clob " + tried(c, "INSERT " + t + " INTO CBL_JDBCCLOB VALUES (?)", false, ways[w], v, "SELECT DBMS_LOB.GETLENGTH(C) FROM CBL_JDBCCLOB")
                        + " block " + tried(c, "BEGIN " + t + " ? := LENGTH(?); END;", true, ways[w], v, null));
            }
        }
        try (Statement s = c.createStatement()) {
            s.execute("DROP TABLE CBL_JDBCLONG");
            s.execute("DROP TABLE CBL_JDBCCLOB");
        }
        c.close();
    }
}
"#;
    fs::write(work.join("JdbcLong.java"), probe).unwrap();
    let made = Command::new("javac").args(["-J-XX:-UsePerfData", "-encoding", "UTF-8", "-nowarn", "-cp"]).arg(ojdbc()).arg("-d").arg(&work).arg(work.join("JdbcLong.java")).output().expect("javac has to be on the PATH");
    assert!(made.status.success(), "{}", shown(&made));
    let separator = if cfg!(windows) { ";" } else { ":" };
    let classpath = format!("{}{separator}{}", work.display(), ojdbc().display());
    let ran = Command::new("java").arg("-XX:-UsePerfData").arg("-cp").arg(&classpath).args(["JdbcLong", &at, "COBALTITE", "COBALTITE"]).output().unwrap();
    // ORA-1460 (unimplemented or unreasonable conversion) in SQL beyond the 32767 bytes of a VARCHAR2; ORA-22835 for
    // an NCLOB (setNString above 32766 characters) into a LONG. ORA-17157 only for setFixedCHAR, above 32766 characters.
    let expected = [
        "database AL32UTF8 AL16UTF16 max_string_size STANDARD",
        "32765 setString sql 32765 long 1 clob 32765 block 32765",
        "32765 setCHAR sql 32765 long 1 clob 32765 block 32765",
        "32765 setNString sql ORA-1460 long 1 clob 32765 block 32765",
        "32765 setCharacterStream sql 32765 long 1 clob 32765 block 32765",
        "32765 setFixedCHAR sql 32765 long 1 clob 32765 block 32765",
        "32766 setString sql 32766 long 1 clob 32766 block 32766",
        "32766 setCHAR sql 32766 long 1 clob 32766 block 32766",
        "32766 setNString sql ORA-1460 long 1 clob 32766 block 32766",
        "32766 setCharacterStream sql 32766 long 1 clob 32766 block 32766",
        "32766 setFixedCHAR sql 32766 long 1 clob 32766 block 32766",
        "32767 setString sql 32767 long 1 clob 32767 block 32767",
        "32767 setCHAR sql 32767 long 1 clob 32767 block 32767",
        "32767 setNString sql 32767 long ORA-22835 clob 32767 block 32767",
        "32767 setCharacterStream sql 32767 long 1 clob 32767 block 32767",
        "32767 setFixedCHAR sql ORA-17157 long ORA-17157 clob ORA-17157 block ORA-17157",
        "40000 setString sql ORA-1460 long 1 clob 40000 block 40000",
        "40000 setCHAR sql ORA-1460 long 1 clob 40000 block ORA-1460",
        "40000 setNString sql 40000 long ORA-22835 clob 40000 block 40000",
        "40000 setCharacterStream sql ORA-1460 long 1 clob 40000 block 40000",
        "40000 setFixedCHAR sql ORA-17157 long ORA-17157 clob ORA-17157 block ORA-17157",
    ];
    assert_eq!(shown(&ran), format!("exit Some(0)\n--- out\n{}\n--- errors\n", expected.join("\n")));
    let _ = fs::remove_dir_all(&work);
}

/// T0605: one statement text executed with binds of other lengths, in run and in Java. Oracle shares the cursor of a text which it
/// parsed before, also one of another process (run before Java, an earlier run of the test), and the JDBC driver's setNString of
/// 32766 characters into a LONG gave a row or ORA-01401 depending on whether it did (T0551). Pro*COBOL prepares a statement once
/// and executes it again with other values of its host variables (Pro*COBOL Programmer's Guide 10.2, 9-10 "Using Method 2", 9-14
/// "Using Method 3"), so a program executes each statement of dynamic SQL with host variables of the lengths around the limits of
/// 2000, 4000, 8191, 16383 and 32767 bytes: `up`, one PREPARE and the lengths ascending, `down`, descending, each with one text for
/// all (the same in run and in Java and in every run of the test), and `new`, a text of its own for each execution, which Oracle
/// parses afresh. A PIC X host variable goes as a CHAR with PICX=CHARF (the default, 4-23) and as a VARCHAR2 with PICX=VARCHAR2
/// (4-34), a PIC N as an NVARCHAR2 (Pro*COBOL Developer's Guide 26, 14.8.5), each with NLS_LANG in US7ASCII, AL32UTF8 and
/// JA16SJIS; a VARCHAR host variable (VARCHAR=YES, 4-21) in static SQL, with lengths up and down. Each execution prints SQLCODE
/// and what it gave, and each is what Oracle Database Free 23.26.4 gave on a first parse (measured), in every pass, in run and
/// in Java: the result of run does not depend on the cursor. A PIC N of more than 16383 characters, more than the 32767 bytes of
/// AL16UTF16, which run sends as an NVARCHAR2 that Oracle refuses (ORA-01460, ORA-01461), the JDBC driver sends as a LONG, whose
/// INSERT into a LONG column gave a row on a first parse and ORA-01401 after a shorter value in `up` (measured with NLS_LANG in
/// US7ASCII): Java refuses it before the statement is sent (`Jdbc.sendable`), at the default level and with `unguaranteed`.
#[test]
#[ignore = "needs an Oracle database: set COBALTITE_ORACLE, see tools/oracle-test.sh"]
fn a_shared_cursor_with_binds_of_other_lengths_t0605() {
    use cobaltite_description::sql::database::Database;
    let at = std::env::var("COBALTITE_ORACLE").expect("COBALTITE_ORACLE is the connect string of the database");
    let mut db = cobaltite_description::sql::Oracle::new(at.clone(), None);
    db.connect("COBALTITE", "COBALTITE", None).unwrap_or_else(|e| panic!("COBALTITE/COBALTITE, which tools/oracle-db.sh makes: {e:?}"));
    for (table, column) in [("CBL_T0605V", "V VARCHAR2(4000)"), ("CBL_T0605C", "C CHAR(2000)"), ("CBL_T0605L", "L LONG"), ("CBL_T0605M", "M NVARCHAR2(2000)")] {
        let _ = db.execute(&format!("DROP TABLE {table}").as_str().into(), &mut []);
        db.execute(&format!("CREATE TABLE {table} ({column})").as_str().into(), &mut []).unwrap();
    }
    db.commit().unwrap();
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("oracle-t0605-{}", std::process::id()));
    fs::create_dir_all(&work).unwrap();
    // The statements: name, text (`@` where the comment goes; the host variable is `:1`, and `:2` after N in the block).
    let statements: [(&str, &str); 6] = [
        ("SEL", "SELECT @ LENGTH(:1) FROM DUAL"),
        ("VC2", "INSERT @ INTO CBL_T0605V (V) VALUES (:1)"),
        ("CHR", "INSERT @ INTO CBL_T0605C (C) VALUES (:1)"),
        ("LNG", "INSERT @ INTO CBL_T0605L (L) VALUES (:1)"),
        ("NVC", "INSERT @ INTO CBL_T0605M (M) VALUES (:1)"),
        ("BLK", "BEGIN @ :1 := LENGTH(:2); END;"),
    ];
    // What a statement gave for a value of `n` characters (all "a"), measured on a first parse: SQLCODE and N as the program shows
    // them. A text: SQL takes more than 32767 bytes as a LONG (ORA-01460 in a query, ORA-01461 in an INSERT but into a LONG); a
    // longer value than the column is ORA-12899, but into an NVARCHAR2 one of more than 16383 characters, more than 32767 bytes of
    // AL16UTF16, ORA-01401. A national text of more than 16383 characters is ORA-01460 in a query or block, else ORA-01461.
    let gave = |national: bool, name: &str, n: usize| -> String {
        let (code, length): (i64, usize) = match name {
            "SEL" | "BLK" if national && n > 16383 => (-1460, 0),
            "SEL" if n > 32767 => (-1460, 0),
            "SEL" | "BLK" => (0, n),
            _ if national && n > 16383 => (-1461, 0),
            "LNG" => (0, 0),
            _ if n > 32767 => (-1461, 0),
            "VC2" if n > 4000 => (-12899, 0),
            "CHR" if n > 2000 => (-12899, 0),
            "NVC" if !national && n > 16383 => (-1401, 0),
            "NVC" if n > 2000 => (-12899, 0),
            _ => (0, 0),
        };
        format!("{}{:09}  {:09}", if code < 0 { '-' } else { ' ' }, code.abs(), length)
    };
    // A literal of COBOL, in pieces which fit the columns of a line, for STRING.
    let pieces = |text: &str| -> Vec<String> { text.as_bytes().chunks(40).map(|c| format!("        \"{}\"", String::from_utf8_lossy(c))).collect() };
    let header = |id: &str| -> Vec<String> {
        let mut lines = vec!["IDENTIFICATION DIVISION.".to_string(), format!("PROGRAM-ID. {id}.")];
        lines.extend(
            [
                "DATA DIVISION.",
                "WORKING-STORAGE SECTION.",
                "01 SQLCA.",
                "   05 SQLCAID PIC X(8).",
                "   05 SQLCABC PIC S9(9) COMP-5.",
                "   05 SQLCODE PIC S9(9) COMP-5.",
                "   05 SQLERRM.",
                "      49 SQLERRML PIC S9(4) COMP-5.",
                "      49 SQLERRMC PIC X(70).",
                "   05 SQLERRP PIC X(8).",
                "   05 SQLERRD OCCURS 6 TIMES PIC S9(9) COMP-5.",
                "   05 SQLWARN PIC X(8).",
                "   05 SQLEXT PIC X(8).",
                "01 USR PIC X(9) VALUE \"COBALTITE\".",
                "01 PWD PIC X(9) VALUE \"COBALTITE\".",
                "01 N PIC S9(9) COMP-5 VALUE 0.",
                "01 SHOWN PIC -9(9).",
                "01 CODE PIC -9(9).",
                "01 KEPT PIC S9(9) COMP-5.",
                "01 STMT PIC X(200).",
            ]
            .map(String::from),
        );
        lines
    };
    // After a statement: the line `label` with SQLCODE and N.
    let show = |lines: &mut Vec<String>, label: &str| {
        lines.push("    MOVE SQLCODE TO CODE. MOVE N TO SHOWN.".to_string());
        lines.push(format!("    DISPLAY \"{label} \" CODE \" \" SHOWN."));
        lines.push("    MOVE 0 TO N.".to_string());
    };
    // OPEN `cursor` (with `using`), and FETCH and CLOSE if it opened; SQLCODE is that of the OPEN or the FETCH.
    let fetch = |lines: &mut Vec<String>, cursor: &str, using: &str| {
        lines.push(format!("    EXEC SQL OPEN {cursor}{using} END-EXEC."));
        lines.push("    IF SQLCODE = 0".to_string());
        lines.push(format!("    EXEC SQL FETCH {cursor} INTO :N END-EXEC"));
        lines.push("    MOVE SQLCODE TO KEPT".to_string());
        lines.push(format!("    EXEC SQL CLOSE {cursor} END-EXEC"));
        lines.push("    MOVE KEPT TO SQLCODE".to_string());
        lines.push("    END-IF.".to_string());
    };
    // The program of dynamic SQL with host variables H<n> of `lengths`, PIC N with `national`, whose texts of `new` have the
    // comment `tag`; and what it prints. `skip` leaves out a statement and a length.
    let dynamic = |national: bool, lengths: &[usize], tag: &str, skip: &dyn Fn(&str, usize) -> bool| -> (String, String) {
        let mut lines = header("T0605");
        for n in lengths {
            lines.push(if national { format!("01 H{n} PIC N({n}) VALUE ALL N\"a\".") } else { format!("01 H{n} PIC X({n}) VALUE ALL \"a\".") });
        }
        lines.extend(["PROCEDURE DIVISION.", "    EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC."].map(String::from));
        lines.extend(["    EXEC SQL DECLARE C1 CURSOR FOR S1 END-EXEC.", "    EXEC SQL DECLARE C2 CURSOR FOR S2 END-EXEC."].map(String::from));
        let mut printed = String::new();
        let mut execute = |lines: &mut Vec<String>, name: &str, statement: &str, cursor: &str, n: usize, pass: &str| {
            match name {
                "SEL" => fetch(lines, cursor, &format!(" USING :H{n}")),
                "BLK" => lines.push(format!("    EXEC SQL EXECUTE {statement} USING :N, :H{n} END-EXEC.")),
                _ => lines.push(format!("    EXEC SQL EXECUTE {statement} USING :H{n} END-EXEC.")),
            }
            show(lines, &format!("{name} {n} {pass}"));
            printed.push_str(&format!("{name} {n} {pass} {}\n", gave(national, name, n)));
        };
        let prepare = |lines: &mut Vec<String>, text: &str, statement: &str| {
            lines.push("    MOVE SPACES TO STMT.".to_string());
            lines.push("    STRING".to_string());
            lines.extend(pieces(text));
            lines.push("    DELIMITED BY SIZE INTO STMT.".to_string());
            lines.push(format!("    EXEC SQL PREPARE {statement} FROM :STMT END-EXEC."));
        };
        for pass in ["up", "down"] {
            for (name, text) in &statements {
                prepare(&mut lines, &text.replace('@', "/* T0605 */"), "S1");
                let order: Vec<usize> = if pass == "up" { lengths.to_vec() } else { lengths.iter().rev().copied().collect() };
                for n in order.into_iter().filter(|&n| !skip(name, n)) {
                    execute(&mut lines, name, "S1", "C1", n, pass);
                }
            }
        }
        for (name, text) in &statements {
            for n in lengths.iter().copied().filter(|&n| !skip(name, n)) {
                prepare(&mut lines, &text.replace('@', &format!("/* T0605 {tag} {n} */")), "S2");
                execute(&mut lines, name, "S2", "C2", n, "new");
            }
        }
        lines.extend(["    EXEC SQL ROLLBACK WORK RELEASE END-EXEC.", "    STOP RUN."].map(String::from));
        (lines.iter().map(|l| format!("       {l}\n")).collect(), printed)
    };
    let way = |source: &Path, options: &[&str], database: &Path, java: bool, level: Option<&str>| -> Output {
        let mut args: Vec<String> = options.iter().map(|o| o.to_string()).collect();
        if let Some(level) = level {
            args.extend(["--unspecified".to_string(), level.to_string()]);
        }
        if java {
            let name = format!("{}-{}", source.file_stem().unwrap().to_string_lossy(), level.is_some());
            return java_one_logged(&name, source, &args, database, &work, None).unwrap_or_else(|e| panic!("{name}: {e}"));
        }
        let mut c = cobaltite();
        c.args(["run", "--dialect", "ibm", "--sql", "oracle"]).args(&args);
        c.arg("--input").arg(database).arg(source).current_dir(&work).output().unwrap()
    };
    let ended = |out: &str| format!("exit Some(0)\n--- out\n{out}--- errors\n");
    let texts: &[usize] = &[1999, 2000, 2001, 3999, 4000, 4001, 8191, 8192, 10922, 10923, 16383, 16384, 32764, 32765, 32766, 32767, 32768, 40000];
    let nationals: &[usize] = &[1999, 2000, 2001, 4000, 4001, 8191, 8192, 16383];
    let mut wrong = Vec::new();
    let mut clear = || -> usize {
        let mut rows = 0;
        for table in ["CBL_T0605V", "CBL_T0605C", "CBL_T0605L", "CBL_T0605M"] {
            rows += db.execute(&format!("DELETE FROM {table}").as_str().into(), &mut []).unwrap() as usize;
        }
        db.commit().unwrap();
        rows
    };
    for set in ["US7ASCII", "AL32UTF8", "JA16SJIS"] {
        let database = work.join(format!("database-{set}.toml"));
        fs::write(&database, format!("format = 1\nenvironment = {{ NLS_LANG = \"AMERICAN_AMERICA.{set}\", NLS_NCHAR = \"AL16UTF16\" }}\n\n[database]\nkind = \"oracle:23\"\nconnect = \"{at}\"\nplsql = \"database\"\n")).unwrap();
        // Left out, as Java refuses them before the statement is sent: a CHARF of more than 32766 characters in SQL (ORA-17157 of
        // the JDBC driver, tests/oracle/indminus2-long.cbl) and of more than 32767 bytes in a block
        // (`a_text_in_the_set_of_the_database_t0605`), and in a block a text of more than 32767 bytes, which run sends as a LONG
        // (`a_text_bind_sized_to_its_value_guid_2a4c92cd`).
        let charf = |_: &str, n: usize| n > 32766;
        let varchar2 = move |name: &str, n: usize| name == "BLK" && n > 32767;
        let none = |_: &str, _: usize| false;
        let modes: [(&str, bool, &[usize], &[&str], &dyn Fn(&str, usize) -> bool); 3] = [
            ("charf", false, texts, &[], &charf),
            ("varchar2", false, texts, &["--precompiler-option", "PICX=VARCHAR2"], &varchar2),
            ("national", true, nationals, &[], &none),
        ];
        for (mode, national, lengths, options, skip) in modes {
            for java in [false, true] {
                let tag = format!("{} {set} {mode} {}", std::process::id(), if java { "java" } else { "run" });
                let source = work.join(format!("t0605-{set}-{mode}-{}.cbl", if java { "java" } else { "run" }));
                let (text, printed) = dynamic(national, lengths, &tag, skip);
                fs::write(&source, text).unwrap();
                let o = way(&source, options, &database, java, None);
                if shown(&o) != ended(&printed) {
                    wrong.push(format!("{set} {mode} java {java}:\n{}", shown(&o)));
                }
                if clear() != 0 {
                    wrong.push(format!("{set} {mode} java {java}: rows were kept after ROLLBACK"));
                }
            }
        }
        // The VARCHAR host variable of static SQL, lengths up and down: as PICX=VARCHAR2.
        let mut lines = header("T0605S");
        lines.extend(["01 TV.", "   49 TV-LEN PIC S9(4) COMP-5 VALUE 1.", "   49 TV-ARR PIC X(32767) VALUE ALL \"a\"."].map(String::from));
        lines.extend(["PROCEDURE DIVISION.", "    EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC."].map(String::from));
        lines.extend(["    EXEC SQL DECLARE C1 CURSOR FOR", "    SELECT LENGTH(:TV) FROM DUAL END-EXEC."].map(String::from));
        let mut printed = String::new();
        for n in [3999, 4000, 4001, 8191, 8192, 10922, 10923, 16383, 16384, 32764, 32765, 32766, 32767, 32766, 32765, 32764, 16384, 8192, 4001, 4000, 3999] {
            lines.push(format!("    MOVE {n} TO TV-LEN."));
            fetch(&mut lines, "C1", "");
            show(&mut lines, &format!("SEL {n} static"));
            printed.push_str(&format!("SEL {n} static {}\n", gave(false, "SEL", n)));
            for (name, table, column) in [("VC2", "CBL_T0605V", "V"), ("CHR", "CBL_T0605C", "C"), ("LNG", "CBL_T0605L", "L"), ("NVC", "CBL_T0605M", "M")] {
                lines.push(format!("    EXEC SQL INSERT INTO {table} ({column})"));
                lines.push("    VALUES (:TV) END-EXEC.".to_string());
                show(&mut lines, &format!("{name} {n} static"));
                printed.push_str(&format!("{name} {n} static {}\n", gave(false, name, n)));
            }
            if !varchar2("BLK", n) {
                lines.extend(["    EXEC SQL EXECUTE BEGIN :N := LENGTH(:TV); END;", "    END-EXEC."].map(String::from));
                show(&mut lines, &format!("BLK {n} static"));
                printed.push_str(&format!("BLK {n} static {}\n", gave(false, "BLK", n)));
            }
        }
        lines.extend(["    EXEC SQL ROLLBACK WORK RELEASE END-EXEC.", "    STOP RUN."].map(String::from));
        let source = work.join(format!("t0605-{set}-static.cbl"));
        fs::write(&source, lines.iter().map(|l| format!("       {l}\n")).collect::<String>()).unwrap();
        for java in [false, true] {
            let o = way(&source, &["--precompiler-option", "VARCHAR=YES"], &database, java, None);
            if shown(&o) != ended(&printed) {
                wrong.push(format!("{set} static java {java}:\n{}", shown(&o)));
            }
            clear();
        }
    }
    // A PIC N of more than 16383 characters: what run does, in every pass (NLS_LANG in US7ASCII), and Java's refusal of the first
    // such host variable, H16384, before the statement is sent, at the default level and with `unguaranteed` (no point of the policy).
    let database = work.join("database-US7ASCII.toml");
    let (text, printed) = dynamic(true, &[16384, 32764], &format!("{} long", std::process::id()), &|_, _| false);
    let source = work.join("t0605-national-long.cbl");
    fs::write(&source, text).unwrap();
    let o = way(&source, &[], &database, false, None);
    if shown(&o) != ended(&printed) {
        wrong.push(format!("national 16384 run:\n{}", shown(&o)));
    }
    clear();
    let refusal = "not supported in Java yet: the value of the national bind variable 1 has 16384 UTF-16 code units, more than the 16383 of 32767 \
                   bytes of AL16UTF16, which run sends as an NVARCHAR2 that Oracle refuses (ORA-01460 or ORA-01461), while the JDBC driver sends it \
                   as a LONG, whose result depends on whether Oracle shares the cursor of the statement (T0605)";
    for level in [None, Some("unguaranteed")] {
        let o = way(&source, &[], &database, true, level);
        if !o.stdout.is_empty() || o.status.success() || !String::from_utf8_lossy(&o.stderr).contains(refusal) {
            wrong.push(format!("national 16384 {level:?} in Java:\n{}", shown(&o)));
        }
        if clear() != 0 {
            wrong.push(format!("national 16384 {level:?} in Java: a row was kept"));
        }
    }
    for table in ["CBL_T0605V", "CBL_T0605C", "CBL_T0605L", "CBL_T0605M"] {
        db.execute(&format!("DROP TABLE {table}").as_str().into(), &mut []).unwrap();
    }
    db.commit().unwrap();
    db.disconnect().unwrap();
    assert!(wrong.is_empty(), "{}", wrong.join("\n\n"));
    let _ = fs::remove_dir_all(&work);
}

/// T0623: the size with which a text bind goes to a statement of SQL, not the length of its value, decides how long an expression
/// with it can be: with a bind of more than 4000 bytes Oracle (MAX_STRING_SIZE=STANDARD) gives `:1 || ...` up to 32767 bytes, else
/// 4000, and ORA-01489 for a longer one; a function such as RPAD cuts its result to 4000 bytes without an error. `run` binds a text as
/// a VARCHAR2 of at least 8191 characters, a PIC N as an NVARCHAR2 of as many, also where they are NULL (the size is left to the program,
/// OCI Programmer's Guide 19c, GUID-2A4C92CD), and a CHARF as a CHAR of the size of its host variable (Pro*COBOL Programmer's Guide
/// 10.2, 4-23), for which Oracle counts its characters of the widest of NLS_LANG, each times 3 at a database in AL32UTF8 and 2 at one
/// in JA16SJIS if that is another set. The JDBC driver gives a value of up to 1000 to 2000 characters a bind of at most 4000 bytes, so
/// that Java gave ORA-01489, or a cut text, where `run` stored the row: Java tells the driver the size (`Jdbc.sizeBinds`), and where
/// the text goes as a RAW, at a database in JA16SJIS, it goes in an NVL with an empty text of such a bind (`asBytes`). Measured on Oracle
/// Database Free 23.26.4, in a query, INSERT into a CLOB, INSERT of a host table, RETURNING and a query with a LONG column, whose
/// expressions have names of more than 32 bytes, for which Java needs DESCRIBE_COLUMNS2 (PL/SQL Packages and Types Reference 19,
/// DBMS_SQL, GUID-D78D23FA); each program has texts of its own. A NULL CHARF of a descriptor or an SQLDA has the size of its item.
#[test]
#[ignore = "needs an Oracle database: set COBALTITE_ORACLE, see tools/oracle-test.sh"]
fn the_declared_size_of_a_text_bind_t0623() {
    use cobaltite_description::sql::database::Database;
    let mut databases = vec![("AL32UTF8", std::env::var("COBALTITE_ORACLE").expect("COBALTITE_ORACLE is the connect string of the database"))];
    match std::env::var("COBALTITE_ORACLE_JA16SJIS") {
        Ok(at) => databases.push(("JA16SJIS", at)),
        Err(_) => eprintln!("Skipped: no database in JA16SJIS (COBALTITE_ORACLE_JA16SJIS), see tools/oracle-db.sh"),
    }
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("oracle-t0623-{}", std::process::id()));
    fs::create_dir_all(&work).unwrap();
    let mut open = Vec::new();
    for (_, at) in &databases {
        let mut db = cobaltite_description::sql::Oracle::new(at.clone(), None);
        db.connect("COBALTITE", "COBALTITE", None).unwrap_or_else(|e| panic!("COBALTITE/COBALTITE, which tools/oracle-db.sh makes: {e:?}"));
        for (table, kind) in [("B", "CLOB"), ("L", "LONG")] {
            let _ = db.execute(&format!("DROP TABLE CBL_T0623{table}").as_str().into(), &mut []);
            db.execute(&format!("CREATE TABLE CBL_T0623{table} (X {kind})").as_str().into(), &mut []).unwrap();
        }
        db.execute(&"INSERT INTO CBL_T0623L VALUES ('LONG')".into(), &mut []).unwrap();
        db.commit().unwrap();
        open.push(db);
    }
    struct Case {
        name: String,
        option: &'static str,
        sjis: bool,
        java: bool,
        source: PathBuf,
        database: PathBuf,
        printed: String,
        // What Java refuses before the statement instead, at the default level and with `unguaranteed`.
        refused: Option<&'static str>,
    }
    let mut cases = Vec::new();
    // The character of each NLS_LANG: X'8790' of JA16SJIS is another code of the character of X'81E0', which Java sends as a RAW.
    let characters = [("US7ASCII", "61"), ("UTF8", "61"), ("AL32UTF8", "61"), ("AL32UTF8", "E38182"), ("JA16SJIS", "61"), ("JA16SJIS", "82A0"), ("JA16SJIS", "8790")];
    for (at, connect) in &databases {
        for (set, hex) in characters {
            for picx in ["CHARF", "VARCHAR2", "NATIONAL"] {
                if picx == "NATIONAL" && hex != "82A0" {
                    continue;
                }
                let w = if picx == "NATIONAL" { 1 } else { hex.len() / 2 };
                // A text with codes which Java sends as a RAW has at most 2000 bytes (T0350).
                let raw = *at == "JA16SJIS" && hex == "8790";
                let lengths: std::collections::BTreeSet<usize> =
                    [10, 500, 501, 666, 667, 1000, 1001, 1333, 1334, 2000, 2001, 3998, 4000].iter().map(|n| n / w * w).filter(|&n| n <= 2000 || !raw).collect();
                for java in [false, true] {
                    // The bytes which Oracle has for the bind of a CHARF of `n` bytes.
                    let widest = match set {
                        "AL32UTF8" => 4,
                        "UTF8" => 3,
                        "JA16SJIS" => 2,
                        _ => 1,
                    };
                    let times = if *at == set { 1 } else if *at == "AL32UTF8" { 3 } else { 2 };
                    let long = |n: usize| picx != "CHARF" || n * widest * times > 4000;
                    let mut hosts: Vec<String> = ["01 N PIC S9(9) COMP-5 VALUE 0.", "01 SHOWN PIC -9(9).", "01 CODE PIC -9(9).", "01 STMT PIC X(200).", "01 LTEXT PIC X(10).", "01 NIND PIC S9(4) COMP-5 VALUE -1."].map(String::from).to_vec();
                    let mut statements: Vec<String> = ["    EXEC SQL DECLARE C1 CURSOR FOR S1 END-EXEC."].map(String::from).to_vec();
                    let mut printed = String::new();
                    // Its own text for each execution: that with which RPAD fills has the process, the program and a number. Oracle
                    // shares the cursor of a text run before with a larger bind, whose expressions are then the longer ones too.
                    let mut number = 0;
                    let program = cases.len();
                    let pad = if picx == "NATIONAL" { 2000 } else { 4000 };
                    let mut fill = || {
                        number += 1;
                        format!("RPAD('b', {pad}, 'b{}x{program}x{number}')", std::process::id())
                    };
                    let prepare = |statements: &mut Vec<String>, text: &str| {
                        statements.extend(["    MOVE SPACES TO STMT.".to_string(), "    STRING".to_string()]);
                        statements.extend(text.as_bytes().chunks(40).map(|c| format!("    \"{}\"", String::from_utf8_lossy(c))));
                        statements.extend(["    DELIMITED BY SIZE INTO STMT.".to_string(), "    EXEC SQL PREPARE S1 FROM :STMT END-EXEC.".to_string()]);
                    };
                    for &n in &lengths {
                        let picture = if picx == "NATIONAL" { format!("PIC N({n}) VALUE ALL NX\"3042\".") } else { format!("PIC X({n}) VALUE ALL X\"{hex}\".") };
                        hosts.extend([format!("01 H{n} {picture}"), format!("01 T{n}."), format!("   05 E{n} OCCURS 2 TIMES {picture}")]);
                        let characters = n / w;
                        // A query has the code of its OPEN or of its FETCH, in which `run` gets an error of the row, in CODE already.
                        let mut show = |statements: &mut Vec<String>, name: &str, code: i64, length: usize| {
                            if !["CAT", "PAD", "NUL", "LNG"].contains(&name) {
                                statements.push("    MOVE SQLCODE TO CODE.".to_string());
                            }
                            statements.extend(["    MOVE N TO SHOWN.".to_string(), format!("    DISPLAY \"{name} {n} \" CODE \" \" SHOWN."), "    MOVE 0 TO N.".to_string()]);
                            printed.push_str(&format!("{name} {n} {}{:09}  {length:09}\n", if code < 0 { '-' } else { ' ' }, code.abs()));
                        };
                        let code = if long(n) { 0 } else { -1489 };
                        // A query with `||`, with RPAD of a text of ASCII, with NULL, and one with a LONG column beside it.
                        let queries = [
                            ("CAT", format!("SELECT LENGTH(:1 || {}) FROM DUAL", fill()), "", code, if long(n) { characters + pad } else { 0 }),
                            ("PAD", format!("SELECT LENGTHB(RPAD(:1, 9000, {})) FROM DUAL", fill()), "", 0, if long(n) { 9000 } else { 4000 }),
                            ("NUL", format!("SELECT LENGTH(:1 || {} || 'c') FROM DUAL", fill()), ":NIND", code, if long(n) { pad + 1 } else { 0 }),
                        ];
                        for (name, text, indicator, code, length) in queries {
                            if name == "PAD" && (hex != "61" || picx == "NATIONAL") {
                                continue;
                            }
                            prepare(&mut statements, &text);
                            statements.extend([
                                format!("    EXEC SQL OPEN C1 USING :H{n}{indicator} END-EXEC."),
                                "    MOVE SQLCODE TO CODE. IF SQLCODE = 0".to_string(),
                                "    EXEC SQL FETCH C1 INTO :N END-EXEC MOVE SQLCODE TO CODE".to_string(),
                                "    EXEC SQL CLOSE C1 END-EXEC END-IF.".to_string(),
                            ]);
                            show(&mut statements, name, code, length);
                        }
                        prepare(&mut statements, &format!("SELECT LENGTH(:1 || {}), X FROM CBL_T0623L", fill()));
                        statements.extend([format!("    EXEC SQL OPEN C1 USING :H{n} END-EXEC."), "    MOVE SQLCODE TO CODE. IF SQLCODE = 0".to_string()]);
                        statements.extend(["    EXEC SQL FETCH C1 INTO :N, :LTEXT END-EXEC".to_string(), "    MOVE SQLCODE TO CODE EXEC SQL CLOSE C1 END-EXEC END-IF.".to_string()]);
                        show(&mut statements, "LNG", code, if long(n) { characters + pad } else { 0 });
                        // The INSERT of the first report (T0605), one of a host table, and one with RETURNING.
                        prepare(&mut statements, &format!("INSERT INTO CBL_T0623B VALUES (:1 || {})", fill()));
                        statements.push(format!("    EXEC SQL EXECUTE S1 USING :H{n} END-EXEC."));
                        show(&mut statements, "INS", code, 0);
                        prepare(&mut statements, &format!("INSERT INTO CBL_T0623B VALUES (:1 || {})", fill()));
                        statements.push(format!("    MOVE H{n} TO E{n}(1). MOVE H{n} TO E{n}(2)."));
                        statements.push(format!("    EXEC SQL EXECUTE S1 USING :E{n} END-EXEC."));
                        statements.push("    MOVE SQLERRD(3) TO N.".to_string());
                        show(&mut statements, "TAB", code, if long(n) { 2 } else { 0 });
                        statements.extend([
                            "    EXEC SQL INSERT INTO CBL_T0623B (X)".to_string(),
                            format!("    VALUES (:H{n} ||"),
                            format!("    {})", fill()),
                            "    RETURNING DBMS_LOB.GETLENGTH(X) INTO :N END-EXEC.".to_string(),
                        ]);
                        show(&mut statements, "RET", code, if long(n) { characters + pad } else { 0 });
                    }
                    statements.push("    EXEC SQL ROLLBACK WORK END-EXEC.".to_string());
                    let name = format!("t0623-{at}-{set}-{hex}-{picx}-{}", if java { "java" } else { "run" });
                    let source = work.join(format!("{name}.cbl"));
                    let hosts: Vec<&str> = hosts.iter().map(String::as_str).collect();
                    fs::write(&source, t0535_program("T0623", &hosts, &statements)).unwrap();
                    let database = work.join(format!("{name}.toml"));
                    fs::write(&database, format!("format = 1\nenvironment = {{ NLS_LANG = \"AMERICAN_AMERICA.{set}\", NLS_NCHAR = \"AL16UTF16\" }}\n\n[database]\nkind = \"oracle:23\"\nconnect = \"{connect}\"\nplsql = \"database\"\n")).unwrap();
                    cases.push(Case { name, option: if picx == "VARCHAR2" { "PICX=VARCHAR2" } else { "PICX=CHARF" }, sjis: *at == "JA16SJIS", java, source, database, printed, refused: None });
                }
            }
        }
    }
    // A bind of the size of that of `run` where Java gives the text in another way (T0626): in a statement of SQL inside a block of
    // PL/SQL, where it is a variable of the block, which PL/SQL binds by its value (`CobolDatabase.widened`); and in SQL for a CHARF of
    // 1001 to 2000 bytes which are no UTF-8, at a database in AL32UTF8 with that NLS_LANG, which goes in a CAST to a CHAR of its bytes
    // (`Jdbc.wideChars`). COL is a column which is itself longer than 4000 bytes. More of it: `a_text_bind_in_sql_of_a_block_t0626`. Each option has a program and texts of its own, as a shared cursor could have the larger bind of the other.
    let prepared = |text: &str| -> Vec<String> {
        let mut lines = vec!["    MOVE SPACES TO STMT.".to_string(), "    STRING".to_string()];
        lines.extend(text.as_bytes().chunks(40).map(|c| format!("    \"{}\"", String::from_utf8_lossy(c))));
        lines.extend(["    DELIMITED BY SIZE INTO STMT.".to_string(), "    EXEC SQL PREPARE S1 FROM :STMT END-EXEC.".to_string()]);
        lines
    };
    let config = |name: &str, set: &str, connect: &str| {
        let database = work.join(format!("{name}.toml"));
        fs::write(&database, format!("format = 1\nenvironment = {{ NLS_LANG = \"AMERICAN_AMERICA.{set}\", NLS_NCHAR = \"AL16UTF16\" }}\n\n[database]\nkind = \"oracle:23\"\nconnect = \"{connect}\"\nplsql = \"database\"\n")).unwrap();
        database
    };
    for (at, connect) in &databases {
        for option in ["PICX=VARCHAR2", "PICX=CHARF"] {
            for java in [false, true] {
                let name = format!("t0623-{at}-gaps-{option}-{}", if java { "java" } else { "run" }).replace('=', "-");
                let own = format!("b{}g{}", std::process::id(), cases.len());
                let mut statements: Vec<String> = vec!["    EXEC SQL DECLARE C1 CURSOR FOR S1 END-EXEC.".to_string()];
                let mut texts = vec![
                    ("BIN", format!("BEGIN INSERT INTO CBL_T0623B VALUES (:1 || RPAD('b', 4000, '{own}')); END;"), "H10"),
                    ("BSQ", format!("BEGIN SELECT LENGTHB(RPAD(:2, 9000, '{own}')) INTO :1 FROM DUAL; END;"), "H10, :N"),
                ];
                // A CHARF of 10 bytes is a short bind in `run` too.
                let mut printed = if option == "PICX=CHARF" { "BIN -000001489  000000000\nBSQ  000000000  000004000\n" } else { "BIN  000000000  000000000\nBSQ  000000000  000009000\n" }.to_string();
                if *at == "AL32UTF8" {
                    texts.push(("RAW", format!("INSERT INTO CBL_T0623B VALUES (:1 || RPAD('b', 4000, '{own}'))"), "F1200"));
                    printed.push_str("RAW  000000000  000000000\n");
                }
                for (label, text, using) in texts {
                    statements.extend(prepared(&text));
                    statements.push(format!("    EXEC SQL EXECUTE S1 USING :{using} END-EXEC."));
                    statements.push("    MOVE SQLCODE TO CODE. MOVE N TO SHOWN.".to_string());
                    statements.push(format!("    DISPLAY \"{label} \" CODE \" \" SHOWN."));
                    statements.push("    MOVE 0 TO N.".to_string());
                }
                statements.extend(prepared(&format!("SELECT RPAD(:1, 9000, '{own}') FROM DUAL")));
                statements.extend(
                    [
                        "    EXEC SQL OPEN C1 USING :H10 END-EXEC.",
                        "    MOVE SQLCODE TO CODE. IF SQLCODE = 0",
                        "    EXEC SQL FETCH C1 INTO :LTEXT END-EXEC",
                        "    MOVE SQLCODE TO CODE EXEC SQL CLOSE C1 END-EXEC END-IF.",
                        "    DISPLAY \"COL \" CODE.",
                        "    IF LTEXT(4000:1) = SPACE DISPLAY \"NO 4000\" END-IF.",
                        "    IF LTEXT(4001:1) = SPACE DISPLAY \"NO 4001\" END-IF.",
                        "    IF LTEXT(9000:1) = SPACE DISPLAY \"NO 9000\" END-IF.",
                        "    EXEC SQL ROLLBACK WORK END-EXEC.",
                    ]
                    .map(String::from),
                );
                printed.push_str(if option == "PICX=CHARF" { "COL  000000000\nNO 4001\nNO 9000\n" } else { "COL  000000000\n" });
                let hosts = ["01 N PIC S9(9) COMP-5 VALUE 0.", "01 SHOWN PIC -9(9).", "01 CODE PIC -9(9).", "01 STMT PIC X(200).", "01 LTEXT PIC X(9000).", "01 H10 PIC X(10) VALUE ALL \"a\".", "01 F1200 PIC X(1200) VALUE ALL X\"FF\"."];
                let source = work.join(format!("{name}.cbl"));
                fs::write(&source, t0535_program("T0623", &hosts, &statements)).unwrap();
                let database = config(&name, at, connect);
                cases.push(Case { name, option, sjis: *at == "JA16SJIS", java, source, database, printed, refused: None });
            }
        }
    }
    // A NULL CHARF of a descriptor, ANSI (TYPE 96, LENGTH; Pro*COBOL Programmer's Guide 10.2, Table 11-2 on 11-12) and SQLDA (BNDDVTYP,
    // BNDDVLN, 11-6): the bind has the size of the item, of more than 4000 bytes at both databases for 2500 and at none for 500.
    let bnddsc = [
        "01 BNDDSC.",
        "   05 SQLDNUM PIC S9(9) COMP VALUE 1.",
        "   05 SQLDFND PIC S9(9) COMP VALUE 1.",
        "   05 BNDDVAR OCCURS 1 TIMES.",
        "      10 BNDDV PIC S9(9) COMP.",
        "      10 BNDDFMT PIC S9(9) COMP.",
        "      10 BNDDVLN PIC S9(9) COMP.",
        "      10 BNDDFMTL PIC S9(4) COMP.",
        "      10 BNDDVTYP PIC S9(4) COMP.",
        "      10 BNDDI PIC S9(9) COMP.",
        "      10 BNDDH-VNAME PIC S9(9) COMP.",
        "      10 BNDDH-MAX-VNAMEL PIC S9(4) COMP.",
        "      10 BNDDH-CUR-VNAMEL PIC S9(4) COMP.",
        "      10 BNDDI-VNAME PIC S9(9) COMP.",
        "      10 BNDDI-MAX-VNAMEL PIC S9(4) COMP.",
        "      10 BNDDI-CUR-VNAMEL PIC S9(4) COMP.",
        "      10 BNDDFCLP PIC S9(9) COMP.",
        "      10 BNDDFCRCP PIC S9(9) COMP.",
        "01 BND-DI PIC S9(4) COMP.",
        "01 BND-DH-VNAME PIC X(10).",
        "01 BND-DI-VNAME PIC X(10).",
    ];
    for (at, connect) in &databases {
        for sqlda in [false, true] {
            for java in [false, true] {
                let name = format!("t0623-{at}-null-{}-{}", if sqlda { "sqlda" } else { "ansi" }, if java { "java" } else { "run" });
                let program = cases.len();
                let mut hosts = vec!["01 N PIC S9(9) COMP-5 VALUE 0.", "01 SHOWN PIC -9(9).", "01 CODE PIC -9(9).", "01 STMT PIC X(200).", "01 TYP PIC S9(9) COMP VALUE 96.", "01 LEN PIC S9(9) COMP.", "01 NIND PIC S9(4) COMP VALUE -1.", "01 F500 PIC X(500) VALUE ALL \"a\".", "01 F2500 PIC X(2500) VALUE ALL \"a\"."];
                let mut statements: Vec<String> = Vec::new();
                if sqlda {
                    hosts.extend(bnddsc);
                } else {
                    statements.extend(["    EXEC SQL ALLOCATE DESCRIPTOR 'in' END-EXEC.", "    EXEC SQL SET DESCRIPTOR 'in' COUNT = 1 END-EXEC."].map(String::from));
                }
                let mut printed = String::new();
                for n in [500, 2500] {
                    // `||` and a function: ORA-01489 and a result cut to 4000 bytes with the bind of 500 bytes.
                    let texts = [
                        ("CAT", format!("(:V || RPAD('b', 4000, 'b{}n{program}c{n}') || 'c')", std::process::id()), if n == 500 { (-1489, -1) } else { (0, 4001) }),
                        ("PAD", format!("(RPAD(NVL(:V, 'a'), 9000, 'b{}n{program}p{n}'))", std::process::id()), if n == 500 { (0, 4000) } else { (0, 9000) }),
                    ];
                    for (label, value, (code, length)) in texts {
                        statements.extend(prepared(&format!("INSERT INTO CBL_T0623B VALUES {value}")));
                        if sqlda {
                            statements.extend(
                                [
                                    "    MOVE 1 TO SQLDNUM IN BNDDSC.",
                                    "    MOVE 10 TO BNDDH-MAX-VNAMEL(1) BNDDI-MAX-VNAMEL(1).",
                                    "    MOVE 0 TO BNDDFMTL(1).",
                                    "    MOVE SPACES TO BND-DH-VNAME BND-DI-VNAME.",
                                    "    CALL \"SQLADR\" USING BND-DH-VNAME BNDDH-VNAME(1).",
                                    "    CALL \"SQLADR\" USING BND-DI BNDDI(1).",
                                    "    CALL \"SQLADR\" USING BND-DI-VNAME BNDDI-VNAME(1).",
                                    "    EXEC SQL DESCRIBE BIND VARIABLES FOR S1 INTO BNDDSC",
                                    "    END-EXEC.",
                                    "    MOVE SQLDFND IN BNDDSC TO SQLDNUM IN BNDDSC.",
                                    "    MOVE 96 TO BNDDVTYP(1). MOVE -1 TO BND-DI.",
                                ]
                                .map(String::from),
                            );
                            statements.push(format!("    CALL \"SQLADR\" USING F{n} BNDDV(1)."));
                            statements.push(format!("    MOVE {n} TO BNDDVLN(1)."));
                            statements.push("    EXEC SQL EXECUTE S1 USING DESCRIPTOR BNDDSC END-EXEC.".to_string());
                        } else {
                            statements.push(format!("    MOVE {n} TO LEN."));
                            statements.push("    EXEC SQL SET DESCRIPTOR 'in' VALUE 1 TYPE = :TYP,".to_string());
                            statements.push(format!("      LENGTH = :LEN, DATA = :F{n}, INDICATOR = :NIND END-EXEC."));
                            statements.push("    EXEC SQL EXECUTE S1 USING DESCRIPTOR 'in' END-EXEC.".to_string());
                        }
                        statements.extend(
                            [
                                "    MOVE SQLCODE TO CODE.",
                                "    EXEC SQL SELECT NVL(MAX(DBMS_LOB.GETLENGTH(X)), -1)",
                                "    INTO :N FROM CBL_T0623B END-EXEC.",
                                "    MOVE N TO SHOWN.",
                            ]
                            .map(String::from),
                        );
                        statements.push(format!("    DISPLAY \"{label} {n} \" CODE \" \" SHOWN."));
                        statements.push("    EXEC SQL ROLLBACK WORK END-EXEC.".to_string());
                        let sign = |v: i64| format!("{}{:09}", if v < 0 { '-' } else { ' ' }, v.abs());
                        printed.push_str(&format!("{label} {n} {} {}\n", sign(code), sign(length)));
                    }
                }
                let source = work.join(format!("{name}.cbl"));
                fs::write(&source, t0535_program("T0623", &hosts, &statements)).unwrap();
                let database = config(&name, at, connect);
                let option = if sqlda { "PICX=CHARF" } else { "DYNAMIC=ANSI" };
                cases.push(Case { name, option, sjis: *at == "JA16SJIS", java, source, database, printed, refused: None });
            }
        }
    }
    // A CHARF of more than 2000 bytes which are no UTF-8, with NLS_LANG and the database in AL32UTF8: `run` binds it, Java, whose CAST
    // takes 2000 bytes (CHAR of SQL, T0352), refuses it before the statement.
    for java in [false, true] {
        let (at, connect) = &databases[0];
        let name = format!("t0623-{at}-over-{}", if java { "java" } else { "run" });
        let mut statements = prepared("INSERT INTO CBL_T0623B VALUES (:1)");
        statements.extend(["    EXEC SQL EXECUTE S1 USING :F2001 END-EXEC.", "    MOVE SQLCODE TO CODE. DISPLAY \"OVER \" CODE.", "    EXEC SQL ROLLBACK WORK END-EXEC."].map(String::from));
        let hosts = ["01 CODE PIC -9(9).", "01 STMT PIC X(200).", "01 F2001 PIC X(2001) VALUE ALL X\"FF\"."];
        let source = work.join(format!("{name}.cbl"));
        fs::write(&source, t0535_program("T0623", &hosts, &statements)).unwrap();
        let database = config(&name, at, connect);
        let refused = java.then_some("so is cast to a CHAR to be compared blank-padded, has 2001 bytes, more than the 2000 of a CHAR");
        cases.push(Case { name, option: "PICX=CHARF", sjis: false, java, source, database, printed: "OVER  000000000\n".to_string(), refused });
    }
    let jars = [jdbc::ojdbc(), jdbc::orai18n()];
    let wrong: Vec<String> = parallel::each(&cases, || (), |_, c: &Case| {
        let expected = format!("exit Some(0)\n--- out\nBEFORE\n{}--- errors\n", c.printed);
        if let Some(refusal) = c.refused {
            let mut wrong = Vec::new();
            for level in [None, Some("unguaranteed")] {
                let mut args = vec!["--precompiler-option".to_string(), c.option.to_string()];
                args.extend(level.iter().flat_map(|l| ["--unspecified".to_string(), l.to_string()]));
                let o = java_one_with(&format!("{}-{}", c.name, level.is_some()), &c.source, &args, &c.database, &work, None, &jars[..1]).unwrap_or_else(|e| panic!("{}: {e}", c.name));
                if o.stdout != b"BEFORE\n" || o.status.success() || !String::from_utf8_lossy(&o.stderr).contains(refusal) {
                    wrong.push(format!("{} {level:?}, not {refusal}\n{}", c.name, shown(&o)));
                }
            }
            return wrong;
        }
        let o = if c.java {
            java_one_with(&c.name, &c.source, &["--precompiler-option".to_string(), c.option.to_string()], &c.database, &work, None, if c.sjis { &jars } else { &jars[..1] }).unwrap_or_else(|e| panic!("{}: {e}", c.name))
        } else {
            t0535_way(&c.source, &[c.option], false, None, &c.database, &work)
        };
        let got = shown(&o);
        if got == expected {
            return Vec::new();
        }
        let differ: Vec<String> = expected.lines().zip(got.lines()).filter(|(a, b)| a != b).map(|(a, b)| format!("  {a} | {b}")).collect();
        vec![format!("{}, expected | got:\n{}\n{}", c.name, differ.join("\n"), String::from_utf8_lossy(&o.stderr))]
    })
    .into_iter()
    .flatten()
    .collect();
    let mut kept = 0;
    for mut db in open {
        // Each program rolls back or is refused before its statement.
        kept += db.execute(&"DELETE FROM CBL_T0623B".into(), &mut []).unwrap();
        for table in ["CBL_T0623B", "CBL_T0623L"] {
            db.execute(&format!("DROP TABLE {table}").as_str().into(), &mut []).unwrap();
        }
        db.disconnect().unwrap();
    }
    assert!(wrong.is_empty() && kept == 0, "{kept} rows were kept\n{}", wrong.join("\n\n"));
    let _ = fs::remove_dir_all(&work);
}

/// T0626: the size of a text bind decides how long an expression with it can be in a statement of SQL inside a block of PL/SQL too
/// (OCI Programmer's Guide 19c, GUID-2A4C92CD; `the_declared_size_of_a_text_bind_t0623`): `run` binds the host variable to the block, and
/// the statement gets its size, more than 4000 bytes for a VARCHAR2. Java has each host variable in a local variable of the block
/// (`CobolDatabase.wrapped`), which PL/SQL binds by its value: `||` was ORA-01489 above 4000 bytes, and RPAD and REPLACE cut their result
/// without an error. So Java puts it in `NVL(Qk, :ej)` there, `:ej` an empty text of a bind of 32764 bytes (`CobolDatabase.widened`).
///
/// Each program displays SQLCODE and a length for each form, and `run` and Java have to show the same, at databases in AL32UTF8 and
/// JA16SJIS, with NLS_LANG in each of three sets, for a VARCHAR2, a CHARF of 10, 1500 and 4001 bytes and a PIC N. What `run` shows is
/// pinned for a VARCHAR2:
/// - A dynamic statement gets the size of the bind of `run` by USING (USE), so Java binds the host variable itself there
///   (`CobolDatabase.direct`), and refuses one to which the block may give a value ("given").
/// - A variable of PL/SQL (VAR) and a parameter of a local procedure (PRC) have the size of their value: 4000 bytes in both.
/// - The delimiter of LISTAGG (LAG) stays as it is, and the character of SYS_CONNECT_BY_PATH has to be a constant (PTH), in both.
///
/// Also a CHARF of 1200 bytes which are no UTF-8 in SQL outside of a block, with NLS_LANG and database in AL32UTF8, which Java sends in a
/// CAST to a CHAR: `Jdbc.wideChars`. What Java refuses, before the statement: such a CHARF where no NVL can stand in its place, or
/// compared with its blanks (SQL Language Reference 23, "Blank-Padded and Nonpadded Comparison Semantics"; "NVL" gives a VARCHAR2), and
/// a bind variable in GROUP BY and in the select list of a block.
#[test]
#[ignore = "needs an Oracle database: set COBALTITE_ORACLE, see tools/oracle-test.sh"]
fn a_text_bind_in_sql_of_a_block_t0626() {
    use cobaltite_description::sql::database::Database;
    let mut databases = vec![("AL32UTF8", std::env::var("COBALTITE_ORACLE").expect("COBALTITE_ORACLE is the connect string of the database"))];
    match std::env::var("COBALTITE_ORACLE_JA16SJIS") {
        Ok(at) => databases.push(("JA16SJIS", at)),
        Err(_) => eprintln!("Skipped: no database in JA16SJIS (COBALTITE_ORACLE_JA16SJIS), see tools/oracle-db.sh"),
    }
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("oracle-t0626-{}", std::process::id()));
    fs::create_dir_all(&work).unwrap();
    let mut open = Vec::new();
    for (_, at) in &databases {
        let mut db = cobaltite_description::sql::Oracle::new(at.clone(), None);
        db.connect("COBALTITE", "COBALTITE", None).unwrap_or_else(|e| panic!("COBALTITE/COBALTITE, which tools/oracle-db.sh makes: {e:?}"));
        let _ = db.execute(&"DROP TABLE CBL_T0626B".into(), &mut []);
        db.execute(&"CREATE TABLE CBL_T0626B (X CLOB)".into(), &mut []).unwrap();
        db.commit().unwrap();
        open.push(db);
    }
    // A label, the kinds of host variable for which the form is, its lines, and what `run` shows for a VARCHAR2. {O} is a text of its own
    // for each program and form, as Oracle shares the cursor of a text run before with a larger bind; {L} is LENGTHB, or LENGTH for a PIC N.
    type Form = (&'static str, &'static str, &'static [&'static str], Option<(i64, i64)>);
    let forms: [Form; 17] = [
        ("INS", "VCN", &["BEGIN INSERT INTO CBL_T0626B VALUES (:H ||", "RPAD('b', 4000, '{O}'));", ":N := SQL%ROWCOUNT; END;"], Some((0, 1))),
        ("SEL", "VCN", &["BEGIN SELECT {L}(RPAD(:H, 9000, '{O}'))", "INTO :N FROM DUAL; END;"], Some((0, 9000))),
        ("REP", "VC", &["BEGIN SELECT {L}(REPLACE(:H, 'a',", "RPAD('c', 900, '{O}'))) INTO :N FROM DUAL; END;"], Some((0, 9000))),
        ("TWO", "VC", &["BEGIN SELECT {L}(RPAD(:H, 9000, '{O}'))", "INTO :N FROM DUAL WHERE SUBSTR(:H, 1, 3) = 'aaa'; END;"], Some((0, 9000))),
        ("CHG", "V", &["BEGIN :H := 'zz'; SELECT {L}(:H ||", "RPAD('b', 4000, '{O}')) INTO :N FROM DUAL;", ":H := 'aaaaaaaaaa'; END;"], Some((0, 4002))),
        ("UPP", "VC", &["BEGIN SELECT COUNT(*) INTO :N FROM DUAL", "WHERE UPPER(:H) LIKE 'AAA%'; END;"], Some((0, 1))),
        ("NUL", "VCN", &["BEGIN SELECT {L}(:H:NIND ||", "RPAD('b', 4000, '{O}') || 'c') INTO :N FROM DUAL;", "END;"], Some((0, 4001))),
        ("FOR", "VC", &["BEGIN FOR R IN (SELECT", "{L}(RPAD(:H, 9000, '{O}')) L FROM DUAL)", "LOOP :N := R.L; END LOOP; END;"], Some((0, 9000))),
        ("CUR", "VC", &["DECLARE CURSOR C IS SELECT", "{L}(RPAD(:H, 9000, '{O}')) FROM DUAL;", "BEGIN OPEN C; FETCH C INTO :N; CLOSE C; END;"], Some((0, 9000))),
        ("OPN", "VC", &["BEGIN OPEN :CV FOR SELECT", "{L}(RPAD(:H, 9000, '{O}')) FROM DUAL; END;"], Some((0, 9000))),
        ("PLS", "VC", &["DECLARE T VARCHAR2(32767); BEGIN", "T := RPAD(:H, 9000, '{O}');", ":N := {L}(T); END;"], Some((0, 9000))),
        ("VAR", "VC", &["DECLARE V VARCHAR2(5000) := :H; BEGIN SELECT", "{L}(RPAD(V, 9000, '{O}'))", "INTO :N FROM DUAL; END;"], Some((0, 4000))),
        ("USE", "VCN", &["BEGIN EXECUTE IMMEDIATE", "'SELECT {L}(RPAD(:x, 9000,' ||", "' ''{O}'')) FROM DUAL'", "INTO :N USING :H; END;"], Some((0, 9000))),
        ("PRC", "V", &["DECLARE PROCEDURE P(T VARCHAR2, M OUT NUMBER) IS", "BEGIN SELECT {L}(RPAD(T, 9000, '{O}'))", "INTO M FROM DUAL; END; BEGIN P(:H, :N); END;"], Some((0, 4000))),
        ("ERR", "VCN", &["BEGIN SELECT COUNT(*) INTO :N FROM DUAL;", "SELECT LENGTH(:H || 'x'), 1 X INTO :N", "FROM CBL_T0626_NONE; END;"], None),
        // The delimiter of LISTAGG and the character of SYS_CONNECT_BY_PATH (SQL Language Reference 23), which Java leaves without an NVL.
        ("LAG", "VC", &["BEGIN SELECT {L}(LISTAGG(X, :H)", "WITHIN GROUP (ORDER BY X)) INTO :N FROM (SELECT", "'X' X FROM DUAL UNION ALL SELECT 'Y' FROM DUAL)", "WHERE '{O}' IS NOT NULL; END;"], Some((0, 12))),
        ("PTH", "VC", &["BEGIN SELECT {L}(SYS_CONNECT_BY_PATH(DUMMY, :H))", "INTO :N FROM DUAL WHERE '{O}' IS NOT NULL", "CONNECT BY 1 = 0; END;"], None),
    ];
    struct Case {
        name: String,
        option: &'static str,
        sjis: bool,
        // Of `run` and of Java.
        sources: [PathBuf; 2],
        database: PathBuf,
        // Lines which `run` has to show.
        pinned: Vec<String>,
        // What Java refuses before the statement instead, at the default level and with `unguaranteed`.
        refused: Option<&'static str>,
    }
    let config = |name: &str, set: &str, connect: &str| {
        let database = work.join(format!("{name}.toml"));
        fs::write(&database, format!("format = 1\nenvironment = {{ NLS_LANG = \"AMERICAN_AMERICA.{set}\", NLS_NCHAR = \"AL16UTF16\" }}\n\n[database]\nkind = \"oracle:23\"\nconnect = \"{connect}\"\nplsql = \"database\"\n")).unwrap();
        database
    };
    let mut cases = Vec::new();
    // `statements(own)`: those of the program with its own text for RPAD.
    let mut add = |name: String, option: &'static str, sjis: bool, database: PathBuf, hosts: &[String], statements: &dyn Fn(&str) -> Vec<String>, pinned: Vec<String>, refused| {
        let number = cases.len();
        let sources = ["r", "j"].map(|way| {
            let source = work.join(format!("{name}-{way}.cbl"));
            let hosts: Vec<&str> = hosts.iter().map(String::as_str).collect();
            fs::write(&source, t0535_program("T0626", &hosts, &statements(&format!("b{}{way}{number:03}", std::process::id())))).unwrap();
            source
        });
        cases.push(Case { name, option, sjis, sources, database, pinned, refused });
    };
    let line = |label: &str, code: i64, n: i64| format!("{label} {}{:09}  {n:09}", if code < 0 { '-' } else { ' ' }, code.abs());
    let show = |statements: &mut Vec<String>, label: &str| {
        statements.push("    MOVE SQLCODE TO CODE. MOVE N TO SHOWN.".to_string());
        statements.push(format!("    DISPLAY \"{label} \" CODE \" \" SHOWN."));
    };
    let common = ["01 N PIC S9(9) COMP-5 VALUE 0.", "01 SHOWN PIC -9(9).", "01 CODE PIC -9(9).", "01 NIND PIC S9(4) COMP-5 VALUE -1.", "01 CV SQL-CURSOR."].map(String::from);
    for (at, connect) in &databases {
        for set in ["US7ASCII", "AL32UTF8", "JA16SJIS"] {
            for (kind, n) in [('V', 10), ('C', 10), ('C', 1500), ('C', 4001), ('N', 10)] {
                let name = format!("t0626-{at}-{set}-{kind}{n}");
                let mut hosts = common.to_vec();
                hosts.push(if kind == 'N' { format!("01 H PIC N({n}) VALUE ALL NX\"3042\".") } else { format!("01 H PIC X({n}) VALUE ALL \"a\".") });
                let here: Vec<&Form> = forms.iter().filter(|(_, kinds, ..)| kinds.contains(kind)).collect();
                let statements = |own: &str| {
                    let mut statements = vec!["    EXEC SQL ALLOCATE :CV END-EXEC.".to_string()];
                    for (label, _, lines, _) in &here {
                        statements.push("    MOVE 0 TO N. MOVE SPACES TO SQLERRMC.".to_string());
                        statements.push("    EXEC SQL EXECUTE".to_string());
                        statements.extend(lines.iter().map(|l| format!("    {}", l.replace("{O}", &format!("{own}{label}")).replace("{L}", if kind == 'N' { "LENGTH" } else { "LENGTHB" }))));
                        statements.push("    END-EXEC.".to_string());
                        if *label == "OPN" {
                            statements.push("    IF SQLCODE = 0 EXEC SQL FETCH :CV INTO :N END-EXEC.".to_string());
                        }
                        show(&mut statements, label);
                        if *label == "ERR" {
                            statements.push("    DISPLAY SQLERRMC.".to_string());
                        }
                    }
                    statements.push("    EXEC SQL ROLLBACK WORK END-EXEC.".to_string());
                    statements
                };
                let pinned = here.iter().filter(|_| kind == 'V').filter_map(|(label, _, _, shows)| shows.map(|(code, n)| line(label, code, n))).collect();
                add(name.clone(), if kind == 'V' { "PICX=VARCHAR2" } else { "PICX=CHARF" }, *at == "JA16SJIS", config(&name, set, connect), &hosts, &statements, pinned, None);
            }
        }
    }
    // The CHARF of 1200 bytes X'FF' in SQL, and what Java refuses.
    let (at, connect) = &databases[0];
    let mut hosts = common.to_vec();
    hosts.extend(["01 F PIC X(1200) VALUE ALL X\"FF\".", "01 H PIC X(10) VALUE ALL \"a\".", "01 T PIC X(20)."].map(String::from));
    // How long Oracle makes a text of bytes which are no UTF-8 is not pinned: PAD and TRM have to be the same in both.
    let raw: [(&str, &[&str], Option<(i64, i64)>); 4] = [
        ("CAT", &["INSERT INTO CBL_T0626B VALUES", "(:F || RPAD('b', 4000, '{O}'))"], Some((0, 0))),
        ("PAD", &["SELECT LENGTHB(RPAD(:F, 9000, '{O}'))", "INTO :N FROM DUAL"], None),
        ("TRM", &["SELECT LENGTHB(RPAD(TRIM(:F), 9000, '{O}'))", "INTO :N FROM DUAL"], None),
        ("CMP", &["SELECT COUNT(*) INTO :N FROM DUAL", "WHERE DUMMY = :F OR DUMMY || 'x' = 'Xx'"], Some((0, 1))),
    ];
    let statement = |statements: &mut Vec<String>, label: &str, lines: &[&str], own: &str| {
        statements.push("    MOVE 0 TO N.".to_string());
        statements.push("    EXEC SQL".to_string());
        statements.extend(lines.iter().map(|l| format!("    {}", l.replace("{O}", &format!("{own}{label}")))));
        statements.push("    END-EXEC.".to_string());
        show(statements, label);
    };
    let name = format!("t0626-{at}-raw");
    let statements = |own: &str| {
        let mut statements = Vec::new();
        for (label, lines, _) in raw {
            statement(&mut statements, label, lines, own);
        }
        statements.push("    EXEC SQL ROLLBACK WORK END-EXEC.".to_string());
        statements
    };
    add(name.clone(), "PICX=CHARF", false, config(&name, at, connect), &hosts, &statements, raw.iter().filter_map(|(label, _, shows)| shows.map(|(code, n)| line(label, code, n))).collect(), None);
    let refused: [(&str, &str, &[&str], &str); 4] = [
        ("given", "PICX=VARCHAR2", &["EXECUTE BEGIN :H := 'b'; EXECUTE IMMEDIATE", "'SELECT LENGTHB(RPAD(:x, 9000)) FROM DUAL'", "INTO :N USING :H; END;"], "in USING of a dynamic statement in a block of PL/SQL which may give it a value"),
        ("within", "PICX=CHARF", &["SELECT LENGTHB(RPAD(UPPER(:F), 9000, '{O}'))", "INTO :N FROM DUAL"], "inside an expression which makes a longer text (|| or a function such as RPAD) other than as its operand"),
        ("compared", "PICX=CHARF", &["SELECT COUNT(*) INTO :N FROM DUAL", "WHERE DUMMY = :F || 'x'"], "or compared with it: Oracle sizes that text by the bind"),
        ("group", "PICX=VARCHAR2", &["EXECUTE BEGIN SELECT :H || DUMMY, COUNT(*)", "INTO :T, :N FROM DUAL GROUP BY :H || DUMMY; END;"], "in GROUP BY, or in ORDER BY with DISTINCT, and elsewhere in a statement of SQL of a block of PL/SQL"),
    ];
    for (what, option, lines, refusal) in refused {
        let name = format!("t0626-{at}-{what}");
        let statements = |own: &str| {
            let mut statements = Vec::new();
            statement(&mut statements, "REF", lines, own);
            statements
        };
        add(name.clone(), option, false, config(&name, at, connect), &hosts, &statements, Vec::new(), Some(refusal));
    }
    let jars = [jdbc::ojdbc(), jdbc::orai18n()];
    let wrong: Vec<String> = parallel::each(&cases, || (), |_, c: &Case| {
        let mut wrong = Vec::new();
        let run = t0535_way(&c.sources[0], &[c.option], false, None, &c.database, &work);
        let ran = shown(&run);
        for line in c.pinned.iter().map(String::as_str).chain(["BEFORE"]) {
            if !ran.lines().any(|l| l == line) {
                wrong.push(format!("{}, run does not show {line}\n{ran}", c.name));
            }
        }
        if !run.status.success() {
            wrong.push(format!("{}, run\n{ran}", c.name));
        }
        let java = |level: Option<&str>| {
            let mut args = vec!["--precompiler-option".to_string(), c.option.to_string()];
            args.extend(level.iter().flat_map(|l| ["--unspecified".to_string(), l.to_string()]));
            java_one_with(&format!("{}-{}", c.name, level.is_some()), &c.sources[1], &args, &c.database, &work, None, if c.sjis { &jars } else { &jars[..1] }).unwrap_or_else(|e| panic!("{}: {e}", c.name))
        };
        if let Some(refusal) = c.refused {
            for level in [None, Some("unguaranteed")] {
                let o = java(level);
                if o.stdout != b"BEFORE\n" || o.status.success() || !String::from_utf8_lossy(&o.stderr).contains(refusal) {
                    wrong.push(format!("{} {level:?}, not {refusal}\n{}", c.name, shown(&o)));
                }
            }
            return wrong;
        }
        let got = shown(&java(None));
        if got != ran {
            let differ: Vec<String> = ran.lines().zip(got.lines()).filter(|(a, b)| a != b).map(|(a, b)| format!("  {a} | {b}")).collect();
            wrong.push(format!("{}, run | Java:\n{}\n{got}", c.name, differ.join("\n")));
        }
        wrong
    })
    .into_iter()
    .flatten()
    .collect();
    for mut db in open {
        db.execute(&"DROP TABLE CBL_T0626B".into(), &mut []).unwrap();
        db.disconnect().unwrap();
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n\n"));
    let _ = fs::remove_dir_all(&work);
}

/// T0626: PL/SQL has each bind variable of a statement of SQL in a block as `:B1 `, and counts the column of ORA-06550 in that text, where the
/// error is in SQL ("PL/SQL: ORA-"), not in PL/SQL ("PLS-"): measured in `run` with Oracle Database Free 23.26.4. Java, whose block has other
/// variables, gives the same columns (`CobolDatabase.Wrapped.sqlColumn`). The columns are those of the text which `run` sends, `:1` for `:N`.
#[test]
#[ignore = "needs an Oracle database: set COBALTITE_ORACLE, see tools/oracle-test.sh"]
fn the_column_of_an_error_in_sql_of_a_block_t0626() {
    let at = std::env::var("COBALTITE_ORACLE").expect("COBALTITE_ORACLE is the connect string of the database");
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("oracle-t0626-columns-{}", std::process::id()));
    fs::create_dir_all(&work).unwrap();
    let database = work.join("database.toml");
    fs::write(&database, format!("format = 1\nenvironment = {{ NLS_LANG = \"AMERICAN_AMERICA.AL32UTF8\" }}\n\n[database]\nkind = \"oracle:23\"\nconnect = \"{at}\"\nplsql = \"database\"\n")).unwrap();
    let mut data: Vec<String> = (1..=10).map(|i| format!("01 N{i} PIC S9(9) COMP-5 VALUE 0.")).collect();
    data.extend(["01 N PIC S9(9) COMP-5 VALUE 0.".to_string(), "01 H PIC X(10) VALUE \"a\".".to_string()]);
    let data: Vec<&str> = data.iter().map(String::as_str).collect();
    // The block, where CBL_NO26 is in the text which `run` sends, and the column of the error.
    let blocks: [(&[&str], usize, usize); 9] = [
        (&["BEGIN SELECT 1 INTO :N FROM CBL_NO26; END;"], 29, 31),
        (&["BEGIN SELECT LENGTH(:H||:H||:H) INTO :N", "FROM CBL_NO26; END;"], 46, 54),
        (&["BEGIN SELECT LENGTH('x' || 'x') INTO :N", "FROM CBL_NO26; END;"], 46, 48),
        (&["BEGIN SELECT COUNT(*) INTO :N FROM DUAL;", "SELECT LENGTH(:H || 'x'), 1 X INTO :N", "FROM CBL_NO26; END;"], 85, 89),
        (&["BEGIN SELECT :N1,:N2,:N3,:N4,:N5,:N6,:N7,", ":N8,:N9,:N10 INTO :N FROM CBL_NO26; END;"], 60, 82),
        (&["BEGIN IF :N = 1 THEN SELECT 1 INTO :N", "FROM CBL_NO26; END IF; END;"], 44, 46),
        (&["BEGIN FOR R IN (SELECT :H X FROM CBL_NO26)", "LOOP NULL; END LOOP; END;"], 34, 36),
        (&["BEGIN UPDATE CBL_NO26 SET DUMMY = :H; END;"], 14, 14),
        (&["BEGIN SELECT 1 INTO :N FROM DUAL;", ":N := CBL_NO26; END;"], 41, 41),
    ];
    let cases: Vec<(usize, PathBuf)> = blocks
        .iter()
        .enumerate()
        .map(|(i, (lines, ..))| {
            let mut statements = vec!["    EXEC SQL EXECUTE".to_string()];
            statements.extend(lines.iter().map(|l| format!("    {l}")));
            statements.extend(["    END-EXEC.", "    DISPLAY SQLERRMC(1:32)."].map(String::from));
            let source = work.join(format!("t0626-column-{i}.cbl"));
            fs::write(&source, t0535_program("T0626", &data, &statements)).unwrap();
            (i, source)
        })
        .collect();
    let wrong: Vec<String> = parallel::each(&cases, || (), |_, (i, source)| {
        let (lines, there, column) = blocks[*i];
        let mut marks: Vec<String> = Vec::new();
        let sent = lines.join(" ").split(':').enumerate().map(|(p, part)| {
            let name: String = part.chars().take_while(|c| c.is_ascii_alphanumeric()).collect();
            if p == 0 || name.is_empty() {
                return if p == 0 { part.to_string() } else { format!(":{part}") };
            }
            let at = marks.iter().position(|m| *m == name).unwrap_or_else(|| { marks.push(name.clone()); marks.len() - 1 });
            format!(":{}{}", at + 1, &part[name.len()..])
        }).collect::<String>();
        let mut wrong = Vec::new();
        if sent.find("CBL_NO26").map(|at| at + 1) != Some(there) {
            wrong.push(format!("{i}: CBL_NO26 is not at {there} of {sent}"));
        }
        let args = ["--precompiler-option".to_string(), "PICX=VARCHAR2".to_string()];
        for (way, o) in [
            ("run", t0535_way(source, &["PICX=VARCHAR2"], false, None, &database, &work)),
            ("java", java_one_with(&format!("column-{i}"), source, &args, &database, &work, None, &[jdbc::ojdbc()]).unwrap_or_else(|e| panic!("{i}: {e}"))),
        ] {
            if !String::from_utf8_lossy(&o.stdout).starts_with(&format!("BEFORE\nORA-06550: line 1, column {column}:")) {
                wrong.push(format!("{i} {way}, not {column}:\n{}", shown(&o)));
            }
        }
        wrong
    })
    .into_iter()
    .flatten()
    .collect();
    assert!(wrong.is_empty(), "{}", wrong.join("\n\n"));
    let _ = fs::remove_dir_all(&work);
}

/// The tables of FROM with a host variable in them give the rows of the database, in `run` and in Java: LATERAL, CROSS APPLY, OUTER
/// APPLY and NATURAL JOIN after a name (table_reference::= and join_clause::= of SELECT, SQL Language Reference 26, pages 48 to 53
/// of chapter 19), TABLE (...), PIVOT, VALUES (23) and XMLTABLE; a query which begins with WITH in parentheses, and MATCH_RECOGNIZE
/// (with_clause and row_pattern_clause, pages 60 to 64 of the same chapter).
#[test]
#[ignore = "needs an Oracle database: set COBALTITE_ORACLE, see tools/oracle-test.sh"]
fn tables_of_from_with_host_variables_with_the_database() {
    queries_with_the_database("from", &[
        (&["SELECT V.B INTO :N", "FROM (SELECT 2 A FROM DUAL) T,", "LATERAL (SELECT T.A * :K B FROM DUAL) V"], 6),
        (&["SELECT V.B INTO :N", "FROM (SELECT 2 A FROM DUAL) T CROSS APPLY", "(SELECT T.A * :K B FROM DUAL) V"], 6),
        (&["SELECT NVL(V.B, -1) INTO :N", "FROM (SELECT 2 A FROM DUAL) T OUTER APPLY", "(SELECT 5 B FROM DUAL WHERE T.A = :K) V"], -1),
        (&["SELECT T.A * U.B INTO :N", "FROM (SELECT 1 J, 5 A FROM DUAL) T NATURAL JOIN", "(SELECT 1 J, :K B FROM DUAL) U"], 15),
        (&["SELECT NVL(U.B, -2) INTO :N", "FROM (SELECT 1 J FROM DUAL) T NATURAL LEFT JOIN", "(SELECT :K J, 5 B FROM DUAL) U"], -2),
        (&["SELECT SUM(V.COLUMN_VALUE) INTO :N", "FROM TABLE(SYS.ODCINUMBERLIST(1, :K, 3)) V"], 7),
        (&["SELECT A_S INTO :N", "FROM (SELECT 1 C, :K B FROM DUAL)", "PIVOT (SUM(B) AS S FOR C IN (1 AS A))"], 3),
        (&["SELECT SUM(V.A * V.B) INTO :N", "FROM (VALUES (1, :K), (2, 5)) V (A, B)"], 13),
        (&["SELECT X.B + :K INTO :N", "FROM XMLTABLE('/a/b' PASSING XMLTYPE(:H)", "COLUMNS B NUMBER PATH '.') X"], 7),
        (&["SELECT V.B INTO :N", "FROM (WITH Q AS (SELECT :K A FROM DUAL)", "SELECT A * 2 B FROM Q WHERE A = :K) V"], 6),
        (&["SELECT COUNT(*) INTO :N FROM DUAL WHERE 3 IN", "(WITH Q AS (SELECT :K A FROM DUAL)", "SELECT A FROM Q)"], 1),
        // The rows 1 to 6: those from the third on are the match.
        (&["SELECT M.C INTO :N", "FROM (SELECT LEVEL A FROM DUAL", "CONNECT BY LEVEL <= 6)", "MATCH_RECOGNIZE (ORDER BY A", "MEASURES COUNT(X.*) AS C", "PATTERN (X+) DEFINE X AS X.A >= :K) M"], 4),
        (&["SELECT M.C INTO :N", "FROM (SELECT LEVEL A FROM DUAL", "CONNECT BY LEVEL <= 6)", "MATCH_RECOGNIZE (ORDER BY A", "MEASURES FINAL LAST(X.A) AS C", "PATTERN (S X?? X) DEFINE", "X AS X.A > PREV(X.A), S AS S.A = :K) M"], 4),
        // A brace and no question mark: in Java the driver takes {2,3} in the escape too, of which A.4.4 tells for ? only.
        (&["SELECT M.C INTO :N", "FROM (SELECT LEVEL A FROM DUAL", "CONNECT BY LEVEL <= 6)", "MATCH_RECOGNIZE (ORDER BY A", "MEASURES FINAL LAST(X.A) AS C", "PATTERN (S X{2,3}) DEFINE", "X AS X.A > PREV(X.A), S AS S.A = :K) M"], 6),
        // A host variable in MEASURES, which the list of what a pattern measure expression can contain does not have (SQL Language
        // Reference 26, page 107 of chapter 19): what the database answers.
        (&["SELECT M.C INTO :N", "FROM (SELECT LEVEL A FROM DUAL", "CONNECT BY LEVEL <= 6)", "MATCH_RECOGNIZE (ORDER BY A", "MEASURES LAST(X.A) + :K AS C", "PATTERN (X+) DEFINE X AS X.A >= 3) M"], 9),
    ]);
}

/// The conditions of SQL whose operands are expressions with a host variable, against the database, in `run` and in Java: the diagrams
/// of chapter 6 of the SQL Language Reference 26 (null_condition, page 21; floating_point_condition, page 8; IS_JSON_condition,
/// page 24; member_condition, page 13; like_condition, page 15; between_condition, page 37; in_condition, page 39;
/// group_comparison_condition, page 7) and boolean_test_condition (page 43 of chapter 5). K is 3, H is <a><b>4</b></a>.
#[test]
#[ignore = "needs an Oracle database: set COBALTITE_ORACLE, see tools/oracle-test.sh"]
fn conditions_of_expressions_with_host_variables_with_the_database() {
    const FROM: &str = "SELECT COUNT(*) INTO :N FROM DUAL WHERE";
    queries_with_the_database("conditions", &[
        (&[FROM, "NULL || :K IS NULL"], 0),
        (&[FROM, "(NULL || :K) IS NOT NULL"], 1),
        (&[FROM, "NULLIF(:K, 3) + :K IS NULL AND 1 = 1"], 1),
        (&[FROM, "CASE WHEN 4 = :K THEN 1 END IS NULL"], 1),
        (&[FROM, "NOT (4 = :K OR :K - 1 IS NULL)"], 1),
        (&[FROM, "TO_BINARY_DOUBLE(:K) / 0 IS INFINITE"], 1),
        (&[FROM, "TO_BINARY_DOUBLE(:K) * 2 IS NAN"], 0),
        (&[FROM, "'[' || :K || ']' IS JSON"], 1),
        (&[FROM, "'[' || :K IS JSON"], 0),
        (&[FROM, "'A' || :K MEMBER OF", "SYS.DBMS_DEBUG_VC2COLL('A3')"], 1),
        (&[FROM, "'A' || :K || '%' LIKE '%' || :K || '!%'", "ESCAPE SUBSTR('!?', :K - 2, 1)"], 1),
        (&[FROM, "NOT 5 BETWEEN :K AND :K + 1"], 1),
        (&[FROM, "(1 + :K) * 2 NOT BETWEEN 9 - :K AND 9"], 0),
        (&[FROM, "2 * :K IN (:K, :K + 3)"], 1),
        (&[FROM, "(1, 1 + :K) IN ((:K, 1), (1, 4))"], 1),
        (&[FROM, "(1, 4) = ANY ((:K, 1), (1, :K + 1))"], 1),
        // With one expression on the left the database has ORA-63813, though the diagram has it.
        (&[FROM, "(:K - 1, 1) IN (VALUES (:K, 1), (2, 1))"], 1),
        (&[FROM, "(3 = :K) IS NOT TRUE"], 0),
        (&[FROM, "REGEXP_LIKE('B' || :K, '^b' || :K, 'i')"], 1),
        (&[FROM, "SUBSTR(:H, 1, 3) || 'x' LIKE '<a>_'"], 1),
        (&[FROM, "SUBSTR(:H, 1, 3) COLLATE BINARY_CI LIKE '<A>'"], 1),
        (&[FROM, "('B' || :K) COLLATE BINARY_CI IN ('b3', :H)"], 1),
        (&[FROM, "('B' || :K) COLLATE BINARY_CI BETWEEN 'B3' AND 'b' || :K"], 1),
        (&["SELECT COUNT(*) INTO :N FROM SYS.DUAL WHERE", "SYS.DUAL.DUMMY || :K LIKE 'X%' AND", "SYS.DUAL.DUMMY IN ('X', :H)"], 1),
    ]);
}

/// Runs each query, as its lines and the number which it gives in N, with the database, in `run` and in Java: K is 3, and H has XML.
fn queries_with_the_database(what: &str, queries: &[(&[&str], i32)]) {
    let at = std::env::var("COBALTITE_ORACLE").expect("COBALTITE_ORACLE is the connect string of the database");
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("oracle-{what}-{}", std::process::id()));
    fs::create_dir_all(&work).unwrap();
    let database = work.join("database.toml");
    fs::write(&database, format!("format = 1\nenvironment = {{ NLS_LANG = \"AMERICAN_AMERICA.AL32UTF8\" }}\n\n[database]\nkind = \"oracle:23\"\nconnect = \"{at}\"\nplsql = \"database\"\n")).unwrap();
    // N is a number which no query gives, so that a statement which fails shows.
    let data = ["01 K PIC S9(9) COMP-5 VALUE 3.", "01 N PIC S9(9) COMP-5 VALUE -99.", "01 E PIC -(5)9.", "01 H PIC X(15) VALUE \"<a><b>4</b></a>\"."];
    let cases: Vec<(usize, PathBuf)> = queries
        .iter()
        .enumerate()
        .map(|(i, (lines, _))| {
            let mut statements = vec!["    EXEC SQL".to_string()];
            statements.extend(lines.iter().map(|l| format!("    {l}")));
            statements.extend(["    END-EXEC.", "    MOVE N TO E.", "    DISPLAY E."].map(String::from));
            let source = work.join(format!("{what}-{i}.cbl"));
            fs::write(&source, t0535_program("QUERY", &data, &statements)).unwrap();
            (i, source)
        })
        .collect();
    let wrong: Vec<String> = parallel::each(&cases, || (), |_, (i, source)| {
        let expected = format!("BEFORE\n{:>6}\n", queries[*i].1);
        let mut wrong = Vec::new();
        for (way, o) in [
            ("run", t0535_way(source, &[], false, None, &database, &work)),
            ("java", java_one_with(&format!("{what}-{i}"), source, &[], &database, &work, None, &[jdbc::ojdbc()]).unwrap_or_else(|e| panic!("{i}: {e}"))),
        ] {
            if String::from_utf8_lossy(&o.stdout) != expected {
                wrong.push(format!("{i} {way}, not {expected}{}", shown(&o)));
            }
        }
        wrong
    })
    .into_iter()
    .flatten()
    .collect();
    assert!(wrong.is_empty(), "{}", wrong.join("\n\n"));
    let _ = fs::remove_dir_all(&work);
}

/// T0659, T0570: a block gives a host variable a value longer than its item, reads it back, and gives it another. Pro*COBOL does
/// not bind it with the size of the item, for which Oracle gives ORA-06502 (cobaltite-description,
/// `a_raw_bind_of_a_block_t0526`): "Pro*COBOL no longer returns ORA-6502 with PL/SQL bind (9905110)" (Release Notes 12.1 to 23,
/// "Bugs Fixed in Pro*COBOL Release 12.1"), and "PL/SQL does not raise an exception when a truncated string value is assigned to a
/// host variable", whose indicator gets the original length (Programmer's Guide 26, 6.1.3.2). So the block reads the whole value, and
/// the host variable gets the last one: a PIC X with PICX=VARCHAR2 given, given again, and read and given (IN OUT), a VARCHAR
/// whose length field is the declared length (6-1), an element of a host table (6-10), a RAW, a PIC X of 30000 bytes at 24573,
/// 24574 and 30000, and Kanji (X'8ABF' of JA16SJIS) cut to whole characters.
///
/// Through `run` and a compiled program, each with the database and with the interpreter of PL/SQL beside it, and in Java with the
/// database (the interpreter is not in Java), with NLS_LANG in JA16SJIS and AL32UTF8 at both databases: all print the same.
#[test]
#[ignore = "needs an Oracle database: set COBALTITE_ORACLE, see tools/oracle-test.sh"]
fn a_longer_value_read_back_in_a_block_6_1_3_2() {
    let mut databases = vec![("AL32UTF8", std::env::var("COBALTITE_ORACLE").expect("COBALTITE_ORACLE is the connect string of the database"))];
    match std::env::var("COBALTITE_ORACLE_JA16SJIS") {
        Ok(at) => databases.push(("JA16SJIS", at)),
        Err(_) => eprintln!("Skipped: no database in JA16SJIS (COBALTITE_ORACLE_JA16SJIS), see tools/oracle-db.sh"),
    }
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("oracle-t0659-{}", std::process::id()));
    fs::create_dir_all(&work).unwrap();
    let data = [
        "01 TXT PIC X(4) VALUE \"ab\".",
        "01 TI PIC S9(4) COMP-5 VALUE 0.",
        "01 N PIC S9(9) COMP-5 VALUE 0.",
        "01 VC.",
        "   49 VC-LEN PIC S9(4) COMP-5 VALUE 4.",
        "   49 VC-ARR PIC X(4) VALUE \"abcd\".",
        "01 TT PIC X(4) OCCURS 2 VALUE \"zz\".",
        "01 RW PIC X(4) VALUE \"0000\".",
        "    EXEC SQL VAR RW IS RAW(4) END-EXEC.",
        "01 BIG PIC X(30000) VALUE \"q\".",
        "01 KJ PIC X(5) VALUE SPACES.",
    ];
    let shown_line = |tag: &str, item: &str| vec!["    MOVE SQLCODE TO CODE.".to_string(), format!("    DISPLAY \"{tag} [\" {item} \"] \" TI \" \" N CODE.")];
    let block = |lines: &[&str]| {
        let mut all = vec!["    EXEC SQL EXECUTE BEGIN".to_string()];
        all.extend(lines.iter().map(|l| format!("      {l}")));
        all.push("    END; END-EXEC.".to_string());
        all
    };
    let mut statements = Vec::new();
    // Given a longer value at the end: cut, with its length in the indicator.
    statements.extend(block(&[":TXT:TI := 'abcdefg'; :N := LENGTHB(:TXT:TI);"]));
    statements.extend(shown_line("LONGER", "TXT"));
    // Given a longer one, then one which fits.
    statements.extend(block(&[":TXT:TI := 'abcdefgh'; :N := LENGTHB(:TXT:TI);", ":TXT:TI := 'xy';"]));
    statements.extend(shown_line("SHORTER", "TXT"));
    // Read and given.
    statements.extend(block(&[":TXT:TI := :TXT:TI || '1234'; :N := LENGTHB(:TXT:TI);"]));
    statements.extend(shown_line("INOUT", "TXT"));
    statements.push("    MOVE 0 TO TI.".to_string());
    statements.extend(block(&[":VC := 'abcdefghi'; :N := LENGTHB(:VC); :VC := 'wxyz';"]));
    statements.extend(shown_line("VARCHAR", "VC-ARR"));
    statements.extend(block(&[":TT(1) := 'abcdefghij'; :N := LENGTHB(:TT(1));", ":TT(1) := 'uv'; :TT(2) := :TT(1) || 'w';"]));
    statements.extend(shown_line("TABLE", "TT(1) TT(2)"));
    statements.extend(block(&[":RW := HEXTORAW('3132333435');", ":N := UTL_RAW.LENGTH(:RW);", ":RW := HEXTORAW('36373839');"]));
    statements.extend(shown_line("RAW", "RW"));
    for n in [24573, 24574, 30000] {
        statements.extend(block(&[&format!(":BIG := RPAD('a', {n}, 'b'); :N := LENGTHB(:BIG);")]));
        statements.extend(shown_line("BIG", &format!("BIG({}:2)", n - 1)));
    }
    // Three characters of UNISTR are cut to those which fit the 5 bytes: two in JA16SJIS, one in AL32UTF8.
    statements.extend(block(&[":KJ:TI := UNISTR('\\6F22\\6F22\\6F22');", ":N := LENGTH(:KJ:TI);"]));
    statements.extend(["    IF KJ = X\"8ABF8ABF20\" OR X\"E6BCA22020\"".to_string(), "      DISPLAY \"KANJI \" TI \" \" N.".to_string()]);
    let mut hosts = vec!["01 CODE PIC -9(9)."];
    hosts.extend(data);
    let source = work.join("t0659.cbl");
    fs::write(&source, t0535_program("T0659", &hosts, &statements)).unwrap();
    let options = ["--precompiler-option", "PICX=VARCHAR2", "--precompiler-option", "VARCHAR=YES"].map(String::from);
    let program = work.join("t0659");
    let compiled = cobaltite().args(["compile", "--dialect", "ibm", "--sql", "oracle"]).args(native::options().unwrap_or_else(|why| panic!("{why}"))).args(&options).arg(&source).arg("-o").arg(&program).output().unwrap();
    assert!(compiled.status.success(), "{}", shown(&compiled));
    let mut wrong = Vec::new();
    for (at, connect) in &databases {
        for set in ["JA16SJIS", "AL32UTF8"] {
            let printed = format!(
                "BEFORE\nLONGER [abcd] 00007 0000000007 000000000\nSHORTER [xy  ] 00000 0000000008 000000000\nINOUT [xy12] 00006 0000000006 000000000\n\
                 VARCHAR [wxyz] 00000 0000000009 000000000\nTABLE [uv  uvw ] 00000 0000000010 000000000\nRAW [6789] 00000 0000000005 000000000\n\
                 BIG [bb] 00000 0000024573 000000000\nBIG [bb] 00000 0000024574 000000000\nBIG [bb] 00000 0000030000 000000000\nKANJI {} 0000000003\n",
                if set == "JA16SJIS" { "00006" } else { "00009" }
            );
            for plsql in ["database", "interpreter"] {
                let database = work.join(format!("{at}-{set}-{plsql}.toml"));
                fs::write(&database, format!("format = 1\nenvironment = {{ NLS_LANG = \"AMERICAN_AMERICA.{set}\" }}\n\n[database]\nkind = \"oracle:23\"\nconnect = \"{connect}\"\nplsql = \"{plsql}\"\n")).unwrap();
                let run = cobaltite().args(["run", "--dialect", "ibm", "--sql", "oracle"]).args(&options).arg("--input").arg(&database).arg(&source).current_dir(&work).output().unwrap();
                let executed = Command::new(&program).env("COBALTITE_INPUT", &database).current_dir(&work).output().unwrap();
                let mut ways = vec![("run", run), ("compiled", executed)];
                if plsql == "database" {
                    let jars = [jdbc::ojdbc(), jdbc::orai18n()];
                    ways.push(("Java", java_one_with(&format!("t0659-{at}-{set}"), &source, &options, &database, &work, None, &jars).unwrap()));
                }
                for (how, o) in ways {
                    if !o.status.success() || String::from_utf8_lossy(&o.stdout) != printed {
                        wrong.push(format!("{at} {set} {plsql} {how}, not:\n{printed}{}", shown(&o)));
                    }
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n\n"));
    let _ = fs::remove_dir_all(&work);
}

/// T0570: at the ends of the 32767 bytes of a VARCHAR2 of PL/SQL (OCI Programmer's Guide 19c, GUID-2A4C92CD), with NLS_LANG in the set
/// of the database, AL32UTF8. A PIC X(32767) with PICX=VARCHAR2 gets all its bytes, "the number of bytes specified for the output host
/// variable" (Pro*COBOL Developer's Guide 26, 4.1.2.20), in run, a compiled program and Java, and by the interpreter as by the database (T0908). A PIC X of 40000 bytes full
/// of text is a LONG for Oracle: with `plsql = "interpreter"` run and a compiled program refuse the block before it runs, and the
/// example of docs/using/input/interpreters.md, `plsql = "database"`, runs it (Java refuses it there, as not supported yet).
#[test]
#[ignore = "needs an Oracle database: set COBALTITE_ORACLE, see tools/oracle-test.sh"]
fn a_text_at_the_most_of_a_varchar2_of_plsql_guid_2a4c92cd() {
    let connect = std::env::var("COBALTITE_ORACLE").expect("COBALTITE_ORACLE is the connect string of the database");
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("oracle-t0570-{}", std::process::id()));
    fs::create_dir_all(&work).unwrap();
    let options = ["--precompiler-option", "PICX=VARCHAR2"].map(String::from);
    let hosts = ["01 CODE PIC -9(9).", "01 N PIC S9(9) COMP-5 VALUE 0.", "01 BIG PIC X(32767) VALUE \"q\".", "01 LNG PIC X(40000) VALUE ALL \"a\"."];
    let mut most = Vec::new();
    for n in [32764, 32765, 32767] {
        most.extend([format!("    EXEC SQL EXECUTE BEGIN :BIG := RPAD('a', {n}, 'b');"), "    END; END-EXEC.".into(), "    MOVE SQLCODE TO CODE.".into(), "    DISPLAY BIG(32763:5) \"|\" CODE.".into()]);
    }
    let long = ["    EXEC SQL EXECUTE BEGIN", "      IF :LNG IS NULL THEN :N := 1; ELSE :N := 2; END IF;", "    END; END-EXEC.", "    DISPLAY N."].map(String::from).to_vec();
    let mut wrong = Vec::new();
    for (name, statements) in [("most", most), ("long", long)] {
        let source = work.join(format!("{name}.cbl"));
        fs::write(&source, t0535_program("T0570", &hosts, &statements)).unwrap();
        let program = work.join(name);
        let compiled = cobaltite().args(["compile", "--dialect", "ibm", "--sql", "oracle"]).args(native::options().unwrap_or_else(|why| panic!("{why}"))).args(&options).arg(&source).arg("-o").arg(&program).output().unwrap();
        assert!(compiled.status.success(), "{}", shown(&compiled));
        for plsql in ["database", "interpreter"] {
            let database = work.join(format!("{name}-{plsql}.toml"));
            fs::write(&database, format!("format = 1\nenvironment = {{ NLS_LANG = \"AMERICAN_AMERICA.AL32UTF8\" }}\n\n[database]\nkind = \"oracle:23\"\nconnect = \"{connect}\"\nplsql = \"{plsql}\"\n")).unwrap();
            let run = cobaltite().args(["run", "--dialect", "ibm", "--sql", "oracle"]).args(&options).arg("--input").arg(&database).arg(&source).current_dir(&work).output().unwrap();
            let executed = Command::new(&program).env("COBALTITE_INPUT", &database).current_dir(&work).output().unwrap();
            let mut ways = vec![("run", run), ("compiled", executed)];
            if plsql == "database" {
                ways.push(("Java", java_one_with(&format!("t0570-{name}"), &source, &options, &database, &work, None, &[jdbc::ojdbc(), jdbc::orai18n()]).unwrap()));
            }
            for (how, o) in ways {
                // What it prints, and why it ends, where the block is refused.
                let (printed, refused) = match (name, plsql, how) {
                    ("most", ..) => ("BEFORE\nbb   |000000000\nbbb  |000000000\nbbbbb|000000000\n", None),
                    (_, "database", "run" | "compiled") => ("BEFORE\n0000000002\n", None),
                    (_, _, "Java") => ("BEFORE\n", Some("32767 bytes")),
                    _ => ("BEFORE\n", Some("not supported yet in PL/SQL: the value of the text bind variable 1 of a block of PL/SQL or CALL has 40000 bytes")),
                };
                let as_expected = o.status.success() == refused.is_none() && refused.is_none_or(|why| String::from_utf8_lossy(&o.stderr).contains(why));
                if !as_expected || String::from_utf8_lossy(&o.stdout).replace("| ", "|") != printed {
                    wrong.push(format!("{name} {plsql} {how}, not:\n{printed}{refused:?}\n{}", shown(&o)));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n\n"));
    let _ = fs::remove_dir_all(&work);
}

/// T0571: a block of PL/SQL or CALL can give a PIC X with PICX=VARCHAR2 a value up to its declared length, also where the value which
/// goes in is shorter: on output Oracle gives the bytes of the host variable, and only a value longer than its declared length is cut
/// (Pro*COBOL Programmer's Guide 10.2, VARCHAR2 on 4-7 and 4-8), while on input its trailing blanks do not go (4-23). So the bind has
/// the declared length, at most the 32767 bytes of a VARCHAR2 of PL/SQL. With the bind of the value, 8191 characters of NLS_LANG for a
/// short one, 9000 bytes came back cut (USQ056) where NLS_LANG is not the set of the database, and 20000 bytes of JA16SJIS were
/// ORA-06502 where it is. A VARCHAR has the length which its length field has before the block, which "you must initialize" to "the
/// declared (maximum) length" (6-1, 6-2, 6-8): with that it gets the whole value too; with a shorter one and a value longer than the bind,
/// USQ056 (`a_text_bind_cut_usq056_with_the_database_t0506`) or, in the set of the database, ORA-06502
/// (`a_text_bind_of_32764_bytes_in_the_same_set_in_java_t0534`); with one out of its range,
/// `a_length_field_out_of_range_before_a_block_t0571`. What CALL ... INTO of a function gives is no matter of the bind:
/// at most 4000 bytes, ORA-06502 for one more with any host variable (measured on Oracle Database Free 23.26.4, MAX_STRING_SIZE=STANDARD),
/// which the 8191 characters of a short bind always hold, for a VARCHAR too. A PIC X which EXEC SQL VAR makes a VARCHAR2 or STRING, which have no length field (4-7), has the declared length
/// whatever PICX is.
///
/// At databases in AL32UTF8 and JA16SJIS, with texts of one, two (X'82A0' of JA16SJIS) and three bytes: the bytes which come back, a DATE
/// into such a bind (PLS-00382 for a bind of more than 32767 bytes), CALL of a procedure and of a function with INTO, and the point
/// USQ056 at the end of the larger bind, 32767 bytes, at the default level and with `measured`. Run
/// and Java alike.
#[test]
#[ignore = "needs an Oracle database: set COBALTITE_ORACLE, see tools/oracle-test.sh"]
fn a_text_bind_of_a_block_has_the_declared_length_t0571() {
    use cobaltite_description::sql::database::Database;
    let mut databases = vec![("AL32UTF8", std::env::var("COBALTITE_ORACLE").expect("COBALTITE_ORACLE is the connect string of the database"))];
    match std::env::var("COBALTITE_ORACLE_JA16SJIS") {
        Ok(at) => databases.push(("JA16SJIS", at)),
        Err(_) => eprintln!("Skipped: no database in JA16SJIS (COBALTITE_ORACLE_JA16SJIS), see tools/oracle-db.sh"),
    }
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("oracle-t0571-{}", std::process::id()));
    fs::create_dir_all(&work).unwrap();
    let mut db = cobaltite_description::sql::Oracle::new(databases[0].1.clone(), None);
    db.connect("COBALTITE", "COBALTITE", None).unwrap_or_else(|e| panic!("COBALTITE/COBALTITE, which tools/oracle-db.sh makes: {e:?}"));
    db.execute(&"CREATE OR REPLACE PROCEDURE CBL_T0571P(T IN OUT VARCHAR2) AS BEGIN T := RPAD(T, 9000, 'b'); END;".into(), &mut []).unwrap();
    db.execute(&"CREATE OR REPLACE FUNCTION CBL_T0571F(N NUMBER) RETURN VARCHAR2 AS BEGIN RETURN RPAD('a', N, 'b'); END;".into(), &mut []).unwrap();
    struct Case {
        name: String,
        option: &'static str,
        sjis: bool,
        source: PathBuf,
        database: PathBuf,
        // What the program displays after BEFORE, with `measured` where `point` is some.
        printed: String,
        // The bytes in the message of USQ056, which refuses the block at the default level.
        point: Option<usize>,
    }
    let mut cases = Vec::new();
    // The database, NLS_LANG, the character, the bytes of the host variable, what gives it a value, the bytes which come back, and the point.
    let given = [
        ("AL32UTF8", "US7ASCII", "61", 20000, "block 9000", 9000, None),
        ("AL32UTF8", "US7ASCII", "61", 20000, "block 20000", 20000, None),
        ("AL32UTF8", "US7ASCII", "61", 40000, "block 32766", 32766, None),
        ("AL32UTF8", "US7ASCII", "61", 32767, "block 32767", 32767, Some(32767)),
        ("AL32UTF8", "JA16SJIS", "82A0", 20000, "block 10000", 20000, None),
        ("AL32UTF8", "JA16SJIS", "61", 32767, "block 32767", 32767, Some(32767)),
        ("JA16SJIS", "JA16SJIS", "82A0", 32767, "block 16383", 32766, None),
        ("JA16SJIS", "JA16SJIS", "61", 32767, "block 32767", 32767, None),
        ("JA16SJIS", "AL32UTF8", "61", 32767, "block 32767", 32767, Some(32767)),
        ("AL32UTF8", "AL32UTF8", "E38182", 20000, "block 6666", 19998, None),
        ("JA16SJIS", "JA16SJIS", "61", 20000, "block 20000", 20000, None),
        ("JA16SJIS", "JA16SJIS", "82A0", 20000, "block 10000", 20000, None),
        ("JA16SJIS", "US7ASCII", "61", 20000, "block 20000", 20000, None),
        ("JA16SJIS", "AL32UTF8", "E38182", 20000, "block 6666", 19998, None),
        ("AL32UTF8", "US7ASCII", "61", 20000, "date", 9, None),
        ("AL32UTF8", "JA16SJIS", "61", 40000, "date", 9, None),
        ("JA16SJIS", "JA16SJIS", "61", 40000, "date", 9, None),
        ("AL32UTF8", "US7ASCII", "61", 20000, "call", 9000, None),
        ("AL32UTF8", "US7ASCII", "61", 20000, "function 4000", 4000, None),
        ("AL32UTF8", "US7ASCII", "61", 20000, "function 4001", 1, None),
        ("AL32UTF8", "US7ASCII", "61", 9000, "varchar", 9000, None),
        ("AL32UTF8", "JA16SJIS", "61", 20000, "varchar", 20000, None),
        ("JA16SJIS", "JA16SJIS", "61", 20000, "varchar", 20000, None),
        // CALL ... INTO a VARCHAR whose length field is the declared length (6-16; a shorter one is USQ096, T0634).
        ("AL32UTF8", "US7ASCII", "61", 20000, "into 4000", 4000, None),
        ("AL32UTF8", "US7ASCII", "61", 20000, "into 4001", 0, None),
        ("AL32UTF8", "US7ASCII", "61", 20000, "var 9000 VARCHAR2", 9000, None),
        // With the LOW-VALUE right behind the text of STRING (4-7).
        ("AL32UTF8", "US7ASCII", "61", 20000, "var 9000 STRING(20000)", 9001, None),
        ("JA16SJIS", "JA16SJIS", "82A0", 20000, "var 10000 VARCHAR2", 20000, None),
        ("JA16SJIS", "JA16SJIS", "82A0", 20000, "var 9500 STRING(20000)", 19001, None),
    ];
    for (i, &(at, set, hex, size, how, back, point)) in given.iter().enumerate() {
        let Some((_, connect)) = databases.iter().find(|(d, _)| *d == at) else { continue };
        let characters = how.split(' ').nth(1).unwrap_or("");
        let statement: Vec<String> = match how.split(' ').next().unwrap() {
            "date" => vec!["    EXEC SQL EXECUTE BEGIN :TXT := SYSDATE; END; END-EXEC.".to_string()],
            "call" => vec!["    EXEC SQL CALL CBL_T0571P(:TXT) END-EXEC.".to_string()],
            "function" => vec![format!("    EXEC SQL CALL CBL_T0571F({characters}) INTO :TXT END-EXEC.")],
            "into" => vec!["    MOVE LENGTH OF TXT-ARR TO TXT-LEN.".to_string(), format!("    EXEC SQL CALL CBL_T0571F({characters}) INTO :TXT END-EXEC.")],
            "varchar" => vec!["    MOVE LENGTH OF TXT-ARR TO TXT-LEN.".to_string(), "    EXEC SQL EXECUTE BEGIN".to_string(), format!("    :TXT := RPAD('a', {size}, 'b'); END;"), "    END-EXEC.".to_string()],
            _ => {
                vec!["    EXEC SQL EXECUTE BEGIN".to_string(), format!("    :TXT := REPLACE(RPAD('a', {characters}, 'a'), 'a',"), "    SUBSTR(:TXT, 1, 1)); END;".to_string(), "    END-EXEC.".to_string()]
            }
        };
        let is_varchar = how == "varchar" || how.starts_with("into");
        let var = how.strip_prefix("var ").map(|v| v.split_once(' ').unwrap().1);
        let (data, field) = if is_varchar {
            // The program sets the length field to the declared length before a block (6-8).
            (vec!["01 TXT.".to_string(), "   49 TXT-LEN PIC S9(4) COMP-5.".to_string(), format!("   49 TXT-ARR PIC X({size}) VALUE SPACES.")], "TXT-ARR")
        } else {
            let mut data = vec![format!("01 TXT PIC X({size}) VALUE X\"{hex}\".")];
            data.extend(var.map(|v| format!("    EXEC SQL VAR TXT IS {v} END-EXEC.")));
            (data, "TXT")
        };
        let mut hosts = vec!["01 K PIC 9(9) VALUE 0.".to_string(), "01 CODE PIC -9(9).".to_string()];
        hosts.extend(data);
        let mut statements = statement;
        statements.extend(["    MOVE SQLCODE TO CODE.".to_string(), format!("    INSPECT {field} TALLYING K"), "      FOR CHARACTERS BEFORE INITIAL SPACE.".to_string(), "    DISPLAY \"GIVEN \" CODE \" \" K.".to_string()]);
        let name = format!("t0571-{i}-{at}-{set}-{}", how.replace([' ', '(', ')'], "-"));
        let source = work.join(format!("{name}.cbl"));
        let hosts: Vec<&str> = hosts.iter().map(String::as_str).collect();
        fs::write(&source, t0535_program("T0571", &hosts, &statements)).unwrap();
        let database = work.join(format!("{name}.toml"));
        fs::write(&database, format!("format = 1\nenvironment = {{ NLS_LANG = \"AMERICAN_AMERICA.{set}\" }}\n\n[database]\nkind = \"oracle:23\"\nconnect = \"{connect}\"\nplsql = \"database\"\n")).unwrap();
        let option = match var {
            _ if is_varchar => "VARCHAR=YES",
            Some(_) => "PICX=CHARF",
            None => "PICX=VARCHAR2",
        };
        cases.push(Case { name, option, sjis: at == "JA16SJIS", source, database, printed: format!("BEFORE\nGIVEN {} {back:09}\n", if characters == "4001" { "-000006502" } else { " 000000000" }), point });
    }
    let jars = [jdbc::ojdbc(), jdbc::orai18n()];
    let wrong: Vec<String> = parallel::each(&cases, || (), |_, c: &Case| {
        let mut wrong = Vec::new();
        for java in [false, true] {
            let way = |level: Option<&str>| {
                if !java {
                    return t0535_way(&c.source, &[c.option], false, level, &c.database, &work);
                }
                let mut args = vec!["--precompiler-option".to_string(), c.option.to_string()];
                args.extend(level.iter().flat_map(|l| ["--unspecified".to_string(), l.to_string()]));
                java_one_with(&format!("{}-{}", c.name, level.is_some()), &c.source, &args, &c.database, &work, None, if c.sjis { &jars } else { &jars[..1] }).unwrap_or_else(|e| panic!("{}: {e}", c.name))
            };
            let o = way(None);
            let errors = String::from_utf8_lossy(&o.stderr).into_owned();
            let right = match c.point {
                None => shown(&o) == format!("exit Some(0)\n--- out\n{}--- errors\n", c.printed),
                Some(n) => o.stdout == b"BEFORE\n" && !o.status.success() && errors.contains(&format!("a value which came back with {n} bytes")) && errors.contains("USQ056 unspecified.sql.block-text-bind-cut"),
            };
            if !right {
                wrong.push(format!("{} java {java}, not {} with the point {:?}:\n{}", c.name, c.printed, c.point, shown(&o)));
            }
            if c.point.is_some() {
                let o = way(Some("USQ056=measured"));
                if String::from_utf8_lossy(&o.stdout) != c.printed || !o.status.success() || !String::from_utf8_lossy(&o.stderr).contains("USQ056") {
                    wrong.push(format!("{} java {java} measured, not {}:\n{}", c.name, c.printed, shown(&o)));
                }
            }
        }
        wrong
    })
    .into_iter()
    .flatten()
    .collect();
    db.execute(&"DROP PROCEDURE CBL_T0571P".into(), &mut []).unwrap();
    db.execute(&"DROP FUNCTION CBL_T0571F".into(), &mut []).unwrap();
    db.disconnect().unwrap();
    assert!(wrong.is_empty(), "{}", wrong.join("\n\n"));
    let _ = fs::remove_dir_all(&work);
}

/// The point USQ096 with the database (T0634): a static or dynamic block of PL/SQL, or CALL, also with INTO, gives a VARCHAR three
/// Japanese characters, 6 bytes in JA16SJIS, where its length field was 5 before (Pro*COBOL Programmer's Guide 19c, 6.1.2,
/// GUID-9F511045; 6.4.3, GUID-823348E3; 10.2, 6-1, 6-8, 6-16). Refused by default, whole with the warning at `unguaranteed`, and
/// with 6 in the length field no point. Run and Java alike.
#[test]
#[ignore = "needs an Oracle database: set COBALTITE_ORACLE, see tools/oracle-test.sh"]
fn a_varchar_with_a_short_length_field_usq096_t0634() {
    use cobaltite_description::sql::database::Database;
    let at = std::env::var("COBALTITE_ORACLE").expect("COBALTITE_ORACLE is the connect string of the database");
    let mut db = cobaltite_description::sql::Oracle::new(at.clone(), None);
    db.connect("COBALTITE", "COBALTITE", None).unwrap_or_else(|e| panic!("COBALTITE/COBALTITE, which tools/oracle-db.sh makes: {e:?}"));
    db.execute(&"CREATE OR REPLACE PROCEDURE CBL_T0634P(T IN OUT VARCHAR2) AS BEGIN T := UNISTR('\\3042\\3044\\3046'); END;".into(), &mut []).unwrap();
    db.execute(&"CREATE OR REPLACE FUNCTION CBL_T0634F RETURN VARCHAR2 AS BEGIN RETURN UNISTR('\\3042\\3044\\3046'); END;".into(), &mut []).unwrap();
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("oracle-t0634-{}", std::process::id()));
    fs::create_dir_all(&work).unwrap();
    let database = work.join("database.toml");
    fs::write(&database, format!("format = 1\nenvironment = {{ NLS_LANG = \"JAPANESE_JAPAN.JA16SJIS\" }}\n\n[database]\nkind = \"oracle:23\"\nconnect = \"{at}\"\nplsql = \"database\"\n")).unwrap();
    let data = ["01 TXT.", "   49 TXT-LEN PIC S9(4) COMP-5.", "   49 TXT-ARR PIC X(20) VALUE SPACES.", "01 Q PIC X(40).", "01 K PIC 9(4)."];
    let mut wrong = Vec::new();
    for how in ["block", "dynamic", "call", "into"] {
        for before in [5, 6] {
            let mut statements = vec![format!("    MOVE {before} TO TXT-LEN.")];
            statements.extend(match how {
                "block" => vec!["    EXEC SQL EXECUTE BEGIN CBL_T0634P(:TXT); END; END-EXEC."],
                "dynamic" => vec![
                    "    MOVE \"BEGIN CBL_T0634P(:A); END;\" TO Q.",
                    "    EXEC SQL PREPARE S FROM :Q END-EXEC.",
                    "    EXEC SQL EXECUTE S USING :TXT END-EXEC.",
                ],
                "call" => vec!["    EXEC SQL CALL CBL_T0634P(:TXT) END-EXEC."],
                _ => vec!["    EXEC SQL CALL CBL_T0634F() INTO :TXT END-EXEC."],
            }.into_iter().map(String::from));
            statements.extend(["    MOVE TXT-LEN TO K.", "    DISPLAY \"GIVEN \" SQLCODE \" \" K."].map(String::from));
            let source = work.join(format!("t0634-{how}-{before}.cbl"));
            fs::write(&source, t0535_program("T0634", &data, &statements)).unwrap();
            for java in [false, true] {
                let o = t0535_way(&source, &["VARCHAR=YES"], java, None, &database, &work);
                let (out, errors) = (String::from_utf8_lossy(&o.stdout).into_owned(), String::from_utf8_lossy(&o.stderr).into_owned());
                let given = out.starts_with("BEFORE\nGIVEN ") && out.ends_with(" 0006\n") && o.status.success();
                let right = match before {
                    6 => given && errors.is_empty(),
                    _ => out == "BEFORE\n" && !o.status.success() && errors.contains("whose length field was 5 before it, a value of 6 bytes") && errors.contains("USQ096 unspecified.sql.block-varchar-short-length"),
                };
                if !right {
                    wrong.push(format!("{how} {before} java {java}:\n{}", shown(&o)));
                }
                if before == 6 {
                    continue;
                }
                let o = t0535_way(&source, &["VARCHAR=YES"], java, Some("USQ096=unguaranteed"), &database, &work);
                let out = String::from_utf8_lossy(&o.stdout).into_owned();
                if !out.starts_with("BEFORE\nGIVEN ") || !out.ends_with(" 0006\n") || !o.status.success() || !String::from_utf8_lossy(&o.stderr).contains("USQ096") {
                    wrong.push(format!("{how} {before} java {java} unguaranteed:\n{}", shown(&o)));
                }
            }
        }
    }
    db.execute(&"DROP PROCEDURE CBL_T0634P".into(), &mut []).unwrap();
    db.execute(&"DROP FUNCTION CBL_T0634F".into(), &mut []).unwrap();
    db.disconnect().unwrap();
    assert!(wrong.is_empty(), "{}", wrong.join("\n\n"));
    let _ = fs::remove_dir_all(&work);
}

/// T0526: host variables of EXEC SQL VAR ... IS RAW, LONG RAW, VARRAW and LONG VARRAW IN, OUT and IN OUT of a static and a dynamic
/// block of PL/SQL and of CALL, also INTO, go as a RAW and get the bytes back (Pro*COBOL Programmer's Guide 10.2, Table 4-9 on 4-31;
/// 23, 4.1.2.15, 4.1.2.22; CALL 10.2, 6-16), at a database in AL32UTF8 and at one in JA16SJIS, with run and in Java. The bytes are
/// X'82A0FF00', which are no text of either set. Before T0526 a block was refused, and CALL gave the hexadecimal characters.
///
/// What the block gives and the host variable does not hold as it is, is refused before any host variable gets a value, at the default
/// level and, where it is a point, at `unguaranteed`:
/// - more bytes than it has: the guide tells only of a text that it is cut "with no exception" (26, 6.1.3.2, 6.5.2); no point;
/// - fewer than a fixed RAW has: USQ070, which no level accepts;
/// - fewer than the data of a VARRAW: USQ078; Java refuses it, run marks the rest as not known;
/// - more than the length field of a VARRAW was before: USQ096, whole at `unguaranteed`;
/// - in Java alone a LONG RAW of more than 32767 bytes, before the block is sent.
///
/// A VARRAW whose length field is less than its data, as an argument of a procedure: with an IN parameter it keeps all of its data, also
/// with a length of 0; with IN OUT its rest is USQ078. The direction is asked before the block runs (`raw_reads` of to_database.rs), by
/// compiling it only (PL/SQL Packages and Types Reference 19, GUID-9723D6EA), in a block with a host table too (`table_reads`). Java asks it for
/// each argument of CALL which has a value (`parametersOfCall`).
#[test]
#[ignore = "needs an Oracle database: set COBALTITE_ORACLE, see tools/oracle-test.sh"]
fn a_raw_in_a_block_or_call_t0526() {
    use cobaltite_description::sql::database::Database;
    let mut databases = vec![("AL32UTF8", std::env::var("COBALTITE_ORACLE").expect("COBALTITE_ORACLE is the connect string of the database"))];
    match std::env::var("COBALTITE_ORACLE_JA16SJIS") {
        Ok(at) => databases.push(("JA16SJIS", at)),
        Err(_) => eprintln!("Skipped: no database in JA16SJIS (COBALTITE_ORACLE_JA16SJIS), see tools/oracle-db.sh"),
    }
    let jars = [jdbc::ojdbc(), jdbc::orai18n()];
    let mut wrong = Vec::new();
    for (set, at) in databases {
        let mut db = cobaltite_description::sql::Oracle::new(at.clone(), None);
        db.connect("COBALTITE", "COBALTITE", None).unwrap_or_else(|e| panic!("COBALTITE/COBALTITE, which tools/oracle-db.sh makes: {e:?}"));
        // It gives the first `N` bytes of X'82A0FF0001', and the bytes which it got the other way round.
        db.execute(&"CREATE OR REPLACE PROCEDURE CBL_T0526P(A IN OUT RAW, B OUT RAW, N NUMBER) AS BEGIN A := UTL_RAW.REVERSE(A); B := UTL_RAW.SUBSTR(HEXTORAW('82A0FF0001'), 1, N); END;".into(), &mut []).unwrap();
        db.execute(&"CREATE OR REPLACE FUNCTION CBL_T0526F(N NUMBER) RETURN RAW AS BEGIN RETURN UTL_RAW.SUBSTR(HEXTORAW('82A0FF0001'), 1, N); END;".into(), &mut []).unwrap();
        let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("oracle-t0526-{set}-{}", std::process::id()));
        fs::create_dir_all(&work).unwrap();
        let database = work.join("database.toml");
        fs::write(&database, format!("format = 1\nenvironment = {{ NLS_LANG = \"AMERICAN_AMERICA.{set}\" }}\n\n[database]\nkind = \"oracle:23\"\nconnect = \"{at}\"\nplsql = \"database\"\n")).unwrap();
        let ways = |source: &Path, java: bool, level: Option<&str>| -> Output {
            if !java {
                return t0535_way(source, &[], false, level, &database, &work);
            }
            let args: Vec<String> = level.iter().flat_map(|l| ["--unspecified".to_string(), l.to_string()]).collect();
            let name = format!("{}-{}", source.file_stem().unwrap().to_string_lossy(), level.map_or("default".to_string(), |l| l.replace('=', "-")));
            java_one_with(&name, source, &args, &database, &work, None, if set == "JA16SJIS" { &jars } else { &jars[..1] }).unwrap_or_else(|e| panic!("{name}: {e}"))
        };
        let ways = &ways;
        let mut jobs: Vec<Job> = Vec::new();
        // The host variable which gets the value: its declaration, the length field before the statement, and how its data are named.
        let kinds: [(&str, &[&str], &str, &str); 4] = [
            ("raw", &["01 V PIC X(4) VALUE ALL \"*\".", "    EXEC SQL VAR V IS RAW(4) END-EXEC."], "", "V"),
            ("longraw", &["01 V PIC X(4) VALUE ALL \"*\".", "    EXEC SQL VAR V IS LONG RAW(4) END-EXEC."], "", "V"),
            ("varraw", &["01 V.", "   05 V-LEN PIC S9(4) COMP.", "   05 V-ARR PIC X(4) VALUE ALL \"*\".", "    EXEC SQL VAR V IS VARRAW(4) END-EXEC."], "V-LEN", "V-ARR"),
            ("longvarraw", &["01 V.", "   05 V-LEN PIC S9(9) COMP.", "   05 V-ARR PIC X(4) VALUE ALL \"*\".", "    EXEC SQL VAR V IS LONG VARRAW(4) END-EXEC."], "V-LEN", "V-ARR"),
        ];
        for (kind, declared, length, name) in kinds {
            for how in ["block", "dynamic", "call", "into"] {
                // The bytes given, and the length field before the statement.
                for (n, before) in [(4, 4), (5, 4), (2, 4), (4, 3)] {
                    // CALL ... INTO of more bytes is cut as a column is (`cut_refused`), which is no matter of T0526.
                    if (length.is_empty() && before == 3) || (how == "into" && n == 5) {
                        continue;
                    }
                    let mut data = vec!["01 G PIC X(3) VALUE X\"0082A0\".", "    EXEC SQL VAR G IS RAW(3) END-EXEC.", "01 N PIC S9(9) COMP-5.", "01 Q PIC X(60)."];
                    data.extend(declared);
                    let mut statements = vec![format!("    MOVE {n} TO N.")];
                    if !length.is_empty() {
                        statements.push(format!("    MOVE {before} TO {length}."));
                    }
                    statements.extend(match how {
                        "block" => vec!["    EXEC SQL EXECUTE BEGIN CBL_T0526P(:G, :V, :N); END;", "    END-EXEC."],
                        "dynamic" => vec![
                            "    MOVE \"BEGIN CBL_T0526P(:A, :B, :C); END;\" TO Q.",
                            "    EXEC SQL PREPARE S FROM :Q END-EXEC.",
                            "    EXEC SQL EXECUTE S USING :G, :V, :N END-EXEC.",
                        ],
                        "call" if n == 5 => vec!["    EXEC SQL CALL CBL_T0526P(:G, :V, 5) END-EXEC."],
                        "call" if n == 2 => vec!["    EXEC SQL CALL CBL_T0526P(:G, :V, 2) END-EXEC."],
                        "call" => vec!["    EXEC SQL CALL CBL_T0526P(:G, :V, 4) END-EXEC."],
                        _ if n == 2 => vec!["    EXEC SQL CALL CBL_T0526F(2) INTO :V END-EXEC."],
                        _ => vec!["    EXEC SQL CALL CBL_T0526F(4) INTO :V END-EXEC."],
                    }.into_iter().map(String::from));
                    statements.push("    IF SQLCODE NOT = 0 DISPLAY SQLERRMC.".to_string());
                    if how != "into" {
                        statements.push("    IF G NOT = X\"A08200\" DISPLAY \"G\".".to_string());
                    }
                    statements.push(format!("    IF {name} = X\"82A0FF00\" DISPLAY \"BYTES\"."));
                    if !length.is_empty() {
                        statements.push(format!("    IF {length} = 4 DISPLAY \"FOUR\"."));
                    }
                    let source = work.join(format!("t0526-{set}-{kind}-{how}-{n}-{before}.cbl"));
                    fs::write(&source, t0535_program("T0526", &data, &statements)).unwrap();
                    let whole = if length.is_empty() { "BEFORE\nBYTES\n" } else { "BEFORE\nBYTES\nFOUR\n" };
                    // What the message has, and whether `unguaranteed` accepts it.
                    let refusal = match (n, before) {
                        (5, _) => Some(("which has 4 bytes: the Pro*COBOL Programmer's Guide (26, 6.1.3.2", false)),
                        (2, _) if length.is_empty() => Some(("USQ070 unspecified.sql.raw-shorter-than-fixed-raw", false)),
                        (2, _) => Some(("USQ078 unspecified.sql.varraw-rest", false)),
                        (4, 3) => Some(("USQ096 unspecified.sql.block-varchar-short-length", true)),
                        _ => None,
                    };
                    for java in [false, true] {
                        for level in [None, Some("unguaranteed")] {
                            if refusal.is_none() && level.is_some() {
                                continue;
                            }
                            let source = source.clone();
                            jobs.push(Box::new(move || {
                                let o = ways(&source, java, level);
                                let (out, errors) = (String::from_utf8_lossy(&o.stdout).into_owned(), String::from_utf8_lossy(&o.stderr).into_owned());
                                let right = match refusal {
                                    None => o.status.success() && out == whole && errors.is_empty(),
                                    Some((why, true)) if level.is_some() => o.status.success() && out == whole && errors.contains(why),
                                    Some((why, _)) => !o.status.success() && out == "BEFORE\n" && errors.contains(why),
                                };
                                (!right).then(|| format!("{set} {kind} {how} {n} bytes, {before} before, java {java} {level:?}:\n{}", shown(&o)))
                            }));
                        }
                    }
                }
            }
        }
        // A short VARRAW as an IN and as an IN OUT argument.
        db.execute(&"CREATE OR REPLACE PROCEDURE CBL_T0526R(A IN RAW, B OUT NUMBER) AS BEGIN B := NVL(UTL_RAW.LENGTH(A), 0); END;".into(), &mut []).unwrap();
        db.execute(&"CREATE OR REPLACE PROCEDURE CBL_T0526U(A IN OUT RAW, B OUT NUMBER) AS BEGIN B := NVL(UTL_RAW.LENGTH(A), 0); END;".into(), &mut []).unwrap();
        for (procedure, length, how) in [
            ("R", 2, "block"),
            ("R", 0, "block"),
            ("R", 2, "dynamic"),
            ("R", 2, "call"),
            ("U", 2, "block"),
            ("U", 2, "call"),
            ("R", 2, "table"),
            ("R", 0, "table"),
        ] {
            let mut data = vec!["01 V.", "   05 V-LEN PIC S9(4) COMP.", "   05 V-ARR PIC X(4) VALUE \"ABCD\".", "    EXEC SQL VAR V IS VARRAW(4) END-EXEC.", "01 H PIC S9(4) COMP-5 VALUE -1.", "01 Q PIC X(60)."];
            data.push("01 T PIC S9(4) COMP-5 OCCURS 2 VALUE 0.");
            let call = format!("CBL_T0526{procedure}(:V, :H)");
            let mut statements = vec![format!("    MOVE {length} TO V-LEN.")];
            statements.extend(match how {
                "block" => vec![format!("    EXEC SQL EXECUTE BEGIN {call}; END;"), "    END-EXEC.".to_string()],
                "table" => vec![format!("    EXEC SQL EXECUTE BEGIN {call}; :T(1) := 1; END;"), "    END-EXEC.".to_string()],
                "call" => vec![format!("    EXEC SQL CALL {call} END-EXEC.")],
                _ => vec![
                    format!("    MOVE \"BEGIN {call}; END;\" TO Q."),
                    "    EXEC SQL PREPARE S FROM :Q END-EXEC.".to_string(),
                    "    EXEC SQL EXECUTE S USING :V, :H END-EXEC.".to_string(),
                ],
            });
            statements.push("    IF SQLCODE NOT = 0 DISPLAY SQLERRMC.".to_string());
            statements.push(format!("    IF V-LEN = {length} AND V-ARR = \"ABCD\" AND H = {length} DISPLAY \"KEPT\"."));
            let source = work.join(format!("t0526-{set}-argument-{procedure}-{length}-{how}.cbl"));
            fs::write(&source, t0535_program("T0526", &data, &statements)).unwrap();
            for java in [false, true] {
                let source = source.clone();
                jobs.push(Box::new(move || {
                    let o = ways(&source, java, None);
                    let refusal = match (procedure, how) {
                        // Asked of the database beside a host table too (`table_reads`).
                        ("R", _) => None,
                        _ => Some("USQ078 unspecified.sql.varraw-rest"),
                    };
                    let right = match refusal {
                        None => shown(&o) == "exit Some(0)\n--- out\nBEFORE\nKEPT\n--- errors\n",
                        Some(why) => !o.status.success() && o.stdout == b"BEFORE\n" && String::from_utf8_lossy(&o.stderr).contains(why),
                    };
                    (!right).then(|| format!("{set} argument {procedure} {length} {how}, java {java}:\n{}", shown(&o)))
                }));
            }
        }
        wrong.extend(parallel::each(&jobs, || (), |_, job| job()).into_iter().flatten());
        drop(jobs);
        // A LONG RAW IN of 32767 bytes, and of 32768, which run sends as a LONG RAW and Java refuses before the block is sent.
        for n in [32767, 32768] {
            let data = [format!("01 V PIC X({n}) VALUE ALL \"a\"."), "    EXEC SQL VAR V IS LONG RAW END-EXEC.".to_string(), "01 N PIC S9(9) COMP-5 VALUE 0.".to_string()];
            let data: Vec<&str> = data.iter().map(String::as_str).collect();
            let statements = ["    EXEC SQL EXECUTE BEGIN :N := UTL_RAW.LENGTH(:V); END;", "    END-EXEC.", "    IF SQLCODE NOT = 0 DISPLAY SQLERRMC.", &format!("    IF N = {n} DISPLAY \"ALL\".")].map(String::from);
            let source = work.join(format!("t0526-{set}-in-{n}.cbl"));
            fs::write(&source, t0535_program("T0526", &data, &statements)).unwrap();
            let ran = ways(&source, false, None);
            if n == 32768 {
                // PL/SQL does not take a LONG RAW of so many bytes for the parameter RAW (Oracle Database Free 23.26.4).
                if !shown(&ran).starts_with("exit Some(0)\n--- out\nBEFORE\nORA-06502: PL/SQL: value or conversion error") {
                    wrong.push(format!("{set} 32768 bytes run:\n{}", shown(&ran)));
                }
                for level in [None, Some("unguaranteed")] {
                    let o = ways(&source, true, level);
                    if o.status.success() || o.stdout != b"BEFORE\n" || !String::from_utf8_lossy(&o.stderr).contains("not supported in Java yet: the value of the RAW bind variable 2 of a block of PL/SQL or CALL has 32768 bytes") {
                        wrong.push(format!("{set} 32768 bytes java {level:?}:\n{}", shown(&o)));
                    }
                }
                continue;
            }
            for (java, o) in [(false, ran), (true, ways(&source, true, None))] {
                if shown(&o) != "exit Some(0)\n--- out\nBEFORE\nALL\n--- errors\n" {
                    wrong.push(format!("{set} 32767 bytes java {java}:\n{}", shown(&o)));
                }
            }
        }
        db.execute(&"DROP PROCEDURE CBL_T0526P".into(), &mut []).unwrap();
        db.execute(&"DROP FUNCTION CBL_T0526F".into(), &mut []).unwrap();
        db.execute(&"DROP PROCEDURE CBL_T0526R".into(), &mut []).unwrap();
        db.execute(&"DROP PROCEDURE CBL_T0526U".into(), &mut []).unwrap();
        db.disconnect().unwrap();
        let _ = fs::remove_dir_all(&work);
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n\n"));
}

/// T0656: a host table (Pro*COBOL Programmer's Guide 10.2, 6-10 to 6-13) whose elements a block only gives values is OUT for Oracle: the elements
/// before the last which gets one come back NULL, indicator -1 (6-2), and those after it stay; one which the block reads somewhere is IN OUT,
/// and each stays. Measured in run, OCI, with Oracle Database Free 23.26.4, for RAW, texts and numbers alike. Java has a table of RAW, and at a
/// database in JA16SJIS one of texts, as a local table of the wrapped block and does the same. The other tables are local ones too where the block reads
/// them or has them more than once; else the JDBC driver binds them. Where the elements are only arguments of a call, the declaration of the subprogram in the block tells the mode
/// (PL/SQL Language Reference 19, "Formal Parameter Declaration"). Where declarations of one name do not agree ("overloaded"), Java
/// refuses a local table after the block, if an element before the last which the block names is as it was and no call
/// surely had it. The index of a loop which surely runs from one number to another names its elements (T0686). The interpreter of PL/SQL does as the database, and refuses an element as an argument of OUT and IN OUT.
#[test]
#[ignore = "needs an Oracle database: set COBALTITE_ORACLE, see tools/oracle-test.sh"]
fn a_host_table_which_a_block_only_gives_values_t0656() {
    let mut databases = vec![("AL32UTF8", std::env::var("COBALTITE_ORACLE").expect("COBALTITE_ORACLE is the connect string of the database"))];
    match std::env::var("COBALTITE_ORACLE_JA16SJIS") {
        Ok(at) => databases.push(("JA16SJIS", at)),
        Err(_) => eprintln!("Skipped: no database in JA16SJIS (COBALTITE_ORACLE_JA16SJIS), see tools/oracle-db.sh"),
    }
    let jars = [jdbc::ojdbc(), jdbc::orai18n()];
    let mut wrong = Vec::new();
    for (set, at) in databases {
        let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("oracle-t0656-given-{set}-{}", std::process::id()));
        fs::create_dir_all(&work).unwrap();
        let database = work.join("database.toml");
        fs::write(&database, format!("format = 1\nenvironment = {{ NLS_LANG = \"AMERICAN_AMERICA.{set}\" }}\n\n[database]\nkind = \"oracle:23\"\nconnect = \"{at}\"\nplsql = \"database\"\n")).unwrap();
        // The host table with its value, the type of a parameter, what the block gives, and how that and the first value are shown.
        let kinds: [(&str, &[&str], &str, &str, &str, &str); 3] = [
            ("raw", &["   05 V PIC X(4) OCCURS 3 VALUE \"****\".", "    EXEC SQL VAR V IS RAW(4) END-EXEC."], "RAW", "HEXTORAW('31323334')", "1234", "****"),
            ("text", &["   05 V PIC X(4) OCCURS 3 VALUE \"****\"."], "VARCHAR2", "'1234'", "1234", "****"),
            ("number", &["   05 V PIC S9(4) COMP-3 OCCURS 3 VALUE 7."], "NUMBER", "1234", "1234", "0007"),
        ];
        let interpreter = work.join("interpreter.toml");
        fs::write(&interpreter, fs::read_to_string(&database).unwrap().replace("plsql = \"database\"", "plsql = \"interpreter\"")).unwrap();
        let (database, interpreter, work, jars) = (&database, &interpreter, &work, &jars);
        let mut jobs: Vec<Job> = Vec::new();
        for (kind, declared, parameter, value, given, kept) in kinds {
            let procedure = |mode: &str, does: &str| {
                vec!["    DECLARE PROCEDURE P(A ".to_string() + mode + " " + parameter + ")", format!("    AS BEGIN {does} END;"), "    BEGIN P(:V:I(2)); END; END;".to_string()]
            };
            let gives = format!("A := {value};");
            let dynamic = |mode: &str| {
                vec![format!("    EXECUTE IMMEDIATE 'BEGIN :A := {}; END;'", value.replace('\'', "''")), format!("    USING {mode} :V:I(2); END;")]
            };
            // The block, the elements which come back NULL, the one which gets the value, and whether nothing tells OUT from IN OUT.
            let first = |mode: &str| {
                let mut block = procedure(mode, &gives);
                block[2] = "    BEGIN P(:V:I(1)); END; END;".to_string();
                block
            };
            let in_a_loop = |mode: &str, bounds: &str, call: &str| {
                let mut block = procedure(mode, &gives);
                block[2] = format!("    BEGIN FOR J IN {bounds} LOOP");
                block.push(format!("    {call} END LOOP; END; END;"));
                block
            };
            let always = "P(:V:I(J));";
            let perhaps = "IF J = 1 THEN P(:V:I(J)); END IF;";
            let overloaded = |mode: &str, other: &str| {
                let mut block = procedure(mode, &gives);
                block.insert(2, format!("    PROCEDURE P(A {other} {parameter}, B NUMBER)"));
                block.insert(3, "    AS BEGIN NULL; END;".to_string());
                block
            };
            let blocks: [(&str, Vec<String>, usize, usize, bool); 22] = [
                ("overloaded-out", overloaded("OUT", "IN OUT"), 1, 2, true),
                ("overloaded-in-out", overloaded("IN OUT", "OUT"), 0, 2, true),
                ("first", vec![format!("    :V:I(1) := {value}; END;")], 0, 1, false),
                ("second", vec![format!("    :V:I(2) := {value}; END;")], 1, 2, false),
                ("third", vec![format!("    :V:I(3) := {value}; END;")], 2, 3, false),
                // The one between two which get a value (`elements` below).
                ("gap", vec![format!("    :V:I(3) := {value};"), format!("    :V:I(1) := {value}; END;")], 0, 0, false),
                ("none", vec!["    IF USER IS NULL THEN".to_string(), format!("    :V:I(2) := {value}; END IF; END;")], 0, 0, false),
                ("read", vec!["    IF :V:I(3) IS NOT NULL THEN".to_string(), format!("    :V:I(2) := {value}; END IF; END;")], 0, 2, false),
                ("into", vec![format!("    SELECT {value} INTO :V:I(2) FROM DUAL; END;")], 1, 2, false),
                ("out", procedure("OUT", &gives), 1, 2, false),
                ("in-out", procedure("IN OUT", &gives), 0, 2, false),
                // The elements after the last which the block names stay with both, so that nothing is unknown.
                ("out-first", first("OUT"), 0, 1, false),
                ("in-out-first", first("IN OUT"), 0, 1, false),
                // A loop over them names its elements, as numbers do (T0686).
                ("out-loop", in_a_loop("OUT", "1 .. 1", always), 0, 1, false),
                ("in-out-loop", in_a_loop("IN OUT", "1 .. 1", always), 0, 1, false),
                ("out-loop-second", in_a_loop("OUT", "2 .. 2", always), 1, 2, false),
                ("in-out-loop-second", in_a_loop("IN OUT", "2 .. 2", always), 0, 2, false),
                // Where the call may not run, the mode tells it.
                ("out-loop-if", in_a_loop("OUT", "1 .. 1", perhaps), 0, 1, false),
                ("in-out-loop-if", in_a_loop("IN OUT", "1 .. 1", perhaps), 0, 1, false),
                ("in", procedure("IN", "NULL;"), 0, 0, false),
                ("using-out", dynamic("OUT"), 1, 2, false),
                ("using-in-out", dynamic("IN OUT"), 0, 2, false),
            ];
            for (how, block, nulls, gets, argument) in blocks {
                let mut data = vec!["01 IS-S.", "   05 I PIC S9(4) COMP-5 OCCURS 3 VALUE 0.", "01 SHOWN PIC -9.", "01 VS."];
                data.extend(declared);
                let mut statements = vec!["    EXEC SQL EXECUTE BEGIN".to_string()];
                statements.extend(block);
                statements.push("    END-EXEC.".to_string());
                statements.push("    IF SQLCODE NOT = 0 DISPLAY SQLERRMC.".to_string());
                for j in 1..=3 {
                    statements.push(format!("    MOVE I({j}) TO SHOWN. DISPLAY SHOWN \" \" V({j})."));
                }
                let source = work.join(format!("t0656-{set}-{kind}-given-{how}.cbl"));
                fs::write(&source, t0535_program("T0656", &data, &statements)).unwrap();
                // A NULL fills a VARCHAR2 with blanks (4-8).
                let null = if kind == "text" { "    " } else { kept };
                let elements: String = if how == "gap" {
                    format!(" 0 {given}\n-1 {null}\n 0 {given}\n")
                } else {
                    (1..=3).map(|j| format!("{} {}\n", if j <= nulls { "-1" } else { " 0" }, if j == gets { given } else if j <= nulls { null } else { kept })).collect()
                };
                let all = format!("exit Some(0)\n--- out\nBEFORE\n{elements}--- errors\n");
                jobs.push(Box::new(move || {
                    let o = t0535_way(&source, &["PICX=VARCHAR2"], false, None, database, work);
                    if shown(&o) != all {
                        return Some(format!("{set} {kind} {how}, run:\n{}", shown(&o)));
                    }
                    let o = t0535_way(&source, &["PICX=VARCHAR2"], false, None, interpreter, work);
                    let right = if how.starts_with("out") || how.starts_with("in-out") || how.starts_with("overloaded") {
                        !o.status.success() && o.stdout == b"BEFORE\n" && String::from_utf8_lossy(&o.stderr).contains("an OUT or IN OUT argument which is a part of a record or a collection")
                    } else {
                        shown(&o) == all
                    };
                    if !right {
                        return Some(format!("{set} {kind} {how}, interpreter:\n{}", shown(&o)));
                    }
                    let args = ["--precompiler-option".to_string(), "PICX=VARCHAR2".to_string()];
                    let name = format!("{kind}-{how}");
                    let o = java_one_with(&name, &source, &args, database, work, None, if set == "JA16SJIS" { jars } else { &jars[..1] }).unwrap_or_else(|e| panic!("{name}: {e}"));
                    let local = kind == "raw" || kind == "text" && set == "JA16SJIS";
                    let why = (local && argument).then_some("of the host table of the bind variable 1, whose elements it has only as arguments of a call");
                    let right = why.map_or_else(|| shown(&o) == all, |why| !o.status.success() && o.stdout == b"BEFORE\n" && String::from_utf8_lossy(&o.stderr).contains(why))
                        && (!(local && argument) || String::from_utf8_lossy(&o.stderr).contains("refused after the block ran"));
                    (!right).then(|| format!("{set} {kind} {how}, Java:\n{}", shown(&o)))
                }));
            }
        }
        wrong.extend(parallel::each(&jobs, || (), |_, job| job()).into_iter().flatten());
        drop(jobs);
        let _ = fs::remove_dir_all(work);
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n\n"));
}

/// T0686, at a database in AL32UTF8 and one in JA16SJIS, by run, by the interpreter of PL/SQL and in Java:
///
/// - an element of a host table of RAW or texts in LIMIT of FETCH ... BULK COLLECT INTO, which the block reads (PL/SQL Language Reference 19,
///   "FETCH Statement"), keeps its value, which Java has in a local table;
/// - the elements of the host table of INTO after the last row stay, whether the block only gives them values or reads them too (Pro*COBOL
///   Programmer's Guide 10.2, 6-10 to 6-13);
/// - a text literal q'...' in dynamic SQL, in which a quote is a character (SQL Language Reference 19, "Text Literals"). The
///   interpreter refuses it.
#[test]
#[ignore = "needs an Oracle database: set COBALTITE_ORACLE, see tools/oracle-test.sh"]
fn host_tables_of_limit_and_bulk_collect_t0686() {
    let mut databases = vec![("AL32UTF8", std::env::var("COBALTITE_ORACLE").expect("COBALTITE_ORACLE is the connect string of the database"))];
    match std::env::var("COBALTITE_ORACLE_JA16SJIS") {
        Ok(at) => databases.push(("JA16SJIS", at)),
        Err(_) => eprintln!("Skipped: no database in JA16SJIS (COBALTITE_ORACLE_JA16SJIS), see tools/oracle-db.sh"),
    }
    let jars = [jdbc::ojdbc(), jdbc::orai18n()];
    let options = ["PICX=VARCHAR2"];
    let mut wrong = Vec::new();
    for (set, at) in databases {
        let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("oracle-t0686-{set}-{}", std::process::id()));
        fs::create_dir_all(&work).unwrap();
        let file = |plsql: &str| {
            let path = work.join(format!("{plsql}.toml"));
            fs::write(&path, format!("format = 1\nenvironment = {{ NLS_LANG = \"AMERICAN_AMERICA.{set}\" }}\n\n[database]\nkind = \"oracle:23\"\nconnect = \"{at}\"\nplsql = \"{plsql}\"\n")).unwrap();
            path
        };
        let (database, interpreter) = (file("database"), file("interpreter"));
        let data = [
            "01 VS.",
            "   05 R PIC X(2) OCCURS 2 VALUE \"AB\".",
            "    EXEC SQL VAR R IS RAW(2) END-EXEC.",
            "   05 T PIC X(2) OCCURS 2 VALUE \"2\".",
            "   05 N PIC S9(4) COMP-5 OCCURS 3 VALUE 9.",
            "01 M PIC S9(4) COMP-5 VALUE 0.",
            "01 TXT PIC X(5) VALUE SPACES.",
            "01 Q PIC X(60).",
        ];
        let fetch = |first: &str, limit: &str| {
            [
                "    EXEC SQL EXECUTE DECLARE CURSOR C IS SELECT LEVEL FROM DUAL",
                "    CONNECT BY LEVEL <= 3; BEGIN OPEN C;",
                first,
                "    FETCH C BULK COLLECT INTO :N",
                limit,
                "    CLOSE C; END; END-EXEC.",
                "    IF SQLCODE = 0 AND N(1) = 1 AND N(2) = 2 AND N(3) = 9",
                "    AND R(1) = \"AB\" AND R(2) = \"AB\" AND T(1) = \"2\"",
                "    AND T(2) = \"2\" DISPLAY \"RIGHT\"",
            ]
            .map(String::from)
            .to_vec()
        };
        let quotes = [
            "    MOVE \"BEGIN :A := q'[it's]'; :B := 5; END;\" TO Q.",
            "    EXEC SQL PREPARE S FROM :Q END-EXEC.",
            "    EXEC SQL EXECUTE S USING :TXT, :M END-EXEC.",
            "    IF SQLCODE = 0 AND TXT = \"it's\" AND M = 5 DISPLAY \"RIGHT\"",
        ]
        .map(String::from)
        .to_vec();
        let cases = [
            ("limit-raw", fetch("", "    LIMIT UTL_RAW.LENGTH(:R(1));")),
            ("limit-text", fetch("", "    LIMIT TO_NUMBER(:T(1));")),
            ("fewer", fetch("", "    LIMIT 2;")),
            ("fewer-read", fetch("    :M := :N(3);", "    LIMIT 2;")),
            ("quotes", quotes),
        ];
        for (name, mut statements) in cases {
            statements.retain(|l| !l.is_empty());
            statements.extend(["    ELSE DISPLAY SQLCODE \" \" N(1) \" \" N(2) \" \" N(3) \" \" R(1)", "    R(2) T(1) T(2) TXT M SQLERRMC."].map(String::from));
            let source = work.join(format!("t0686-{set}-{name}.cbl"));
            fs::write(&source, t0535_program("T0686", &data, &statements)).unwrap();
            for (how, o) in [
                ("run", t0535_way(&source, &options, false, None, &database, &work)),
                ("interpreter", t0535_way(&source, &options, false, None, &interpreter, &work)),
                ("Java", {
                    let args: Vec<String> = options.iter().flat_map(|o| ["--precompiler-option".to_string(), o.to_string()]).collect();
                    java_one_with(name, &source, &args, &database, &work, None, if set == "JA16SJIS" { &jars } else { &jars[..1] }).unwrap_or_else(|e| panic!("{name}: {e}"))
                }),
            ] {
                let why = match (how, name) {
                    ("interpreter", "quotes") => Some("the alternative quoting mechanism, q'...'"),
                    _ => None,
                };
                let right = match why {
                    Some(why) => !o.status.success() && o.stdout == b"BEFORE\n" && String::from_utf8_lossy(&o.stderr).contains(why),
                    None => shown(&o) == "exit Some(0)\n--- out\nBEFORE\nRIGHT\n--- errors\n",
                };
                if !right {
                    wrong.push(format!("{set} {name}, {how}:\n{}", shown(&o)));
                }
            }
        }
        let _ = fs::remove_dir_all(&work);
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n\n"));
}

/// The mode of the parameter of a stored subprogram, whose argument is a host table as a whole or an element (Pro*COBOL Programmer's Guide 10.2,
/// 6-10 to 6-13), at a database in AL32UTF8 and one in JA16SJIS: Java does what run does, as DBMS_UTILITY.NAME_RESOLVE (PL/SQL Packages and
/// Types Reference 19, GUID-4A02342B) and ALL_ARGUMENTS.IN_OUT (Database Reference 19, 2.72, GUID-1F535054) tell the mode, and the elements of
/// a table which is only read stay, characters which are not ASCII too.
///
/// - The name of the routine: of a package, a synonym, a quoted identifier, with its schema; the argument by its position or its name.
/// - DBMS_OUTPUT, whose object number in NAME_RESOLVE is not the OBJECT_ID of ALL_ARGUMENTS.
/// - Overloaded procedures whose parameters have one mode, and refused in Java before the block, whose row is not there, a table as a whole of ones
///   which do not agree; an element of ones for PLS_INTEGER and NUMBER is that for NUMBER ("Overloaded Subprograms", PL/SQL Language Reference 19, 8).
/// - At a database in JA16SJIS a host table of texts as a whole is refused in Java before the block, as before.
#[test]
#[ignore = "needs an Oracle database: set COBALTITE_ORACLE, see tools/oracle-test.sh"]
fn the_mode_of_a_parameter_by_the_data_dictionary_guid_1f535054() {
    use cobaltite_description::sql::database::Database;
    let mut databases = vec![("AL32UTF8", std::env::var("COBALTITE_ORACLE").expect("COBALTITE_ORACLE is the connect string of the database"))];
    match std::env::var("COBALTITE_ORACLE_JA16SJIS") {
        Ok(at) => databases.push(("JA16SJIS", at)),
        Err(_) => eprintln!("Skipped: no database in JA16SJIS (COBALTITE_ORACLE_JA16SJIS), see tools/oracle-db.sh"),
    }
    let jars = [jdbc::ojdbc(), jdbc::orai18n()];
    let mut wrong = Vec::new();
    for (set, at) in databases {
        let mut db = cobaltite_description::sql::Oracle::new(at.clone(), None);
        db.connect("COBALTITE", "COBALTITE", None).unwrap_or_else(|e| panic!("COBALTITE/COBALTITE, which tools/oracle-db.sh makes: {e:?}"));
        let _ = db.execute(&"DROP TABLE CBL_T0711L".into(), &mut []);
        db.execute(&"CREATE TABLE CBL_T0711L (N NUMBER(4))".into(), &mut []).unwrap();
        for text in [
            "PACKAGE CBL_T0711K AS TYPE T IS TABLE OF VARCHAR2(100) INDEX BY BINARY_INTEGER; TYPE U IS TABLE OF NUMBER INDEX BY BINARY_INTEGER; \
             PROCEDURE R(A IN T, N OUT NUMBER); PROCEDURE U1(N OUT NUMBER, X IN OUT U); PROCEDURE S(X IN U, N OUT NUMBER); \
             PROCEDURE V(X IN U); PROCEDURE V(X IN U, N OUT NUMBER); \
             PROCEDURE W(X IN U, N OUT NUMBER); PROCEDURE W(X IN OUT U); \
             PROCEDURE \"Tq\"(X IN U, N OUT NUMBER); PROCEDURE O(X IN PLS_INTEGER); PROCEDURE O(X OUT NUMBER); END;",
            "PACKAGE BODY CBL_T0711K AS PROCEDURE R(A IN T, N OUT NUMBER) IS BEGIN N := LENGTH(A(1)); END; \
             PROCEDURE U1(N OUT NUMBER, X IN OUT U) IS BEGIN N := X(1); X(1) := 7; END; \
             PROCEDURE S(X IN U, N OUT NUMBER) IS BEGIN N := X(1) + X(2); END; \
             PROCEDURE V(X IN U) IS BEGIN NULL; END; \
             PROCEDURE V(X IN U, N OUT NUMBER) IS BEGIN N := X(1) + X(2); END; \
             PROCEDURE W(X IN U, N OUT NUMBER) IS PRAGMA AUTONOMOUS_TRANSACTION; BEGIN INSERT INTO CBL_T0711L VALUES (1); COMMIT; N := X(1) + X(2); END; \
             PROCEDURE W(X IN OUT U) IS BEGIN NULL; END; \
             PROCEDURE \"Tq\"(X IN U, N OUT NUMBER) IS BEGIN N := X(1) + X(2); END; \
             PROCEDURE O(X IN PLS_INTEGER) IS BEGIN NULL; END; PROCEDURE O(X OUT NUMBER) IS BEGIN X := 7; END; END;",
            "SYNONYM CBL_T0711S FOR CBL_T0711K",
            "PROCEDURE \"Cbl_T0711q\"(A IN VARCHAR2, N OUT NUMBER) AS BEGIN N := LENGTH(A); END;",
            "PROCEDURE CBL_T0711O(A OUT VARCHAR2) AS BEGIN A := 'X'; END;",
        ] {
            db.execute(&format!("CREATE OR REPLACE {text}").as_str().into(), &mut []).unwrap();
        }
        let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("oracle-t0711-{set}-{}", std::process::id()));
        fs::create_dir_all(&work).unwrap();
        let database = work.join("database.toml");
        fs::write(&database, format!("format = 1\nenvironment = {{ NLS_LANG = \"AMERICAN_AMERICA.{set}\" }}\n\n[database]\nkind = \"oracle:23\"\nconnect = \"{at}\"\nplsql = \"database\"\n")).unwrap();
        // The elements of E are U+3042 and U+3044, by UNISTR in a block, as the source is ASCII.
        let data = [
            "01 TS.",
            "   05 E PIC X(6) OCCURS 2.",
            "   05 F PIC X(6) OCCURS 2.",
            "   05 X PIC S9(4) COMP-5 OCCURS 2 VALUE 3.",
            "01 N PIC S9(9) COMP-5 VALUE 0.",
            "01 SHOWN PIC -9(4).",
        ];
        // The name, the block, what N, X(1) and E(1) have after it ("X" for the text X, "SAME"), and what Java refuses.
        let whole = (set == "JA16SJIS").then_some("other than by its elements");
        let cases: [(&str, &str, i32, i32, &str, Option<&str>); 14] = [
            ("text-in", "BEGIN CBL_T0711K.R(:E, :N); END;", 1, 3, "SAME", whole),
            ("in", "BEGIN CBL_T0711K.S(:X, :N); END;", 6, 3, "SAME", None),
            ("in-out", "BEGIN CBL_T0711K.U1(:N, :X); END;", 3, 7, "SAME", None),
            ("named", "BEGIN CBL_T0711K.U1(X => :X, N => :N); END;", 3, 7, "SAME", None),
            ("synonym", "BEGIN CBL_T0711S.S(:X, :N); END;", 6, 3, "SAME", None),
            ("schema", "BEGIN COBALTITE.CBL_T0711K.S(:X, :N); END;", 6, 3, "SAME", None),
            ("quoted", "BEGIN \"Cbl_T0711q\"(:E(1), :N); END;", 1, 3, "SAME", None),
            ("out", "BEGIN CBL_T0711O(:E(1)); :N := 1; END;", 1, 3, "X", None),
            // The element is in the block twice, once as an OUT argument.
            ("twice", "BEGIN CBL_T0711O(:E(1)); :N := LENGTH(:E(2)); END;", 1, 3, "X", None),
            ("agree", "BEGIN CBL_T0711K.V(:X, :N); END;", 6, 3, "SAME", None),
            (
                "overloaded",
                "BEGIN CBL_T0711K.W(:X, :N); END;",
                6,
                3,
                "SAME",
                Some("the host table of the bind variable 1 as a whole, the argument 1 of CBL_T0711K.W, in a block of PL/SQL, where neither the block nor the data dictionary tells"),
            ),
            // Compiling the block does not tell anything of a table of the type of the package.
            ("quoted-whole", "BEGIN CBL_T0711K.\"Tq\"(:X, :N); END;", 6, 3, "SAME", None),
            ("numbers", "BEGIN CBL_T0711K.O(:X(1)); :N := 1; END;", 1, 7, "SAME", None),
            (
                "sys",
                "BEGIN DBMS_OUTPUT.ENABLE; DBMS_OUTPUT.PUT_LINE('X');\n\
                 DBMS_OUTPUT.PUT_LINE(UNISTR('\\3044')); :N := 2;\n\
                 DBMS_OUTPUT.GET_LINES(:E, :N); END;",
                2,
                3,
                "X",
                whole,
            ),
        ];
        for (name, block, n, x, e, refused) in cases {
            let mut statements = vec![
                "    EXEC SQL EXECUTE BEGIN :E(1) := UNISTR('\\3042');".to_string(),
                "    :E(2) := UNISTR('\\3044'); END; END-EXEC.".to_string(),
                "    MOVE E(1) TO F(1). MOVE E(2) TO F(2).".to_string(),
                "    EXEC SQL EXECUTE".to_string(),
            ];
            statements.extend(block.lines().map(|l| format!("    {l}")));
            statements.extend([
                "    END-EXEC.".to_string(),
                "    IF SQLCODE NOT = 0 DISPLAY SQLERRMC.".to_string(),
                "    MOVE N TO SHOWN. DISPLAY \"N\" SHOWN.".to_string(),
                "    MOVE X(1) TO SHOWN. DISPLAY \"X\" SHOWN.".to_string(),
                "    IF E(2) = F(2) AND X(2) = 3 DISPLAY \"REST\".".to_string(),
                "    IF E(1) = F(1) DISPLAY \"SAME\" ELSE DISPLAY E(1)(1:1).".to_string(),
            ]);
            let source = work.join(format!("t0711-{set}-{name}.cbl"));
            fs::write(&source, t0535_program("T0711", &data, &statements)).unwrap();
            let expected = format!("exit Some(0)\n--- out\nBEFORE\nN {n:04}\nX {x:04}\nREST\n{e}\n--- errors\n");
            let mut called = |expected: u64| {
                let rows = db.execute(&"DELETE FROM CBL_T0711L".into(), &mut []).unwrap();
                db.commit().unwrap();
                rows == if name == "overloaded" { expected } else { 0 }
            };
            let ran = t0535_way(&source, &["PICX=VARCHAR2"], false, None, &database, &work);
            if !called(1) || shown(&ran) != expected {
                wrong.push(format!("{set} {name}, run:\n{}", shown(&ran)));
            }
            let args = ["--precompiler-option".to_string(), "PICX=VARCHAR2".to_string()];
            let o = java_one_with(name, &source, &args, &database, &work, None, if set == "JA16SJIS" { &jars } else { &jars[..1] }).unwrap_or_else(|e| panic!("{name}: {e}"));
            let right = match refused {
                Some(why) => !o.status.success() && o.stdout == b"BEFORE\n" && String::from_utf8_lossy(&o.stderr).contains(why),
                None => shown(&o) == expected,
            };
            if !called(0) || !right {
                wrong.push(format!("{set} {name}, Java:\n{}", shown(&o)));
            }
        }
        for what in ["SYNONYM CBL_T0711S", "PACKAGE CBL_T0711K", "PROCEDURE \"Cbl_T0711q\"", "PROCEDURE CBL_T0711O", "TABLE CBL_T0711L"] {
            db.execute(&format!("DROP {what}").as_str().into(), &mut []).unwrap();
        }
        db.disconnect().unwrap();
        let _ = fs::remove_dir_all(&work);
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n\n"));
}

/// Host tables in a block which Java refuses before it runs (Pro*COBOL Programmer's Guide 19c, 6.6 GUID-F737A34F: a host table of CHARF is a
/// table of CHAR of the bytes of its element):
///
/// - one of CHARF, with NLS_LANG in JA16SJIS at a database in AL32UTF8, whose elements have different numbers of bytes there, as X'82A0'
///   has three, and one whose elements have 32767 there, one more than the driver takes; one whose elements have the same number is right;
/// - one of EXEC SQL VAR CHARZ, which run binds as a table of CHAR and the JDBC driver as one of VARCHAR2. One of STRING is a table of VARCHAR2 (Table 6-1).
#[test]
#[ignore = "needs an Oracle database: set COBALTITE_ORACLE, see tools/oracle-test.sh"]
fn host_tables_of_char_which_java_refuses_in_a_block_guid_f737a34f() {
    let at = std::env::var("COBALTITE_ORACLE").expect("COBALTITE_ORACLE is the connect string of the database");
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("oracle-char-tables-{}", std::process::id()));
    fs::create_dir_all(&work).unwrap();
    let database = work.join("database.toml");
    fs::write(
        &database,
        format!("format = 1\nenvironment = {{ NLS_LANG = \"AMERICAN_AMERICA.JA16SJIS\" }}\n\n[database]\nkind = \"oracle:23\"\nconnect = \"{at}\"\nplsql = \"database\"\n"),
    )
    .unwrap();
    let data = [
        "01 TS.",
        "   05 E PIC X(4) OCCURS 2.",
        "   05 S PIC X(4) OCCURS 2.",
        "   05 L PIC X(21845) OCCURS 2.",
        "EXEC SQL VAR S IS CHARZ(4) END-EXEC.",
        "01 N PIC S9(9) COMP-5 VALUE 0.",
        "01 SHOWN PIC -9(4).",
    ];
    // The name, what goes into the table, the expression of the block, and what Java refuses.
    let cases: [(&str, &str, &str, Option<&str>); 4] = [
        (
            "long",
            "MOVE ALL X\"82A0\" TO L(1). MOVE \"A\" TO L(1)(21845:1).\n    MOVE L(1) TO L(2).",
            "LENGTH(:L(1))",
            Some("the element 1 of the host table of the bind variable 2 of a block of PL/SQL has 32767 bytes, more than the 32766"),
        ),
        ("same", "MOVE \"ABCD\" TO E(1). MOVE \"EFGH\" TO E(2).", "LENGTH(:E(1)) + LENGTH(:E(2))", None),
        (
            "bytes",
            "MOVE X\"82A0\" TO E(1). MOVE \"EFGH\" TO E(2).",
            "LENGTH(:E(1)) + LENGTH(:E(2))",
            Some("whose elements have different numbers of bytes in the character set of the database, 5 and 4"),
        ),
        ("charz", "MOVE LOW-VALUES TO TS. MOVE \"A\" TO S(1)(1:1).", "LENGTH(:S(1))", Some("a host table of EXEC SQL VAR CHARZ or LONG in a block of PL/SQL")),
    ];
    for (name, moved, expression, refused) in cases {
        let mut statements: Vec<String> = format!("    {moved}").lines().map(String::from).collect();
        statements.extend([
            "    EXEC SQL EXECUTE BEGIN".to_string(),
            format!("    :N := {expression}; END;"),
            "    END-EXEC.".to_string(),
            "    IF SQLCODE NOT = 0 DISPLAY SQLERRMC.".to_string(),
            "    MOVE N TO SHOWN. DISPLAY \"N\" SHOWN.".to_string(),
        ]);
        let source = work.join(format!("char-table-{name}.cbl"));
        fs::write(&source, t0535_program("CHARTAB", &data, &statements)).unwrap();
        let java = t0535_way(&source, &[], true, None, &database, &work);
        match refused {
            Some(why) => {
                assert!(!java.status.success() && String::from_utf8_lossy(&java.stderr).contains(why), "{name}: {}", shown(&java));
                assert_eq!(String::from_utf8_lossy(&java.stdout), "BEFORE\n", "{name}: {}", shown(&java));
            }
            None => {
                let expected = "exit Some(0)\n--- out\nBEFORE\nN 0008\n--- errors\n";
                assert_eq!(shown(&java), expected, "{name}");
                assert_eq!(shown(&t0535_way(&source, &[], false, None, &database, &work)), expected, "{name}, run");
            }
        }
    }
    let _ = fs::remove_dir_all(&work);
}

/// A block which gives an element of a host table 32767 bytes, the most of a VARCHAR2 of PL/SQL (PL/SQL Language Reference 19, "VARCHAR2 Data Type"): run
/// gets it whole; Java refuses it after the block, as its driver gives back at most 32766 bytes, and what the block did since its last COMMIT is
/// undone. The element is at the only place of the table in the block, or at one of two. It is the first one, as one before it which gets no value would
/// be NULL, without an indicator ORA-01405 (Pro*COBOL Programmer's Guide 10.2, 14-30).
#[test]
#[ignore = "needs an Oracle database: set COBALTITE_ORACLE, see tools/oracle-test.sh"]
fn an_element_of_32767_bytes_which_a_block_gives_t0908() {
    use cobaltite_description::sql::database::Database;
    let connect = std::env::var("COBALTITE_ORACLE").expect("COBALTITE_ORACLE is the connect string of the database");
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("oracle-t0908-{}", std::process::id()));
    fs::create_dir_all(&work).unwrap();
    let mut db = cobaltite_description::sql::Oracle::new(connect.clone(), None);
    db.connect("COBALTITE", "COBALTITE", None).unwrap_or_else(|e| panic!("COBALTITE/COBALTITE, which tools/oracle-db.sh makes: {e:?}"));
    let _ = db.execute(&"DROP TABLE CBL_T0908G".into(), &mut []);
    db.execute(&"CREATE TABLE CBL_T0908G (N NUMBER)".into(), &mut []).unwrap();
    let database = work.join("database.toml");
    fs::write(&database, format!("format = 1\nenvironment = {{ NLS_LANG = \"AMERICAN_AMERICA.AL32UTF8\" }}\n\n[database]\nkind = \"oracle:23\"\nconnect = \"{connect}\"\nplsql = \"database\"\n")).unwrap();
    let data = ["01 TS.", "   05 ELEM PIC X(32767) OCCURS 2.", "01 N PIC S9(9) COMP-5 VALUE 0.", "01 SHOWN PIC -9(6)."];
    let program = |name: &str, statements: &[&str]| {
        let source = work.join(format!("{name}.cbl"));
        fs::write(&source, t0535_program("T0908G", &data, &statements.iter().map(|s| format!("    {s}")).collect::<Vec<_>>())).unwrap();
        source
    };
    let option = ["PICX=VARCHAR2"];
    let count = program("count", &["EXEC SQL SELECT COUNT(*) INTO :N FROM CBL_T0908G END-EXEC.", "MOVE N TO SHOWN. DISPLAY SHOWN."]);
    let mut wrong = Vec::new();
    // How many rows are there after run, and after Java too.
    for (name, read, rows) in [("alone", "", [" 000002", " 000003"]), ("read-too", ":N := LENGTHB(:ELEM(2));", [" 000005", " 000006"])] {
        let source = program(name, &[
            "MOVE SPACES TO TS. MOVE \"a\" TO ELEM(1)(1:1) ELEM(2)(1:1).",
            "EXEC SQL EXECUTE BEGIN",
            read,
            "INSERT INTO CBL_T0908G VALUES (1); COMMIT;",
            "INSERT INTO CBL_T0908G VALUES (2);",
            ":ELEM(1) := RPAD('c', 32767, 'd'); END;",
            "END-EXEC.",
            "MOVE SQLCODE TO SHOWN.",
            "DISPLAY SHOWN ELEM(1)(1:1) ELEM(1)(32767:1).",
        ]);
        let ran = t0535_way(&source, &option, false, None, &database, &work);
        if !ran.status.success() || String::from_utf8_lossy(&ran.stdout) != "BEFORE\n 000000cd\n" {
            wrong.push(format!("{name} run: {}", shown(&ran)));
        }
        let after = |wrong: &mut Vec<String>, way: &str, rows: &str| {
            let counted = t0535_way(&count, &option, false, None, &database, &work);
            if String::from_utf8_lossy(&counted.stdout) != format!("BEFORE\n{rows}\n") {
                wrong.push(format!("{name}, rows after {way}, not {rows}: {}", shown(&counted)));
            }
        };
        after(&mut wrong, "run", rows[0]);
        let java = t0535_way(&source, &option, true, None, &database, &work);
        let why = "gave an element of the host table of the bind variable";
        let refused = String::from_utf8_lossy(&java.stderr).contains(why) && String::from_utf8_lossy(&java.stderr).contains("what the block did since its last COMMIT is taken back");
        if java.status.success() || String::from_utf8_lossy(&java.stdout) != "BEFORE\n" || !refused {
            wrong.push(format!("{name} Java: {}", shown(&java)));
        }
        after(&mut wrong, "Java", rows[1]);
    }
    let _ = db.execute(&"DROP TABLE CBL_T0908G".into(), &mut []);
    let _ = fs::remove_dir_all(&work);
    assert!(wrong.is_empty(), "{}", wrong.join("\n\n"));
}

/// The PL/SQL tables of the host tables of texts (Pro*COBOL Programmer's Guide 10.2, 6-11, Table 6-1; Developer's Guide 26, 6.6), with PICX=CHARF, at
/// databases in AL32UTF8 and JA16SJIS, run and Java:
///
/// - STRING and VARCHAR are a table of VARCHAR2: an element has its own length, 3000 characters too with NLS_LANG in another set, what the block gives
///   it has no blanks behind it, and a parameter TABLE OF VARCHAR2 takes it;
/// - one passed to a parameter TABLE OF CHAR is ORA-06550 with PLS-00418 (array bind type must match PL/SQL table row type), as Oracle has it, and so
///   is another error of the block with its own text, also where the table goes whole;
/// - Java refuses a table as a whole where NLS_LANG and the database are in JA16SJIS, before the block;
/// - CHARZ, a table of CHAR, whose element has more than 2000 characters of the widest of NLS_LANG in another set than the database is refused in run before
///   the block, as Oracle gives it too small a LENGTH; one which the block only gives a value is not.
#[test]
#[ignore = "needs an Oracle database: set COBALTITE_ORACLE, see tools/oracle-test.sh"]
fn host_tables_of_string_varchar_and_charz_in_a_block_6_11() {
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("oracle-table-6-1-{}", std::process::id()));
    fs::create_dir_all(&work).unwrap();
    let data = [
        "01 TS.",
        "   05 S PIC X(3001) OCCURS 2.",
        "   05 Z PIC X(3001) OCCURS 2.",
        "EXEC SQL VAR S IS STRING(3001) END-EXEC.",
        "EXEC SQL VAR Z IS CHARZ(3001) END-EXEC.",
        "01 VT.",
        "   05 V OCCURS 2.",
        "      49 VL PIC S9(4) COMP-5.",
        "      49 VA PIC X(20).",
        "01 N PIC S9(9) COMP-5 VALUE 0.",
        "01 SHOWN PIC -9(6).",
        "01 CODE PIC -9(9).",
        "01 TYPES PIC 9 VALUE 0.",
        "01 NAMES PIC 9 VALUE 0.",
    ];
    let and = |of: &str, table: &str, more: &str| {
        format!("DECLARE TYPE T IS TABLE OF {of}\nINDEX BY BINARY_INTEGER; K NUMBER;\nPROCEDURE P(A T) IS\nBEGIN K := LENGTH(A(1)); END;\nBEGIN P(:{table}); {more}\n:N := K; END;")
    };
    let to = |of: &str, table: &str| and(of, table, "");
    // The name, the block, what is displayed (N, SQLCODE, S(2), whether SQLERRMC has PLS-00418 and PLS-00201), and what run and Java refuse, in a
    // database set of NLS_LANG (0) or another (1). WHOLE: what Java refuses with NLS_LANG and the database in JA16SJIS.
    type Refused = Option<&'static str>;
    const WHOLE: &str = "in a block of PL/SQL other than by its elements";
    let java_charz: Refused = Some("a host table of EXEC SQL VAR CHARZ or LONG in a block of PL/SQL");
    let short: Refused = Some("has 3000 bytes and goes as a CHAR, with NLS_LANG in US7ASCII");
    let cases: Vec<(&str, String, &str, [Refused; 2], Refused)> = vec![
        ("length", "BEGIN :N := LENGTH(:S(1)); END;".into(), " 003000| 000000000|A|00", [None; 2], None),
        ("given", "BEGIN :S(2) := 'ZZ'; :N := LENGTH(:S(2)); END;".into(), " 000002| 000000000|Z|00", [None; 2], None),
        ("varying", "BEGIN :V(2) := :V(1) || 'ZZ'; :N := LENGTH(:V(2)); END;".into(), " 000005| 000000000|A|00", [None; 2], None),
        ("varchar2", to("VARCHAR2(4000)", "S"), " 003000| 000000000|A|00", [None; 2], None),
        ("char", to("CHAR(4000)", "S"), " 000000|-000006550|A|10", [None; 2], None),
        ("varying-char", to("CHAR(20)", "V"), " 000000|-000006550|A|10", [None; 2], None),
        ("wrong-whole", and("VARCHAR2(4000)", "S", "K := NO_SUCH_NAME;"), " 000000|-000006550|A|01", [None; 2], None),
        ("wrong-read", "BEGIN :N := LENGTH(:S(1)) + NO_SUCH_NAME; END;".into(), " 000000|-000006550|A|01", [None; 2], None),
        ("wrong", "BEGIN :S(1) := NO_SUCH_NAME; END;".into(), " 000000|-000006550|A|01", [None; 2], None),
        ("charz", "BEGIN :N := LENGTH(:Z(1)); END;".into(), " 003000| 000000000|A|00", [None, short], java_charz),
        ("charz-given", "BEGIN :Z(1) := 'ZZ'; :N := 1; END;".into(), " 000001| 000000000|A|00", [None; 2], java_charz),
    ];
    let mut wrong = Vec::new();
    for (set, at) in database_of_each_set() {
        for (other, client) in [(0, set), (1, "US7ASCII")] {
            let database = work.join(format!("{set}-{client}.toml"));
            fs::write(&database, format!("format = 1\nenvironment = {{ NLS_LANG = \"AMERICAN_AMERICA.{client}\" }}\n\n[database]\nkind = \"oracle:23\"\nconnect = \"{at}\"\nplsql = \"database\"\n")).unwrap();
            for (name, block, shown_, by_run, by_java) in &cases {
                let mut statements: Vec<String> = [
                    "    MOVE LOW-VALUES TO TS.",
                    "    MOVE ALL \"A\" TO S(1)(1:3000) Z(1)(1:3000).",
                    "    MOVE \"A\" TO S(2)(1:1). MOVE \"A\" TO Z(2)(1:1).",
                    // An output VARCHAR has its greatest length before the block (19, 6.4.3 GUID-823348E3; 10.2, 6-8).
                    "    MOVE 3 TO VL(1). MOVE 20 TO VL(2). MOVE \"AAA\" TO VA(1) VA(2).",
                    "    EXEC SQL EXECUTE",
                ]
                .map(String::from)
                .to_vec();
                statements.extend(block.lines().map(|l| format!("    {}", l.trim_start())));
                statements.extend(["    END-EXEC.", "    MOVE N TO SHOWN. MOVE SQLCODE TO CODE.",
                    "    INSPECT SQLERRMC TALLYING TYPES FOR ALL \"PLS-00418\"", "      NAMES FOR ALL \"PLS-00201\".", "    DISPLAY SHOWN \"|\" CODE \"|\" S(2)(1:1) \"|\" TYPES NAMES."].map(String::from));
                let source = work.join(format!("{set}-{client}-{name}.cbl"));
                let text = t0535_program("TABLES61", &data, &statements);
                assert!(text.lines().all(|l| l.len() <= 72), "{text}");
                fs::write(&source, text).unwrap();
                let is_whole = block.contains("P(:") && set == "JA16SJIS" && other == 0;
                for (java, refused) in [(false, by_run[other]), (true, if is_whole { Some(WHOLE) } else { *by_java })] {
                    let out = t0535_way(&source, &["VARCHAR=YES"], java, None, &database, &work);
                    let right = match refused {
                        Some(why) => !out.status.success() && String::from_utf8_lossy(&out.stdout) == "BEFORE\n" && String::from_utf8_lossy(&out.stderr).contains(why),
                        None => out.status.success() && String::from_utf8_lossy(&out.stdout) == format!("BEFORE\n{shown_}\n"),
                    };
                    if !right {
                        wrong.push(format!("{set} {client} {name} {}: {}", if java { "Java" } else { "run" }, shown(&out)));
                    }
                }
            }
        }
    }
    let _ = fs::remove_dir_all(&work);
    assert!(wrong.is_empty(), "{}", wrong.join("\n\n"));
}

/// The databases of the tests which need one in AL32UTF8 and one in JA16SJIS, by their character set.
fn database_of_each_set() -> Vec<(&'static str, String)> {
    let mut databases = vec![("AL32UTF8", std::env::var("COBALTITE_ORACLE").expect("COBALTITE_ORACLE is the connect string of the database"))];
    match std::env::var("COBALTITE_ORACLE_JA16SJIS") {
        Ok(at) => databases.push(("JA16SJIS", at)),
        Err(_) => eprintln!("Skipped: no database in JA16SJIS (COBALTITE_ORACLE_JA16SJIS), see tools/oracle-db.sh"),
    }
    databases
}

/// The program `statements` with `data`, by `run` or Java, at the database `at` in `set`, which is that of NLS_LANG too.
fn at_a_database(set: &str, at: &str, name: &str, data: &[&str], statements: &[String], options: &[&str], java: bool, work: &Path) -> Output {
    try_at_a_database(set, at, name, data, statements, options, java, work).unwrap_or_else(|e| panic!("{set} {name}: {e}"))
}

/// `at_a_database`, with what the translator or javac says where there is no program in Java.
fn try_at_a_database(set: &str, at: &str, name: &str, data: &[&str], statements: &[String], options: &[&str], java: bool, work: &Path) -> Result<Output, String> {
    let database = work.join(format!("{set}.toml"));
    fs::write(&database, format!("format = 1\nenvironment = {{ NLS_LANG = \"AMERICAN_AMERICA.{set}\" }}\n\n[database]\nkind = \"oracle:23\"\nconnect = \"{at}\"\nplsql = \"database\"\n")).unwrap();
    let source = work.join(format!("{set}-{name}.cbl"));
    fs::write(&source, t0535_program("ATDB", data, statements)).unwrap();
    if !java {
        return Ok(t0535_way(&source, options, false, None, &database, work));
    }
    let args: Vec<String> = options.iter().flat_map(|o| ["--precompiler-option".to_string(), o.to_string()]).collect();
    let jars = [jdbc::ojdbc(), jdbc::orai18n()];
    java_one_with(&format!("{set}-{name}"), &source, &args, &database, work, None, if set == "JA16SJIS" { &jars } else { &jars[..1] })
}

/// A block which ends by RETURN gives its values back: "In an anonymous block, the RETURN statement exits its own block and all enclosing blocks"
/// (PL/SQL Language Reference 19, 8, "RETURN Statement in Anonymous Block"), the block of the program, not that which Java puts round it. Scalars and
/// host tables of texts, numbers and RAW (Pro*COBOL Programmer's Guide 10.2, 6-10 to 6-13), PICX=CHARF and VARCHAR2, at a database in AL32UTF8 and
/// one in JA16SJIS, run and Java; and an error of such a block has the same SQLERRMC in both, without a line for the call of Java.
#[test]
#[ignore = "needs an Oracle database: set COBALTITE_ORACLE, see tools/oracle-test.sh"]
fn a_block_which_ends_by_return_gives_its_values_back() {
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("oracle-return-{}", std::process::id()));
    fs::create_dir_all(&work).unwrap();
    let data = [
        "01 NM PIC X(4) VALUE \"OLD\".",
        "01 TS.",
        "   05 E PIC X(4) OCCURS 2 VALUE \"AB\".",
        "   05 X PIC S9(4) COMP-5 OCCURS 2 VALUE 3.",
        "   05 R PIC X(2) OCCURS 2 VALUE \"RS\".",
        "    EXEC SQL VAR R IS RAW(2) END-EXEC.",
        "01 N PIC S9(9) COMP-5 VALUE 0.",
        "01 A PIC -9(4).",
        "01 B PIC -9(4).",
        "01 C PIC -9(4).",
        "01 CODE PIC -9(6).",
    ];
    // The name, the block, and what NM, N, E, X and R have after it.
    let cases = [
        ("scalar", "BEGIN :NM := 'NEW'; :N := 5; RETURN; :N := 6; END;", "NEW  0005 AB  AB   0003 0003 RSRS"),
        ("inner", "BEGIN BEGIN :NM := 'NEW'; :N := 5; RETURN; END;\n:N := 6; END;", "NEW  0005 AB  AB   0003 0003 RSRS"),
        ("loop", "BEGIN FOR J IN 1 .. 9 LOOP :N := J;\nIF J = 4 THEN RETURN; END IF; END LOOP; END;", "OLD  0004 AB  AB   0003 0003 RSRS"),
        (
            "handler",
            "BEGIN RAISE NO_DATA_FOUND; EXCEPTION\nWHEN NO_DATA_FOUND THEN :NM := 'NEW'; RETURN; END;",
            "NEW  0000 AB  AB   0003 0003 RSRS",
        ),
        ("texts", "BEGIN :E(1) := 'NEW'; RETURN; END;", "OLD  0000 NEW AB   0003 0003 RSRS"),
        ("texts-read", "BEGIN BEGIN :E(2) := RTRIM(:E(1)) || 'C'; RETURN; END; END;", "OLD  0000 AB  ABC  0003 0003 RSRS"),
        ("numbers", "BEGIN :X(1) := 7; RETURN; END;", "OLD  0000 AB  AB   0007 0003 RSRS"),
        ("numbers-read", "BEGIN BEGIN :X(2) := :X(1) + 1; RETURN; END; END;", "OLD  0000 AB  AB   0003 0004 RSRS"),
        ("raw", "BEGIN BEGIN :R(2) := UTL_RAW.REVERSE(:R(1)); RETURN; END;\nEND;", "OLD  0000 AB  AB   0003 0003 RSSR"),
        // The RETURN of a subprogram leaves only that.
        (
            "own",
            "DECLARE PROCEDURE P IS BEGIN :N := 5; RETURN; :N := 6; END;\nBEGIN P; :NM := 'NEW'; END;",
            "NEW  0005 AB  AB   0003 0003 RSRS",
        ),
        // Labels, GOTO and a subprogram of the block in the procedure of Java.
        (
            "label",
            "<<Z>> DECLARE V NUMBER := 1;\nFUNCTION F RETURN NUMBER IS BEGIN RETURN 7; END;\nBEGIN Z.V := F; GOTO L; :NM := 'NO'; <<L>> :N := Z.V;\nRETURN; END Z;",
            "OLD  0007 AB  AB   0003 0003 RSRS",
        ),
    ];
    let mut wrong = Vec::new();
    for (set, at) in database_of_each_set() {
        for picx in ["PICX=CHARF", "PICX=VARCHAR2"] {
            for (name, block, after) in cases {
                // A label is no beginning of EXEC SQL EXECUTE, so the block is in another one.
                let block = if name == "label" { format!("BEGIN {block} END;") } else { block.to_string() };
                let mut statements = vec!["    EXEC SQL EXECUTE".to_string()];
                statements.extend(block.lines().map(|l| format!("    {l}")));
                statements.extend(
                    [
                        "    END-EXEC.",
                        "    IF SQLCODE NOT = 0 DISPLAY SQLERRMC.",
                        "    MOVE N TO A. MOVE X(1) TO B. MOVE X(2) TO C.",
                        "    DISPLAY NM A \" \" E(1) E(2) B C \" \" R(1) R(2).",
                    ]
                    .map(String::from),
                );
                for java in [false, true] {
                    let o = at_a_database(set, &at, &format!("{name}-{}", &picx[5..]), &data, &statements, &[picx], java, &work);
                    if shown(&o) != format!("exit Some(0)\n--- out\nBEFORE\n{after}\n--- errors\n") {
                        wrong.push(format!("{set} {picx} {name}, java {java}, expected {after}:\n{}", shown(&o)));
                    }
                }
            }
        }
        // The lines of ORA-06512 of an error of the block itself, and of a subprogram which it declares.
        for (name, block, lines) in [
            ("raise", "BEGIN\nIF :N = 1 THEN RETURN; END IF;\nRAISE_APPLICATION_ERROR(-20001, 'MINE'); END;", 1),
            ("raise-own", "DECLARE PROCEDURE P IS BEGIN\nRAISE_APPLICATION_ERROR(-20001, 'MINE'); END;\nBEGIN IF :N = 1 THEN RETURN; END IF;\nP; END;", 2),
        ] {
            let mut statements = vec!["    EXEC SQL EXECUTE".to_string()];
            statements.extend(block.lines().map(|l| format!("    {l}")));
            statements.extend(["    END-EXEC.", "    MOVE SQLCODE TO CODE. DISPLAY CODE. DISPLAY SQLERRMC."].map(String::from));
            let [run, java] = [false, true].map(|java| shown(&at_a_database(set, &at, name, &data, &statements, &["PICX=VARCHAR2"], java, &work)));
            // The driver has the page of the error after them.
            let of = |shown: &str| shown.lines().filter(|l| l.starts_with("ORA-") || l.starts_with("-0")).map(|l| l.trim_end().to_string()).collect::<Vec<_>>();
            if of(&run) != of(&java) || of(&run)[..2] != ["-020001", "ORA-20001: MINE"] || of(&run).len() != 2 + lines {
                wrong.push(format!("{set} {name}, run:\n{run}\nJava:\n{java}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n\n"));
    let _ = fs::remove_dir_all(&work);
}

/// A block without a RETURN statement of its own has the call stack of `run` in Java, where it is a block in that which Java puts round it: DBMS_UTILITY.FORMAT_CALL_STACK
/// (PL/SQL Packages and Types Reference 19, DBMS_UTILITY) gives the same lines, but for the addresses, and one of them is of an anonymous block. Scalars, a host
/// table and a subprogram which has a RETURN, at a database in AL32UTF8 and one in JA16SJIS.
#[test]
#[ignore = "needs an Oracle database: set COBALTITE_ORACLE, see tools/oracle-test.sh"]
fn a_block_without_return_has_the_call_stack_of_run() {
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("oracle-stack-{}", std::process::id()));
    fs::create_dir_all(&work).unwrap();
    let data = ["01 S PIC X(400).", "01 N PIC S9(9) COMP-5 VALUE 0.", "01 A PIC -9(4).", "01 TS.", "   05 X PIC S9(4) COMP-5 OCCURS 2 VALUE 3."];
    let stack = ":S := REPLACE(REGEXP_REPLACE(\nDBMS_UTILITY.FORMAT_CALL_STACK, '0x[0-9a-fA-F]+',\n'ADDRESS'), CHR(10), '/');";
    let count = ":N := REGEXP_COUNT(\nDBMS_UTILITY.FORMAT_CALL_STACK, 'anonymous block');";
    let cases = [
        ("scalar", format!("BEGIN\n{stack}\n{count}\nEND;")),
        ("table", format!("BEGIN\n:X(2) := :X(1) + 1;\n{stack}\n{count}\nEND;")),
        ("own", format!("DECLARE V NUMBER;\nFUNCTION F RETURN NUMBER IS BEGIN RETURN 7; END;\nBEGIN V := F;\n{stack}\n{count}\nEND;")),
    ];
    for (set, at) in database_of_each_set() {
        for (name, block) in &cases {
            let mut statements = vec!["    EXEC SQL EXECUTE".to_string()];
            statements.extend(block.lines().map(|l| format!("    {l}")));
            statements.extend(["    END-EXEC.", "    IF SQLCODE NOT = 0 DISPLAY SQLERRMC.", "    MOVE N TO A. DISPLAY \"BLOCKS\" A. DISPLAY S."].map(String::from));
            let [run, java] = [false, true].map(|java| shown(&at_a_database(set, &at, name, &data, &statements, &["PICX=CHARF"], java, &work)));
            assert!(run.contains("BLOCKS 0001\n") && run.contains("ADDRESS"), "{set} {name}, run:\n{run}");
            assert_eq!(java, run, "{set} {name}");
        }
    }
    let _ = fs::remove_dir_all(&work);
}

/// Host variables with two dots or a sign right after them in a block, FORALL i IN :lower..:upper with a host table (PL/SQL Language Reference 19,
/// Example 12-28, "Anonymous Block Bulk-Binds Input Host Array"), FOR, :A-:B and :A-(:B), at a database in AL32UTF8 and one in JA16SJIS, run and Java.
#[test]
#[ignore = "needs an Oracle database: set COBALTITE_ORACLE, see tools/oracle-test.sh"]
fn a_range_of_host_variables_plsql_example_12_28() {
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("oracle-range-{}", std::process::id()));
    fs::create_dir_all(&work).unwrap();
    let data = [
        "01 LO PIC S9(4) COMP-5 VALUE 2.",
        "01 HI PIC S9(4) COMP-5 VALUE 3.",
        "01 DS.",
        "   05 DEPTS PIC S9(4) COMP-5 OCCURS 3.",
        "01 N PIC S9(9) COMP-5 VALUE 0.",
        "01 D PIC S9(9) COMP-5 VALUE 0.",
        "01 A PIC -9(4).",
        "01 B PIC -9(4).",
    ];
    let statements = [
        "    MOVE 10 TO DEPTS(1). MOVE 20 TO DEPTS(2).",
        "    MOVE 30 TO DEPTS(3).",
        "    EXEC SQL EXECUTE BEGIN",
        "    FORALL I IN :LO..:HI DELETE FROM CBL_RANGE",
        "    WHERE K = :DEPTS(I);",
        "    FOR J IN :LO..:HI LOOP :N := :N + 1; END LOOP;",
        "    :D := :HI-:LO; :D := :HI-(:LO)+:D - 1; END; END-EXEC.",
        "    IF SQLCODE NOT = 0 DISPLAY SQLERRMC.",
        "    MOVE N TO A. MOVE D TO B. DISPLAY A B.",
        "    EXEC SQL SELECT COUNT(*), MIN(K) INTO :N, :D",
        "    FROM CBL_RANGE WHERE K > :HI-(:LO) END-EXEC.",
        "    MOVE N TO A. MOVE D TO B. DISPLAY A B.",
        "    EXEC SQL ROLLBACK END-EXEC.",
        // A comment right after a name (2.2.6 of the guide): the condition on the next line leaves out the row 30.
        "    EXEC SQL SELECT COUNT(*) INTO :N",
        "    FROM CBL_RANGE WHERE K > :LO--(key)",
        "    AND K < 30 END-EXEC.",
        "    EXEC SQL EXECUTE BEGIN :D := :HI--(:LO)",
        "    - 1; END; END-EXEC.",
        "    MOVE N TO A. MOVE D TO B. DISPLAY A B.",
    ]
    .map(String::from);
    for (set, at) in database_of_each_set() {
        use cobaltite_description::sql::database::Database;
        let mut db = cobaltite_description::sql::Oracle::new(at.clone(), None);
        db.connect("COBALTITE", "COBALTITE", None).unwrap_or_else(|e| panic!("COBALTITE/COBALTITE, which tools/oracle-db.sh makes: {e:?}"));
        let _ = db.execute(&"DROP TABLE CBL_RANGE".into(), &mut []);
        db.execute(&"CREATE TABLE CBL_RANGE AS SELECT LEVEL * 10 K FROM DUAL CONNECT BY LEVEL <= 3".into(), &mut []).unwrap();
        for java in [false, true] {
            let o = at_a_database(set, &at, "range", &data, &statements, &[], java, &work);
            assert_eq!(shown(&o), "exit Some(0)\n--- out\nBEFORE\n 0002 0001\n 0001 0010\n 0002 0002\n--- errors\n", "{set}, java {java}");
        }
        db.execute(&"DROP TABLE CBL_RANGE".into(), &mut []).unwrap();
        db.disconnect().unwrap();
    }
    let _ = fs::remove_dir_all(&work);
}

/// A function which a statement of SQL of a block calls has no OUT parameter (ORA-06572, Database Error Messages 19), but one in the index of a collection
/// of PL/SQL there can give its argument a value, as PL/SQL works the index out (no page tells it, measured at Oracle Database Free 23.26.4): so
/// `given_values` counts F(:A) in ARR(F(:A)). And USING right after FOR and IMMEDIATE is a function of that name, as it is no reserved word
/// (Tables D-1 and D-2 of the PL/SQL Language Reference 19). The same in run and Java.
#[test]
#[ignore = "needs an Oracle database: set COBALTITE_ORACLE, see tools/oracle-test.sh"]
fn an_index_in_a_statement_of_sql_of_a_block_is_of_plsql() {
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("oracle-index-{}", std::process::id()));
    fs::create_dir_all(&work).unwrap();
    let data = ["01 A PIC X(3).", "01 C PIC -9(5)."];
    let using = "FUNCTION USING(X IN OUT VARCHAR2)";
    let blocks: [&[&str]; 4] = [
        &["DECLARE TYPE L IS TABLE OF NUMBER;", "ARR L := L(7);", "BEGIN INSERT INTO CBL_INDEX", "VALUES (ARR(CBL_INDEX_F(:A))); END;"],
        &["BEGIN INSERT INTO CBL_INDEX", "VALUES (CBL_INDEX_F(:A)); END;"],
        &["DECLARE R SYS_REFCURSOR;", using, "RETURN VARCHAR2 IS BEGIN X := 'OUT';", "RETURN 'SELECT 1 FROM DUAL'; END;", "BEGIN OPEN R FOR USING(:A); CLOSE R; END;"],
        &["DECLARE", using, "RETURN VARCHAR2 IS BEGIN X := 'OUT';", "RETURN 'BEGIN NULL; END;'; END;", "BEGIN EXECUTE IMMEDIATE USING(:A); END;"],
    ];
    let mut statements = Vec::new();
    for block in blocks {
        statements.push("    MOVE \"IN\" TO A. EXEC SQL EXECUTE".to_string());
        statements.extend(block.iter().map(|l| format!("    {l}")));
        statements.push("    END-EXEC. MOVE SQLCODE TO C. DISPLAY C A.".to_string());
    }
    statements.push("    EXEC SQL ROLLBACK END-EXEC.".to_string());
    for (set, at) in database_of_each_set() {
        use cobaltite_description::sql::database::Database;
        let mut db = cobaltite_description::sql::Oracle::new(at.clone(), None);
        db.connect("COBALTITE", "COBALTITE", None).unwrap_or_else(|e| panic!("COBALTITE/COBALTITE, which tools/oracle-db.sh makes: {e:?}"));
        let _ = db.execute(&"DROP TABLE CBL_INDEX".into(), &mut []);
        db.execute(&"CREATE TABLE CBL_INDEX (N NUMBER)".into(), &mut []).unwrap();
        db.execute(&"CREATE OR REPLACE FUNCTION CBL_INDEX_F(X IN OUT VARCHAR2) RETURN NUMBER IS BEGIN X := 'OUT'; RETURN 1; END;".into(), &mut []).unwrap();
        for java in [false, true] {
            let o = at_a_database(set, &at, "index", &data, &statements, &[], java, &work);
            assert_eq!(shown(&o), "exit Some(0)\n--- out\nBEFORE\n 00000OUT\n-06572IN \n 00000OUT\n 00000OUT\n--- errors\n", "{set}, java {java}");
        }
        db.execute(&"DROP FUNCTION CBL_INDEX_F".into(), &mut []).unwrap();
        db.execute(&"DROP TABLE CBL_INDEX".into(), &mut []).unwrap();
        db.disconnect().unwrap();
    }
    let _ = fs::remove_dir_all(&work);
}

/// A CHARF is a CHAR in a statement of SQL of a block, compared blank-padded with a CHAR (Pro*COBOL Programmer's Guide 10.2, 4-23; SQL Language Reference 23,
/// "Blank-Padded and Nonpadded Comparison Semantics"), also where the statement makes a longer text with it, for which Java gives Oracle the size of the bind of
/// run (`CobolDatabase.widened`, `direct`): with 10 bytes, with 4001 and 32000, which are more than 4000 in the database, and with 1500 and NLS_LANG in
/// US7ASCII at a database in AL32UTF8, which only the bind of run makes so. The same in run and Java for each form which `CobolDatabase.inText` takes.
///
/// The forms which it does not take are refused in Java before the block, with the name of the form, except with 10 bytes, where they give what
/// run gives. What run gives for the others is shown, not pinned, as no page tells it. LATERAL, APPLY and NATURAL JOIN, which only a text of dynamic SQL
/// can have with a bind variable, are in the unit test of cobaltite-java. The way out of the guide, a variable of the block, is the same in both.
#[test]
#[ignore = "needs an Oracle database: set COBALTITE_ORACLE, see tools/oracle-test.sh"]
fn a_charf_in_a_block_which_makes_a_longer_text_is_compared_blank_padded() {
    use cobaltite_description::sql::database::Database;
    // The name, the lines of the block, and N where the pages tell it; without one run and Java only have to be the same.
    type Block = (String, Vec<String>, Option<i64>);
    let block = |name: &str, lines: &[&str], shows: Option<i64>| -> Block { (name.to_string(), lines.iter().map(|l| l.to_string()).collect(), shows) };
    let count = "BEGIN SELECT COUNT(*) INTO :N FROM CBL_LONGCMP";
    let longer = "AND LENGTH(:SP || 'X') > 0; END;";
    let mut taken = vec![
        block("PARAMETER", &["DECLARE PROCEDURE P(C IN CHAR) IS BEGIN", "SELECT COUNT(*) INTO :N FROM CBL_LONGCMP", "WHERE :NM = C AND LENGTH(:NM || 'X') > 0;", "END; BEGIN P(RPAD('A', {n}, 'A') || '  '); END;"], Some(1)),
        block("VARCHAR2", &["DECLARE PROCEDURE P(C IN VARCHAR2) IS BEGIN", "SELECT COUNT(*) INTO :N FROM CBL_LONGCMP", "WHERE :NM = C AND LENGTH(:NM || 'X') > 0;", "END; BEGIN P(RPAD('A', {n}, 'A') || '  '); END;"], Some(0)),
        block("COLUMN", &[count, "WHERE K = :SP", longer], Some(1)),
        block("LESS", &[count, "WHERE K <= :SP", longer], Some(1)),
        block("BETWEEN", &[count, "WHERE K BETWEEN 'A' AND :SP", longer], Some(1)),
        block("LIKE", &[count, "WHERE K LIKE :SP", longer], None),
        block("IN", &[count, "WHERE K IN ('Z', :SP)", longer], Some(1)),
        block("LITERAL", &[count, "WHERE :SP = 'AB'", longer], Some(1)),
        block("CASE", &["BEGIN SELECT COUNT(CASE K WHEN :SP THEN 1 END)", "+ 10 * SIGN(LENGTH(:SP || 'X'))", "INTO :N FROM CBL_LONGCMP; END;"], Some(11)),
        block("USING", &["BEGIN EXECUTE IMMEDIATE", "'SELECT COUNT(*) FROM CBL_LONGCMP WHERE ' ||", "'K = :A AND LENGTH(:B || ''X'') > 0'", "INTO :N USING :SP, :SP; END;"], Some(1)),
        // From the table, not DUAL: Oracle takes a statement of the shared pool which an earlier run of this test parsed with 32000 bytes also for 10,
        // which gives 32100 in place of 4000. The table is dropped first, and its statements with it.
        block("USING-RPAD", &["BEGIN EXECUTE IMMEDIATE", "'SELECT LENGTH(RPAD(:A, 32100)) FROM CBL_LONGCMP'", "INTO :N USING :SP; END;"], None),
        block("UPDATE", &["BEGIN UPDATE CBL_LONGCMP", "SET V = SUBSTR(:SP || 'X', 1, 2)", "WHERE K = :SP; :N := SQL%ROWCOUNT; END;"], Some(1)),
        block("MERGE-SET", &["BEGIN MERGE INTO CBL_LONGCMP USING DUAL", "ON (K = :SP) WHEN MATCHED THEN UPDATE", "SET V = SUBSTR(:SP || 'X', 1, 2);", ":N := SQL%ROWCOUNT; END;"], Some(1)),
        block("SET", &["BEGIN UPDATE CBL_LONGCMP SET L = :SP || 'X';", "SELECT LENGTH(L) INTO :N FROM CBL_LONGCMP; END;"], None),
        block("VALUES", &["BEGIN INSERT INTO CBL_LONGCMP (L)", "VALUES (:SP || 'X');", "SELECT LENGTH(L) INTO :N FROM CBL_LONGCMP", "WHERE K IS NULL;", "DELETE FROM CBL_LONGCMP WHERE K IS NULL; END;"], None),
        block("ITEM", &["DECLARE V VARCHAR2(32767); BEGIN", "SELECT :SP || 'X' INTO V FROM DUAL;", ":N := LENGTH(V); END;"], None),
        block("TYPE", &["BEGIN SELECT CASE WHEN DUMP(:SP) LIKE 'Typ=96 %'", "THEN 96 END * SIGN(LENGTH(:SP || 'X'))", "INTO :N FROM DUAL; END;"], Some(96)),
        block("RPAD-CASE", &["BEGIN SELECT LENGTH(RPAD(CASE WHEN K = :SP", "THEN :SP END, 32100)) INTO :N", "FROM CBL_LONGCMP; END;"], None),
        block("QUERY", &["BEGIN SELECT COUNT(*) INTO :N FROM (", "SELECT V || 'X' C FROM CBL_LONGCMP", "WHERE K = :SP); END;"], Some(1)),
        // As a text of dynamic SQL: the grammar has no || before IS NULL in a statement with a host variable yet.
        block("IS", &["BEGIN EXECUTE IMMEDIATE", "'SELECT COUNT(*) FROM CBL_LONGCMP WHERE ' ||", "':A || ''X'' IS NOT NULL' INTO :N USING :SP; END;"], Some(1)),
        block("LENGTHB", &["BEGIN SELECT LENGTHB(:SP || 'X') INTO :N", "FROM DUAL; END;"], None),
        block("INSTR", &["BEGIN SELECT INSTR(:SP || 'X', 'X') INTO :N", "FROM DUAL; END;"], None),
        block("COUNT", &["BEGIN SELECT COUNT(:SP || 'X') INTO :N", "FROM DUAL; END;"], Some(1)),
        block("CONCAT", &["BEGIN SELECT LENGTH(CONCAT(:SP, 'X')) INTO :N", "FROM DUAL; END;"], None),
        // Two rows which would be equal only blank-padded: DISTINCT, GROUP BY, ORDER BY and the set operators do not pad.
        block("DISTINCT", &["DECLARE V VARCHAR2(32767); BEGIN", "SELECT DISTINCT :SP || 'X' INTO V FROM DUAL;", ":N := LENGTH(V); END;"], None),
        block("COUNT-DISTINCT", &["BEGIN SELECT COUNT(DISTINCT CASE WHEN LEVEL = 1", "THEN :SP || 'X ' ELSE :SP || 'X' END) INTO :N", "FROM DUAL CONNECT BY LEVEL <= 2; END;"], Some(2)),
        block("GROUP", &["BEGIN SELECT COUNT(COUNT(*)) INTO :N", "FROM DUAL CONNECT BY LEVEL <= 2 GROUP BY CASE", "WHEN LEVEL = 1 THEN :SP || 'X ' ELSE :SQ || 'X'", "END; END;"], Some(2)),
        block("ORDER", &["BEGIN SELECT LEVEL INTO :N FROM DUAL CONNECT BY", "LEVEL <= 2 ORDER BY CASE WHEN LEVEL = 1", "THEN :SP || 'X' ELSE :SP || 'X ' END,", "LEVEL DESC FETCH FIRST 1 ROW ONLY; END;"], Some(1)),
        block("UNION", &["DECLARE TYPE T IS TABLE OF VARCHAR2(32767);", "V T; BEGIN SELECT :SP || 'X ' BULK COLLECT INTO V", "FROM DUAL UNION SELECT :SP || 'X' FROM DUAL;", ":N := V.COUNT; END;"], Some(2)),
        block("INTERSECT", &["DECLARE TYPE T IS TABLE OF VARCHAR2(32767);", "V T; BEGIN SELECT :SP || 'X ' BULK COLLECT INTO V", "FROM DUAL INTERSECT SELECT :SP || 'X' FROM DUAL;", ":N := V.COUNT; END;"], Some(0)),
        block("MINUS", &["DECLARE TYPE T IS TABLE OF VARCHAR2(32767);", "V T; BEGIN SELECT :SP || 'X ' BULK COLLECT INTO V", "FROM DUAL MINUS SELECT :SP || 'X' FROM DUAL;", ":N := V.COUNT; END;"], Some(1)),
        // The way out of the guide (docs/using/input/interpreters.md).
        block("VARIABLE", &["DECLARE V CHAR({n}) := :SP;", "BEGIN SELECT COUNT(*) INTO :N FROM CBL_LONGCMP", "WHERE K || 'X' = V || 'X'; END;"], None),
    ];
    // Each function of `CobolDatabase.OF_VARCHAR2` and `KEEPING`, in a longer text and compared.
    for function in [
        "ASCIISTR(:SP)", "CONVERT(:SP, 'AL32UTF8')", "LPAD(:SP, 32100)", "LTRIM(:SP, 'A')", "NVL(:SP, 'Z')", "REGEXP_REPLACE(:SP, 'B', 'CC')", "REGEXP_SUBSTR(:SP, '.*')",
        "REPLACE(:SP, 'B', 'CC')", "RPAD(:SP, 32100)", "RTRIM(:SP)", "SUBSTR(:SP, 2)", "SUBSTRB(:SP, 2)", "TRANSLATE(:SP, 'B', 'C')", "TRIM(:SP)", "INITCAP(:SP)", "LOWER(:SP)", "UPPER(:SP)",
    ] {
        let name = format!("F-{}", function.split('(').next().unwrap());
        taken.push(block(&name, &["BEGIN SELECT LENGTH(", function, "|| 'X') + CASE WHEN", function, "= K THEN 100000 ELSE 0 END", "INTO :N FROM CBL_LONGCMP; END;"], None));
    }
    // With NULL, by the indicator SI; then with a value which the block gives it afterwards, which Java refuses with NLS_LANG in another set.
    taken.push(block("NULL", &["BEGIN SELECT LENGTH(RPAD(CASE WHEN K = 'AB'", "THEN :SP:SI END || K, 9000)) INTO :N", "FROM CBL_LONGCMP; END;"], None));
    let given = block("NULL-GIVEN", &["BEGIN SELECT LENGTH(RPAD(CASE WHEN K = 'AB'", "THEN :SP:SI END || K, 9000)) INTO :N", "FROM CBL_LONGCMP; :SP:SI := 'X'; END;"], None);
    let subquery = "a subquery which gives it on";
    let not_taken: [(Block, &str); 7] = [
        (block("COMPARED", &[count, "WHERE :SP || 'X ' = :SQ || 'X'; END;"], None), "a longer text which is itself compared"),
        (block("COMPARED-UPPER", &[count, "WHERE UPPER(:SP || 'X ') = :SQ || 'X'; END;"], None), "a longer text which is itself compared"),
        (block("MERGE", &["BEGIN MERGE INTO CBL_LONGCMP T USING (SELECT", ":SP C FROM DUAL) S ON (T.K = S.C)", "WHEN MATCHED THEN UPDATE", "SET V = LENGTH(RPAD(S.C, 32100));", "SELECT TO_NUMBER(V) INTO :N FROM CBL_LONGCMP;", "UPDATE CBL_LONGCMP SET V = 'AB'; END;"], None), subquery),
        (block("FROM", &["BEGIN SELECT COUNT(*) INTO :N FROM (SELECT", ":SP || 'X' C FROM DUAL) WHERE ROWNUM = 1; END;"], None), subquery),
        (block("JOIN-USING", &["BEGIN SELECT COUNT(*) INTO :N FROM (SELECT", ":SP || 'X ' C FROM DUAL) A JOIN (SELECT", ":SP || 'X' C FROM DUAL) B USING (C); END;"], None), subquery),
        (block("ANY-VALUE", &["BEGIN SELECT COUNT(*) INTO :N FROM CBL_LONGCMP", "HAVING MAX(K) = ANY_VALUE(:SP || 'X'); END;"], None), "ANY_VALUE( )"),
        (block("DUMP", &["BEGIN SELECT TO_NUMBER(REGEXP_SUBSTR(DUMP(", ":SP || 'X'), '[0-9]+')) INTO :N FROM DUAL; END;"], None), "DUMP( )"),
    ];
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("oracle-longcmp-{}", std::process::id()));
    let mut wrong = Vec::new();
    for (set, at) in database_of_each_set() {
        let work = work.join(set);
        fs::create_dir_all(&work).unwrap();
        let mut db = cobaltite_description::sql::Oracle::new(at.clone(), None);
        db.connect("COBALTITE", "COBALTITE", None).unwrap_or_else(|e| panic!("COBALTITE/COBALTITE, which tools/oracle-db.sh makes: {e:?}"));
        let _ = db.execute(&"DROP TABLE CBL_LONGCMP".into(), &mut []);
        db.execute(&"CREATE TABLE CBL_LONGCMP (K CHAR(10), V VARCHAR2(10), L CLOB)".into(), &mut []).unwrap();
        db.execute(&"INSERT INTO CBL_LONGCMP VALUES ('AB', 'AB', NULL)".into(), &mut []).unwrap();
        db.commit().unwrap();
        let mut programs = vec![(set, 10), (set, 4001), (set, 32000)];
        if set == "AL32UTF8" {
            programs.push(("US7ASCII", 1500));
        }
        for (client, n) in programs {
            let data = [
                "01 N PIC S9(9) COMP-5.".to_string(),
                "01 SI PIC S9(4) COMP-5 VALUE -1.".to_string(),
                "01 SHOWN PIC -9(9).".to_string(),
                "01 CODE PIC -9(9).".to_string(),
                format!("01 NM PIC X({n}) VALUE ALL \"A\"."),
                format!("01 SP PIC X({n}) VALUE \"AB\"."),
                format!("01 SQ PIC X({n}) VALUE \"AB\"."),
            ];
            let data: Vec<&str> = data.iter().map(String::as_str).collect();
            let statements = |blocks: &[&Block]| {
                let mut statements = Vec::new();
                for (name, lines, _) in blocks {
                    statements.push("    MOVE -1 TO N. EXEC SQL EXECUTE".to_string());
                    statements.extend(lines.iter().map(|l| format!("    {}", l.replace("{n}", &n.to_string()))));
                    statements.push("    END-EXEC. MOVE SQLCODE TO CODE. MOVE N TO SHOWN.".to_string());
                    statements.push(format!("    DISPLAY \"{name}\" CODE SHOWN."));
                }
                statements.push("    EXEC SQL ROLLBACK END-EXEC.".to_string());
                statements
            };
            // An error is what the translator or javac says, so that one form does not hide the others.
            let way = |name: &str, blocks: &[&Block], java: bool| try_at_a_database(client, &at, &format!("longcmp{n}-{name}"), &data, &statements(blocks), &["PICX=CHARF"], java, &work);
            let mut both: Vec<&Block> = taken.iter().collect();
            if n == 10 {
                both.extend(not_taken.iter().map(|(b, _)| b));
            }
            if client == set {
                both.push(&given);
            }
            // Programs of a few blocks each.
            for (part, blocks) in both.chunks(12).enumerate() {
                let [run, java] = [false, true].map(|java| way(&format!("taken{part}"), blocks, java).map_or_else(|e| e, |o| shown(&o)));
                for (name, _, shows) in blocks {
                    if let Some(shows) = shows {
                        let line = format!("{name} {:09} {shows:09}", 0);
                        if !run.lines().any(|l| l == line) {
                            wrong.push(format!("{set} {client} {n}, run does not show {line}"));
                        }
                    }
                }
                if run != java || !run.starts_with("exit Some(0)") {
                    let differ: Vec<String> = run.lines().zip(java.lines()).filter(|(a, b)| a != b).map(|(a, b)| format!("  {a} | {b}")).collect();
                    wrong.push(format!("{set} {client} {n}, run | Java:\n{}\nrun\n{run}\nJava\n{java}", differ.join("\n")));
                }
            }
            if n == 10 {
                continue;
            }
            let others: Vec<&Block> = not_taken.iter().map(|(b, _)| b).collect();
            eprintln!("what run gives for the forms which Java refuses, {set}, NLS_LANG {client}, {n} bytes:\n{}", way("others", &others, false).map_or_else(|e| e, |o| shown(&o)));
            // One size of each kind is enough, as each is a program of its own.
            if n == 32000 {
                continue;
            }
            for (b, form) in &not_taken {
                let o = match way(&b.0, &[b], true) {
                    Ok(o) => o,
                    Err(e) => {
                        wrong.push(format!("{set} {client} {n}, {}: {e}", b.0));
                        continue;
                    }
                };
                let why = format!("which has || or a function such as RPAD or UPPER, here in {form}: it is not known that Java");
                if o.status.success() || o.stdout != b"BEFORE\n" || !String::from_utf8_lossy(&o.stderr).contains(&why) {
                    wrong.push(format!("{set} {client} {n}, {} is not refused for {form}\n{}", b.0, shown(&o)));
                }
            }
        }
        db.execute(&"DROP TABLE CBL_LONGCMP".into(), &mut []).unwrap();
        db.disconnect().unwrap();
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n\n"));
    let _ = fs::remove_dir_all(&work);
}

/// An element of a host table which a block only gives values, and which is NULL after it: a value which is too long leaves NULL in a new element of
/// a PL/SQL table where a handler goes on, and Java, which has the host table as such a table, cannot tell it from a NULL which the block gives, while run
/// keeps the value of the host variable. So Java refuses it after a block with an exception handler (PL/SQL Language Reference 19, "Exception
/// Handler"), for texts, CHARF and RAW, whatever made it NULL; not for numbers, of which no element is made then, not after a block which
/// only declares an exception, and not for a table which the driver binds itself, as run does: at a database in AL32UTF8 one of texts whose only place gets
/// a value (`asLocal` of CobolDatabase.java).
#[test]
#[ignore = "needs an Oracle database: set COBALTITE_ORACLE, see tools/oracle-test.sh"]
fn an_element_which_is_null_after_a_block_with_a_handler_in_java() {
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("oracle-null-given-{}", std::process::id()));
    fs::create_dir_all(&work).unwrap();
    let data = [
        "01 TS.",
        "   05 V PIC X(4) OCCURS 2 VALUE \"AB\".",
        "   05 R PIC X(4) OCCURS 2 VALUE \"RSTU\".",
        "    EXEC SQL VAR R IS RAW(4) END-EXEC.",
        "   05 X PIC S9(4) COMP-5 OCCURS 2 VALUE 3.",
        "01 IX.",
        "   05 I PIC S9(4) COMP-5 OCCURS 2 VALUE 0.",
        "01 CODE PIC -9(6).",
        "01 A PIC -9(4).",
    ];
    // What is displayed of the element: a text, the bytes of a RAW, a number.
    let text = "DISPLAY CODE \" \" V(1) I(1).";
    let raw = "DISPLAY CODE \" \" R(1) I(1).";
    let number = "MOVE X(1) TO A. DISPLAY CODE \" \" A.";
    let handler = "EXCEPTION WHEN OTHERS THEN NULL; END;";
    let varchar2 = "PICX=VARCHAR2";
    let charf = "PICX=CHARF";
    let own: &[&str] = &["AL32UTF8", "JA16SJIS"];
    let (bytes, none) = (&own[1..], &own[..0]);
    // The name, the option, the lines of the block, what is displayed, and the sets of the databases at which Java refuses it.
    let cases: [(&str, &str, [&str; 3], &str, &[&str]); 11] = [
        ("text-null", varchar2, ["BEGIN", ":V:I(1) := NULL;", handler], text, bytes),
        ("text-long", varchar2, ["BEGIN", ":V:I(1) := RPAD('A', 32767, 'A');", handler], text, bytes),
        ("text-two", varchar2, ["BEGIN :V:I(2) := 'X';", ":V:I(1) := NULL;", handler], text, own),
        ("number-two", varchar2, ["BEGIN :X(2) := 5;", ":X(1) := TO_NUMBER('A');", handler], number, none),
        ("charf-long", charf, ["BEGIN", ":V:I(1) := 'ABCDEF';", handler], text, own),
        ("charf-null", charf, ["BEGIN", ":V:I(1) := NULL;", handler], text, own),
        ("raw-null", varchar2, ["BEGIN", ":R:I(1) := NULL;", handler], raw, own),
        ("number-long", varchar2, ["BEGIN", ":X(1) := TO_NUMBER('A');", handler], number, none),
        ("text-declared", varchar2, ["DECLARE E EXCEPTION; BEGIN", ":V:I(1) := NULL;", "END;"], text, none),
        ("charf-declared", charf, ["DECLARE E EXCEPTION; BEGIN", ":V:I(1) := NULL;", "END;"], text, none),
        ("raw-declared", varchar2, ["DECLARE E EXCEPTION; BEGIN", ":R:I(1) := NULL;", "END;"], raw, none),
    ];
    let mut wrong = Vec::new();
    for (set, at) in database_of_each_set() {
        for (name, option, block, display, refused) in &cases {
            let mut statements = vec!["    EXEC SQL EXECUTE".to_string()];
            statements.extend(block.iter().map(|l| format!("    {l}")));
            statements.push("    END-EXEC. MOVE SQLCODE TO CODE.".to_string());
            statements.push(format!("    {display}"));
            let [run, java] = [false, true].map(|java| at_a_database(set, &at, &format!("null-{name}"), &data, &statements, &[*option], java, &work));
            if !run.status.success() {
                wrong.push(format!("{set} {name}, run\n{}", shown(&run)));
            }
            let why = "which is NULL after a block of PL/SQL with an exception handler";
            let refused = refused.contains(&set);
            let right = if refused { !java.status.success() && java.stdout == b"BEFORE\n" && String::from_utf8_lossy(&java.stderr).contains(why) } else { shown(&java) == shown(&run) };
            if !right {
                wrong.push(format!("{set} {name}, refused {refused}: run\n{}\nJava\n{}", shown(&run), shown(&java)));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n\n"));
    let _ = fs::remove_dir_all(&work);
}

/// A CHARF whose value ends with an incomplete character, X'E3' at a database in AL32UTF8 and X'82' at one in JA16SJIS, in a block: run binds it as a
/// CHAR of its bytes (Pro*COBOL Programmer's Guide 19c, 4.1.2.2 GUID-C6E97CC3, 6.6 GUID-F737A34F), and the block has each of them, while Oracle
/// drops such a character from a value which PL/SQL gives a CHAR variable, as that in which Java has a CHARF.
///
/// - The block only reads it, also as the argument of an IN parameter: Java does what run does. It is a CHAR there, so that PL/SQL and a statement of SQL
///   of the block compare it blank-padded with another CHAR (PL/SQL Language Reference 19, 3, "Value
///   Comparisons"), with one of VARCHAR2 not. An error of such a block has the same SQLERRMC in both.
/// - The block may give it a value, or the mode of the parameter is not known, or it is an element of a host table which goes in: Java refuses the block
///   before it runs.
/// - A table to whose elements the block only gives values does not go in, so that the bytes stay.
/// - A value which the block gives and which ends so comes back without the character, blank-padded, in both.
#[test]
#[ignore = "needs an Oracle database: set COBALTITE_ORACLE, see tools/oracle-test.sh"]
fn a_charf_which_ends_with_an_incomplete_character_in_a_block_guid_c6e97cc3() {
    use cobaltite_description::sql::database::Database;
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("oracle-incomplete-{}", std::process::id()));
    fs::create_dir_all(&work).unwrap();
    let mut wrong = Vec::new();
    for (set, at) in database_of_each_set() {
        let (value, last, given) = if set == "AL32UTF8" { ("414243E3", "E3", "41E3") } else { ("41424382", "82", "4182") };
        let byte = i32::from_str_radix(last, 16).unwrap();
        let mut db = cobaltite_description::sql::Oracle::new(at.clone(), None);
        db.connect("COBALTITE", "COBALTITE", None).unwrap_or_else(|e| panic!("COBALTITE/COBALTITE, which tools/oracle-db.sh makes: {e:?}"));
        for text in [
            "FUNCTION CBL_HALF(A IN CHAR) RETURN NUMBER AS BEGIN RETURN TO_NUMBER(RAWTOHEX(UTL_RAW.SUBSTR(UTL_RAW.CAST_TO_RAW(A), 4, 1)), 'XX'); END;",
            "PACKAGE CBL_HALFK AS TYPE T IS TABLE OF NUMBER INDEX BY BINARY_INTEGER; PROCEDURE P(X IN OUT T); END;",
            "PACKAGE BODY CBL_HALFK AS PROCEDURE P(X IN OUT T) IS BEGIN X(1) := 1; END; END;",
        ] {
            db.execute(&format!("CREATE OR REPLACE {text}").as_str().into(), &mut []).unwrap();
        }
        let nm = format!("01 NM PIC X(4) VALUE X\"{value}\".");
        let es = format!("   05 E PIC X(4) OCCURS 2 VALUE X\"{value}\".");
        let ot = format!("01 OT PIC X(4) VALUE X\"{value}\".");
        let data =
            [nm.as_str(), ot.as_str(), "01 TS.", es.as_str(), "   05 T PIC S9(4) COMP-5 OCCURS 2 VALUE 0.", "01 N PIC S9(9) COMP-5 VALUE 0.", "01 SHOWN PIC -9(4)."];
        let expression = |of: &str| format!(":N := TO_NUMBER(RAWTOHEX(UTL_RAW.SUBSTR(\nUTL_RAW.CAST_TO_RAW({of}), 4, 1)), 'XX');");
        let scalar = format!("the CHARF host variable of the bind variable 2 of a block of PL/SQL, to which the block may give a value, ends with X'{last}', an incomplete character");
        let element = format!("the element 1 of the CHARF host table of the bind variable 2 of a block of PL/SQL ends with X'{last}', an incomplete character");
        // The name, the block, what N, NM, E(1) and E(2) have after it ("SAME", or a text), and what Java refuses.
        // The bytes of NM and two blanks, as the CHAR parameter C, or the VARCHAR2 parameter C, of a procedure of the block.
        let compared = |kind: &str, body: &str| {
            format!("DECLARE PROCEDURE P(C IN {kind}) IS BEGIN\n{body}\nEND; BEGIN P(UTL_RAW.CAST_TO_VARCHAR2(\nHEXTORAW('{value}2020'))); END;")
        };
        let same = "IF :NM = C THEN :N := 1; ELSE :N := 2; END IF;";
        let cases: [(&str, String, i32, [&str; 3], Option<&str>); 12] = [
            ("compared", compared("CHAR", same), 1, ["SAME", "SAME", "SAME"], None),
            ("compared-varchar2", compared("VARCHAR2", same), 2, ["SAME", "SAME", "SAME"], None),
            ("compared-sql", compared("CHAR", "SELECT COUNT(*) INTO :N FROM DUAL WHERE :NM = C;"), 1, ["SAME", "SAME", "SAME"], None),
            ("compared-return", compared("CHAR", same).replace("))); END;", "))); RETURN; END;"), 1, ["SAME", "SAME", "SAME"], None),
            ("read", format!("BEGIN {} END;", expression(":NM")), byte, ["SAME", "SAME", "SAME"], None),
            ("in", "BEGIN :N := CBL_HALF(:NM); END;".to_string(), byte, ["SAME", "SAME", "SAME"], None),
            ("set", format!("BEGIN {}\n:NM := 'X'; END;", expression(":NM")), byte, ["X", "SAME", "SAME"], Some(&scalar)),
            (
                "unknown",
                "DECLARE PROCEDURE W(B NUMBER, A IN CHAR) AS\nBEGIN NULL; END; PROCEDURE W(B DATE, A IN OUT CHAR) AS\n\
                 BEGIN NULL; END; BEGIN W(TO_NUMBER(:N), :NM);\nCBL_HALFK.P(:T); :N := 10; END;"
                    .to_string(),
                10,
                ["SAME", "SAME", "SAME"],
                Some(&scalar),
            ),
            ("element", format!("BEGIN {} END;", expression(":E(1)")), byte, ["SAME", "SAME", "SAME"], Some(&element)),
            ("element-given", "BEGIN :N := 1; :E(1) := 'X'; END;".to_string(), 1, ["SAME", "X", "SAME"], None),
            ("gives", format!("BEGIN :N := 1; :NM := UTL_RAW.CAST_TO_VARCHAR2(\nHEXTORAW('{given}')); END;"), 1, ["A", "SAME", "SAME"], None),
            (
                "element-gives",
                format!("BEGIN :N := 1; :E(1) := UTL_RAW.CAST_TO_VARCHAR2(\nHEXTORAW('{given}')); END;"),
                1,
                ["SAME", "A", "SAME"],
                None,
            ),
        ];
        for (name, block, n, after, refused) in cases {
            let mut statements = Vec::new();
            if name == "gives" {
                // The value before is complete, as it goes in.
                statements.push("    MOVE SPACES TO NM.".to_string());
            }
            statements.push("    EXEC SQL EXECUTE".to_string());
            statements.extend(block.lines().map(|l| format!("    {l}")));
            statements.extend(["    END-EXEC.", "    IF SQLCODE NOT = 0 DISPLAY SQLERRMC.", "    MOVE N TO SHOWN. DISPLAY \"N\" SHOWN."].map(String::from));
            for of in ["NM", "E(1)", "E(2)"] {
                statements.push(format!("    IF {of} = OT DISPLAY \"SAME\" ELSE"));
                statements.push(format!("    IF {of}(2:3) = SPACES DISPLAY {of}(1:1)"));
                statements.push("    ELSE DISPLAY \"OTHER\".".to_string());
            }
            let expected = format!("exit Some(0)\n--- out\nBEFORE\nN {n:04}\n{}\n--- errors\n", after.join("\n"));
            for java in [false, true] {
                let o = at_a_database(set, &at, name, &data, &statements, &["PICX=CHARF"], java, &work);
                let right = match refused {
                    Some(why) if java => !o.status.success() && o.stdout == b"BEFORE\n" && String::from_utf8_lossy(&o.stderr).contains(why),
                    _ => shown(&o) == expected,
                };
                if !right {
                    wrong.push(format!("{set} {name}, java {java}, expected\n{expected}\n{}", shown(&o)));
                }
            }
        }
        // Two such variables in one block, one of them of 2500 bytes, more than a CHAR of SQL has, with a host table which the block reads and gives a value,
        // compared in PL/SQL and in SQL.
        let long = "01 LG PIC X(2500) VALUE ALL \"A\".";
        let mut two: Vec<&str> = data.to_vec();
        two.extend([long, "01 OG PIC X(2500)."]);
        for (name, statement) in [
            ("two", "IF :NM = C AND :LG = L THEN :T(2) := 1; END IF;"),
            ("two-sql", "SELECT COUNT(*) INTO :T(2) FROM DUAL\nWHERE :NM = C AND :LG = L;"),
        ] {
            let block = format!(
                "DECLARE PROCEDURE P(C IN CHAR, L IN CHAR) IS BEGIN\n:N := :T(1) + LENGTHB(:LG);\n{statement}\nEND; BEGIN P(\n\
                 UTL_RAW.CAST_TO_VARCHAR2(HEXTORAW('{value}2020')),\nRPAD('A', 2499, 'A') ||\nUTL_RAW.CAST_TO_VARCHAR2(HEXTORAW('{last}2020'))); END;"
            );
            let mut statements = vec![format!("    MOVE X\"{last}\" TO LG(2500:1). MOVE LG TO OG."), "    MOVE 7 TO T(1).".to_string(), "    EXEC SQL EXECUTE".to_string()];
            statements.extend(block.lines().map(|l| format!("    {l}")));
            statements.extend(
                [
                    "    END-EXEC.",
                    "    IF SQLCODE NOT = 0 DISPLAY SQLERRMC.",
                    "    MOVE N TO SHOWN. DISPLAY \"N\" SHOWN.",
                    "    MOVE T(1) TO SHOWN. DISPLAY \"T1\" SHOWN.",
                    "    MOVE T(2) TO SHOWN. DISPLAY \"T2\" SHOWN.",
                    "    IF NM = OT AND LG = OG DISPLAY \"SAME\".",
                ]
                .map(String::from),
            );
            for java in [false, true] {
                let o = at_a_database(set, &at, name, &two, &statements, &["PICX=CHARF"], java, &work);
                if shown(&o) != "exit Some(0)\n--- out\nBEFORE\nN 2507\nT1 0007\nT2 0001\nSAME\n--- errors\n" {
                    wrong.push(format!("{set} {name}, java {java}:\n{}", shown(&o)));
                }
            }
        }
        let statements = [
            "    EXEC SQL EXECUTE BEGIN",
            "    :N := LENGTHB(:NM);",
            "    RAISE_APPLICATION_ERROR(-20001, 'MINE'); END;",
            "    END-EXEC.",
            "    DISPLAY SQLERRMC.",
        ]
        .map(String::from);
        let [run, java] = [false, true].map(|java| shown(&at_a_database(set, &at, "raise", &data, &statements, &["PICX=CHARF"], java, &work)));
        let of = |shown: &str| shown.lines().filter(|l| l.starts_with("ORA-")).map(|l| l.trim_end().to_string()).collect::<Vec<_>>();
        if of(&run) != of(&java) || of(&run).len() != 2 || of(&run)[0] != "ORA-20001: MINE" {
            wrong.push(format!("{set} raise, run:\n{run}\nJava:\n{java}"));
        }
        for what in ["FUNCTION CBL_HALF", "PACKAGE CBL_HALFK"] {
            db.execute(&format!("DROP {what}").as_str().into(), &mut []).unwrap();
        }
        db.disconnect().unwrap();
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n\n"));
    let _ = fs::remove_dir_all(&work);
}

/// An element of a host table of texts which has more bytes in the character set of the database than in NLS_LANG, 20000 of JA16SJIS and 30000 of
/// AL32UTF8, goes into a block whole (Pro*COBOL Programmer's Guide 10.2, 6-10), run and Java: the driver is told the bytes of NLS_LANG, and the
/// local table of Java has those of the database.
#[test]
#[ignore = "needs an Oracle database: set COBALTITE_ORACLE, see tools/oracle-test.sh"]
fn an_element_which_is_longer_in_the_set_of_the_database_6_10() {
    let at = std::env::var("COBALTITE_ORACLE").expect("COBALTITE_ORACLE is the connect string of the database");
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("oracle-longer-{}", std::process::id()));
    fs::create_dir_all(&work).unwrap();
    let database = work.join("database.toml");
    fs::write(
        &database,
        format!("format = 1\nenvironment = {{ NLS_LANG = \"AMERICAN_AMERICA.JA16SJIS\" }}\n\n[database]\nkind = \"oracle:23\"\nconnect = \"{at}\"\nplsql = \"database\"\n"),
    )
    .unwrap();
    let statements = [
        "    MOVE ALL X\"82A0\" TO E(1). MOVE E(1) TO E(2).",
        "    EXEC SQL EXECUTE",
        "    BEGIN :N := LENGTHB(:E(1)) + LENGTHB(:E(2)); END;",
        "    END-EXEC.",
        "    IF SQLCODE NOT = 0 DISPLAY SQLERRMC.",
        "    MOVE N TO SHOWN. DISPLAY \"N\" SHOWN.",
    ]
    .map(String::from);
    let source = work.join("longer.cbl");
    fs::write(&source, t0535_program("LONGER", &["01 TS.", "   05 E PIC X(20000) OCCURS 2.", "01 N PIC S9(9) COMP-5 VALUE 0.", "01 SHOWN PIC -9(6)."], &statements)).unwrap();
    for java in [false, true] {
        assert_eq!(shown(&t0535_way(&source, &["PICX=VARCHAR2"], java, None, &database, &work)), "exit Some(0)\n--- out\nBEFORE\nN 060000\n--- errors\n", "java {java}");
    }
    let _ = fs::remove_dir_all(&work);
}

/// T0656: host tables of EXEC SQL VAR ... IS RAW, VARRAW and LONG VARRAW in a block of PL/SQL are PL/SQL tables of RAW (Pro*COBOL
/// Programmer's Guide 10.2, 6-10 to 6-13, Table 6-1 on 6-11), IN, OUT and IN OUT, at a database in AL32UTF8 and one in JA16SJIS, run and
/// Java. The bytes are X'82A0FF00', which are no text of either set.
///
/// - "elements": the block names the elements, `:V(1)`; "whole": the table is the argument of a procedure of a package, which Java refuses
///   before the block runs, as "the values can be only numeric or string" of a PL/SQL table which the driver binds (JDBC Java API Reference
///   19, OraclePreparedStatement.setPlsqlIndexTable).
/// - What an element does not hold as it is, is refused as for a host variable which is no table (`a_raw_in_a_block_or_call_t0526`): more
///   bytes than it has, with no point; fewer than a RAW has, USQ070; fewer than the data of a VARRAW, USQ078; more than its length field was
///   before, USQ096, whole at `unguaranteed`.
/// - "kept": the elements of a VARRAW which the block only reads keep the data after their length, also with a length of 0, NULL in PL/SQL.
/// - "other": a block which reads one element and gives one a value gives back the whole table: another VARRAW element with two bytes is USQ078, and
///   one with none is NULL, which without an indicator is ORA-01405 (14-30), after the block ran. Where the block only gives a value, each element
///   before that one comes back NULL (`a_host_table_which_a_block_only_gives_values_t0656`).
/// - "null": NULL in and out through an indicator table (6-2, 6-11), by the elements, and whole in run alone.
/// - An element of 32767 bytes, the most of a RAW of PL/SQL (PL/SQL Language Reference 19, Table 3-1), goes and comes; one of 32768 is
///   refused by both before the block is sent.
///
/// LONG RAW: tests/oracle-refused/raw-table-block.cbl; also with the interpreter of PL/SQL and with the answers: tests/oracle/rawtable.cbl.
#[test]
#[ignore = "needs an Oracle database: set COBALTITE_ORACLE, see tools/oracle-test.sh"]
fn a_host_table_of_raw_in_a_block_t0656() {
    use cobaltite_description::sql::database::Database;
    let mut databases = vec![("AL32UTF8", std::env::var("COBALTITE_ORACLE").expect("COBALTITE_ORACLE is the connect string of the database"))];
    match std::env::var("COBALTITE_ORACLE_JA16SJIS") {
        Ok(at) => databases.push(("JA16SJIS", at)),
        Err(_) => eprintln!("Skipped: no database in JA16SJIS (COBALTITE_ORACLE_JA16SJIS), see tools/oracle-db.sh"),
    }
    let jars = [jdbc::ojdbc(), jdbc::orai18n()];
    let mut wrong = Vec::new();
    for (set, at) in databases {
        let mut db = cobaltite_description::sql::Oracle::new(at.clone(), None);
        db.connect("COBALTITE", "COBALTITE", None).unwrap_or_else(|e| panic!("COBALTITE/COBALTITE, which tools/oracle-db.sh makes: {e:?}"));
        // P does what the blocks of "elements" do; Q replaces a NULL and gives one.
        db.execute(&"CREATE OR REPLACE PACKAGE CBL_T0656K AS TYPE T IS TABLE OF RAW(32767) INDEX BY BINARY_INTEGER; PROCEDURE P(A IN OUT T, B OUT T, N NUMBER); PROCEDURE Q(A IN OUT T); END;".into(), &mut []).unwrap();
        db.execute(
            &"CREATE OR REPLACE PACKAGE BODY CBL_T0656K AS \
              PROCEDURE P(A IN OUT T, B OUT T, N NUMBER) AS BEGIN A(1) := UTL_RAW.REVERSE(A(1)); B(1) := UTL_RAW.SUBSTR(HEXTORAW('82A0FF0001'), 1, N); B(2) := HEXTORAW('31323334'); END; \
              PROCEDURE Q(A IN OUT T) AS BEGIN IF A(1) IS NULL THEN A(1) := HEXTORAW('41424344'); END IF; A(2) := NULL; END; END;"
                .into(),
            &mut [],
        )
        .unwrap();
        let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("oracle-t0656-{set}-{}", std::process::id()));
        fs::create_dir_all(&work).unwrap();
        let database = work.join("database.toml");
        fs::write(&database, format!("format = 1\nenvironment = {{ NLS_LANG = \"AMERICAN_AMERICA.{set}\" }}\n\n[database]\nkind = \"oracle:23\"\nconnect = \"{at}\"\nplsql = \"database\"\n")).unwrap();
        let ways = |source: &Path, java: bool, level: Option<&str>| -> Output {
            if !java {
                return t0535_way(source, &[], false, level, &database, &work);
            }
            let args: Vec<String> = level.iter().flat_map(|l| ["--unspecified".to_string(), l.to_string()]).collect();
            let name = format!("{}-{}", source.file_stem().unwrap().to_string_lossy(), level.unwrap_or("default"));
            java_one_with(&name, source, &args, &database, &work, None, if set == "JA16SJIS" { &jars } else { &jars[..1] }).unwrap_or_else(|e| panic!("{name}: {e}"))
        };
        let ways = &ways;
        let mut jobs: Vec<Job> = Vec::new();
        let refused = &|o: &Output, why: &str| !o.status.success() && o.stdout == b"BEFORE\n" && String::from_utf8_lossy(&o.stderr).contains(why);
        // The host table: its declaration, and whether its elements have a length field.
        let kinds: [(&str, &[&str], bool); 3] = [
            ("raw", &["01 VS.", "   05 V PIC X(4) OCCURS 2 VALUE ALL \"*\".", "    EXEC SQL VAR V IS RAW(4) END-EXEC."], false),
            (
                "varraw",
                &["01 VS.", "   05 V OCCURS 2.", "      10 V-LEN PIC S9(4) COMP.", "      10 V-ARR PIC X(4) VALUE ALL \"*\".", "    EXEC SQL VAR V IS VARRAW(4) END-EXEC."],
                true,
            ),
            (
                "longvarraw",
                &["01 VS.", "   05 V OCCURS 2.", "      10 V-LEN PIC S9(9) COMP.", "      10 V-ARR PIC X(4) VALUE ALL \"*\".", "    EXEC SQL VAR V IS LONG VARRAW(4) END-EXEC."],
                true,
            ),
        ];
        for (kind, declared, varying) in kinds {
            let name = if varying { "V-ARR" } else { "V" };
            for how in ["elements", "whole"] {
                // The bytes which the first element gets, and its length field before the block.
                for (n, before) in [(4, 4), (5, 4), (2, 4), (4, 3)] {
                    if !varying && before == 3 {
                        continue;
                    }
                    let mut data = vec!["01 GS.", "   05 G PIC X(3) OCCURS 2 VALUE X\"0082A0\".", "    EXEC SQL VAR G IS RAW(3) END-EXEC.", "01 N PIC S9(9) COMP-5."];
                    data.extend(declared);
                    let mut statements = vec![format!("    MOVE {n} TO N.")];
                    if varying {
                        statements.push(format!("    MOVE {before} TO V-LEN(1). MOVE 4 TO V-LEN(2)."));
                    }
                    let block: &[&str] = match how {
                        "elements" => &[
                            "    EXEC SQL EXECUTE BEGIN",
                            "    :V(1) := UTL_RAW.SUBSTR(HEXTORAW('82A0FF0001'), 1, :N);",
                            "    :V(2) := HEXTORAW('31323334');",
                            "    :G(1) := UTL_RAW.REVERSE(:G(1)); END;",
                            "    END-EXEC.",
                        ],
                        _ => &["    EXEC SQL EXECUTE BEGIN CBL_T0656K.P(:G, :V, :N); END;", "    END-EXEC."],
                    };
                    statements.extend(block.iter().map(|l| l.to_string()));
                    statements.push("    IF SQLCODE NOT = 0 DISPLAY SQLERRMC.".to_string());
                    statements.push("    IF GS NOT = X\"A082000082A0\" DISPLAY \"G\".".to_string());
                    statements.push(format!("    IF {name}(1) = X\"82A0FF00\" DISPLAY \"BYTES\"."));
                    statements.push(format!("    IF {name}(2) = \"1234\" DISPLAY \"SECOND\"."));
                    if varying {
                        statements.push("    IF V-LEN(1) = 4 AND V-LEN(2) = 4 DISPLAY \"FOUR\".".to_string());
                    }
                    let source = work.join(format!("t0656-{set}-{kind}-{how}-{n}-{before}.cbl"));
                    fs::write(&source, t0535_program("T0656", &data, &statements)).unwrap();
                    let whole = if varying { "BEFORE\nBYTES\nSECOND\nFOUR\n" } else { "BEFORE\nBYTES\nSECOND\n" };
                    for java in [false, true] {
                        // What the message has, and whether `unguaranteed` accepts it.
                        let refusal = match (n, before) {
                            _ if java && how == "whole" => Some(("not supported in Java: the host table of EXEC SQL VAR RAW, VARRAW or LONG VARRAW of the bind variable", false)),
                            (5, _) => Some(("which has 4 bytes: the Pro*COBOL Programmer's Guide (26, 6.1.3.2", false)),
                            (2, _) if !varying => Some(("USQ070 unspecified.sql.raw-shorter-than-fixed-raw", false)),
                            (2, _) => Some(("USQ078 unspecified.sql.varraw-rest", false)),
                            (4, 3) => Some(("USQ096 unspecified.sql.block-varchar-short-length", true)),
                            _ => None,
                        };
                        for level in [None, Some("unguaranteed")] {
                            if refusal.is_none() && level.is_some() {
                                continue;
                            }
                            let source = source.clone();
                            jobs.push(Box::new(move || {
                                let o = ways(&source, java, level);
                                let right = match refusal {
                                    None => o.status.success() && o.stdout == whole.as_bytes() && o.stderr.is_empty(),
                                    Some((why, true)) if level.is_some() => o.status.success() && o.stdout == whole.as_bytes() && String::from_utf8_lossy(&o.stderr).contains(why),
                                    Some((why, _)) => refused(&o, why),
                                };
                                (!right).then(|| format!("{set} {kind} {how} {n} bytes, {before} before, java {java} {level:?}:\n{}", shown(&o)))
                            }));
                        }
                    }
                }
            }
            if varying {
                // "kept": two bytes and none, only read.
                let mut data = vec!["01 N PIC S9(9) COMP-5 VALUE 0."];
                data.extend(declared);
                let statements = [
                    "    MOVE 2 TO V-LEN(1). MOVE 0 TO V-LEN(2).",
                    "    EXEC SQL EXECUTE BEGIN",
                    "    :N := UTL_RAW.LENGTH(:V(1));",
                    "    IF :V(2) IS NULL THEN :N := :N + 10; END IF; END;",
                    "    END-EXEC.",
                    "    IF SQLCODE NOT = 0 DISPLAY SQLERRMC.",
                    "    IF N = 12 DISPLAY \"READ\".",
                    "    IF V-LEN(1) = 2 AND V-LEN(2) = 0 DISPLAY \"LENGTHS\".",
                    "    IF V-ARR(1) = \"****\" AND V-ARR(2) = \"****\" DISPLAY \"KEPT\".",
                ]
                .map(String::from);
                let source = work.join(format!("t0656-{set}-{kind}-kept.cbl"));
                fs::write(&source, t0535_program("T0656", &data, &statements)).unwrap();
                for java in [false, true] {
                    let source = source.clone();
                    jobs.push(Box::new(move || {
                        let o = ways(&source, java, None);
                        (shown(&o) != "exit Some(0)\n--- out\nBEFORE\nREAD\nLENGTHS\nKEPT\n--- errors\n").then(|| format!("{set} {kind} kept, java {java}:\n{}", shown(&o)))
                    }));
                }
                // The block has the table as OUT, or with "read" as IN OUT.
                for (length, read) in [(2, true), (2, false), (0, true), (0, false)] {
                    let statements = [
                        format!("    MOVE {length} TO V-LEN(1). MOVE 4 TO V-LEN(2)."),
                        "    EXEC SQL EXECUTE BEGIN".to_string(),
                        format!("    :V(2) := {}; END;", if read { "UTL_RAW.REVERSE(:V(2))" } else { "HEXTORAW('31323334')" }),
                        "    END-EXEC.".to_string(),
                        "    IF SQLCODE = -1405 DISPLAY \"NULL\".".to_string(),
                        "    IF V-ARR(1) = \"****\" DISPLAY \"KEPT\".".to_string(),
                    ];
                    let source = work.join(format!("t0656-{set}-{kind}-other-{length}-{read}.cbl"));
                    fs::write(&source, t0535_program("T0656", declared, &statements)).unwrap();
                    for java in [false, true] {
                        let source = source.clone();
                        jobs.push(Box::new(move || {
                            let o = ways(&source, java, None);
                            let right = if length == 2 && read { refused(&o, "USQ078 unspecified.sql.varraw-rest") } else { shown(&o) == "exit Some(0)\n--- out\nBEFORE\nNULL\nKEPT\n--- errors\n" };
                            (!right).then(|| format!("{set} {kind} other, {length} bytes, read {read}, java {java}:\n{}", shown(&o)))
                        }));
                    }
                }
            } else {
                let mut data = vec!["01 IS-S.", "   05 I PIC S9(4) COMP-5 OCCURS 2 VALUE 0."];
                data.extend(declared);
                let blocks: [(&str, &[&str], &[bool]); 2] = [
                    ("whole", &["    EXEC SQL EXECUTE BEGIN CBL_T0656K.Q(:V:I); END;"], &[false]),
                    (
                        "elements",
                        &["    EXEC SQL EXECUTE BEGIN IF :V:I(1) IS NULL THEN", "    :V:I(1) := HEXTORAW('41424344'); END IF;", "    :V:I(2) := NULL; END;"],
                        &[false, true],
                    ),
                ];
                for (how, block, javas) in blocks {
                    let mut statements = vec!["    MOVE -1 TO I(1)."];
                    statements.extend(block);
                    statements.extend([
                        "    END-EXEC.",
                        "    IF SQLCODE NOT = 0 DISPLAY SQLERRMC.",
                        "    IF I(1) = 0 AND I(2) = -1 DISPLAY \"INDICATORS\".",
                        "    IF V(1) = \"ABCD\" DISPLAY \"VALUE\".",
                    ]);
                    let statements: Vec<String> = statements.into_iter().map(String::from).collect();
                    let source = work.join(format!("t0656-{set}-{kind}-null-{how}.cbl"));
                    fs::write(&source, t0535_program("T0656", &data, &statements)).unwrap();
                    for &java in javas {
                        let source = source.clone();
                        jobs.push(Box::new(move || {
                            let o = ways(&source, java, None);
                            (shown(&o) != "exit Some(0)\n--- out\nBEFORE\nINDICATORS\nVALUE\n--- errors\n").then(|| format!("{set} {kind} null {how}, java {java}:\n{}", shown(&o)))
                        }));
                    }
                }
            }
        }
        for n in [32767, 32768] {
            let element = format!("   05 V PIC X({n}) OCCURS 2 VALUE ALL \"a\".");
            let data = ["01 N PIC S9(9) COMP-5 VALUE 0.", "01 VS.", element.as_str(), "    EXEC SQL VAR V IS RAW END-EXEC."];
            let statements = [
                format!("    MOVE \"b\" TO V(1)({n}:1)."),
                "    EXEC SQL EXECUTE BEGIN :N := UTL_RAW.LENGTH(:V(1));".to_string(),
                "    :V(2) := UTL_RAW.REVERSE(:V(1)); END;".to_string(),
                "    END-EXEC.".to_string(),
                "    IF SQLCODE NOT = 0 DISPLAY SQLERRMC.".to_string(),
                format!("    IF N = {n} AND V(2)(1:2) = \"ba\" DISPLAY \"ALL\"."),
            ];
            let source = work.join(format!("t0656-{set}-long-{n}.cbl"));
            fs::write(&source, t0535_program("T0656", &data, &statements)).unwrap();
            for java in [false, true] {
                let why = "the element 1 of the host table of the bind variable 2 of a block of PL/SQL has 32768 bytes, more than the 32767 of a RAW of PL/SQL (PL/SQL Language Reference 19, Table 3-1)";
                let levels: &[Option<&str>] = if n == 32768 { &[None, Some("unguaranteed")] } else { &[None] };
                for level in levels {
                    let o = ways(&source, java, *level);
                    let right = if n == 32768 { refused(&o, why) } else { shown(&o) == "exit Some(0)\n--- out\nBEFORE\nALL\n--- errors\n" };
                    if !right {
                        wrong.push(format!("{set} an element of {n} bytes, java {java} {level:?}:\n{}", shown(&o)));
                    }
                }
            }
        }
        wrong.extend(parallel::each(&jobs, || (), |_, job| job()).into_iter().flatten());
        drop(jobs);
        db.execute(&"DROP PACKAGE CBL_T0656K".into(), &mut []).unwrap();
        db.disconnect().unwrap();
        let _ = fs::remove_dir_all(&work);
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n\n"));
}

/// T0662: an empty text which a block of PL/SQL only reads stays empty, at a database in AL32UTF8 and one in JA16SJIS, run and Java alike:
/// a VARCHAR whose length field is 0 (Pro*COBOL Programmer's Guide 10.2, 6-1, 6-2), and a PIC X of blanks with PICX=VARCHAR2, which
/// strips them (4-23). For PL/SQL it is NULL ("PL/SQL treats any zero-length string as a NULL value", PL/SQL Language Reference 19, 3), and
/// Java got it back so: SQLCODE -1405, or -1 in the indicator.
///
/// - Kept: an expression, an IN parameter, static, dynamic and in a block with a cursor variable or a host table. For an IN parameter Java has
///   the database compile the block, without executing it (PL/SQL Packages and Types Reference 19, GUID-9723D6EA), and where that does not tell, as
///   with a host table as a whole, it takes the mode of the declaration in the block or of ALL_ARGUMENTS (Database Reference 19, GUID-1F535054).
/// - NULL in both: an IN OUT parameter which the procedure leaves, also of a procedure with a quoted name, and an assignment.
/// - Refused in Java alone, where the declarations of one name in the block do not agree on the mode ("overloaded"): before the block a host table
///   as a whole; after it an empty scalar, and at JA16SJIS an empty element after the last which the block names. The index of a loop
///   which surely runs from one number to another names its elements (T0686).
#[test]
#[ignore = "needs an Oracle database: set COBALTITE_ORACLE, see tools/oracle-test.sh"]
fn an_empty_text_which_a_block_only_reads_t0662() {
    use cobaltite_description::sql::database::Database;
    let mut databases = vec![("AL32UTF8", std::env::var("COBALTITE_ORACLE").expect("COBALTITE_ORACLE is the connect string of the database"))];
    match std::env::var("COBALTITE_ORACLE_JA16SJIS") {
        Ok(at) => databases.push(("JA16SJIS", at)),
        Err(_) => eprintln!("Skipped: no database in JA16SJIS (COBALTITE_ORACLE_JA16SJIS), see tools/oracle-db.sh"),
    }
    let jars = [jdbc::ojdbc(), jdbc::orai18n()];
    let options = ["VARCHAR=YES", "PICX=VARCHAR2"];
    let mut wrong = Vec::new();
    for (set, at) in databases {
        let mut db = cobaltite_description::sql::Oracle::new(at.clone(), None);
        db.connect("COBALTITE", "COBALTITE", None).unwrap_or_else(|e| panic!("COBALTITE/COBALTITE, which tools/oracle-db.sh makes: {e:?}"));
        for procedure in [
            "CBL_T0662R(A IN VARCHAR2, N OUT NUMBER) AS BEGIN N := NVL(LENGTH(A), 0) + 10; END;",
            "CBL_T0662U(A IN OUT VARCHAR2, N OUT NUMBER) AS BEGIN N := NVL(LENGTH(A), 0) + 10; END;",
            "\"Cbl_T0662q\"(A IN OUT VARCHAR2, N OUT NUMBER) AS BEGIN N := NVL(LENGTH(A), 0) + 10; END;",
            "CBL_T0662C(C OUT SYS_REFCURSOR, A IN VARCHAR2) AS BEGIN OPEN C FOR SELECT NVL(LENGTH(A), 0) + 10 FROM DUAL; END;",
        ] {
            db.execute(&format!("CREATE OR REPLACE PROCEDURE {procedure}").as_str().into(), &mut []).unwrap();
        }
        for package in [
            "PACKAGE CBL_T0662K AS TYPE T IS TABLE OF NUMBER INDEX BY BINARY_INTEGER; PROCEDURE P(X IN OUT T); PROCEDURE Q(A OUT VARCHAR2, X IN OUT T); PROCEDURE R(A IN VARCHAR2, X IN OUT T); END;",
            "PACKAGE BODY CBL_T0662K AS PROCEDURE P(X IN OUT T) IS BEGIN X(1) := 1; END; \
             PROCEDURE Q(A OUT VARCHAR2, X IN OUT T) IS BEGIN X(1) := 1; END; \
             PROCEDURE R(A IN VARCHAR2, X IN OUT T) IS BEGIN X(1) := 1; END; END;",
        ] {
            db.execute(&format!("CREATE OR REPLACE {package}").as_str().into(), &mut []).unwrap();
        }
        let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("oracle-t0662-{set}-{}", std::process::id()));
        fs::create_dir_all(&work).unwrap();
        let database = work.join("database.toml");
        fs::write(&database, format!("format = 1\nenvironment = {{ NLS_LANG = \"AMERICAN_AMERICA.{set}\" }}\n\n[database]\nkind = \"oracle:23\"\nconnect = \"{at}\"\nplsql = \"database\"\n")).unwrap();
        let data = [
            "01 TXT.",
            "   49 TXT-LEN PIC S9(4) COMP-5 VALUE 0.",
            "   49 TXT-ARR PIC X(4) VALUE \"****\".",
            "01 BL PIC X(4) VALUE SPACES.",
            "01 I PIC S9(4) COMP-5 VALUE 0.",
            "01 N PIC S9(9) COMP-5 VALUE 0.",
            "01 TS.",
            "   05 T PIC S9(4) COMP-5 OCCURS 2 VALUE 0.",
            "   05 E PIC X(4) OCCURS 2 VALUE SPACES.",
            "01 CV SQL-CURSOR.",
            "01 Q PIC X(60).",
        ];
        const KEPT: &str = "KEPT";
        const NULL: &str = "NULL";
        let cases: [(&str, &[&str], &str); 31] = [
            (
                "scalar-overloaded",
                &[
                    "    EXEC SQL EXECUTE DECLARE PROCEDURE W(A IN VARCHAR2) AS",
                    "    BEGIN NULL; END; PROCEDURE W(A IN OUT VARCHAR2, B DATE) AS",
                    "    BEGIN NULL; END; BEGIN W(:TXT); CBL_T0662K.P(:T); :N := 10;",
                    "    END; END-EXEC.",
                ],
                "REFUSED",
            ),
            (
                "table-overloaded",
                &[
                    "    EXEC SQL EXECUTE DECLARE PROCEDURE W(X IN CBL_T0662K.T)",
                    "    AS BEGIN NULL; END; PROCEDURE W(X IN OUT CBL_T0662K.T,",
                    "    B DATE) AS BEGIN NULL; END; BEGIN W(:T); :N := 10; END;",
                    "    END-EXEC.",
                ],
                "REFUSED",
            ),
            (
                "element-overloaded",
                &[
                    "    EXEC SQL EXECUTE DECLARE PROCEDURE W(A OUT VARCHAR2) AS",
                    "    BEGIN A := 'X'; END; PROCEDURE W(A IN OUT VARCHAR2, B DATE)",
                    "    AS BEGIN NULL; END; BEGIN W(:E(1)); END;",
                    "    END-EXEC.",
                    "    IF SQLCODE = 0 IF E(1) = \"X\" MOVE SPACES TO E(1)",
                    "    MOVE 10 TO N.",
                ],
                "REFUSED",
            ),
            ("read", &["    EXEC SQL EXECUTE BEGIN", "    :N := NVL(LENGTH(:TXT), 0) + 10; END;", "    END-EXEC."], KEPT),
            ("blank", &["    EXEC SQL EXECUTE BEGIN", "    :N := NVL(LENGTH(:BL), 0) + 10; END;", "    END-EXEC."], KEPT),
            ("in", &["    EXEC SQL EXECUTE BEGIN CBL_T0662R(:TXT, :N); END;", "    END-EXEC."], KEPT),
            ("blank-in", &["    EXEC SQL EXECUTE BEGIN CBL_T0662R(:BL, :N); END;", "    END-EXEC."], KEPT),
            ("indicator", &["    EXEC SQL EXECUTE BEGIN CBL_T0662R(:TXT:I, :N); END;", "    END-EXEC."], KEPT),
            (
                "dynamic",
                &[
                    "    MOVE \"BEGIN CBL_T0662R(:A, :B); END;\" TO Q.",
                    "    EXEC SQL PREPARE S FROM :Q END-EXEC.",
                    "    EXEC SQL EXECUTE S USING :TXT, :N END-EXEC.",
                ],
                KEPT,
            ),
            (
                "cursor",
                &[
                    "    EXEC SQL ALLOCATE :CV END-EXEC.",
                    "    EXEC SQL EXECUTE BEGIN CBL_T0662C(:CV, :TXT); END;",
                    "    END-EXEC.",
                    "    IF SQLCODE = 0 EXEC SQL FETCH :CV INTO :N END-EXEC.",
                ],
                KEPT,
            ),
            ("table", &["    EXEC SQL EXECUTE BEGIN", "    :N := NVL(LENGTH(:TXT), 0) + 10; :T(1) := 1; END;", "    END-EXEC."], KEPT),
            ("elements", &["    EXEC SQL EXECUTE BEGIN", "    :N := NVL(LENGTH(:E(1)), 0) + 10; END;", "    END-EXEC."], KEPT),
            ("table-in", &["    EXEC SQL EXECUTE BEGIN CBL_T0662R(:TXT, :N);", "    :T(1) := 1; END;", "    END-EXEC."], KEPT),
            ("out", &["    EXEC SQL EXECUTE BEGIN CBL_T0662U(:TXT:I, :N); END;", "    END-EXEC."], "INDICATOR"),
            ("quoted", &["    EXEC SQL EXECUTE BEGIN \"Cbl_T0662q\"(:TXT:I, :N); END;", "    END-EXEC."], "INDICATOR"),
            ("quoted-lines", &["    EXEC SQL EXECUTE BEGIN \"Cbl_T0662q\" /* A, N */", "    (:TXT:I, :N); END;", "    END-EXEC."], "INDICATOR"),
            ("element-in", &["    EXEC SQL EXECUTE BEGIN CBL_T0662R(:E(1), :N); END;", "    END-EXEC."], KEPT),
            // The other host table as a whole is of the type of the package, so that compiling the block without it does not tell that E(1)
            // is IN; the data dictionary does.
            ("element-in-whole", &["    EXEC SQL EXECUTE BEGIN CBL_T0662R(:E(1), :N);", "    CBL_T0662K.P(:T); END;", "    END-EXEC."], KEPT),
            // OUT: NULL in both. The errors of compiling have PLS-00363 for this call beside that for the other one.
            (
                "element-out-whole",
                &[
                    "    MOVE \"Y\" TO E(2).",
                    "    EXEC SQL EXECUTE DECLARE PROCEDURE W(A OUT VARCHAR2)",
                    "    AS BEGIN NULL; END; BEGIN W(:E(1)); CBL_T0662K.P(:T); END;",
                    "    END-EXEC.",
                ],
                NULL,
            ),
            // In the same call as the whole table: compiling names the OUT argument (PLS-00363) beside the wrong type of the table, and for an IN
            // one only the latter.
            (
                "element-out-same-call",
                &["    MOVE \"Y\" TO E(2).", "    EXEC SQL EXECUTE BEGIN CBL_T0662K.Q(:E(1), :T); END;", "    END-EXEC."],
                NULL,
            ),
            (
                "element-in-same-call",
                &["    EXEC SQL EXECUTE BEGIN CBL_T0662K.R(:E(1), :T); END;", "    END-EXEC.", "    MOVE 10 TO N."],
                KEPT,
            ),
            // A NULL for an empty element, whose indicator is -1.
            (
                "element-null",
                &[
                    "    EXEC SQL EXECUTE DECLARE PROCEDURE W(J NUMBER,",
                    "    A OUT VARCHAR2) AS BEGIN A := CASE J WHEN 1 THEN 'X' END;",
                    "    END; BEGIN W(2, :E:T(2));",
                    "    END; END-EXEC.",
                    "    IF SQLCODE = 0 IF T(2) = -1 AND T(1) = -1 MOVE -1 TO I.",
                ],
                "INDICATOR",
            ),
            (
                "element-in-out-null",
                &[
                    "    EXEC SQL EXECUTE DECLARE PROCEDURE W(J NUMBER,",
                    "    A IN OUT VARCHAR2) AS BEGIN A := CASE J WHEN 1 THEN 'X' END;",
                    "    END; BEGIN W(2, :E:T(2));",
                    "    END; END-EXEC.",
                    "    IF SQLCODE = 0 IF T(2) = -1 AND T(1) = -1 MOVE -1 TO I.",
                ],
                "INDICATOR",
            ),
            (
                "element-loop",
                &[
                    "    EXEC SQL EXECUTE DECLARE PROCEDURE W(J NUMBER,",
                    "    A OUT VARCHAR2) AS BEGIN A := CASE J WHEN 1 THEN 'X' END;",
                    "    END; BEGIN FOR J IN 1 .. 2 LOOP W(J, :E:T(J)); END LOOP;",
                    "    END; END-EXEC.",
                    "    IF SQLCODE = 0 IF T(2) = -1 AND T(1) = 0 MOVE -1 TO I.",
                ],
                "INDICATOR",
            ),
            (
                "element-in-out-loop",
                &[
                    "    EXEC SQL EXECUTE DECLARE PROCEDURE W(J NUMBER,",
                    "    A IN OUT VARCHAR2) AS BEGIN A := CASE J WHEN 1 THEN 'X' END;",
                    "    END; BEGIN FOR J IN 1 .. 2 LOOP W(J, :E:T(J)); END LOOP;",
                    "    END; END-EXEC.",
                    "    IF SQLCODE = 0 IF T(2) = -1 AND T(1) = 0 MOVE -1 TO I.",
                ],
                "INDICATOR",
            ),
            // The empty element after the last of the loop stays with OUT, also where the call may not run.
            (
                "element-out-loop-first",
                &[
                    "    EXEC SQL EXECUTE DECLARE PROCEDURE W(A OUT VARCHAR2)",
                    "    AS BEGIN A := 'X'; END;",
                    "    BEGIN FOR J IN 1 .. 1 LOOP W(:E(J)); END LOOP; END;",
                    "    END-EXEC.",
                    "    IF SQLCODE = 0 IF E(1) = \"X\" MOVE SPACES TO E(1)",
                    "    MOVE 10 TO N.",
                ],
                KEPT,
            ),
            (
                "element-out-loop-if",
                &[
                    "    EXEC SQL EXECUTE DECLARE PROCEDURE W(A OUT VARCHAR2)",
                    "    AS BEGIN A := 'X'; END;",
                    "    BEGIN FOR J IN 1 .. 2 LOOP",
                    "    IF J = 1 THEN W(:E(J)); END IF; END LOOP; END;",
                    "    END-EXEC.",
                    "    IF SQLCODE = 0 IF E(1) = \"X\" MOVE SPACES TO E(1)",
                    "    MOVE 10 TO N.",
                ],
                KEPT,
            ),
            // An OUT argument of a call which does not run: no element gets a value, so that the empty text stays.
            (
                "element-out-not-run",
                &[
                    "    MOVE \"Y\" TO E(2).",
                    "    EXEC SQL EXECUTE DECLARE PROCEDURE W(A OUT VARCHAR2)",
                    "    AS BEGIN A := 'X'; END;",
                    "    BEGIN IF :N = 1 THEN W(:E:T(1)); END IF; :N := 10; END;",
                    "    END-EXEC.",
                    "    IF E(2) = \"Y\" MOVE SPACES TO E(2).",
                    "    IF SQLCODE = 0 AND T(1) = -1 MOVE -1 TO I.",
                ],
                KEPT,
            ),
            // The empty element after the one which the block names stays with OUT, and is NULL with IN OUT, which goes in.
            (
                "element-out",
                &[
                    "    EXEC SQL EXECUTE DECLARE PROCEDURE W(A OUT VARCHAR2)",
                    "    AS BEGIN A := 'X'; END; BEGIN W(:E(1)); END;",
                    "    END-EXEC.",
                    "    IF SQLCODE = 0 IF E(1) = \"X\" MOVE SPACES TO E(1)",
                    "    MOVE 10 TO N.",
                ],
                KEPT,
            ),
            (
                "element-in-out",
                &[
                    "    EXEC SQL EXECUTE DECLARE PROCEDURE W(A IN OUT VARCHAR2)",
                    "    AS BEGIN A := 'X'; END; BEGIN W(:E(1)); END;",
                    "    END-EXEC.",
                    "    IF SQLCODE = 0 IF E(1) = \"X\" MOVE SPACES TO E(1)",
                    "    MOVE 10 TO N.",
                ],
                NULL,
            ),
            ("set", &["    EXEC SQL EXECUTE BEGIN :TXT := NULL; END;", "    END-EXEC."], NULL),
        ];
        for (name, block, how) in cases {
            let mut statements: Vec<String> = block.iter().map(|l| l.to_string()).collect();
            statements.extend(
                [
                    "    IF SQLCODE = -1405 DISPLAY \"NULL\"",
                    "    ELSE IF SQLCODE NOT = 0 DISPLAY SQLERRMC",
                    "    ELSE IF I = -1 DISPLAY \"INDICATOR\"",
                    "    ELSE IF N = 10 AND TXT-LEN = 0 AND BL = SPACES",
                    "    AND E(1) = SPACES AND E(2) = SPACES DISPLAY \"KEPT\".",
                ]
                .map(String::from),
            );
            let source = work.join(format!("t0662-{set}-{name}.cbl"));
            fs::write(&source, t0535_program("T0662", &data, &statements)).unwrap();
            for java in [false, true] {
                let o = if java {
                    let args: Vec<String> = options.iter().flat_map(|o| ["--precompiler-option".to_string(), o.to_string()]).collect();
                    java_one_with(name, &source, &args, &database, &work, None, if set == "JA16SJIS" { &jars } else { &jars[..1] }).unwrap_or_else(|e| panic!("{name}: {e}"))
                } else {
                    t0535_way(&source, &options, false, None, &database, &work)
                };
                // At AL32UTF8 the driver binds the table of an element which only gets a value, and gives back as NULL what run does.
                let told = set == "AL32UTF8" && name == "element-overloaded";
                let right = if how == "REFUSED" && java && !told {
                    !o.status.success()
                        && o.stdout == b"BEFORE\n"
                        && String::from_utf8_lossy(&o.stderr).contains("refused after the block ran") == (name != "table-overloaded")
                        && String::from_utf8_lossy(&o.stderr).contains(if name == "table-overloaded" {
                            "not supported in Java: the host table of the bind variable 1 as a whole, the argument 1 of W, in a block of PL/SQL, where neither the block nor the data dictionary tells"
                        } else if name == "element-overloaded" {
                            "not supported in Java: what the block of PL/SQL leaves in the element 2 of the host table of the bind variable 1, an empty value"
                        } else {
                            "not supported in Java: what the block of PL/SQL leaves in the bind variable 1, an empty value"
                        })
                } else {
                    let printed = if how == "REFUSED" { KEPT } else { how };
                    shown(&o) == format!("exit Some(0)\n--- out\nBEFORE\n{printed}\n--- errors\n")
                };
                if !right {
                    wrong.push(format!("{set} {name}, java {java}:\n{}", shown(&o)));
                }
            }
        }
        db.execute(&"DROP PACKAGE CBL_T0662K".into(), &mut []).unwrap();
        for procedure in ["CBL_T0662R", "CBL_T0662U", "CBL_T0662C", "\"Cbl_T0662q\""] {
            db.execute(&format!("DROP PROCEDURE {procedure}").as_str().into(), &mut []).unwrap();
        }
        db.disconnect().unwrap();
        let _ = fs::remove_dir_all(&work);
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n\n"));
}

/// T0571: the length field of a VARCHAR which goes into a block of PL/SQL or CALL (Pro*COBOL Programmer's Guide 10.2, 6-1, 6-2, 6-8; 4-21) is
/// refused where it is negative or more than the declared length, before the statement goes to the database: the procedure, which keeps a
/// row by an autonomous transaction, was not called. With 0 and the declared length it is. Run and Java, at the default level and with
/// `unguaranteed`, as it is no point of the policy; with 0 the value it gives back is longer than the length field was, the point
/// USQ096 (T0634), so that the run ends after the call at the default level. Without a database: `a_length_field_out_of_range_before_a_block_6_1` of
/// crates/cobaltite-interp/tests/sql/cases.rs.
#[test]
#[ignore = "needs an Oracle database: set COBALTITE_ORACLE, see tools/oracle-test.sh"]
fn a_length_field_out_of_range_before_a_block_t0571() {
    use cobaltite_description::sql::database::Database;
    let at = std::env::var("COBALTITE_ORACLE").expect("COBALTITE_ORACLE is the connect string of the database");
    let mut db = cobaltite_description::sql::Oracle::new(at.clone(), None);
    db.connect("COBALTITE", "COBALTITE", None).unwrap_or_else(|e| panic!("COBALTITE/COBALTITE, which tools/oracle-db.sh makes: {e:?}"));
    let _ = db.execute(&"DROP TABLE CBL_T0571L".into(), &mut []);
    db.execute(&"CREATE TABLE CBL_T0571L (N NUMBER(4))".into(), &mut []).unwrap();
    db.execute(
        &"CREATE OR REPLACE PROCEDURE CBL_T0571Q(T IN OUT VARCHAR2) AS PRAGMA AUTONOMOUS_TRANSACTION; BEGIN INSERT INTO CBL_T0571L VALUES (1); COMMIT; T := 'x'; END;".into(),
        &mut [],
    )
    .unwrap();
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("oracle-t0571l-{}", std::process::id()));
    fs::create_dir_all(&work).unwrap();
    let database = work.join("database.toml");
    fs::write(&database, format!("format = 1\nenvironment = {{ NLS_LANG = \"AMERICAN_AMERICA.US7ASCII\" }}\n\n[database]\nkind = \"oracle:23\"\nconnect = \"{at}\"\nplsql = \"database\"\n")).unwrap();
    let mut wrong = Vec::new();
    for (how, statement) in [("block", "EXECUTE BEGIN CBL_T0571Q(:TXT); END;"), ("call", "CALL CBL_T0571Q(:TXT)")] {
        for n in [-1, 0, 20, 21] {
            let data = ["01 TXT.", "   49 TXT-LEN PIC S9(4) COMP-5.", "   49 TXT-ARR PIC X(20) VALUE \"y\"."];
            let statements = [format!("    MOVE {n} TO TXT-LEN."), format!("    EXEC SQL {statement} END-EXEC."), "    DISPLAY \"GIVEN \" TXT-ARR(1:1).".to_string()];
            let source = work.join(format!("t0571l-{how}-{}.cbl", if n < 0 { "negative".to_string() } else { n.to_string() }));
            fs::write(&source, t0535_program("T0571L", &data, &statements)).unwrap();
            for java in [false, true] {
                for level in [None, Some("unguaranteed")] {
                    let o = t0535_way(&source, &["VARCHAR=YES"], java, level, &database, &work);
                    let called = db.execute(&"DELETE FROM CBL_T0571L".into(), &mut []).unwrap();
                    db.commit().unwrap();
                    let right = if n == 0 && level.is_none() {
                        called == 1 && !o.status.success() && o.stdout == b"BEFORE\n" && String::from_utf8_lossy(&o.stderr).contains("USQ096")
                    } else if (0..=20).contains(&n) {
                        called == 1 && o.status.success() && o.stdout == b"BEFORE\nGIVEN x\n"
                    } else {
                        called == 0 && !o.status.success() && o.stdout == b"BEFORE\n" && String::from_utf8_lossy(&o.stderr).contains("the length of TXT is not from 0 to 20")
                    };
                    if !right {
                        wrong.push(format!("{how} {n} java {java} {level:?}, called {called} times:\n{}", shown(&o)));
                    }
                }
            }
        }
    }
    db.execute(&"DROP PROCEDURE CBL_T0571Q".into(), &mut []).unwrap();
    db.execute(&"DROP TABLE CBL_T0571L".into(), &mut []).unwrap();
    db.disconnect().unwrap();
    assert!(wrong.is_empty(), "{}", wrong.join("\n\n"));
    let _ = fs::remove_dir_all(&work);
}

/// T0605: a text of each character set of the client at a database in AL32UTF8 and at one in JA16SJIS, whose bytes in the set of the
/// database can be more (or fewer) than those which the program has: in a CHARF and a VARCHAR2 host variable (PICX, Pro*COBOL
/// Programmer's Guide 10.2, 4-23, 4-34), in a block of PL/SQL and in SQL, around the limits of 2000, 4000, 16383 and 32767 bytes.
/// The size of a bind is left to the program (OCI Programmer's Guide 19c, GUID-2A4C92CD). What `run` gives is measured on Oracle
/// Database Free 23.26.4 and the same in Java (at JA16SJIS with orai18n.jar), but where Java refuses before the statement is sent,
/// at the default level and with `unguaranteed`:
/// - a CHARF of more than 32767 bytes in a block, which `run` sends as a LONG: PL/SQL gives its LENGTH, and ORA-22998 for its LENGTHB;
/// - a text whose bind in `run` has at most 32767 bytes and which grows over 32767 in the set of the database, which Oracle refuses
///   (ORA-01460, ORA-01461), but takes from the JDBC driver into a LONG or CLOB column (also through EXECUTE USING DESCRIPTOR);
/// - a PIC N of more than 16383 characters (Pro*COBOL Developer's Guide 26, 14.8.5) in EXECUTE USING.
///
/// Without orai18n.jar the JDBC driver itself fails a text of more than 16383 characters in a block at the database in JA16SJIS
/// (ORA-17056), before the block runs. A PIC N of supplementary characters (four bytes of UTF-8 in two units of UTF-16) goes up to
/// the 32764 bytes of UTF-8 of the national bind.
#[test]
#[ignore = "needs an Oracle database: set COBALTITE_ORACLE, see tools/oracle-test.sh"]
fn a_text_in_the_set_of_the_database_t0605() {
    use cobaltite_description::sql::database::Database;
    let mut databases = vec![("AL32UTF8", std::env::var("COBALTITE_ORACLE").expect("COBALTITE_ORACLE is the connect string of the database"))];
    match std::env::var("COBALTITE_ORACLE_JA16SJIS") {
        Ok(at) => databases.push(("JA16SJIS", at)),
        Err(_) => eprintln!("Skipped: no database in JA16SJIS (COBALTITE_ORACLE_JA16SJIS), see tools/oracle-db.sh"),
    }
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("oracle-t0605s-{}", std::process::id()));
    fs::create_dir_all(&work).unwrap();
    const TABLES: [(&str, &str); 5] = [("V", "VARCHAR2(4000)"), ("C", "CHAR(2000)"), ("L", "LONG"), ("M", "NVARCHAR2(2000)"), ("B", "CLOB")];
    // Name and text of each statement.
    const STATEMENTS: [(&str, &str); 7] = [
        ("BLK", "BEGIN :1 := LENGTHB(:2); END;"),
        ("SEL", "SELECT LENGTHB(:1) FROM DUAL"),
        ("VC2", "INSERT INTO CBL_T0605SV VALUES (:1)"),
        ("CHR", "INSERT INTO CBL_T0605SC VALUES (:1)"),
        ("LNG", "INSERT INTO CBL_T0605SL VALUES (:1)"),
        ("NVC", "INSERT INTO CBL_T0605SM VALUES (:1)"),
        ("CLB", "INSERT INTO CBL_T0605SB VALUES (:1)"),
    ];
    let mut open = Vec::new();
    for (_, at) in &databases {
        let mut db = cobaltite_description::sql::Oracle::new(at.clone(), None);
        db.connect("COBALTITE", "COBALTITE", None).unwrap_or_else(|e| panic!("COBALTITE/COBALTITE, which tools/oracle-db.sh makes: {e:?}"));
        for (table, kind) in TABLES {
            let _ = db.execute(&format!("DROP TABLE CBL_T0605S{table}").as_str().into(), &mut []);
            db.execute(&format!("CREATE TABLE CBL_T0605S{table} (X {kind})").as_str().into(), &mut []).unwrap();
        }
        open.push(db);
    }
    // The bytes of the widest character of NLS_LANG `set`.
    let widest = |set: &str| match set {
        "AL32UTF8" => 4,
        "JA16SJIS" => 2,
        _ => 1,
    };
    // The bytes of `n` bytes of the character `hex` of NLS_LANG in the set of the database.
    let grown = |database: &str, hex: &str, n: usize| match (database, hex) {
        ("AL32UTF8", "82A0") => n / 2 * 3,
        ("AL32UTF8", "B1") => n * 3,
        ("JA16SJIS", "E38182") => n / 3 * 2,
        _ => n,
    };
    // The bytes of the bind of `run` for a value of `n` bytes: a CHAR of the characters of a CHARF, of its bytes in a block
    // (`Oracle::bind_one`), and a VARCHAR2 as `text_chars` has it, in a block `given_bytes`.
    let bind = |name: &str, picx: &str, set: &str, n: usize| {
        let w = widest(set);
        match picx {
            "CHARF" if name == "BLK" => n,
            "CHARF" => n * w,
            _ if n <= 8191 * w => 8191 * w,
            _ if name == "BLK" && n <= 32767 => 32767,
            _ if n <= 32767 / w * w => 32767 / w * w,
            _ => n.div_ceil(w) * w,
        }
    };
    // SQLCODE and N after a statement, measured. A text of more than 32767 bytes there is a LONG, which SQL takes only into a LONG or
    // CLOB column, and that only if the bind of the client has more than 32767 bytes too.
    let gave = |name: &str, there: usize, characters: usize, bind: usize| -> String {
        let (code, length): (i64, usize) = match name {
            "BLK" if bind > 32767 => (-22998, 0),
            "BLK" | "SEL" if there > 32767 => (-1460, 0),
            "BLK" | "SEL" => (0, there),
            "LNG" | "CLB" if there <= 32767 || bind > 32767 => (0, 0),
            _ if there > 32767 => (-1461, 0),
            "VC2" if there > 4000 => (-12899, 0),
            "CHR" if there > 2000 => (-12899, 0),
            "NVC" if characters > 16383 => (-1401, 0),
            "NVC" if characters > 2000 => (-12899, 0),
            _ => (0, 0),
        };
        format!("{}{:09}  {:09}", if code < 0 { '-' } else { ' ' }, code.abs(), length)
    };
    // The statements of the program for the statement `text` of dynamic SQL with the host variable H<n>, which show `label`.
    let execute = |label: &str, text: &str, n: usize| -> Vec<String> {
        let mut lines = vec![format!("    MOVE \"{text}\""), "    TO STMT.".to_string(), "    EXEC SQL PREPARE S1 FROM :STMT END-EXEC.".to_string()];
        if text.starts_with("SELECT") {
            lines.push(format!("    EXEC SQL OPEN C1 USING :H{n} END-EXEC."));
            lines.push("    MOVE SQLCODE TO CODE.".to_string());
            lines.push("    IF SQLCODE = 0 EXEC SQL FETCH C1 INTO :N END-EXEC".to_string());
            lines.push("    MOVE SQLCODE TO CODE".to_string());
            lines.push("    EXEC SQL CLOSE C1 END-EXEC END-IF.".to_string());
        } else {
            lines.push(format!("    EXEC SQL EXECUTE S1 USING {}:H{n} END-EXEC.", if text.starts_with("BEGIN") { ":N, " } else { "" }));
            lines.push("    MOVE SQLCODE TO CODE.".to_string());
        }
        lines.push("    MOVE N TO SHOWN.".to_string());
        lines.push(format!("    DISPLAY \"{label} {n} \" CODE \" \" SHOWN."));
        lines.push("    MOVE 0 TO N.".to_string());
        lines
    };
    let data = ["01 N PIC S9(9) COMP-5 VALUE 0.", "01 SHOWN PIC -9(9).", "01 CODE PIC -9(9).", "01 STMT PIC X(200)."];
    let cursor = "    EXEC SQL DECLARE C1 CURSOR FOR S1 END-EXEC.";
    let rollback = "    EXEC SQL ROLLBACK WORK END-EXEC.";
    // A program, what it displays in `run`, and what Java refuses instead (None: Java displays the same).
    struct Case {
        source: PathBuf,
        database: PathBuf,
        option: String,
        sjis: bool,
        printed: String,
        java: Option<String>,
    }
    let mut cases = Vec::new();
    let mut add = |name: String, at: &str, set: &str, option: &str, data: &[String], statements: &[String], printed: String, java: Option<String>| {
        let source = work.join(format!("{name}.cbl"));
        let mut all = vec![cursor.to_string()];
        all.extend(statements.iter().cloned());
        all.push(rollback.to_string());
        let data: Vec<&str> = data.iter().map(String::as_str).collect();
        fs::write(&source, t0535_program("T0605", &data, &all)).unwrap();
        let connect = &databases.iter().find(|(d, _)| *d == at).unwrap().1;
        let database = work.join(format!("{name}.toml"));
        fs::write(&database, format!("format = 1\nenvironment = {{ NLS_LANG = \"AMERICAN_AMERICA.{set}\", NLS_NCHAR = \"AL16UTF16\" }}\n\n[database]\nkind = \"oracle:23\"\nconnect = \"{connect}\"\nplsql = \"database\"\n")).unwrap();
        cases.push(Case { source, database, option: option.to_string(), sjis: at == "JA16SJIS", printed, java });
    };
    let owned = |lines: &[&str]| -> Vec<String> { lines.iter().map(|l| l.to_string()).collect() };
    let text = |n: usize, hex: &str| format!("01 H{n} PIC X({n}) VALUE ALL X\"{hex}\".");
    for (at, _) in &databases {
        for (set, hex) in [("US7ASCII", "61"), ("AL32UTF8", "61"), ("AL32UTF8", "E38182"), ("JA16SJIS", "61"), ("JA16SJIS", "82A0"), ("JA16SJIS", "B1")] {
            let w = hex.len() / 2;
            let lengths: std::collections::BTreeSet<usize> =
                [1998, 2004, 2664, 2670, 4000, 4002, 8190, 8196, 10920, 10926, 16380, 16383, 16384, 16386, 21842, 24576, 32766, 32767, 32768, 40000].iter().map(|n| n / w * w).collect();
            for picx in ["CHARF", "VARCHAR2"] {
                let mut hosts = owned(&data);
                let (mut statements, mut printed) = (Vec::new(), String::new());
                for &n in &lengths {
                    hosts.push(text(n, hex));
                    for (name, sql) in STATEMENTS {
                        let (there, bind) = (grown(at, hex, n), bind(name, picx, set, n));
                        let refused = name == "BLK" && bind > 32767
                            || bind <= 32767 && there > 32767
                            // ORA-17157, whose limit is in characters.
                            || picx == "CHARF" && name != "BLK" && n / w > 32766;
                        if !refused {
                            statements.extend(execute(name, sql, n));
                            printed.push_str(&format!("{name} {n} {}\n", gave(name, there, n / w, bind)));
                        }
                    }
                }
                add(format!("t0605s-{at}-{set}-{hex}-{picx}"), at, set, &format!("PICX={picx}"), &hosts, &statements, printed, None);
            }
        }
        // What Java refuses, each in a program of its own: the statement, NLS_LANG, the character, PICX and the bytes.
        let long = |n: usize| {
            format!(
                "not supported in Java yet: the value of the CHARF bind variable 2 of a block of PL/SQL or CALL has {n} bytes, more than the 32767 of a \
                 VARCHAR2 of PL/SQL, so that run sends it as a LONG"
            )
        };
        let over = |place: usize, there: usize| {
            format!("not supported in Java yet: the value of the text bind variable {place} has {there} bytes in the character set of the database, AL32UTF8, more than 32767")
        };
        for (set, hex) in [("US7ASCII", "61"), ("JA16SJIS", "82A0")] {
            for n in [32768, 40000] {
                for (label, sql) in [("LEN", "BEGIN :1 := LENGTH(:2); END;"), ("BLK", STATEMENTS[0].1)] {
                    let length = n / (hex.len() / 2);
                    let printed = if label == "LEN" { format!("LEN {n}  000000000  {length:09}\n") } else { format!("BLK {n} {}\n", gave("BLK", n, length, n)) };
                    let mut hosts = owned(&data);
                    hosts.push(text(n, hex));
                    add(format!("t0605s-{at}-{set}-{label}-{n}"), at, set, "PICX=CHARF", &hosts, &execute(label, sql, n), printed, Some(long(n)));
                }
            }
        }
        if *at == "AL32UTF8" {
            for (name, hex, picx, n) in [
                ("BLK", "82A0", "CHARF", 21846),
                ("BLK", "B1", "CHARF", 32766),
                ("BLK", "B1", "VARCHAR2", 10923),
                ("SEL", "B1", "CHARF", 10923),
                ("LNG", "B1", "CHARF", 16383),
                ("CLB", "82A0", "VARCHAR2", 32766),
                ("VC2", "82A0", "VARCHAR2", 21846),
            ] {
                let sql = STATEMENTS.iter().find(|(s, _)| *s == name).unwrap().1;
                let there = grown(at, hex, n);
                let mut hosts = owned(&data);
                hosts.push(text(n, hex));
                let printed = format!("{name} {n} {}\n", gave(name, there, n, bind(name, picx, "JA16SJIS", n)));
                let refusal = over(if name == "BLK" { 2 } else { 1 }, there);
                add(format!("t0605s-grown-{name}-{hex}-{picx}"), at, "JA16SJIS", &format!("PICX={picx}"), &hosts, &execute(name, sql, n), printed, Some(refusal));
            }
            // The same where the text goes with others: in a row of a host table, whose first row is short, and beside RETURNING (T0623).
            let grown_text = |name: &str| format!("{name} PIC X(10923) VALUE ALL X\"B1\".");
            let mut hosts = owned(&data);
            hosts.extend(["01 T.".to_string(), grown_text("   05 E OCCURS 2 TIMES")]);
            let mut statements = owned(&["    MOVE \"a\" TO E(1)."]);
            statements.extend(execute("TAB", STATEMENTS[4].1, 0).into_iter().map(|l| l.replace(":H0", ":E")));
            add("t0605s-grown-table".to_string(), at, "JA16SJIS", "PICX=VARCHAR2", &hosts, &statements, "TAB 0 -000001461  000000000\n".to_string(), Some(over(1, 32769)));
            let mut hosts = owned(&data);
            hosts.push(grown_text("01 H10923"));
            let statements = owned(&[
                "    EXEC SQL INSERT INTO CBL_T0605SB (X) VALUES (:H10923)",
                "    RETURNING DBMS_LOB.GETLENGTH(X) INTO :N END-EXEC.",
                "    MOVE SQLCODE TO CODE. DISPLAY \"RET \" CODE.",
            ]);
            add("t0605s-grown-returning".to_string(), at, "JA16SJIS", "PICX=VARCHAR2", &hosts, &statements, "RET -000001461\n".to_string(), Some(over(1, 32769)));
            let mut hosts = owned(&data);
            hosts.push("01 H16382 PIC N(16382) VALUE ALL NX\"D842DFB7\".".to_string());
            let mut statements = execute("NSEL", "SELECT LENGTH(:1) FROM DUAL", 16382);
            statements.extend(execute("NBLK", "BEGIN :1 := LENGTH(:2); END;", 16382));
            add("t0605s-supplementary".to_string(), at, "US7ASCII", "PICX=CHARF", &hosts, &statements, "NSEL 16382  000000000  000016382\nNBLK 16382  000000000  000016382\n".to_string(), None);
            let national = "not supported in Java yet: the value of the national bind variable 1 has 16384 UTF-16 code units, more than the 16383";
            let mut hosts = owned(&data);
            hosts.push("01 H16384 PIC N(16384) VALUE ALL N\"a\".".to_string());
            add("t0605s-execute-using".to_string(), at, "US7ASCII", "PICX=CHARF", &hosts, &execute("NLNG", STATEMENTS[4].1, 16384), "NLNG 16384 -000001461  000000000\n".to_string(), Some(national.to_string()));
            // A PIC N does not go into DATA of a descriptor (Table 11-2 on 11-12), nor a descriptor into a block with a database; a CHARF
            // in SQL does, as the type 96.
            let mut hosts = owned(&data);
            hosts.push(text(10923, "B1"));
            hosts.extend(owned(&["01 TYP PIC S9(9) COMP VALUE 96.", "01 LEN PIC S9(9) COMP VALUE 10923."]));
            let statements = owned(&[
                "    MOVE \"INSERT INTO CBL_T0605SL VALUES (:V)\"",
                "    TO STMT.",
                "    EXEC SQL PREPARE S1 FROM :STMT END-EXEC.",
                "    EXEC SQL ALLOCATE DESCRIPTOR 'in' END-EXEC.",
                "    EXEC SQL SET DESCRIPTOR 'in' COUNT = 1 END-EXEC.",
                "    EXEC SQL SET DESCRIPTOR 'in' VALUE 1 TYPE = :TYP,",
                "      LENGTH = :LEN, DATA = :H10923 END-EXEC.",
                "    EXEC SQL EXECUTE S1 USING DESCRIPTOR 'in' END-EXEC.",
                "    MOVE SQLCODE TO CODE. DISPLAY \"DESC \" CODE.",
            ]);
            add("t0605s-descriptor".to_string(), at, "JA16SJIS", "DYNAMIC=ANSI", &hosts, &statements, "DESC -000001461\n".to_string(), Some(over(1, 32769)));
        }
    }
    let jars = [jdbc::ojdbc(), jdbc::orai18n()];
    let wrong: Vec<String> = parallel::each(&cases, || (), |_, c: &Case| {
        let name = c.source.file_stem().unwrap().to_string_lossy().into_owned();
        let mut wrong = Vec::new();
        let expected = format!("exit Some(0)\n--- out\nBEFORE\n{}--- errors\n", c.printed);
        let o = t0535_way(&c.source, &[&c.option], false, None, &c.database, &work);
        if shown(&o) != expected {
            wrong.push(format!("{name} run, not\n{}\n{}", c.printed, shown(&o)));
        }
        let java = |level: Option<&str>, jars: &[PathBuf]| {
            let mut args = vec!["--precompiler-option".to_string(), c.option.clone()];
            args.extend(level.iter().flat_map(|l| ["--unspecified".to_string(), l.to_string()]));
            java_one_with(&format!("{name}-{}-{}", level.is_some(), jars.len()), &c.source, &args, &c.database, &work, None, jars).unwrap_or_else(|e| panic!("{name}: {e}"))
        };
        match &c.java {
            None => {
                let o = java(None, if c.sjis { &jars } else { &jars[..1] });
                if shown(&o) != expected {
                    wrong.push(format!("{name} java, not\n{}\n{}", c.printed, shown(&o)));
                }
            }
            Some(refusal) => {
                for level in [None, Some("unguaranteed")] {
                    let o = java(level, &jars[..1]);
                    if o.stdout != b"BEFORE\n" || o.status.success() || !String::from_utf8_lossy(&o.stderr).contains(refusal.as_str()) {
                        wrong.push(format!("{name} java {level:?}, not {refusal}\n{}", shown(&o)));
                    }
                }
            }
        }
        // Without orai18n.jar at the database in JA16SJIS: the lines before the first text of more than 16383 characters in a block.
        if c.sjis && c.java.is_none() && name.ends_with("JA16SJIS-61-CHARF") {
            let o = java(None, &jars[..1]);
            let before = c.printed.split("BLK 16384 ").next().unwrap();
            if String::from_utf8_lossy(&o.stdout) != format!("BEFORE\n{before}") || o.status.success() || !String::from_utf8_lossy(&o.stderr).contains("ORA-17056") {
                wrong.push(format!("{name} java without orai18n.jar:\n{}", shown(&o)));
            }
        }
        wrong
    })
    .into_iter()
    .flatten()
    .collect();
    let mut kept = Vec::new();
    for ((at, _), mut db) in databases.iter().zip(open) {
        for (table, _) in TABLES {
            let rows = db.execute(&format!("DELETE FROM CBL_T0605S{table}").as_str().into(), &mut []).unwrap();
            if rows != 0 {
                kept.push(format!("{at}: {rows} rows were kept in CBL_T0605S{table}"));
            }
            db.execute(&format!("DROP TABLE CBL_T0605S{table}").as_str().into(), &mut []).unwrap();
        }
        db.disconnect().unwrap();
    }
    assert!(wrong.is_empty() && kept.is_empty(), "{}\n\n{}", kept.join("\n"), wrong.join("\n\n"));
    let _ = fs::remove_dir_all(&work);
}

/// INSERT with SET, BY NAME and more than one row in VALUES (SQL Language Reference 23ai, chapter 18) in run and Java at a database of 23ai: scalars,
/// host tables (Pro*COBOL Programmer's Guide 10.2, 7-10), and what the table then has.
#[test]
#[ignore = "needs an Oracle database: set COBALTITE_ORACLE, see tools/oracle-test.sh"]
fn set_by_name_and_rows_of_insert_t0627() {
    use cobaltite_description::sql::database::Database;
    let at = std::env::var("COBALTITE_ORACLE").expect("COBALTITE_ORACLE is the connect string of the database");
    let mut db = cobaltite_description::sql::Oracle::new(at.clone(), None);
    db.connect("COBALTITE", "COBALTITE", None).unwrap_or_else(|e| panic!("COBALTITE/COBALTITE, which tools/oracle-db.sh makes: {e:?}"));
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("oracle-t0627-{}", std::process::id()));
    fs::create_dir_all(&work).unwrap();
    let _ = db.execute(&"DROP TABLE CBL_T0627".into(), &mut []);
    db.execute(&"CREATE TABLE CBL_T0627 (A NUMBER, B VARCHAR2(3))".into(), &mut []).unwrap();
    let database = work.join("database.toml");
    fs::write(&database, format!("format = 1\nenvironment = {{ NLS_LANG = \"AMERICAN_AMERICA.AL32UTF8\" }}\n[database]\nkind = \"oracle:23\"\nconnect = \"{at}\"\n")).unwrap();
    let data = ["01 A PIC S9(4) COMP VALUE 1.", "01 B PIC X(3) VALUE \"abc\".", "01 TAS.", "   05 TA PIC S9(4) COMP OCCURS 3.", "01 N PIC S9(9) COMP VALUE 0.", "01 S PIC S9(9) COMP VALUE 0.",
        "01 CODE1 PIC -(8)9.", "01 ROWS1 PIC -(8)9."];
    let mut statements: Vec<String> = vec!["    MOVE 11 TO TA(1). MOVE 12 TO TA(2). MOVE 13 TO TA(3).".to_string()];
    let mut printed = "BEFORE\n".to_string();
    // The statement, and SQLERRD(3) after it.
    for (name, lines, rows) in [
        ("ONE", &["INSERT INTO CBL_T0627 SET A = :A, B = :B"][..], 1),
        ("ROWS", &["INSERT INTO CBL_T0627 SET (A = :A, B = :B),", "(A = 2, B = DEFAULT)"], 2),
        ("TABLE", &["INSERT INTO CBL_T0627 SET A = :TA"], 3),
        ("VALUES", &["INSERT INTO CBL_T0627 (B, A) VALUES (:B, :A),", "('z', 100)"], 2),
        ("NAME", &["INSERT INTO CBL_T0627 BY NAME", "SELECT :B AS B, 1000 AS A FROM DUAL"], 1),
        ("BLOCK", &["EXECUTE BEGIN", "INSERT INTO CBL_T0627 SET A = :A; END;"], 1),
    ] {
        statements.push("    EXEC SQL".to_string());
        statements.extend(lines.iter().map(|l| format!("      {l}")));
        statements.push("    END-EXEC.".to_string());
        statements.push(format!("    MOVE SQLCODE TO CODE1. MOVE SQLERRD(3) TO ROWS1.\n           DISPLAY \"{name}\" CODE1 ROWS1."));
        printed.push_str(&format!("{name}{:>9}{rows:>9}\n", 0));
    }
    statements.push("    EXEC SQL SELECT COUNT(*), SUM(A) INTO :N, :S\n             FROM CBL_T0627 END-EXEC.".to_string());
    statements.push("    MOVE N TO CODE1. MOVE S TO ROWS1. DISPLAY CODE1 ROWS1.\n           EXEC SQL ROLLBACK END-EXEC.".to_string());
    printed.push_str(&format!("{:>9}{:>9}\n", 10, 1 + 3 + 36 + 101 + 1000 + 1));
    let text = t0535_program("T0627", &data, &statements);
    assert!(text.lines().all(|l| l.trim_end().len() <= 72), "{text}");
    let source = work.join("t0627.cbl");
    fs::write(&source, text).unwrap();
    let mut wrong = Vec::new();
    for java in [false, true] {
        let o = t0535_way(&source, &[], java, None, &database, &work);
        if shown(&o) != format!("exit Some(0)\n--- out\n{printed}--- errors\n") {
            wrong.push(format!("java {java}, not\n{printed}\n{}", shown(&o)));
        }
    }
    db.execute(&"DROP TABLE CBL_T0627".into(), &mut []).unwrap();
    db.disconnect().unwrap();
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    let _ = fs::remove_dir_all(&work);
}

/// A name of its own for the table of INSERT (T0622): t_alias of insert_into_clause::= (INSERT, SQL Language Reference 26,
/// chapter 18), before the columns, VALUES and the query, after a partition and a subquery, with RETURNING, a host table and in a
/// block of PL/SQL, by `run` and Java. The database itself refuses what the page forbids, "You cannot specify t_alias during a
/// multi-table insert", and AS before it, here by dynamic SQL, as a static one with a host variable is refused before the run
/// (the page gives no codes: ORA-00928 and ORA-00926 are measured on Oracle Database Free 23.26.4).
#[test]
#[ignore = "needs an Oracle database: set COBALTITE_ORACLE, see tools/oracle-test.sh"]
fn a_name_for_the_table_of_insert_t0622() {
    use cobaltite_description::sql::database::Database;
    let at = std::env::var("COBALTITE_ORACLE").expect("COBALTITE_ORACLE is the connect string of the database");
    let mut db = cobaltite_description::sql::Oracle::new(at.clone(), None);
    db.connect("COBALTITE", "COBALTITE", None).unwrap_or_else(|e| panic!("COBALTITE/COBALTITE, which tools/oracle-db.sh makes: {e:?}"));
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("oracle-t0622-{}", std::process::id()));
    fs::create_dir_all(&work).unwrap();
    let data = [
        "01 A PIC S9(4) COMP VALUE 1.",
        "01 B PIC X(3) VALUE \"abc\".",
        "01 R PIC S9(4) COMP VALUE 0.",
        "01 TAS.",
        "   05 TA PIC S9(4) COMP OCCURS 3.",
        "01 STMT PIC X(80).",
        "01 CODE1 PIC -(8)9.",
        "01 ROWS1 PIC -(8)9.",
    ];
    // The name, the statement, and the rows it inserts.
    let inserts = [
        ("COLUMNS", "INSERT INTO CBL_T0622 E (E.A, B) VALUES (:A, :B)", 1),
        ("VALUES", "INSERT INTO CBL_T0622 E VALUES (:A, :B)", 1),
        ("PARTITION", "INSERT INTO CBL_T0622 PARTITION (P1) E (E.A) VALUES (:A)", 1),
        ("SUBQUERY", "INSERT INTO (SELECT A FROM CBL_T0622) E (E.A) VALUES (:A)", 1),
        ("QUERY", "INSERT INTO CBL_T0622 E (A) SELECT :A FROM DUAL", 1),
        ("PARENTHESES", "INSERT INTO CBL_T0622 E (SELECT :A, :B FROM DUAL)", 1),
        ("RETURNING", "INSERT INTO CBL_T0622 E (A) VALUES (:A) RETURNING E.A + 41 INTO :R", 1),
        ("TABLE", "INSERT INTO CBL_T0622 E (E.A) VALUES (:TA)", 3),
        ("BLOCK", "EXECUTE BEGIN INSERT INTO CBL_T0622 E (E.A) VALUES (:A); END;", 1),
    ];
    let mut statements: Vec<String> = ["    MOVE 11 TO TA(1). MOVE 12 TO TA(2). MOVE 13 TO TA(3)."].map(String::from).to_vec();
    let mut printed = String::from("BEFORE\n");
    let mut show = |statements: &mut Vec<String>, name: &str, code: i32, rows: i32| {
        // After an error SQLERRD(3) is undefined (Pro*COBOL Programmer's Guide 10.2, 8-9; USQ118).
        if code == 0 {
            statements.push("    MOVE SQLCODE TO CODE1. MOVE SQLERRD(3) TO ROWS1.".to_string());
            statements.push(format!("    DISPLAY \"{name}\" CODE1 ROWS1."));
            printed.push_str(&format!("{name}{code:>9}{rows:>9}\n"));
        } else {
            statements.push(format!("    MOVE SQLCODE TO CODE1. DISPLAY \"{name}\" CODE1."));
            printed.push_str(&format!("{name}{code:>9}\n"));
        }
    };
    for (name, sql, rows) in inserts {
        statements.push("    EXEC SQL".to_string());
        statements.push(format!("      {}", sql.replace(" VALUES", "\n             VALUES")));
        statements.push("    END-EXEC.".to_string());
        show(&mut statements, name, 0, rows);
    }
    for (name, sql, code) in [
        ("ALL", "INSERT ALL INTO CBL_T0622 E (A) VALUES (1) SELECT 1 FROM DUAL", -928),
        ("AS", "INSERT INTO CBL_T0622 AS E (A) VALUES (1)", -926),
    ] {
        let (into, values) = sql.split_at(sql.find("VALUES").unwrap());
        statements.push(format!("    MOVE SPACES TO STMT.\n           STRING \"{into}\""));
        statements.push(format!("      \"{values}\""));
        statements.push("      DELIMITED BY SIZE INTO STMT.".to_string());
        statements.push("    EXEC SQL EXECUTE IMMEDIATE :STMT END-EXEC.".to_string());
        show(&mut statements, name, code, 0);
    }
    statements.push("    MOVE R TO CODE1. DISPLAY \"R\" CODE1.".to_string());
    printed.push_str(&format!("R{:>9}\n", 42));
    let text = t0535_program("T0622", &data, &statements);
    assert!(text.lines().all(|l| l.trim_end().len() <= 72), "{text}");
    let source = work.join("t0622.cbl");
    fs::write(&source, text).unwrap();
    let database = work.join("database.toml");
    fs::write(&database, format!("format = 1\nenvironment = {{ NLS_LANG = \"AMERICAN_AMERICA.AL32UTF8\" }}\n[database]\nkind = \"oracle:23\"\nconnect = \"{at}\"\n")).unwrap();
    let mut wrong = Vec::new();
    for java in [false, true] {
        let _ = db.execute(&"DROP TABLE CBL_T0622".into(), &mut []);
        let table = "CREATE TABLE CBL_T0622 (A NUMBER(4), B VARCHAR2(3)) PARTITION BY RANGE (A) (PARTITION P1 VALUES LESS THAN (10), PARTITION P2 VALUES LESS THAN (100))";
        db.execute(&table.into(), &mut []).unwrap();
        let o = t0535_way(&source, &[], java, None, &database, &work);
        if shown(&o) != format!("exit Some(0)\n--- out\n{printed}--- errors\n") {
            wrong.push(format!("java {java}, not\n{printed}\n{}", shown(&o)));
        }
        // The rows are in the table: 8 of 1, 3 of 11 to 13; three have B.
        for (condition, rows) in [("A = 1", 8), ("A > 10", 3)] {
            let found = db.execute(&format!("DELETE FROM CBL_T0622 WHERE {condition}").as_str().into(), &mut []).unwrap();
            if found != rows {
                wrong.push(format!("java {java}: {found} rows with {condition}, not {rows}"));
            }
        }
        db.commit().unwrap();
    }
    db.execute(&"DROP TABLE CBL_T0622".into(), &mut []).unwrap();
    db.disconnect().unwrap();
    assert!(wrong.is_empty(), "{}", wrong.join("\n\n"));
    let _ = fs::remove_dir_all(&work);
}

/// Pro*COBOL Programmer's Guide 10.2, 7-6: "An error is detected while processing a row" is one of the cases in which a FETCH or SELECT INTO of
/// host tables returns fewer rows, and "the cumulative number of rows returned can be found in SQLERRD(3)" (8-9: "the number of rows processed
/// successfully"). The rows before the error are in the host tables, the elements after them keep their values: SELECT INTO, FETCH of a
/// cursor, whose second FETCH adds to the rows of the first, and FETCH of a cursor variable; by `run` and Java.
#[test]
#[ignore = "needs an Oracle database: set COBALTITE_ORACLE, see tools/oracle-test.sh"]
fn rows_of_host_tables_before_an_error_7_6() {
    let at = std::env::var("COBALTITE_ORACLE").expect("COBALTITE_ORACLE is the connect string of the database");
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("oracle-rows-before-{}", std::process::id()));
    fs::create_dir_all(&work).unwrap();
    let data = ["01 TAS.", "   05 TA PIC S9(4) COMP OCCURS 3.", "01 SHOWN PIC -(8)9.", "01 CV SQL-CURSOR."];
    let clear = "    MOVE 7 TO TA(1) TA(2) TA(3).";
    let show = |name: &str| {
        [
            format!("    MOVE SQLCODE TO SHOWN. DISPLAY \"{name}\" SHOWN."),
            "    MOVE SQLERRD(3) TO SHOWN. DISPLAY SHOWN.".to_string(),
            "    DISPLAY TA(1) \" \" TA(2) \" \" TA(3).".to_string(),
        ]
    };
    let mut statements = Vec::new();
    let mut add = |lines: &[&str], name: &str| {
        statements.push(clear.to_string());
        statements.extend(lines.iter().map(|l| format!("    {l}")));
        statements.extend(show(name));
    };
    // The third row divides by zero: ORA-01476.
    add(&["EXEC SQL SELECT 60 / (3 - LEVEL) INTO :TA FROM DUAL", "  CONNECT BY LEVEL <= 5 END-EXEC."], "SELECT");
    // The fifth row does.
    add(&["EXEC SQL DECLARE C1 CURSOR FOR SELECT 60 / (5 - LEVEL)", "  FROM DUAL CONNECT BY LEVEL <= 6 END-EXEC.", "EXEC SQL OPEN C1 END-EXEC.", "EXEC SQL FETCH C1 INTO :TA END-EXEC."], "FETCH");
    add(&["EXEC SQL FETCH C1 INTO :TA END-EXEC."], "AGAIN");
    add(
        &["EXEC SQL ALLOCATE :CV END-EXEC.", "EXEC SQL EXECUTE BEGIN OPEN :CV FOR", "  SELECT 60 / (2 - LEVEL) FROM DUAL CONNECT BY LEVEL <= 4;", "  END; END-EXEC.", "EXEC SQL FETCH :CV INTO :TA END-EXEC."],
        "VARIABLE",
    );
    let printed = "BEFORE\nSELECT    -1476\n        2\n0030 0060 0007\nFETCH        0\n        3\n0015 0020 0030\n\
        AGAIN    -1476\n        4\n0060 0007 0007\nVARIABLE    -1476\n        1\n0060 0007 0007\n";
    let text = t0535_program("ROWSBEF", &data, &statements);
    assert!(text.lines().all(|l| l.trim_end().len() <= 72), "{text}");
    let source = work.join("rowsbef.cbl");
    fs::write(&source, text).unwrap();
    let database = work.join("database.toml");
    fs::write(&database, format!("format = 1\n[database]\nkind = \"oracle:23\"\nconnect = \"{at}\"\n")).unwrap();
    for java in [false, true] {
        let o = t0535_way(&source, &[], java, None, &database, &work);
        assert_eq!(shown(&o), format!("exit Some(0)\n--- out\n{printed}--- errors\n"), "java {java}");
    }
    let _ = fs::remove_dir_all(&work);
}

/// SQLERRD(3) where the database does not tell the rows (Pro*COBOL Programmer's Guide 10.2, 8-9; README of 10.1 and 11.1, bug 414298): after CREATE TABLE ...
/// AS SELECT the program ends at the look, whatever the level of USQ118, also after the PREPARE which executes it (9-4), but not after its EXECUTE,
/// which executes nothing; a prepared block with a host table which failed, and a FETCH of host
/// tables of a closed cursor (USQ077 accepted), are no table operation, so they are the point USQ118; by `run` and Java.
#[test]
#[ignore = "needs an Oracle database: set COBALTITE_ORACLE, see tools/oracle-test.sh"]
fn rows_processed_which_the_database_does_not_tell_8_9_usq118() {
    use cobaltite_description::sql::database::Database;
    let at = std::env::var("COBALTITE_ORACLE").expect("COBALTITE_ORACLE is the connect string of the database");
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("oracle-rows-not-told-{}", std::process::id()));
    fs::create_dir_all(&work).unwrap();
    let data = ["01 TAS.", "   05 TA PIC S9(4) COMP OCCURS 3.", "01 SHOWN PIC -(8)9."];
    let database = work.join("database.toml");
    fs::write(&database, format!("format = 1\n[database]\nkind = \"oracle:23\"\nconnect = \"{at}\"\n")).unwrap();
    let drop = ["EXEC SQL EXECUTE BEGIN", "  EXECUTE IMMEDIATE 'DROP TABLE CBL_ROWS89';", "  EXCEPTION WHEN OTHERS THEN NULL; END; END-EXEC."];
    let create = ["EXEC SQL CREATE TABLE CBL_ROWS89 AS", "  SELECT LEVEL A FROM DUAL", "  CONNECT BY LEVEL <= 3 END-EXEC."];
    let prepare = ["EXEC SQL PREPARE S1 FROM", "  'CREATE TABLE CBL_ROWS89 AS SELECT 1 A FROM DUAL'", "  END-EXEC."];
    let execute = ["EXEC SQL EXECUTE S1 END-EXEC."];
    let block = ["MOVE 1 TO TA(1) TA(2) TA(3).", "EXEC SQL PREPARE S1 FROM", "  'BEGIN :A := 1 / 0; END;' END-EXEC.", "EXEC SQL EXECUTE S1 USING :TA END-EXEC."];
    let closed = ["EXEC SQL DECLARE C1 CURSOR FOR SELECT 1 FROM DUAL", "  END-EXEC.", "EXEC SQL OPEN C1 END-EXEC.", "EXEC SQL CLOSE C1 END-EXEC.", "EXEC SQL FETCH C1 INTO :TA END-EXEC."];
    let table = "the library of the database, which does not tell the rows which a CREATE TABLE ... AS SELECT processed";
    // The statements, the SQLCODE, the levels at which it ends at the look, what it says, and the level which accepts 0.
    // Without either the program goes on: no row was processed where the table is not there (ORA-00942).
    let missing = ["EXEC SQL SELECT A INTO :TA FROM CBL_NOT_THERE", "  END-EXEC."];
    let cases: [(&str, &[&[&str]], i32, &[Option<&str>], &str, Option<&str>); 6] = [
        ("ROWSNONE", &[&missing], -942, &[], "", None),
        ("ROWSCTAS", &[&drop, &create], 0, &[None, Some("USQ=unguaranteed")], table, None),
        ("ROWSPREP", &[&drop, &prepare], 0, &[None, Some("USQ=unguaranteed")], table, None),
        ("ROWSEXEC", &[&drop, &prepare, &execute], 0, &[], "", None),
        ("ROWSBLCK", &[&block], -1476, &[None], "which failed with SQLCODE -1476, after which the guide calls it undefined", Some("USQ118=unguaranteed")),
        ("ROWSCLOS", &[&closed], -1001, &[Some("USQ077=unguaranteed")], "which failed with SQLCODE -1001, after which the guide calls it undefined", Some("USQ=unguaranteed")),
    ];
    for (id, parts, code, levels, says, accepts) in cases {
        let mut statements: Vec<String> = parts.iter().flat_map(|p| p.iter()).map(|l| format!("    {l}")).collect();
        statements.extend(["    MOVE SQLCODE TO SHOWN. DISPLAY SHOWN.", "    MOVE SQLERRD(3) TO SHOWN. DISPLAY SHOWN."].map(String::from));
        let text = t0535_program(id, &data, &statements);
        assert!(text.lines().all(|l| l.trim_end().len() <= 72), "{text}");
        let source = work.join(format!("{}.cbl", id.to_lowercase()));
        fs::write(&source, text).unwrap();
        for java in [false, true] {
            for &level in levels {
                let o = t0535_way(&source, &[], java, level, &database, &work);
                assert_eq!(String::from_utf8_lossy(&o.stdout), format!("BEFORE\n{code:>9}\n"), "{id} java {java} {level:?}: {}", shown(&o));
                let errors = String::from_utf8_lossy(&o.stderr);
                assert!(!o.status.success() && errors.contains(says) && errors.contains("USQ118") != matches!(id, "ROWSCTAS" | "ROWSPREP"), "{id} java {java} {level:?}: {}", shown(&o));
            }
            if levels.is_empty() {
                let o = t0535_way(&source, &[], java, None, &database, &work);
                assert_eq!(shown(&o), format!("exit Some(0)\n--- out\nBEFORE\n{code:>9}\n        0\n--- errors\n"), "{id} java {java}");
            }
            if accepts.is_some() {
                let o = t0535_way(&source, &[], java, accepts, &database, &work);
                assert_eq!(String::from_utf8_lossy(&o.stdout), format!("BEFORE\n{code:>9}\n        0\n"), "{id} java {java}: {}", shown(&o));
                assert!(o.status.success() && String::from_utf8_lossy(&o.stderr).contains("USQ118"), "{id} java {java}: {}", shown(&o));
            }
        }
    }
    let mut db = cobaltite_description::sql::Oracle::new(at, None);
    db.connect("COBALTITE", "COBALTITE", None).unwrap();
    db.execute(&"DROP TABLE CBL_ROWS89".into(), &mut []).unwrap();
    db.disconnect().unwrap();
    let _ = fs::remove_dir_all(&work);
}

/// The ROWID which a cursor of CURRENT OF gets behind its columns is no column, also where an error stops a FETCH of host tables (Pro*COBOL
/// Programmer's Guide 10.2, 5-12, 7-6): the row before the error is in the host table; by `run` and Java.
#[test]
#[ignore = "needs an Oracle database: set COBALTITE_ORACLE, see tools/oracle-test.sh"]
fn rows_before_an_error_with_current_of_5_12_7_6() {
    let at = std::env::var("COBALTITE_ORACLE").expect("COBALTITE_ORACLE is the connect string of the database");
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("oracle-rows-current-{}", std::process::id()));
    fs::create_dir_all(&work).unwrap();
    let data = ["01 TAS.", "   05 TA PIC S9(4) COMP OCCURS 3.", "01 SHOWN PIC -(8)9."];
    let statements = [
        "EXEC SQL EXECUTE BEGIN", "  EXECUTE IMMEDIATE 'DROP TABLE CBL_CUR512';", "  EXCEPTION WHEN OTHERS THEN NULL; END; END-EXEC.",
        "EXEC SQL CREATE TABLE CBL_CUR512 (A NUMBER) END-EXEC.", "EXEC SQL INSERT INTO CBL_CUR512 VALUES (1) END-EXEC.", "EXEC SQL INSERT INTO CBL_CUR512 VALUES (2) END-EXEC.",
        "EXEC SQL COMMIT END-EXEC.", "EXEC SQL DECLARE C1 CURSOR FOR", "  SELECT 60 / (2 - A) FROM CBL_CUR512 END-EXEC.", "EXEC SQL OPEN C1 END-EXEC.",
        "MOVE 7 TO TA(1) TA(2) TA(3).", "EXEC SQL FETCH C1 INTO :TA END-EXEC.", "MOVE SQLCODE TO SHOWN. DISPLAY SHOWN.", "MOVE SQLERRD(3) TO SHOWN. DISPLAY SHOWN.",
        "DISPLAY TA(1) \" \" TA(2) \" \" TA(3).", "EXEC SQL ROLLBACK END-EXEC.", "EXEC SQL DROP TABLE CBL_CUR512 END-EXEC.",
        // Only names C1 in CURRENT OF, which makes its query get the ROWID.
        "IF TA(1) = 0", "  EXEC SQL DELETE FROM CBL_CUR512", "    WHERE CURRENT OF C1 END-EXEC", "END-IF.",
    ];
    let text = t0535_program("ROWSCUR", &data, &statements.map(|l| format!("    {l}")));
    assert!(text.lines().all(|l| l.trim_end().len() <= 72), "{text}");
    let source = work.join("rowscur.cbl");
    fs::write(&source, text).unwrap();
    let database = work.join("database.toml");
    fs::write(&database, format!("format = 1\n[database]\nkind = \"oracle:23\"\nconnect = \"{at}\"\n")).unwrap();
    for java in [false, true] {
        let o = t0535_way(&source, &[], java, None, &database, &work);
        assert_eq!(shown(&o), "exit Some(0)\n--- out\nBEFORE\n    -1476\n        1\n0060 0007 0007\n--- errors\n", "java {java}");
    }
    let _ = fs::remove_dir_all(&work);
}

/// CURRENT OF after a FETCH of host tables is "the latest row returned by a FETCH statement" (Pro*COBOL Programmer's Guide 10.2, 7-13; 5-12):
/// the last of a full FETCH, of one with FOR n, and of the last one, which has fewer rows and is NOT FOUND (7-6). After a FETCH of no row it is
/// SQL-02118 and changes nothing. The host tables and indicators have the columns, without the ROWID; by `run`, compiled and in Java.
#[test]
#[ignore = "needs an Oracle database: set COBALTITE_ORACLE, see tools/oracle-test.sh"]
fn current_of_after_a_fetch_of_host_tables_7_13() {
    let at = std::env::var("COBALTITE_ORACLE").expect("COBALTITE_ORACLE is the connect string of the database");
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("oracle-current-tables-{}", std::process::id()));
    fs::create_dir_all(&work).unwrap();
    let data = [
        "01 TAS.", "   05 TA PIC S9(4) COMP OCCURS 3.", "   05 TC PIC S9(4) COMP OCCURS 3.", "   05 TI PIC S9(4) COMP OCCURS 3.",
        "01 RAS.", "   05 RA PIC S9(4) COMP OCCURS 6.", "   05 RB PIC S9(4) COMP OCCURS 6.",
        "01 N PIC S9(4) COMP VALUE 2.", "01 I PIC S9(4) COMP.", "01 SHOWN PIC -(8)9.",
    ];
    let code = "MOVE SQLCODE TO SHOWN. DISPLAY SHOWN.";
    let rows = "MOVE SQLERRD(3) TO SHOWN. DISPLAY SHOWN.";
    let keys = "DISPLAY TA(1) \" \" TA(2) \" \" TA(3).";
    let fetch = "EXEC SQL FETCH C1 INTO :TA, :TC:TI END-EXEC.";
    let mut statements = vec![
        "EXEC SQL EXECUTE BEGIN", "  EXECUTE IMMEDIATE 'DROP TABLE CBL_CUR713';", "  EXCEPTION WHEN OTHERS THEN NULL; END; END-EXEC.",
        "EXEC SQL CREATE TABLE CBL_CUR713", "  (A NUMBER, B NUMBER, C NUMBER) END-EXEC.",
        // The rows 1 to 7, B 0, and C ten times A but NULL in the row 2.
        "EXEC SQL INSERT INTO CBL_CUR713", "  SELECT LEVEL, 0, DECODE(LEVEL, 2, NULL, LEVEL * 10)", "  FROM DUAL CONNECT BY LEVEL <= 7 END-EXEC.",
        "EXEC SQL COMMIT END-EXEC.",
        "EXEC SQL DECLARE C1 CURSOR FOR", "  SELECT A, C FROM CBL_CUR713 ORDER BY A END-EXEC.",
        "EXEC SQL OPEN C1 END-EXEC.",
    ];
    // Rows 1 to 3: the row 3 is changed.
    statements.extend([fetch, code, rows, keys, "MOVE TI(2) TO SHOWN. DISPLAY SHOWN.", "DISPLAY TI(1) \" \" TI(3) \" \" TC(1) \" \" TC(3)."]);
    statements.extend(["EXEC SQL UPDATE CBL_CUR713 SET B = 1", "  WHERE CURRENT OF C1 END-EXEC.", code, rows]);
    // Rows 4 and 5: the row 5 is deleted, and the third element stays.
    statements.extend(["EXEC SQL FOR :N FETCH C1 INTO :TA, :TC:TI", "  END-EXEC.", code, rows, keys]);
    statements.extend(["EXEC SQL DELETE FROM CBL_CUR713", "  WHERE CURRENT OF C1 END-EXEC.", code, rows]);
    // Rows 6 and 7, NOT FOUND: the row 7 is changed.
    statements.extend([fetch, code, rows, keys]);
    statements.extend(["EXEC SQL UPDATE CBL_CUR713 SET B = 2", "  WHERE CURRENT OF C1 END-EXEC.", code, rows]);
    // No row: none is current.
    statements.extend([fetch, code, rows]);
    statements.extend(["EXEC SQL UPDATE CBL_CUR713 SET B = 3", "  WHERE CURRENT OF C1 END-EXEC.", code]);
    statements.extend([
        "EXEC SQL CLOSE C1 END-EXEC.",
        "EXEC SQL DECLARE C2 CURSOR FOR", "  SELECT A, B FROM CBL_CUR713 ORDER BY A END-EXEC.",
        "EXEC SQL OPEN C2 END-EXEC.", "EXEC SQL FETCH C2 INTO :RA, :RB END-EXEC.", code,
        "PERFORM VARYING I FROM 1 BY 1 UNTIL I > 6", "  DISPLAY RA(I) \" \" RB(I)", "END-PERFORM.",
        "EXEC SQL CLOSE C2 END-EXEC.", "EXEC SQL DROP TABLE CBL_CUR713 END-EXEC.",
    ]);
    let statements: Vec<String> = statements.iter().map(|l| format!("    {l}")).collect();
    let text = t0535_program("CURTAB", &data, &statements);
    assert!(text.lines().all(|l| l.trim_end().len() <= 72), "{text}");
    let source = work.join("curtab.cbl");
    fs::write(&source, text).unwrap();
    let database = work.join("database.toml");
    fs::write(&database, format!("format = 1\n[database]\nkind = \"oracle:23\"\nconnect = \"{at}\"\n")).unwrap();
    let n = |v: i32| format!("{v:>9}\n");
    let expected = [
        "exit Some(0)\n--- out\nBEFORE\n".to_string(),
        n(0), n(3), "0001 0002 0003\n".into(), n(-1), "0000 0000 0010 0030\n".into(), n(0), n(1),
        n(0), n(5), "0004 0005 0003\n".into(), n(0), n(1),
        n(1403), n(7), "0006 0007 0003\n".into(), n(0), n(1),
        n(1403), n(7), n(-2118),
        n(0), "0001 0000\n0002 0000\n0003 0001\n0004 0000\n0006 0000\n0007 0002\n--- errors\n".into(),
    ].concat();
    let program = work.join("curtab");
    let native = native::options().unwrap_or_else(|why| panic!("{why}"));
    let made = cobaltite().arg("compile").args(native).args(["--dialect", "ibm", "--sql", "oracle"]).arg(&source).arg("-o").arg(&program).output().unwrap();
    assert!(made.status.success(), "not compiled: {}", shown(&made));
    let compiled = Command::new(&program).env("COBALTITE_INPUT", &database).current_dir(&work).output().unwrap();
    for (how, o) in [("run", t0535_way(&source, &[], false, None, &database, &work)), ("java", t0535_way(&source, &[], true, None, &database, &work)), ("compiled", compiled)] {
        assert_eq!(shown(&o), expected, "{how}");
    }
    let _ = fs::remove_dir_all(&work);
}

/// IS [NOT] DISTINCT FROM, which no SQL Language Reference up to 26 has, is refused by the database too: ORA-00908, "Unexpected
/// token string after IS or IS NOT, when expecting a predicate, like NULL or TRUE" (Error Help of 26ai, ora-00908), measured on Oracle Database Free 23.26.4. The same
/// query with DECODE, for which two nulls are equal, is taken. If the database takes the predicate one day, this test tells.
#[test]
#[ignore = "needs an Oracle database: set COBALTITE_ORACLE, see tools/oracle-test.sh"]
fn is_distinct_from_is_refused_by_the_database_t0646() {
    use cobaltite_description::sql::database::{Database, Failed};
    let at = std::env::var("COBALTITE_ORACLE").expect("COBALTITE_ORACLE is the connect string of the database");
    let mut db = cobaltite_description::sql::Oracle::new(at, None);
    db.connect("COBALTITE", "COBALTITE", None).unwrap_or_else(|e| panic!("COBALTITE/COBALTITE, which tools/oracle-db.sh makes: {e:?}"));
    let mut ask = |condition: &str| {
        let answer = db.open("C1", &format!("SELECT 1 FROM (SELECT DUMMY A, DUMMY B FROM DUAL) WHERE {condition}").as_str().into(), &[], 0, false, &[], &[], &[]);
        if answer.is_ok() {
            db.close("C1").unwrap();
        }
        answer
    };
    ask("DECODE(A, B, 0, 1) = 0").unwrap();
    for condition in ["A IS NOT DISTINCT FROM B", "A IS DISTINCT FROM B"] {
        match ask(condition) {
            Err(Failed::Database { code: 908, message, .. }) => {
                let message = String::from_utf8_lossy(message.as_bytes()).into_owned();
                assert!(message.starts_with("ORA-00908: "), "{condition}: {message}");
            }
            other => panic!("{condition}: not ORA-00908 but {other:?}"),
        }
    }
    db.disconnect().unwrap();
}

/// The rows of `design/cases/procobol-statements.tsv` which run at the database: each program displays `<id>.out`, which is from
/// the manual, by `run`, compiled and in Java, and so does `<id>-after.cbl` after it. A row whose state is `defect` fails when it
/// holds in all three, one of a way which is `no` when that way does not refuse it as not supported, and one which is `unsettled` when they do not do the same.
#[test]
#[ignore = "needs an Oracle database: set COBALTITE_ORACLE, see tools/oracle-test.sh"]
fn statements_of_pro_cobol() {
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("oracle-statements-{}", std::process::id()));
    fs::create_dir_all(&work).unwrap();
    let native = native::options().unwrap_or_else(|why| panic!("{why}"));
    let database = with_database(&work, "statements", false);
    let cases: Vec<statements::Case> = statements::cases().into_iter().filter(|c| statements::file(&c.id, "why").is_none()).collect();
    let wrong = parallel::each(&cases, || (), |(), case| {
        let options = statements::options(&case.id);
        let one = |name: &str, way: usize| -> String {
            let source = Path::new(statements::PROGRAMS).join(format!("{name}.cbl"));
            let done = match way {
                0 => Ok(cobaltite().args(["run", "--dialect", "ibm", "--sql", "oracle", "--input"]).arg(&database).args(&options).arg(&source).current_dir(&work).output().unwrap()),
                1 => {
                    let program = work.join(name);
                    let compiled = cobaltite().arg("compile").args(native).args(["--dialect", "ibm", "--sql", "oracle"]).args(&options).arg(&source).arg("-o").arg(&program).output().unwrap();
                    match compiled.status.success() {
                        true => Ok(Command::new(&program).env("COBALTITE_INPUT", &database).current_dir(&work).output().unwrap()),
                        false => Err(shown(&compiled)),
                    }
                }
                _ => java_one_with(name, &source, &options, &database, &work, None, &[ojdbc()]),
            };
            done.map(|o| shown(&o)).unwrap_or_else(|why| why)
        };
        let after = format!("{}-after", case.id);
        let has_after = statements::file(&after, "cbl").is_some();
        let expected = |name: &str| format!("exit Some(0)\n--- out\n{}--- errors\n", statements::file(name, "out").unwrap());
        let mut failed = Vec::new();
        let mut did = Vec::new();
        let mut holds = true;
        for (way, how) in ["run", "compiled", "java"].into_iter().enumerate() {
            let own = one(&case.id, way);
            // What it left in the database, also after a refusal.
            let (left, wanted_left) = if has_after { (one(&after, way), expected(&after)) } else { Default::default() };
            let result = format!("{own}{left}");
            let wanted = expected(&case.id) + &wanted_left;
            // A warning has `<id>.err`, and the ways which do not give it `<id>.quiet`: each of the others has to.
            let warns = statements::file(&case.id, "err").filter(|_| !statements::file(&case.id, "quiet").is_some_and(|q| q.split_whitespace().any(|w| w == how)));
            let warned = warns.as_ref().is_some_and(|w| result.starts_with(wanted.as_str()) && result.contains(w.trim()));
            holds &= result == wanted || warned;
            let right = match case.ways[way] {
                true if warns.is_some() => warned,
                true => result == wanted,
                // Refused where it runs, with `<id>.err`, after what `<id>.out` has; of a defect that is what it should do.
                false => own.contains(statements::file(&case.id, "err").unwrap().trim()) && (case.state == "defect" || own.starts_with(&expected(&case.id).replace("exit Some(0)", "exit Some(3)")) && left == wanted_left),
            };
            if !right {
                failed.push(format!("{} {how}:\n{result}", case.id));
            }
            did.push(result);
        }
        match case.state.as_str() {
            "defect" if holds => Some(format!("{} is a defect no more: set its state to ok", case.id)),
            "defect" => None,
            "unsettled" if did.iter().any(|d| *d != did[0]) => Some(failed.join("\n")),
            "unsettled" => None,
            _ if failed.is_empty() => None,
            _ => Some(failed.join("\n")),
        }
    });
    let wrong: Vec<String> = wrong.into_iter().flatten().collect();
    assert!(wrong.is_empty(), "{} of {} rows:\n{}", wrong.len(), cases.len(), wrong.join("\n\n"));
    fs::remove_dir_all(&work).unwrap();
}

/// PREPARE of a block, which the database does not parse with `plsql = "mock"` and `"interpreter"`, needs a connection as every other
/// statement (Pro*COBOL Programmer's Guide 10.2, 3-1): ORA-01012 "not logged on" (Oracle Database Error Messages 19, 72-15) at PREPARE
/// and at EXECUTE; after CONNECT nothing is parsed, ORA-01003 (72-14).
#[test]
#[ignore = "needs an Oracle database: set COBALTITE_ORACLE, see tools/oracle-test.sh"]
fn prepare_of_a_block_without_a_connection_3_1() {
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("oracle-block-unconnected-{}", std::process::id()));
    fs::create_dir_all(&work).unwrap();
    let native = native::options().unwrap_or_else(|why| panic!("{why}"));
    let lines = [
        "IDENTIFICATION DIVISION.",
        "PROGRAM-ID. BLOCKUN.",
        "DATA DIVISION.",
        "WORKING-STORAGE SECTION.",
        "    EXEC SQL INCLUDE SQLCA END-EXEC.",
        "01 USR PIC X(9) VALUE \"COBALTITE\".",
        "01 E1 PIC -(8)9.",
        "PROCEDURE DIVISION.",
        "    EXEC SQL PREPARE S1 FROM 'BEGIN NULL; END;' END-EXEC.",
        "    MOVE SQLCODE TO E1.",
        "    DISPLAY \"prepare\" E1.",
        "    EXEC SQL EXECUTE S1 END-EXEC.",
        "    MOVE SQLCODE TO E1.",
        "    DISPLAY \"execute\" E1.",
        "    EXEC SQL CONNECT :USR IDENTIFIED BY :USR END-EXEC.",
        "    EXEC SQL EXECUTE S1 END-EXEC.",
        "    MOVE SQLCODE TO E1.",
        "    DISPLAY \"execute\" E1.",
        "    EXEC SQL COMMIT WORK RELEASE END-EXEC.",
        "    STOP RUN.",
    ];
    let source = work.join("blockun.cbl");
    fs::write(&source, lines.iter().map(|l| format!("       {l}\n")).collect::<String>()).unwrap();
    let program = work.join("blockun");
    let made = cobaltite().arg("compile").args(native).args(["--dialect", "ibm", "--sql", "oracle", "--preprocess"]).arg(&source).arg("-o").arg(&program).output().unwrap();
    assert!(made.status.success(), "{}", shown(&made));
    let at = with_database(&work, "block-unconnected", false);
    let plain = fs::read_to_string(&at).unwrap();
    for plsql in ["mock", "interpreter"] {
        let database = work.join(format!("{plsql}.toml"));
        fs::write(&database, format!("{plain}plsql = \"{plsql}\"\n")).unwrap();
        let run = cobaltite().args(["run", "--dialect", "ibm", "--sql", "oracle", "--preprocess", "--input"]).arg(&database).arg(&source).current_dir(&work).output().unwrap();
        let compiled = Command::new(&program).env("COBALTITE_INPUT", &database).current_dir(&work).output().unwrap();
        let java = java_one_with("blockun", &source, &["--preprocess".to_string()], &database, &work, None, &[ojdbc()]).unwrap_or_else(|e| panic!("{e}"));
        for (how, o) in [("run", run), ("compiled", compiled), ("java", java)] {
            // The interpreter of PL/SQL is not in the Java runtime (`REFUSED_IN_JAVA`): the run ends before CONNECT.
            let expected = match (plsql, how) {
                ("interpreter", "java") => "exit Some(3)\n--- out\n--- errors\nnot supported in Java yet: plsql = \"interpreter\" of [database], as the interpreter of PL/SQL is not in the Java runtime\n",
                _ => "exit Some(0)\n--- out\nprepare    -1012\nexecute    -1012\nexecute    -1003\n--- errors\n",
            };
            assert_eq!(shown(&o), expected, "{plsql} {how}");
        }
    }
    fs::remove_dir_all(&work).unwrap();
}

/// The tests which make a package DBMS_SQL in the schema of CBL_PLAIN do not run at the same time.
static PLAIN_DBMS_SQL: Mutex<()> = Mutex::new(());

/// PREPARE has the database parse the text (Pro*COBOL Programmer's Guide 10.2, 9-14). JDBC has no call for that, so Java does it by
/// DBMS_SQL.PARSE. A user who cannot call DBMS_SQL is told so where the PREPARE runs, and no SQLCODE of the block of the runtime comes
/// to the program: here a package of the schema of CBL_PLAIN (tools/oracle-pdb.sh) hides that of SYS. OCI needs no package: 0 by run
/// and compiled.
#[test]
#[ignore = "needs an Oracle database: set COBALTITE_ORACLE, see tools/oracle-test.sh"]
fn prepare_in_java_needs_dbms_sql_9_14() {
    let _alone = PLAIN_DBMS_SQL.lock().unwrap_or_else(|e| e.into_inner());
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("oracle-no-dbms-sql-{}", std::process::id()));
    fs::create_dir_all(&work).unwrap();
    let native = native::options().unwrap_or_else(|why| panic!("{why}"));
    let database = with_database(&work, "no-dbms-sql", false);
    let lines = [
        "IDENTIFICATION DIVISION.",
        "PROGRAM-ID. NODBMS.",
        "DATA DIVISION.",
        "WORKING-STORAGE SECTION.",
        "    EXEC SQL INCLUDE SQLCA END-EXEC.",
        "01 USR PIC X(9) VALUE \"CBL_PLAIN\".",
        "01 E1 PIC -(8)9.",
        "PROCEDURE DIVISION.",
        "    EXEC SQL CONNECT :USR IDENTIFIED BY :USR END-EXEC.",
        "    EXEC SQL EXECUTE IMMEDIATE",
        "      'CREATE OR REPLACE PACKAGE DBMS_SQL AS N NUMBER; END;'",
        "      END-EXEC.",
        "    MOVE SQLCODE TO E1.",
        "    DISPLAY \"package\" E1.",
        "    EXEC SQL PREPARE S1 FROM 'SELECT DUMMY FROM DUAL'",
        "      END-EXEC.",
        "    MOVE SQLCODE TO E1.",
        "    DISPLAY \"prepare\" E1.",
        "    EXEC SQL COMMIT WORK RELEASE END-EXEC.",
        "    STOP RUN.",
    ];
    let source = work.join("nodbms.cbl");
    fs::write(&source, lines.iter().map(|l| format!("       {l}\n")).collect::<String>()).unwrap();
    let run = cobaltite().args(["run", "--dialect", "ibm", "--sql", "oracle", "--preprocess", "--input"]).arg(&database).arg(&source).current_dir(&work).output().unwrap();
    let program = work.join("nodbms");
    let made = cobaltite().arg("compile").args(native).args(["--dialect", "ibm", "--sql", "oracle", "--preprocess"]).arg(&source).arg("-o").arg(&program).output().unwrap();
    assert!(made.status.success(), "{}", shown(&made));
    let compiled = Command::new(&program).env("COBALTITE_INPUT", &database).current_dir(&work).output().unwrap();
    for (how, o) in [("run", run), ("compiled", compiled)] {
        assert_eq!(shown(&o), "exit Some(0)\n--- out\npackage        0\nprepare        0\n--- errors\n", "{how}");
    }
    let java = java_one_with("nodbms", &source, &["--preprocess".to_string()], &database, &work, None, &[ojdbc()]).unwrap_or_else(|e| panic!("{e}"));
    let errors = String::from_utf8_lossy(&java.stderr);
    assert_eq!((java.status.code(), String::from_utf8_lossy(&java.stdout).as_ref()), (Some(3), "package        0\n"), "{errors}");
    assert!(errors.contains("PREPARE needs the privilege EXECUTE on DBMS_SQL and DBMS_UTILITY in Java, which the user of the connection does not have"), "{errors}");
    fs::remove_dir_all(&work).unwrap();
}

/// The units of PL/SQL which a program makes. Static: "To embed a CREATE FUNCTION, CREATE PROCEDURE or CREATE PACKAGE statement" the
/// program has its text as a block of PL/SQL, whose last semicolon is before END-EXEC (Pro*COBOL Programmer's Guide 10.2, 6-15, 6-16), and
/// the same goes for a trigger and the body of a type. By EXECUTE IMMEDIATE the text goes as it is, and :NEW of a trigger is no bind variable
/// (PL/SQL Language Reference 19, ch. 10, "Correlation Names and Pseudorecords").
/// A unit which does not compile is kept as INVALID: "The failure generates a warning, not an error" (6-16), SQLWARN5 with SQLWARN0 (8-9),
/// ORA-24344 (Database Error Messages 19), for WHENEVER SQLWARNING (8-11) and an ORACA with ORASTXTF 2 (8-19) too.
/// SQLWARN5 is for a static CREATE of a procedure, function, package or package body only (8-9). At any other statement which the database
/// ends with ORA-24344 it is the point USQ120: the program stops by default, and `measured` sets the flag. Another warning, ORA-24347 for
/// the NULLs which an aggregate function leaves out, comes for neither CREATE TABLE ... AS SELECT (JDBC gives it) nor CREATE MATERIALIZED VIEW,
/// though 8-9 has SQLWARN2 for such NULLs without a limit to queries: the point USQ115, which this program accepts, so that the flags are blank.
/// By run, compiled and Java, at databases in AL32UTF8 and JA16SJIS.
#[test]
#[ignore = "needs an Oracle database: set COBALTITE_ORACLE, see tools/oracle-test.sh"]
fn the_units_of_plsql_which_a_program_makes_6_15_8_9() {
    use cobaltite_description::sql::database::Database;
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("oracle-stored-units-{}", std::process::id()));
    fs::create_dir_all(&work).unwrap();
    let data = [
        "01 ORACA.",
        "   05 ORACAID PIC X(8).",
        "   05 ORACABC PIC S9(9) COMP.",
        "   05 ORACCHF PIC S9(9) COMP.",
        "   05 ORADBGF PIC S9(9) COMP.",
        "   05 ORAHCHF PIC S9(9) COMP.",
        "   05 ORASTXTF PIC S9(9) COMP.",
        "   05 ORASTXT.",
        "      49 ORASTXTL PIC S9(4) COMP.",
        "      49 ORASTXTC PIC X(70).",
        "   05 ORASFNM.",
        "      49 ORASFNML PIC S9(4) COMP.",
        "      49 ORASFNMC PIC X(70).",
        "   05 ORASLNR PIC S9(9) COMP.",
        "   05 ORAHOC PIC S9(9) COMP.",
        "   05 ORAMOC PIC S9(9) COMP.",
        "   05 ORACOC PIC S9(9) COMP.",
        "   05 ORANOR PIC S9(9) COMP.",
        "   05 ORANPR PIC S9(9) COMP.",
        "   05 ORANEX PIC S9(9) COMP.",
        "01 WHAT PIC X(6).",
        "01 UNAME PIC X(8).",
        "01 UTYPE PIC X(17).",
        "01 CODE PIC -(6)9.",
        "01 FLAGS PIC X(8).",
        "01 STAT PIC X(7).",
        "01 X PIC S9(4) COMP.",
        "01 STMT PIC X(200).",
    ];
    // The name of the case, the text without its last semicolon, the unit, and whether the database has it as VALID without that semicolon.
    let units: [(&str, &[&str], &str, &str, bool); 14] = [
        ("PRC", &["CREATE PROCEDURE CBL_SU1(X OUT NUMBER) IS", "BEGIN X := 7; END"], "CBL_SU1", "PROCEDURE", false),
        ("PRCR", &["CREATE OR REPLACE PROCEDURE CBL_SU1(", "X OUT NUMBER) IS BEGIN X := 8; END CBL_SU1"], "CBL_SU1", "PROCEDURE", false),
        ("PRCE", &["CREATE OR REPLACE EDITIONABLE PROCEDURE", "CBL_SU1(X OUT NUMBER) IS BEGIN X := 9; END"], "CBL_SU1", "PROCEDURE", false),
        ("FUN", &["CREATE FUNCTION CBL_SU2(X NUMBER)", "RETURN NUMBER AS BEGIN RETURN X * 2; END"], "CBL_SU2", "FUNCTION", false),
        ("FUNR", &["CREATE OR REPLACE FUNCTION CBL_SU2(", "X NUMBER) RETURN NUMBER AS", "BEGIN RETURN X * 3; END"], "CBL_SU2", "FUNCTION", false),
        ("PKG", &["CREATE OR REPLACE PACKAGE CBL_SU3 AS", "FUNCTION F(X NUMBER) RETURN NUMBER; END"], "CBL_SU3", "PACKAGE", false),
        ("PKB", &["CREATE OR REPLACE PACKAGE BODY CBL_SU3 AS", "FUNCTION F(X NUMBER) RETURN NUMBER IS", "BEGIN RETURN X + 1; END; END"], "CBL_SU3", "PACKAGE BODY", false),
        ("TYO", &["CREATE OR REPLACE TYPE CBL_SU4 AS OBJECT", "(A NUMBER, MEMBER FUNCTION F RETURN NUMBER)"], "CBL_SU4", "TYPE", true),
        ("TYB", &["CREATE OR REPLACE TYPE BODY CBL_SU4 AS", "MEMBER FUNCTION F RETURN NUMBER IS", "BEGIN RETURN A * 5; END; END"], "CBL_SU4", "TYPE BODY", false),
        ("TYV", &["CREATE OR REPLACE TYPE CBL_SU5 AS", "VARRAY(3) OF NUMBER"], "CBL_SU5", "TYPE", true),
        ("TRG", &["CREATE OR REPLACE TRIGGER CBL_SU6", "BEFORE INSERT ON CBL_SUT FOR EACH ROW", "BEGIN CBL_SUP; END"], "CBL_SU6", "TRIGGER", false),
        ("TRC", &["CREATE OR REPLACE TRIGGER CBL_SU7", "BEFORE DELETE ON CBL_SUT CALL CBL_SUP"], "CBL_SU7", "TRIGGER", true),
        ("TRW", &["CREATE OR REPLACE TRIGGER CBL_SU7", "BEFORE UPDATE OF CALL ON CBL_SUT FOR EACH ROW", "WHEN (NEW.CALL = 1) BEGIN CBL_SUP; END"], "CBL_SU7", "TRIGGER", false),
        ("BAD", &["CREATE OR REPLACE PROCEDURE CBL_SU8 IS", "BEGIN CBL_NOT_THERE; END"], "CBL_SU8", "PROCEDURE", false),
    ];
    let mut statements: Vec<String> = Vec::new();
    let mut say = |lines: &[&str]| statements.extend(lines.iter().map(|l| format!("    {l}")));
    say(&["GO TO MAIN-PART."]);
    let paragraph = |name: &str| format!("\u{8}{name}.");
    say(&[
        &paragraph("SHOW-UNIT"),
        "MOVE SQLCODE TO CODE. MOVE SQLWARN TO FLAGS.",
        "MOVE \"none\" TO STAT.",
        "EXEC SQL SELECT STATUS INTO :STAT FROM USER_OBJECTS",
        "  WHERE OBJECT_NAME = RTRIM(:UNAME)",
        "  AND OBJECT_TYPE = RTRIM(:UTYPE) END-EXEC.",
        "DISPLAY WHAT CODE \" [\" FLAGS \"] \" STAT.",
        &paragraph("WARNED"),
        "DISPLAY \"WARNED \" SQLWARN5-OF ORASTXTC(1:34).",
        "GO TO AFTER-WARNED.",
        &paragraph("MAIN-PART"),
        "EXEC SQL CREATE TABLE CBL_SUT (A NUMBER, CALL NUMBER)", "  END-EXEC.",
        "EXEC SQL CREATE PROCEDURE CBL_SUP IS",
        "  BEGIN NULL; END; END-EXEC.",
    ]);
    let mut expected = String::from("BEFORE\n");
    let line = |what: &str, valid: bool| {
        let (flags, status) = if valid { ("        ", "VALID  ") } else { ("W    W  ", "INVALID") };
        format!("{what:<6}      0 [{flags}] {status}\n")
    };
    for (what, text, name, kind, whole) in &units {
        let named = [format!("MOVE \"{name}\" TO UNAME. MOVE \"{kind}\" TO UTYPE.")];
        say(&[&named[0], &format!("MOVE \"s{what}\" TO WHAT.")]);
        let mut lines: Vec<String> = text.iter().map(|l| l.to_string()).collect();
        lines[0].insert_str(0, "EXEC SQL ");
        *lines.last_mut().unwrap() += ";";
        lines.push("END-EXEC. PERFORM SHOW-UNIT.".to_string());
        say(&lines.iter().map(String::as_str).collect::<Vec<_>>());
        expected += &line(&format!("s{what}"), *what != "BAD");
        // OR REPLACE by EXECUTE IMMEDIATE, without the semicolon and with it.
        for (how, end) in [("n", ""), ("d", ";")] {
            say(&["MOVE SPACES TO STMT.", "STRING"]);
            let mut whole_text = text.join(" ");
            if !whole_text.contains("OR REPLACE") {
                whole_text = whole_text.replacen("CREATE", "CREATE OR REPLACE", 1);
            }
            whole_text += end;
            let chars: Vec<char> = whole_text.chars().collect();
            for part in chars.chunks(45) {
                say(&[&format!("  \"{}\"", part.iter().collect::<String>())]);
            }
            say(&["  DELIMITED BY SIZE INTO STMT.", &format!("MOVE \"{how}{what}\" TO WHAT."), "EXEC SQL EXECUTE IMMEDIATE :STMT END-EXEC.", "PERFORM SHOW-UNIT."]);
            expected += &line(&format!("{how}{what}"), *what != "BAD" && (*whole || how == "d") && !(*what == "TRC" && how == "d"));
        }
    }
    // The units do what they say, and the trigger with :NEW.
    say(&[
        "EXEC SQL CREATE OR REPLACE PROCEDURE CBL_SU1(",
        "  X OUT NUMBER) IS BEGIN X := 9; END; END-EXEC.",
        "EXEC SQL EXECUTE BEGIN CBL_SU1(:X); END; END-EXEC.",
        "MOVE X TO CODE. DISPLAY \"SU1\" CODE.",
        "EXEC SQL SELECT CBL_SU3.F(4) INTO :X FROM DUAL END-EXEC.",
        "MOVE X TO CODE. DISPLAY \"SU3\" CODE.",
        "MOVE SPACES TO STMT.",
        "STRING \"CREATE OR REPLACE TRIGGER CBL_SU6 BEFORE \"",
        "  \"INSERT ON CBL_SUT FOR EACH ROW \"",
        "  \"BEGIN :NEW.A := :NEW.A * 11; END;\"",
        "  DELIMITED BY SIZE INTO STMT.",
        "MOVE \"dNEW\" TO WHAT.",
        "MOVE \"CBL_SU6\" TO UNAME. MOVE \"TRIGGER\" TO UTYPE.",
        "EXEC SQL EXECUTE IMMEDIATE :STMT END-EXEC.",
        "PERFORM SHOW-UNIT.",
        "EXEC SQL PREPARE S1 FROM :STMT END-EXEC.",
        "EXEC SQL EXECUTE S1 END-EXEC.",
        "MOVE \"pNEW\" TO WHAT. PERFORM SHOW-UNIT.",
        "EXEC SQL INSERT INTO CBL_SUT (A) VALUES (3) END-EXEC.",
        "EXEC SQL SELECT A INTO :X FROM CBL_SUT END-EXEC.",
        "MOVE X TO CODE. DISPLAY \"SU6\" CODE.",
        "EXEC SQL CREATE TABLE CBL_SUN AS SELECT SUM(X) S FROM",
        "  (SELECT 1 X FROM DUAL UNION ALL",
        "  SELECT NULL FROM DUAL) END-EXEC.",
        "MOVE \"sNUL\" TO WHAT.",
        "MOVE \"CBL_SUN\" TO UNAME. MOVE \"TABLE\" TO UTYPE.",
        "PERFORM SHOW-UNIT.",
        "EXEC SQL CREATE MATERIALIZED VIEW CBL_SUM AS",
        "  SELECT SUM(X) S FROM (SELECT 1 X FROM DUAL UNION ALL",
        "  SELECT NULL FROM DUAL) END-EXEC.",
        "MOVE \"sMAT\" TO WHAT. MOVE \"CBL_SUM\" TO UNAME.",
        "MOVE \"MATERIALIZED VIEW\" TO UTYPE.",
        "PERFORM SHOW-UNIT.",
        "MOVE 2 TO ORASTXTF.",
        "EXEC SQL WHENEVER SQLWARNING GO TO WARNED END-EXEC.",
        "EXEC SQL CREATE OR REPLACE PROCEDURE CBL_SU8 IS",
        "  BEGIN CBL_NOT_THERE; END; END-EXEC.",
        "DISPLAY \"NOT WARNED\".",
        &paragraph("AFTER-WARNED"),
        "EXEC SQL WHENEVER SQLWARNING CONTINUE END-EXEC.",
    ]);
    expected += &format!("SU1{:>7}\nSU3{:>7}\n{}{}SU6{:>7}\n{}WARNED W CREATE OR REPLACE PROCEDURE CBL_SU\n", 9, 5, line("dNEW", true), line("pNEW", true), 33, line("sNUL", true) + &line("sMAT", true));
    let statements: Vec<String> = statements.iter().map(|l| l.trim_start().strip_prefix('\u{8}').map(String::from).unwrap_or_else(|| l.replace("SQLWARN5-OF", "SQLWARN(6:1) \" \""))).collect();
    let jars = [jdbc::ojdbc(), jdbc::orai18n()];
    // SQLSTATE is a status variable with MODE=ANSI (8-28, Table 8-5): 01000, "warning" (Table 8-4), and 00000 after a good statement. ALTER ...
    // COMPILE and CREATE FORCE VIEW have the same warning of the database, ORA-24344.
    let ansi = "IDENTIFICATION DIVISION.
PROGRAM-ID. ATDB.
DATA DIVISION.
WORKING-STORAGE SECTION.
EXEC SQL BEGIN DECLARE SECTION END-EXEC.
01 SQLCODE PIC S9(9) COMP-5.
01 SQLSTATE PIC X(5).
01 USR PIC X(9) VALUE \"COBALTITE\".
01 PWD PIC X(9) VALUE \"COBALTITE\".
EXEC SQL END DECLARE SECTION END-EXEC.
01 CODE PIC -(6)9.
PROCEDURE DIVISION.
    EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
    EXEC SQL CREATE OR REPLACE PROCEDURE CBL_SU8 IS
      BEGIN CBL_NOT_THERE; END; END-EXEC.
    MOVE SQLCODE TO CODE. DISPLAY CODE \" \" SQLSTATE.
    EXEC SQL EXECUTE IMMEDIATE
      'ALTER PROCEDURE CBL_SU8 COMPILE' END-EXEC.
    MOVE SQLCODE TO CODE. DISPLAY CODE \" \" SQLSTATE.
    EXEC SQL CREATE OR REPLACE FORCE VIEW CBL_SUV
      AS SELECT A FROM CBL_NOT_THERE END-EXEC.
    MOVE SQLCODE TO CODE. DISPLAY CODE \" \" SQLSTATE.
    EXEC SQL CREATE OR REPLACE PROCEDURE CBL_SU8 IS
      BEGIN NULL; END; END-EXEC.
    MOVE SQLCODE TO CODE. DISPLAY CODE \" \" SQLSTATE.
    EXEC SQL COMMIT WORK RELEASE END-EXEC.
    STOP RUN.";
    // A statement which is not one of 8-9, at the default level.
    let others: [&[&str]; 6] = [
        &["EXEC SQL CREATE OR REPLACE TRIGGER CBL_SU6", "  BEFORE INSERT ON CBL_SUT", "  BEGIN CBL_NOT_THERE; END; END-EXEC."],
        &["EXEC SQL CREATE OR REPLACE TYPE CBL_SU4 AS OBJECT", "  (A CBL_NOT_THERE) END-EXEC."],
        &["EXEC SQL CREATE OR REPLACE FORCE VIEW CBL_SUV", "  AS SELECT A FROM CBL_NOT_THERE END-EXEC."],
        &["EXEC SQL ALTER PROCEDURE CBL_SU8 COMPILE END-EXEC."],
        &["EXEC SQL EXECUTE IMMEDIATE", "  'CREATE OR REPLACE PROCEDURE CBL_SU8 IS BEG' END-EXEC."],
        &["EXEC SQL PREPARE S1 FROM", "  'ALTER PROCEDURE CBL_SU8 COMPILE' END-EXEC.", "EXEC SQL EXECUTE S1 END-EXEC."],
    ];
    let mut wrong = Vec::new();
    // By run, Java and compiled, with these arguments, and `clear` after each.
    let ways = |name: &str, source: &Path, args: &[&str], database: &Path, jars: &[PathBuf], clear: &dyn Fn()| -> Vec<(String, Output)> {
        let program = work.join(name);
        let made = cobaltite().args(["compile", "--dialect", "ibm", "--sql", "oracle"]).args(native::options().unwrap_or_else(|why| panic!("{why}"))).args(args).arg(source).arg("-o").arg(&program).output().unwrap();
        assert!(made.status.success(), "{name} not compiled: {}", shown(&made));
        let strings: Vec<String> = args.iter().map(|a| a.to_string()).collect();
        let mut all = Vec::new();
        for how in ["run", "java", "compiled"] {
            let o = match how {
                "run" => cobaltite().args(["run", "--dialect", "ibm", "--sql", "oracle"]).args(args).arg("--input").arg(database).arg(source).current_dir(&work).output().unwrap(),
                "java" => java_one_with(name, source, &strings, database, &work, None, jars).unwrap_or_else(|e| panic!("{name}: {e}")),
                _ => Command::new(&program).env("COBALTITE_INPUT", database).current_dir(&work).output().unwrap(),
            };
            all.push((format!("{name} {how}"), o));
            clear();
        }
        all
    };
    let noticed = |o: &Output| String::from_utf8_lossy(&o.stderr).lines().filter(|l| !l.trim().is_empty()).all(|l| l.contains("USQ120") || l.contains("USQ115"));
    for (set, at) in database_of_each_set() {
        let clear = || {
            let mut db = cobaltite_description::sql::Oracle::new(at.clone(), None);
            db.connect("COBALTITE", "COBALTITE", None).unwrap();
            for unit in ["VIEW CBL_SUV", "MATERIALIZED VIEW CBL_SUM", "TABLE CBL_SUN", "TABLE CBL_SUT", "PROCEDURE CBL_SUP", "PROCEDURE CBL_SU1", "FUNCTION CBL_SU2", "PACKAGE CBL_SU3", "TYPE CBL_SU4", "TYPE CBL_SU5", "PROCEDURE CBL_SU8"] {
                let _ = db.execute(&format!("DROP {unit}").as_str().into(), &mut []);
            }
        };
        clear();
        let jars = if set == "JA16SJIS" { &jars[..] } else { &jars[..1] };
        let database = work.join(format!("{set}.toml"));
        fs::write(&database, format!("format = 1\nenvironment = {{ NLS_LANG = \"AMERICAN_AMERICA.{set}\" }}\n\n[database]\nkind = \"oracle:23\"\nconnect = \"{at}\"\nplsql = \"database\"\n")).unwrap();
        let source = work.join(format!("{set}-units.cbl"));
        fs::write(&source, t0535_program("ATDB", &data, &statements)).unwrap();
        for (how, o) in ways(&format!("{set}-units"), &source, &["--precompiler-option", "ORACA=YES", "--unspecified", "USQ120=measured", "--unspecified", "USQ115=unguaranteed"], &database, jars, &clear) {
            if !o.status.success() || !noticed(&o) || String::from_utf8_lossy(&o.stdout) != expected {
                wrong.push(format!("{how}:\n{}", shown(&o)));
            }
        }
        let source = work.join(format!("{set}-ansi.cbl"));
        fs::write(&source, ansi.lines().map(|l| format!("       {l}\n")).collect::<String>()).unwrap();
        for (how, o) in ways(&format!("{set}-ansi"), &source, &["--precompiler-option", "MODE=ANSI", "--unspecified", "USQ120=measured"], &database, jars, &clear) {
            if !o.status.success() || !noticed(&o) || String::from_utf8_lossy(&o.stdout) != "      0 01000\n      0 01000\n      0 01000\n      0 00000\n" {
                wrong.push(format!("{how} with MODE=ANSI:\n{}", shown(&o)));
            }
        }
        for (n, lines) in others.iter().enumerate().filter(|_| set == "AL32UTF8") {
            let mut statements = vec!["    EXEC SQL CREATE TABLE CBL_SUT (A NUMBER) END-EXEC.".to_string(), "    EXEC SQL CREATE PROCEDURE CBL_SU8 IS".to_string(), "      BEGIN CBL_NOT_THERE; END; END-EXEC.".to_string()];
            statements.extend(lines.iter().map(|l| format!("    {l}")));
            statements.push("    DISPLAY \"AFTER\".".to_string());
            let source = work.join(format!("other{n}.cbl"));
            fs::write(&source, t0535_program("OTHER", &[], &statements)).unwrap();
            for (how, o) in ways(&format!("other{n}"), &source, &[], &database, jars, &clear) {
                let errors = String::from_utf8_lossy(&o.stderr);
                let why = "not supported: the database executed and committed this statement with the warning ORA-24344";
                if o.status.success() || String::from_utf8_lossy(&o.stdout) != "BEFORE\n" || !errors.contains(why) || !errors.contains("USQ120 unspecified.sql.compile-warning-of-other-statement") {
                    wrong.push(format!("{how} at the default level: {lines:?}\n{}", shown(&o)));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "expected:\n{expected}\n{}", wrong.join("\n"));
    let _ = fs::remove_dir_all(&work);
}

/// What a program with `statements` (`t0535_program`) shows after "BEFORE" by run, in Java and compiled: `out`, and with `why` the message which stops it
/// then.
struct Shows {
    name: &'static str,
    args: &'static [&'static str],
    statements: Vec<String>,
    out: String,
    why: Option<&'static str>,
    /// The message which stops Java before `out`, where run and the compiled program show it.
    java: Option<&'static str>,
    /// The programs after it in its source.
    others: &'static str,
}

impl Shows {
    fn new(name: &'static str, args: &'static [&'static str], statements: &str, out: &str) -> Shows {
        let statements = statements.lines().map(|l| l.trim_end().to_string()).filter(|l| !l.is_empty()).collect();
        Shows { name, args, statements, out: out.to_string(), why: None, java: None, others: "" }
    }
    fn followed_by(self, others: &'static str) -> Shows {
        Shows { others, ..self }
    }
    fn stops(self, why: &'static str) -> Shows {
        Shows { why: Some(why), ..self }
    }
    fn stops_java(self, why: &'static str) -> Shows {
        Shows { java: Some(why), ..self }
    }
}

/// What is wrong with these programs at the database `at` in `set`.
fn shown_wrong(folder: &str, set: &str, at: &str, data: &[&str], programs: &[Shows], jars: &[PathBuf]) -> Vec<String> {
    shown_wrong_by("database", folder, set, at, data, programs, jars)
}

/// `shown_wrong` with this `plsql` of `[database]`.
fn shown_wrong_by(plsql: &str, folder: &str, set: &str, at: &str, data: &[&str], programs: &[Shows], jars: &[PathBuf]) -> Vec<String> {
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("oracle-{folder}-{set}-{}", std::process::id()));
    fs::create_dir_all(&work).unwrap();
    let database = work.join("database.toml");
    fs::write(&database, format!("format = 1\nenvironment = {{ NLS_LANG = \"AMERICAN_AMERICA.{set}\" }}\n\n[database]\nkind = \"oracle:23\"\nconnect = \"{at}\"\nplsql = \"{plsql}\"\n")).unwrap();
    let mut wrong = Vec::new();
    for p in programs {
        let source = work.join(format!("{}.cbl", p.name));
        let mut text = t0535_program("SHOWS", data, &p.statements);
        if !p.others.is_empty() {
            text += "       END PROGRAM SHOWS.\n";
            text += &p.others.lines().map(|l| format!("       {l}\n")).collect::<String>();
        }
        fs::write(&source, text).unwrap();
        let program = work.join(p.name);
        let made = cobaltite().args(["compile", "--dialect", "ibm", "--sql", "oracle"]).args(native::options().unwrap_or_else(|why| panic!("{why}"))).args(p.args).arg(&source).arg("-o").arg(&program).output().unwrap();
        if !made.status.success() {
            wrong.push(format!("{} not compiled: {}", p.name, shown(&made)));
            continue;
        }
        let args: Vec<String> = p.args.iter().map(|a| a.to_string()).collect();
        let ran = cobaltite().args(["run", "--dialect", "ibm", "--sql", "oracle"]).args(p.args).arg("--input").arg(&database).arg(&source).current_dir(&work).output().unwrap();
        let java = java_one_with(p.name, &source, &args, &database, &work, None, jars).unwrap_or_else(|e| panic!("{}: {e}", p.name));
        let executed = Command::new(&program).env("COBALTITE_INPUT", &database).current_dir(&work).output().unwrap();
        for (how, o) in [("run", ran), ("java", java), ("compiled", executed)] {
            let refused = p.java.filter(|_| how == "java");
            let (out, why) = (if refused.is_some() { "" } else { &p.out }, refused.or(p.why));
            let errors = String::from_utf8_lossy(&o.stderr);
            // A warning is only of a point which the arguments accept.
            let ended = match why {
                Some(why) => !o.status.success() && errors.contains(why),
                None => o.status.success() && errors.lines().filter(|l| !l.trim().is_empty()).all(|l| p.args.iter().any(|a| a.split_once('=').is_some_and(|(code, _)| l.contains(code)))),
            };
            if !ended || String::from_utf8_lossy(&o.stdout) != format!("BEFORE\n{out}") {
                wrong.push(format!("{} {how}, expected\n{out}{}\nbut\n{}", p.name, why.unwrap_or(""), shown(&o)));
            }
        }
    }
    let _ = fs::remove_dir_all(&work);
    wrong
}

/// Which flags of SQLWARN are known after a statement, and which are the point USQ115 (Pro*COBOL Programmer's Guide 10.2, 5-8, 8-9, 9-5, 9-10, E-66;
/// 8.0.5, 9-20, 9-25): only those are refused, where the program looks at them, so that a look at SQLWARN1 goes on. COUNT(*) leaves out no NULL and a function with OVER is no group function (SQL Language Reference 10.2,
/// 5-8, 5-10). By run, in Java and compiled. PHV-098, PHV-107, PHV-171, PHV-172, PHV-177, PHV-184, PHV-187 to PHV-190.
#[test]
#[ignore = "needs an Oracle database: set COBALTITE_ORACLE, see tools/oracle-test.sh"]
fn flags_of_sqlwarn_which_are_not_known_8_9_5_8_usq115() {
    let at = std::env::var("COBALTITE_ORACLE").expect("COBALTITE_ORACLE is the connect string of the database");
    let data = ["01 N PIC S9(4) COMP.", "01 ST PIC X(120).", "01 G PIC X(4)."];
    let table = "    EXEC SQL CREATE TABLE CBL_SWT (K NUMBER, V NUMBER)
      END-EXEC.
    EXEC SQL INSERT INTO CBL_SWT VALUES (1, NULL) END-EXEC.
    EXEC SQL INSERT INTO CBL_SWT VALUES (1, 5) END-EXEC.
";
    let with = |statements: &str| format!("{table}{statements}");
    // SQLWARN1, which is known; then the whole. A statement which fails has blank flags too, so its message is shown.
    let looks = "    IF SQLCODE < 0 DISPLAY SQLERRMC END-IF.
    DISPLAY \"1 [\" SQLWARN(2:1) \"]\".
    DISPLAY \"[\" SQLWARN \"]\".
";
    let bad = "    EXEC SQL EXECUTE BEGIN EXECUTE IMMEDIATE
      'CREATE OR REPLACE PROCEDURE CBL_SWP IS BEGIN X; END;';
      END; END-EXEC.
";
    let immediate = |text: &str| format!("    MOVE\n      \"{text}\"\n      TO ST.\n    EXEC SQL EXECUTE IMMEDIATE :ST END-EXEC.\n");
    let prepared = |text: &str| format!("    MOVE\n      \"{text}\"\n      TO ST.\n    EXEC SQL PREPARE S1 FROM :ST END-EXEC.\n");
    let execute = "    EXEC SQL EXECUTE S1 END-EXEC.\n";
    let delete = "    EXEC SQL DELETE FROM CBL_SWT END-EXEC.\n";
    let sum = "INSERT INTO CBL_SWT SELECT 2, SUM(V) FROM CBL_SWT";
    const NO_WHERE: &str = "without WHERE, as the Pro*COBOL Programmer's Guide 10.2 tells of a warning";
    const GROUP: &str = "SQLWARN after INSERT with a group function";
    const CREATED: &str = "SQLWARN after CREATE with a group function";
    const OLD: &str = "SQLWARN after a warning of the database with the release 8.0";
    const BLOCK: &str = "SQLWARN and SQLSTATE after a block which compiled an object with errors";
    let (known, blank) = ("1 [ ]\n", "1 [ ]\n[        ]\n");
    let (v80, v81): (&[&str], &[&str]) = (&["--sql", "oracle:8.0.5"], &["--sql", "oracle:8.1.7"]);
    let accepted: &[&str] = &["--unspecified", "USQ115=unguaranteed"];
    let old_accepted: &[&str] = &["--sql", "oracle:8.0.5", "--unspecified", "USQ115=unguaranteed"];
    let nulls = "    EXEC SQL SELECT COUNT(V) INTO :N FROM CBL_SWT END-EXEC.\n";
    let programs = [
        // UPDATE and DELETE without WHERE: from 8.1 on in doubt, in 8.0 SQLWARN4.
        Shows::new("delete", &[], &with(&format!("{delete}{looks}")), known).stops(NO_WHERE),
        Shows::new("delete81", v81, &with(&format!("{delete}{looks}")), known).stops(NO_WHERE),
        Shows::new("delete80", v80, &with(&format!("{delete}{looks}")), "1 [ ]\n[W   W   ]\n"),
        Shows::new("deleteok", accepted, &with(&format!("{delete}{looks}")), blank),
        // The two ways to write them of the guide (docs/using/input/sqlca.md): the SELECT has the flag of the NULLs, and the INSERT resets it.
        Shows::new("deleteall", &[], &with(&format!("    EXEC SQL DELETE FROM CBL_SWT WHERE 1 = 1 END-EXEC.\n{looks}")), blank),
        Shows::new("sumfirst", &[], &with(&format!("    EXEC SQL SELECT SUM(V) INTO :N FROM CBL_SWT END-EXEC.\n    EXEC SQL INSERT INTO CBL_SWT VALUES (2, :N) END-EXEC.\n{looks}").replacen("    EXEC SQL INSERT", &format!("{looks}    EXEC SQL INSERT"), 1)), &format!("1 [ ]\n[W W     ]\n{blank}")),
        // PREPARE is where the program checks it; EXECUTE resets the flags.
        Shows::new("prepare", &[], &with(&format!("{}{looks}", prepared("UPDATE CBL_SWT SET V = 1"))), known).stops(NO_WHERE),
        Shows::new("prepare80", v80, &with(&format!("{}{looks}{execute}{looks}", prepared("UPDATE CBL_SWT SET V = 1"))), &format!("1 [ ]\n[W   W   ]\n{blank}")),
        Shows::new("executed", &[], &with(&format!("{}{execute}{looks}", prepared("UPDATE CBL_SWT SET V = 1"))), blank),
        // A group function which leaves out NULLs.
        Shows::new("sum", &[], &with(&format!("{}{looks}", immediate(sum))), known).stops(GROUP),
        Shows::new("sumprep", &[], &with(&format!("{}{looks}{execute}{looks}", prepared(sum))), &format!("{blank}{known}")).stops(GROUP),
        Shows::new("sumok", accepted, &with(&format!("{}{looks}", immediate(sum))), blank),
        Shows::new("median", &[], &with(&format!("{}{looks}", immediate("INSERT INTO CBL_SWT SELECT 2, MEDIAN(V) FROM CBL_SWT"))), known).stops(GROUP),
        Shows::new("countall", &[], &with(&format!("{}{looks}", immediate("INSERT INTO CBL_SWT SELECT 2, COUNT(*) FROM CBL_SWT"))), blank),
        Shows::new("over", &[], &with(&format!("{}{looks}", immediate("INSERT INTO CBL_SWT SELECT 2, SUM(V) OVER () FROM CBL_SWT"))), blank),
        Shows::new("ctas", &[], &with(&format!("    EXEC SQL CREATE TABLE CBL_SWU AS\n      SELECT SUM(V) S FROM CBL_SWT END-EXEC.\n{looks}")), known).stops(CREATED),
        Shows::new("ctasok", accepted, &with(&format!("    EXEC SQL CREATE TABLE CBL_SWU AS\n      SELECT SUM(V) S FROM CBL_SWT END-EXEC.\n{looks}")), blank),
        Shows::new("ctasdyn", &[], &with(&format!("{}{looks}", immediate("CREATE TABLE CBL_SWU AS SELECT SUM(V) S FROM CBL_SWT"))), known).stops(CREATED),
        // PREPARE executes it at the database, and EXECUTE after it nothing (9-4).
        Shows::new("ctasprep", &[], &with(&format!("{}{looks}", prepared("CREATE TABLE CBL_SWU AS SELECT SUM(V) S FROM CBL_SWT"))), known).stops(CREATED),
        Shows::new("ctasexec", &[], &with(&format!("{}{execute}{looks}", prepared("CREATE TABLE CBL_SWU AS SELECT SUM(V) S FROM CBL_SWT"))), blank),
        // CREATE MATERIALIZED VIEW executes its query, for which 8-9 has the flag and the client tells nothing; not with BUILD DEFERRED, nor
        // with a table which has the rows already (SQL Language Reference 19, ch. 14, ON PREBUILT TABLE).
        Shows::new("mview", &[], &with(&format!("    EXEC SQL CREATE MATERIALIZED VIEW CBL_SWU AS\n      SELECT SUM(V) S FROM CBL_SWT END-EXEC.\n{looks}")), known).stops(CREATED),
        Shows::new("mviewok", accepted, &with(&format!("    EXEC SQL CREATE MATERIALIZED VIEW CBL_SWU AS\n      SELECT SUM(V) S FROM CBL_SWT END-EXEC.\n{looks}")), blank),
        Shows::new("mviewlater", &[], &with(&format!("    EXEC SQL CREATE MATERIALIZED VIEW CBL_SWU\n      BUILD DEFERRED AS\n      SELECT SUM(V) S FROM CBL_SWT END-EXEC.\n{looks}")), blank),
        Shows::new("mviewtable", &[], &with(&format!("    EXEC SQL CREATE TABLE CBL_SWU (S NUMBER) END-EXEC.\n    EXEC SQL CREATE MATERIALIZED VIEW CBL_SWU\n      ON PREBUILT TABLE AS\n      SELECT SUM(V) S FROM CBL_SWT END-EXEC.\n{looks}")), blank),
        Shows::new("nulls80", v80, &with(&format!("{nulls}    DISPLAY SQLWARN(4:1).\n    DISPLAY SQLWARN(3:1).\n")), " \n").stops(OLD),
        Shows::new("nullsok80", old_accepted, &with(&format!("{nulls}{looks}")), blank),
        Shows::new("create80", v80, &format!("    EXEC SQL CREATE PROCEDURE CBL_SWP IS\n      BEGIN X; END; END-EXEC.\n{looks}"), known).stops(OLD),
        Shows::new("createok80", old_accepted, &format!("    EXEC SQL CREATE PROCEDURE CBL_SWP IS\n      BEGIN X; END; END-EXEC.\n{looks}"), blank),
        // A block which compiled something with errors.
        Shows::new("block", &[], &format!("{bad}{looks}"), known).stops(BLOCK),
        Shows::new("blockok", accepted, &format!("{bad}{looks}"), blank),
    ];
    let clear = || {
        let mut db = cobaltite_description::sql::Oracle::new(at.clone(), None);
        use cobaltite_description::sql::database::Database;
        db.connect("COBALTITE", "COBALTITE", None).unwrap();
        for unit in ["MATERIALIZED VIEW CBL_SWU", "TABLE CBL_SWT", "TABLE CBL_SWU", "PROCEDURE CBL_SWP"] {
            let _ = db.execute(&format!("DROP {unit}").as_str().into(), &mut []);
        }
    };
    let mut wrong = Vec::new();
    for mut p in programs {
        // Each way makes the objects again.
        p.statements.splice(0..0, ["MATERIALIZED VIEW CBL_SWU", "TABLE CBL_SWT", "TABLE CBL_SWU", "PROCEDURE CBL_SWP"].iter().flat_map(|u| ["    EXEC SQL EXECUTE BEGIN EXECUTE IMMEDIATE".to_string(), format!("      'DROP {u}';"), "      EXCEPTION WHEN OTHERS THEN NULL; END; END-EXEC.".to_string()]));
        wrong.extend(shown_wrong("sqlwarn-known", "AL32UTF8", &at, &data, &[p], &[ojdbc()]));
    }
    clear();
    assert!(wrong.is_empty(), "{}", wrong.join("\n\n"));
}

/// In Java the rows of a LONG column at a database of another character set than AL32UTF8 come through DBMS_SQL, which does not tell of NULLs which a
/// group function left out, SQLWARN2 (Pro*COBOL Programmer's Guide 10.2, 8-9): the point USQ115, only for a query with a group function and only
/// for SQLWARN0 and SQLWARN2. By run the client of Oracle tells it. PHV-195.
#[test]
#[ignore = "needs an Oracle database in JA16SJIS: set COBALTITE_ORACLE_JA16SJIS, see tools/oracle-db.sh"]
fn flags_of_rows_which_java_gets_through_dbms_sql_8_9_usq115() {
    let Ok(at) = std::env::var("COBALTITE_ORACLE_JA16SJIS") else {
        eprintln!("Skipped: no database in JA16SJIS (COBALTITE_ORACLE_JA16SJIS), see tools/oracle-db.sh");
        return;
    };
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("oracle-sqlwarn-dbms-{}", std::process::id()));
    fs::create_dir_all(&work).unwrap();
    let database = work.join("database.toml");
    fs::write(&database, format!("format = 1\nenvironment = {{ NLS_LANG = \"AMERICAN_AMERICA.JA16SJIS\" }}\n\n[database]\nkind = \"oracle:23\"\nconnect = \"{at}\"\nplsql = \"database\"\n")).unwrap();
    let data = ["01 L PIC X(4)."];
    let program = |inner: &str, looks: &str| {
        let text = format!(
            "    EXEC SQL EXECUTE BEGIN EXECUTE IMMEDIATE
      'DROP TABLE CBL_SWL'; EXCEPTION WHEN OTHERS THEN NULL;
      END; END-EXEC.
    EXEC SQL CREATE TABLE CBL_SWL (K NUMBER, L LONG)
      END-EXEC.
    EXEC SQL INSERT INTO CBL_SWL VALUES (1, 'ab') END-EXEC.
    EXEC SQL SELECT L INTO :L FROM CBL_SWL
      WHERE K = (SELECT {inner} FROM CBL_SWL) END-EXEC.
    DISPLAY L \"[\" SQLWARN(2:1) \"]\".
    {looks}
    EXEC SQL DROP TABLE CBL_SWL END-EXEC."
        );
        text.lines().map(str::to_string).collect::<Vec<_>>()
    };
    let whole = "DISPLAY \"[\" SQLWARN \"]\".";
    const WHY: &str = "SQLWARN after rows of a query with a group function which the Java runtime gets through DBMS_SQL";
    let (known, blank) = ("BEFORE\nab  [ ]\n", "BEFORE\nab  [ ]\n[        ]\n");
    let level = |l: &str| vec!["--unspecified".to_string(), format!("USQ115={l}")];
    // The name, the value in the subquery, what is looked at, the arguments, by Java or run, what it shows, and why it stops.
    let programs = [
        ("GROUP", "MAX(K)", whole, vec![], true, known, Some(WHY)),
        ("GROUPM", "MAX(K)", whole, level("measured"), true, known, Some(WHY)),
        ("GROUPU", "MAX(K)", whole, level("unguaranteed"), true, blank, None),
        ("GROUP3", "MAX(K)", "DISPLAY \"[\" SQLWARN(4:5) \"]\".", vec![], true, "BEFORE\nab  [ ]\n[     ]\n", None),
        ("GROUPR", "MAX(K)", whole, vec![], false, blank, None),
        ("NOGROUP", "K", whole, vec![], true, blank, None),
    ];
    let jars = [jdbc::ojdbc(), jdbc::orai18n()];
    let mut wrong = Vec::new();
    for (name, inner, looks, args, java, out, why) in programs {
        let source = work.join(format!("{name}.cbl"));
        fs::write(&source, t0535_program(name, &data, &program(inner, looks))).unwrap();
        let o = match java {
            true => java_one_with(name, &source, &args, &database, &work, None, &jars).unwrap_or_else(|e| panic!("{name}: {e}")),
            false => cobaltite().args(["run", "--dialect", "ibm", "--sql", "oracle"]).args(&args).arg("--input").arg(&database).arg(&source).current_dir(&work).output().unwrap(),
        };
        let errors = String::from_utf8_lossy(&o.stderr);
        let ended = match why {
            Some(why) => !o.status.success() && errors.contains(why) && errors.contains("USQ115 unspecified.sql.sqlwarn-in-doubt"),
            None => o.status.success() && (args.is_empty() && errors.trim().is_empty() || !args.is_empty() && errors.contains("USQ115")),
        };
        if !ended || String::from_utf8_lossy(&o.stdout) != out {
            wrong.push(format!("{name}, expected\n{out}{}\nbut\n{}", why.unwrap_or(""), shown(&o)));
        }
    }
    let _ = fs::remove_dir_all(&work);
    assert!(wrong.is_empty(), "{}", wrong.join("\n\n"));
}

/// PREFETCH: "the number of rows pre-fetched" by an OPEN (Pro*COBOL Programmer's Guide 10.2, 14-26; 5-13; 26, 14.8.50), 1 by default, 0 for none. An error
/// of a row, and the warning of NULLs which a group function left out, comes with the statement which fetches its batch, as the client of Oracle
/// has it (design/probes/procobol-sqlca). It has no effect for host tables, nor for LONG and LOB columns, and cursor variables have none.
/// Where the rows are not known, an error is the point USQ121. By run, in Java and compiled. PHV-152, PHV-180, PHV-191 to PHV-194, PHV-200 to PHV-202.
#[test]
#[ignore = "needs an Oracle database: set COBALTITE_ORACLE, see tools/oracle-test.sh"]
fn rows_which_an_open_fetches_ahead_14_26_5_13_usq121() {
    let at = std::env::var("COBALTITE_ORACLE").expect("COBALTITE_ORACLE is the connect string of the database");
    let data = ["01 E PIC S9(4) COMP.", "01 N PIC S9(4) COMP.", "01 K PIC S9(9) COMP.", "01 C PIC X(3).", "01 C-ED PIC -(6)9.", "01 CV SQL-CURSOR.", "01 TB.", "   05 T PIC S9(4) COMP OCCURS 2."];
    let query = "SELECT 12 /\n      (:E - LEVEL) FROM DUAL CONNECT BY LEVEL < 7";
    // Opens for an error in the row E = 1 to 7, the last one without, and fetches up to the end or ORA-01002. The DECLARE is before the FETCH in the
    // source (5-10).
    let tries = |before: &str, declared: &str, fetch: &str| {
        format!(
            "{before}
    {declared}
    GO TO MAIN-PART.
\u{8}SHOW.
    MOVE SQLCODE TO C-ED.
    DISPLAY E \" \" N C-ED \" [\" SQLWARN(1:3) \"]\".
\u{8}FETCH-IT.
    ADD 1 TO N.
    {fetch}
    PERFORM SHOW.
\u{8}MAIN-PART.
    PERFORM VARYING E FROM 1 BY 1 UNTIL E > 7
      MOVE 0 TO N
      EXEC SQL OPEN C1 END-EXEC
      PERFORM SHOW
      IF SQLCODE = 0 PERFORM FETCH-IT UNTIL SQLCODE = -1002
        OR SQLCODE = 1403
      EXEC SQL CLOSE C1 END-EXEC END-IF
    END-PERFORM.
"
        )
    };
    let shows = |e: usize, n: usize, code: i32| format!("{e:0>4} {n:0>4}{code:>7} [   ]\n");
    // The batches of the client: `ahead` rows with the OPEN, one more with each FETCH which finds none left.
    let batches = |ahead: usize| {
        let mut out = String::new();
        for e in 1..=7usize {
            if e <= ahead {
                out += &shows(e, 0, -1476);
                continue;
            }
            out += &shows(e, 0, 0);
            let mut got = ahead;
            for n in 1.. {
                if n > got && n <= 6 {
                    got += ahead + 1;
                    if (n..=got).contains(&e) && e <= 6 {
                        out += &shows(e, n, -1476);
                        out += &shows(e, n + 1, -1002);
                        break;
                    }
                }
                if n > 6 {
                    out += &shows(e, n, 1403);
                    break;
                }
                out += &shows(e, n, 0);
            }
        }
        out
    };
    let option = |o: &str| format!("    EXEC ORACLE OPTION ({o}) END-EXEC.");
    let plain = format!("EXEC SQL DECLARE C1 CURSOR FOR {query} END-EXEC.");
    let one = "EXEC SQL FETCH C1 INTO :K END-EXEC.";
    let scrolls = plain.replace("CURSOR", "SCROLL CURSOR");
    let lob = "EXEC SQL DECLARE C1 CURSOR FOR SELECT TO_CLOB('ab'),\n      12 / (:E - LEVEL) FROM DUAL CONNECT BY LEVEL < 7 END-EXEC.";
    // One FETCH for host tables beside the one for a row, which no E reaches.
    let both = "IF N > 90 EXEC SQL FETCH C1 INTO :T END-EXEC.\n    EXEC SQL FETCH C1 INTO :K END-EXEC.";
    const ROWS: &str = "at which statement the program gets it, as the rows are fetched ahead";
    let accepted: &[&str] = &["--unspecified", "USQ121=unguaranteed"];
    // With an error at the first row the default level stops at the first FETCH.
    let first = shows(1, 0, 0);
    let mut programs = vec![
        Shows::new("default", &[], &tries("", &plain, one), &batches(1)),
        Shows::new("none", &[], &tries(&option("PREFETCH=0"), &plain, one), &batches(0)),
        Shows::new("two", &[], &tries(&option("PREFETCH=2"), &plain, one), &batches(2)),
        Shows::new("five", &["--precompiler-option", "PREFETCH=5"], &tries("", &plain, one), &batches(5)),
        Shows::new("old", &["--sql", "oracle:8.0.5"], &tries("", &plain, one), &batches(0)),
        Shows::new("since", &["--sql", "oracle:8.1.5"], &tries("", &plain, one), &batches(1)),
        Shows::new("memnone", &["--precompiler-option", "MEMFORPREFETCH=0"], &tries("", &plain, one), &batches(0)),
        Shows::new("memory", &["--precompiler-option", "MEMFORPREFETCH=100"], &tries("", &plain, one), &first).stops(ROWS),
        Shows::new("memoryok", &["--precompiler-option", "MEMFORPREFETCH=100", "--unspecified", "USQ121=unguaranteed"], &tries("", &plain, one), &batches(0)),
        Shows::new("lob", &[], &tries("", lob, "EXEC SQL FETCH C1 INTO :C, :K END-EXEC."), &batches(0)),
        Shows::new("scroll0", &[], &tries(&option("PREFETCH=0"), &scrolls, one).replace("-1002", "-1476"), &batches(0).lines().filter(|l| !l.contains("-1002")).map(|l| format!("{l}\n")).collect::<String>()),
        Shows::new("scroll", &[], &tries("", &scrolls, one), &first).stops(ROWS),
        Shows::new("scrollok", accepted, &tries("", &scrolls, one).replace("-1002", "-1476"), &batches(0).lines().filter(|l| !l.contains("-1002")).map(|l| format!("{l}\n")).collect::<String>()),
        Shows::new("mixed", &[], &tries("", &plain, both), &first).stops(ROWS),
    ];
    // NULLs in the third of four groups: with the second FETCH, whose batch has it, or with the third. Where the database makes
    // all groups before it gives the first, as it sorts them, with the first FETCH.
    let counted = |n: usize| format!("SELECT COUNT({}) FROM DUAL", if n == 3 { "NULLIF(DUMMY, 'X')" } else { "DUMMY" });
    let one_by_one = format!("EXEC SQL DECLARE C1 CURSOR FOR\n      {} END-EXEC.", (1..5).map(counted).collect::<Vec<_>>().join("\n      UNION ALL "));
    let sorted = "EXEC SQL DECLARE C1 CURSOR FOR SELECT COUNT(V) FROM\n      (SELECT LEVEL K, DECODE(LEVEL, 3, NULL, 1) V FROM DUAL\n      CONNECT BY LEVEL < 5) GROUP BY K ORDER BY K END-EXEC.".to_string();
    for (name, before, groups, at) in [("nulls", String::new(), &one_by_one, 2), ("nulls0", option("PREFETCH=0"), &one_by_one, 3), ("sorted", String::new(), &sorted, 1), ("sorted0", option("PREFETCH=0"), &sorted, 1)] {
        let out: String = (0..=5).map(|n| shows(1, n, if n == 5 { 1403 } else { 0 }).replace("[   ]", if n == at { "[W W]" } else { "[   ]" })).collect();
        programs.push(Shows::new(name, &[], &tries(&before, groups, one).replace("UNTIL E > 7", "UNTIL E > 1"), &out));
    }
    // A cursor variable, whose rows come one by one however many were fetched.
    let variable = "    EXEC SQL ALLOCATE :CV END-EXEC.
    EXEC SQL EXECUTE BEGIN OPEN :CV FOR
      SELECT 840 / (8 - LEVEL) FROM DUAL CONNECT BY LEVEL < 10;
      END; END-EXEC.
    PERFORM VARYING N FROM 1 BY 1 UNTIL N > 8
      EXEC SQL FETCH :CV INTO :K END-EXEC
      MOVE SQLCODE TO C-ED
      DISPLAY N C-ED
    END-PERFORM.
";
    let out: String = (1..=8).map(|n| format!("{n:0>4}{:>7}\n", if n == 8 { -1476 } else { 0 })).collect();
    programs.push(Shows::new("variable", &[], variable, &out));
    // The program which does not test SQLCODE after OPEN: the cursor is not open, so that its FETCH or CLOSE is the point USQ077 (5-11), whose
    // message names PREFETCH where the OPEN had the error of a row. PHV-200 to PHV-202.
    let told = "    MOVE SQLCODE TO C-ED.\n    DISPLAY N C-ED.\n";
    let step = |e: usize, n: usize, statement: &str| format!("    MOVE {e} TO E. MOVE {n} TO N.\n    EXEC SQL {statement} END-EXEC.\n");
    let fetch = "FETCH C1 INTO :K";
    let declares = |before: &str| format!("{before}\n    {plain}\n");
    let line = |n: usize, code: i32| format!("{n:0>4}{code:>7}\n");
    const AHEAD: &str = "as the cursor C1 is not open: its OPEN, which fetches rows ahead and has their errors, ended with ORA-01476 (PREFETCH=1, 14-26; test SQLCODE after OPEN, or set PREFETCH=0)";
    const AHEAD_5: &str = "ended with ORA-01476 (PREFETCH=5, 14-26; test SQLCODE after OPEN, or set PREFETCH=0)";
    const NOT_OPENED: &str = "as the cursor C1 is not open: it was not opened, or its OPEN failed";
    let closed_ok: &[&str] = &["--unspecified", "USQ077=unguaranteed"];
    let (opens, fetches, closes) = (step(1, 0, "OPEN C1"), step(1, 1, fetch), step(1, 2, "CLOSE C1"));
    let missing = "    EXEC SQL DECLARE C1 CURSOR FOR\n      SELECT K FROM CBL_NOT_THERE END-EXEC.\n";
    programs.extend([
        Shows::new("untested", &[], &format!("{}{opens}{fetches}{told}", declares("")), "").stops(AHEAD),
        Shows::new("untestedm", &["--unspecified", "USQ077=measured"], &format!("{}{opens}{fetches}{told}", declares("")), "").stops(AHEAD),
        // Its FETCH is not executed: of a cursor which no FETCH takes rows from it is not known whether rows are fetched ahead.
        Shows::new("unclosed", &[], &format!("{}{opens}{told}    IF N > 90 EXEC SQL {fetch} END-EXEC END-IF.\n{closes}{told}", declares("")), &line(0, -1476)).stops(AHEAD),
        Shows::new("untested5", &[], &format!("{}{}{fetches}{told}", declares(&option("PREFETCH=5")), step(4, 0, "OPEN C1")), "").stops(AHEAD_5),
        Shows::new("untested0", &[], &format!("{}{opens}{told}{fetches}{told}{closes}{told}", declares(&option("PREFETCH=0"))), &(line(0, 0) + &line(1, -1476) + &line(2, 0))),
        Shows::new("untestedok", closed_ok, &format!("{}{opens}{told}{fetches}{told}{closes}{told}", declares("")), &(line(0, -1476) + &line(1, -1001) + &line(2, 0))),
        // An OPEN again, without CLOSE and after it, whose first row has the error; a CLOSE after CLOSE is settled (14-22).
        Shows::new("again", &[], &format!("{}{}{}{told}{opens}{told}{fetches}{told}", declares(""), step(7, 0, "OPEN C1"), step(7, 1, fetch)), &(line(1, 0) + &line(0, -1476))).stops(AHEAD),
        Shows::new("closed", &[], &format!("{}{}{}{opens}{told}{closes}{told}{fetches}{told}", declares(""), step(7, 0, "OPEN C1"), step(7, 1, "CLOSE C1")), &(line(0, -1476) + &line(2, 0))).stops(AHEAD),
        // It opens well the next time.
        Shows::new("better", &[], &format!("{}{opens}{told}{}{}{told}", declares(""), step(7, 0, "OPEN C1"), step(7, 1, fetch)), &(line(0, -1476) + &line(1, 0))),
        // The error of the text is none of a row.
        Shows::new("notable", &[], &format!("{missing}{opens}{told}{fetches}{told}"), &line(0, -942)).stops(NOT_OPENED),
    ]);
    for p in &mut programs {
        for l in &mut p.statements {
            if let Some(name) = l.trim_start().strip_prefix('\u{8}') {
                *l = name.to_string();
            }
        }
    }
    let wrong = shown_wrong("prefetch", "AL32UTF8", &at, &data, &programs, &[ojdbc()]);
    assert!(wrong.is_empty(), "{}", wrong.join("\n\n"));
}

/// "If you try to fetch from a FOR UPDATE cursor after a commit, Oracle9i generates a Fetch out of Sequence error" (Pro*COBOL Programmer's Guide
/// 10.2, 3-16), and COMMIT, ROLLBACK and a data definition statement end the transaction (3-11, 3-12): however many rows were fetched, and whatever
/// PREFETCH says, such a FETCH is ORA-01002 and gives no row, as no row of it is fetched ahead. So it is for a cursor of CURRENT OF,
/// which Pro*COBOL makes FOR UPDATE (3-16), and into host tables. A cursor without FOR UPDATE goes on after COMMIT (3-16, "Fetching Across
/// Commits"). By run, in Java and compiled. PHV-203 to PHV-206.
#[test]
#[ignore = "needs an Oracle database: set COBALTITE_ORACLE, see tools/oracle-test.sh"]
fn no_row_of_a_cursor_for_update_after_commit_or_rollback_3_16() {
    let at = std::env::var("COBALTITE_ORACLE").expect("COBALTITE_ORACLE is the connect string of the database");
    let data = ["01 E PIC S9(4) COMP.", "01 N PIC S9(4) COMP.", "01 K PIC S9(9) COMP.", "01 K-ED PIC Z9.", "01 C-ED PIC -(6)9.", "01 TB.", "   05 T PIC S9(4) COMP OCCURS 2."];
    let program = |options: &str| {
        format!(
            "{options}
    EXEC SQL EXECUTE BEGIN EXECUTE IMMEDIATE
      'DROP TABLE CBL_FUA'; EXCEPTION WHEN OTHERS THEN NULL;
      END; END-EXEC.
    EXEC SQL CREATE TABLE CBL_FUA (K NUMBER, V NUMBER)
      END-EXEC.
    EXEC SQL INSERT INTO CBL_FUA (K) SELECT LEVEL FROM DUAL
      CONNECT BY LEVEL < 7 END-EXEC.
    EXEC SQL COMMIT END-EXEC.
    EXEC SQL DECLARE C1 CURSOR FOR SELECT K FROM CBL_FUA
      ORDER BY K FOR UPDATE END-EXEC.
    EXEC SQL DECLARE C2 CURSOR FOR SELECT K FROM CBL_FUA
      WHERE K < 5 END-EXEC.
    EXEC SQL DECLARE C3 CURSOR FOR SELECT K FROM CBL_FUA
      ORDER BY K FOR UPDATE END-EXEC.
    EXEC SQL DECLARE C4 CURSOR FOR SELECT K FROM CBL_FUA
      ORDER BY K END-EXEC.
    PERFORM VARYING E FROM 0 BY 1 UNTIL E > 6
      PERFORM VARYING N FROM 1 BY 1 UNTIL N > 3
        MOVE 0 TO K
        EXEC SQL OPEN C1 END-EXEC
        PERFORM E TIMES
          EXEC SQL FETCH C1 INTO :K END-EXEC
        END-PERFORM
        EVALUATE N
          WHEN 1 EXEC SQL COMMIT END-EXEC
          WHEN 2 EXEC SQL ROLLBACK END-EXEC
          WHEN 3 EXEC SQL COMMENT ON TABLE CBL_FUA IS 'A'
            END-EXEC
        END-EVALUATE
        EXEC SQL FETCH C1 INTO :K END-EXEC
        MOVE K TO K-ED
        MOVE SQLCODE TO C-ED
        DISPLAY E \" \" N \" \" K-ED C-ED \" \" SQLERRMC(1:32)
        EXEC SQL FETCH C1 INTO :K END-EXEC
        MOVE K TO K-ED
        MOVE SQLCODE TO C-ED
        DISPLAY \"  AGAIN \" K-ED C-ED
        EXEC SQL CLOSE C1 END-EXEC
      END-PERFORM
    END-PERFORM.
    EXEC SQL OPEN C2 END-EXEC.
    EXEC SQL FETCH C2 INTO :K END-EXEC.
    EXEC SQL UPDATE CBL_FUA SET V = 1 WHERE CURRENT OF C2
      END-EXEC.
    EXEC SQL FETCH C2 INTO :K END-EXEC.
    EXEC SQL COMMIT END-EXEC.
    EXEC SQL FETCH C2 INTO :K END-EXEC.
    MOVE SQLCODE TO C-ED.
    DISPLAY \"CURRENT OF\" C-ED.
    EXEC SQL CLOSE C2 END-EXEC.
    MOVE 0 TO T(1) T(2).
    EXEC SQL OPEN C3 END-EXEC.
    EXEC SQL COMMIT END-EXEC.
    EXEC SQL FETCH C3 INTO :T END-EXEC.
    MOVE SQLCODE TO C-ED.
    DISPLAY \"TABLE\" C-ED \" \" T(1) T(2).
    EXEC SQL CLOSE C3 END-EXEC.
    EXEC SQL OPEN C4 END-EXEC.
    PERFORM 6 TIMES
      EXEC SQL FETCH C4 INTO :K END-EXEC
      MOVE K TO K-ED
      MOVE SQLCODE TO C-ED
      DISPLAY \"ACROSS \" K-ED C-ED
      EXEC SQL COMMIT END-EXEC
    END-PERFORM.
    EXEC SQL CLOSE C4 END-EXEC.
    EXEC SQL DROP TABLE CBL_FUA END-EXEC.
"
        )
    };
    let mut out = String::new();
    for e in 0..=6usize {
        for n in 1..=3 {
            let k = e;
            out += &format!("{e:0>4} {n:0>4} {k:>2}{:>7} ORA-01002: fetch out of sequence\n  AGAIN {k:>2}{:>7}\n", -1002, -1002);
        }
    }
    out += &format!("CURRENT OF{:>7}\nTABLE{:>7} 00000000\n", -1002, -1002);
    out += &(1..=6).map(|k| format!("ACROSS {k:>2}{:>7}\n", 0)).collect::<String>();
    let programs = [
        Shows::new("ahead1", &[], &program(""), &out),
        Shows::new("ahead0", &["--precompiler-option", "PREFETCH=0"], &program(""), &out),
        Shows::new("ahead2", &[], &program("    EXEC ORACLE OPTION (PREFETCH=2) END-EXEC."), &out),
        Shows::new("ahead9", &["--precompiler-option", "PREFETCH=9"], &program(""), &out),
    ];
    let wrong = shown_wrong("for-update-ahead", "AL32UTF8", &at, &data, &programs, &[ojdbc()]);
    assert!(wrong.is_empty(), "{}", wrong.join("\n\n"));
}

/// The database answers each FETCH of a cursor FOR UPDATE itself, whatever ended its transaction (Pro*COBOL Programmer's Guide 10.2, 3-16): a COMMIT in
/// a block of PL/SQL, in a procedure which a block or CALL calls, and in another program of the run; with two such cursors open; ROLLBACK TO a
/// savepoint from before the OPEN, which gives back the locks (SQL Language Reference 19, ROLLBACK; design/probes/procobol-sqlca, m8). A cursor
/// without FOR UPDATE goes on after each, also WITH HOLD (3-11), and one FOR UPDATE after a COMMIT at another connection (3-3 to 3-6). As no row is
/// fetched ahead, the error of a row comes at its FETCH, though PREFETCH is 1, and that of the WHERE at the OPEN, which locks the rows (3-16). A
/// long query with quotes and bind variables, which Java sends in a block, is the same query. By run, in Java and compiled. PHV-209 to PHV-216,
/// PHV-233 to PHV-237.
#[test]
#[ignore = "needs an Oracle database: set COBALTITE_ORACLE, see tools/oracle-test.sh"]
fn a_cursor_for_update_is_answered_by_the_database_3_16() {
    let at = std::env::var("COBALTITE_ORACLE").expect("COBALTITE_ORACLE is the connect string of the database");
    let data = [
        "01 E PIC S9(4) COMP.",
        "01 N PIC S9(4) COMP.",
        "01 K PIC S9(9) COMP.",
        "01 L PIC S9(9) COMP VALUE 2.",
        "01 T PIC X(3) VALUE \"A'B\".",
        "01 K-ED PIC Z9.",
        "01 C-ED PIC -(6)9.",
        "01 WHO PIC X(8).",
        "01 ST PIC X(9000).",
        "01 CUR SQL-CURSOR.",
    ];
    let program = |table: &str, rest: &str| {
        format!(
            "    EXEC SQL EXECUTE BEGIN EXECUTE IMMEDIATE
      'DROP TABLE {table}'; EXCEPTION WHEN OTHERS THEN NULL;
      END; END-EXEC.
    EXEC SQL CREATE TABLE {table} (K NUMBER, V NUMBER)
      END-EXEC.
    EXEC SQL INSERT INTO {table} (K) SELECT LEVEL FROM DUAL
      CONNECT BY LEVEL < 7 END-EXEC.
    EXEC SQL COMMIT END-EXEC.
    EXEC SQL DECLARE C1 CURSOR FOR SELECT K FROM {table}
      ORDER BY K FOR UPDATE END-EXEC.
{rest}
    EXEC SQL DROP TABLE {table} END-EXEC.
    GO TO THE-END.
SHOW-IT.
    MOVE K TO K-ED.
    MOVE SQLCODE TO C-ED.
    DISPLAY WHO K-ED C-ED.
THE-END.
"
        )
    };
    let blocks = "    EXEC SQL EXECUTE BEGIN EXECUTE IMMEDIATE
      'CREATE OR REPLACE PROCEDURE CBL_FUP IS ' ||
      'BEGIN COMMIT; END;'; END; END-EXEC.
    PERFORM VARYING E FROM 0 BY 1 UNTIL E > 3
      PERFORM VARYING N FROM 1 BY 1 UNTIL N > 3
        MOVE 0 TO K
        EXEC SQL OPEN C1 END-EXEC
        PERFORM E TIMES
          EXEC SQL FETCH C1 INTO :K END-EXEC
        END-PERFORM
        EVALUATE N
          WHEN 1 EXEC SQL EXECUTE BEGIN COMMIT; END; END-EXEC
          WHEN 2 EXEC SQL EXECUTE BEGIN CBL_FUP; END; END-EXEC
          WHEN 3 EXEC SQL CALL CBL_FUP() END-EXEC
        END-EVALUATE
        EXEC SQL FETCH C1 INTO :K END-EXEC
        MOVE \"BLOCK\" TO WHO
        PERFORM SHOW-IT
        EXEC SQL CLOSE C1 END-EXEC
      END-PERFORM
    END-PERFORM.
    EXEC SQL DROP PROCEDURE CBL_FUP END-EXEC.";
    let mut blocks_out = String::new();
    for e in 0..=3 {
        for _ in 0..3 {
            blocks_out += &format!("BLOCK   {e:>2}{:>7}\n", -1002);
        }
    }
    let several = "    EXEC SQL DECLARE C2 CURSOR FOR SELECT K FROM CBL_FUC
      WHERE K > 1 ORDER BY K FOR UPDATE END-EXEC.
    EXEC SQL DECLARE C3 CURSOR WITH HOLD FOR
      SELECT K FROM CBL_FUC ORDER BY K END-EXEC.
    EXEC SQL DECLARE C4 CURSOR FOR
      SELECT K FROM CBL_FUC WHERE K > 2 END-EXEC.
    PERFORM VARYING N FROM 1 BY 1 UNTIL N > 2
      EXEC SQL OPEN C1 END-EXEC
      EXEC SQL OPEN C2 END-EXEC
      EXEC SQL OPEN C3 END-EXEC
      EXEC SQL OPEN C4 END-EXEC
      EXEC SQL FETCH C1 INTO :K END-EXEC
      EXEC SQL FETCH C2 INTO :K END-EXEC
      EXEC SQL FETCH C3 INTO :K END-EXEC
      EXEC SQL FETCH C4 INTO :K END-EXEC
      EXEC SQL UPDATE CBL_FUC SET V = 1 WHERE CURRENT OF C4
        END-EXEC
      EVALUATE N
        WHEN 1 EXEC SQL COMMIT END-EXEC
        WHEN 2 EXEC SQL EXECUTE BEGIN COMMIT; END; END-EXEC
      END-EVALUATE
      MOVE 0 TO K
      EXEC SQL FETCH C1 INTO :K END-EXEC
      MOVE \"FIRST\" TO WHO
      PERFORM SHOW-IT
      EXEC SQL FETCH C2 INTO :K END-EXEC
      MOVE \"SECOND\" TO WHO
      PERFORM SHOW-IT
      EXEC SQL FETCH C4 INTO :K END-EXEC
      MOVE \"CURRENT\" TO WHO
      PERFORM SHOW-IT
      EXEC SQL FETCH C3 INTO :K END-EXEC
      MOVE \"HELD\" TO WHO
      PERFORM SHOW-IT
      EXEC SQL CLOSE C1 END-EXEC
      EXEC SQL CLOSE C2 END-EXEC
      EXEC SQL CLOSE C3 END-EXEC
      EXEC SQL CLOSE C4 END-EXEC
    END-PERFORM.";
    let one = format!("FIRST    0{0:>7}\nSECOND   0{0:>7}\nCURRENT  0{0:>7}\nHELD     2{1:>7}\n", -1002, 0);
    let elsewhere = "    EXEC SQL DECLARE DB1 DATABASE END-EXEC.
    EXEC SQL AT DB1 CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
    EXEC SQL OPEN C1 END-EXEC.
    EXEC SQL FETCH C1 INTO :K END-EXEC.
    EXEC SQL FETCH C1 INTO :K END-EXEC.
    EXEC SQL AT DB1 COMMIT END-EXEC.
    EXEC SQL FETCH C1 INTO :K END-EXEC.
    MOVE \"AT DB1\" TO WHO.
    PERFORM SHOW-IT.
    CALL \"FUAEND\".
    EXEC SQL FETCH C1 INTO :K END-EXEC.
    MOVE \"PROGRAM\" TO WHO.
    PERFORM SHOW-IT.
    EXEC SQL CLOSE C1 END-EXEC.
    EXEC SQL AT DB1 COMMIT RELEASE END-EXEC.";
    let ends = "IDENTIFICATION DIVISION.
PROGRAM-ID. FUAEND.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 SQLCA.
   05 SQLCAID PIC X(8).
   05 SQLCABC PIC S9(9) COMP-5.
   05 SQLCODE PIC S9(9) COMP-5.
   05 SQLERRM.
      49 SQLERRML PIC S9(4) COMP-5.
      49 SQLERRMC PIC X(70).
   05 SQLERRP PIC X(8).
   05 SQLERRD OCCURS 6 TIMES PIC S9(9) COMP-5.
   05 SQLWARN PIC X(8).
   05 SQLEXT PIC X(8).
PROCEDURE DIVISION.
    EXEC SQL COMMIT END-EXEC.
    GOBACK.
END PROGRAM FUAEND.";
    let savepoint = "    EXEC SQL SAVEPOINT A8 END-EXEC.
    EXEC SQL OPEN C1 END-EXEC.
    EXEC SQL FETCH C1 INTO :K END-EXEC.
    EXEC SQL FETCH C1 INTO :K END-EXEC.
    EXEC SQL ROLLBACK TO SAVEPOINT A8 END-EXEC.
    EXEC SQL FETCH C1 INTO :K END-EXEC.
    MOVE \"BACK\" TO WHO.
    PERFORM SHOW-IT.
    EXEC SQL CLOSE C1 END-EXEC.";
    let errors = "    EXEC SQL DECLARE C2 CURSOR FOR
      SELECT 10 / (K - 1) FROM CBL_FUR WHERE K < 2
      FOR UPDATE END-EXEC.
    EXEC SQL DECLARE C3 CURSOR FOR
      SELECT K FROM CBL_FUR WHERE 10 / (K - 3) < 20
      FOR UPDATE END-EXEC.
    EXEC SQL DECLARE C4 CURSOR FOR S4 END-EXEC.
    MOVE 0 TO K.
    EXEC SQL OPEN C2 END-EXEC.
    MOVE \"OPEN\" TO WHO.
    PERFORM SHOW-IT.
    MOVE \"FETCH\" TO WHO.
    PERFORM 2 TIMES
      EXEC SQL FETCH C2 INTO :K END-EXEC
      PERFORM SHOW-IT
    END-PERFORM.
    EXEC SQL CLOSE C2 END-EXEC.
    MOVE 0 TO K.
    EXEC SQL OPEN C3 END-EXEC.
    MOVE \"WHERE\" TO WHO.
    PERFORM SHOW-IT.
    MOVE \"SELECT K FROM CBL_FUR WHERE 'A''B' = :T\" TO ST.
    MOVE \"AND K > :L ORDER BY K FOR UPDATE\" TO ST(8900:32).
    EXEC SQL PREPARE S4 FROM :ST END-EXEC.
    EXEC SQL OPEN C4 USING :T, :L END-EXEC.
    MOVE \"LONG\" TO WHO.
    PERFORM SHOW-IT.
    EXEC SQL FETCH C4 INTO :K END-EXEC.
    PERFORM SHOW-IT.
    EXEC SQL CLOSE C4 END-EXEC.
    MOVE 0 TO K.
    MOVE \"SELECT K FROM CBL_FUX FOR UPDATE\" TO ST.
    EXEC SQL PREPARE S4 FROM :ST END-EXEC.
    MOVE \"NOTABLE\" TO WHO.
    PERFORM SHOW-IT.";
    // PHV-233 to PHV-235: a query FOR UPDATE which PREPARE got; a cursor which only CURRENT OF of another program of the source names; and a
    // cursor variable, which a block opens.
    let prepared = "    EXEC SQL DECLARE C5 CURSOR FOR S5 END-EXEC.
    MOVE \"SELECT K FROM CBL_FUP2 ORDER BY K FOR UPDATE\" TO ST.
    EXEC SQL PREPARE S5 FROM :ST END-EXEC.
    EXEC SQL OPEN C5 END-EXEC.
    EXEC SQL FETCH C5 INTO :K END-EXEC.
    EXEC SQL COMMIT END-EXEC.
    EXEC SQL FETCH C5 INTO :K END-EXEC.
    MOVE \"PREPARED\" TO WHO.
    PERFORM SHOW-IT.
    EXEC SQL CLOSE C5 END-EXEC.";
    // PHV-236: "you cannot use the CURRENT OF clause in dynamic SQL" (5-13): the database refuses it, and it adds no FOR UPDATE to the cursor.
    let dynamic = "    EXEC SQL DECLARE C6 CURSOR FOR SELECT K FROM CBL_FUY
      ORDER BY K END-EXEC.
    EXEC SQL OPEN C6 END-EXEC.
    EXEC SQL FETCH C6 INTO :K END-EXEC.
    MOVE \"UPDATE CBL_FUY SET V = 1 WHERE CURRENT OF C6\" TO ST.
    EXEC SQL EXECUTE IMMEDIATE :ST END-EXEC.
    MOVE \"DYNAMIC\" TO WHO.
    PERFORM SHOW-IT.
    EXEC SQL COMMIT END-EXEC.
    EXEC SQL FETCH C6 INTO :K END-EXEC.
    PERFORM SHOW-IT.
    EXEC SQL CLOSE C6 END-EXEC.";
    // PHV-237: with SCROLL, where the driver of JDBC keeps the rows itself (design/probes/procobol-sqlca/oci-12.txt, jdbc-12.txt).
    let scrolls = "    EXEC SQL DECLARE C7 SCROLL CURSOR FOR
      SELECT K FROM CBL_FUZ ORDER BY K FOR UPDATE END-EXEC.
    PERFORM VARYING N FROM 1 BY 1 UNTIL N > 4
      EXEC SQL OPEN C7 END-EXEC
      EXEC SQL FETCH C7 INTO :K END-EXEC
      EXEC SQL FETCH C7 INTO :K END-EXEC
      EXEC SQL FETCH FIRST C7 INTO :K END-EXEC
      EXEC SQL FETCH NEXT C7 INTO :K END-EXEC
      MOVE \"BEFORE\" TO WHO
      PERFORM SHOW-IT
      EVALUATE N
        WHEN 1 EXEC SQL COMMIT END-EXEC
        WHEN 2 EXEC SQL ROLLBACK END-EXEC
        WHEN 3 EXEC SQL COMMENT ON TABLE CBL_FUZ IS 'A' END-EXEC
        WHEN 4 EXEC SQL EXECUTE BEGIN COMMIT; END; END-EXEC
      END-EVALUATE
      MOVE 0 TO K
      MOVE \"SCROLL\" TO WHO
      EXEC SQL FETCH NEXT C7 INTO :K END-EXEC
      PERFORM SHOW-IT
      EXEC SQL FETCH FIRST C7 INTO :K END-EXEC
      PERFORM SHOW-IT
      EXEC SQL FETCH LAST C7 INTO :K END-EXEC
      PERFORM SHOW-IT
      EXEC SQL CLOSE C7 END-EXEC
    END-PERFORM.
    EXEC SQL OPEN C7 END-EXEC.
    EXEC SQL FETCH FIRST C7 INTO :K END-EXEC.
    EXEC SQL COMMIT END-EXEC.
    MOVE \"SAME\" TO WHO.
    EXEC SQL FETCH FIRST C7 INTO :K END-EXEC.
    PERFORM SHOW-IT.
    EXEC SQL CLOSE C7 END-EXEC.";
    let variable = "    EXEC SQL ALLOCATE :CUR END-EXEC.
    EXEC SQL EXECUTE BEGIN
      OPEN :CUR FOR SELECT K FROM CBL_FUV ORDER BY K FOR UPDATE;
      END; END-EXEC.
    EXEC SQL FETCH :CUR INTO :K END-EXEC.
    EXEC SQL COMMIT END-EXEC.
    EXEC SQL FETCH :CUR INTO :K END-EXEC.
    MOVE \"VARIABLE\" TO WHO.
    PERFORM SHOW-IT.
    EXEC SQL CLOSE :CUR END-EXEC.";
    let named = "    EXEC SQL DECLARE C8 CURSOR FOR SELECT K FROM CBL_FUW
      ORDER BY K END-EXEC.
    EXEC SQL OPEN C8 END-EXEC.
    EXEC SQL FETCH C8 INTO :K END-EXEC.
    EXEC SQL COMMIT END-EXEC.
    EXEC SQL FETCH C8 INTO :K END-EXEC.
    MOVE \"NAMED\" TO WHO.
    PERFORM SHOW-IT.
    EXEC SQL CLOSE C8 END-EXEC.";
    // It is never called.
    let names_it = "IDENTIFICATION DIVISION.
PROGRAM-ID. FUANAMES.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 SQLCA.
   05 SQLCAID PIC X(8).
   05 SQLCABC PIC S9(9) COMP-5.
   05 SQLCODE PIC S9(9) COMP-5.
   05 SQLERRM.
      49 SQLERRML PIC S9(4) COMP-5.
      49 SQLERRMC PIC X(70).
   05 SQLERRP PIC X(8).
   05 SQLERRD OCCURS 6 TIMES PIC S9(9) COMP-5.
   05 SQLWARN PIC X(8).
   05 SQLEXT PIC X(8).
PROCEDURE DIVISION.
    EXEC SQL UPDATE CBL_FUW SET V = 1 WHERE CURRENT OF C8
      END-EXEC.
    GOBACK.
END PROGRAM FUANAMES.";
    let line = |who: &str, k: i32, code: i32| format!("{who:<8}{k:>2}{code:>7}\n");
    let scrolls_out = (line("BEFORE", 2, 0) + &line("SCROLL", 0, -1002).repeat(3)).repeat(4) + &line("SAME", 1, -1002);
    let errors_out = [
        line("OPEN", 0, 0),
        line("FETCH", 0, -1476),
        line("FETCH", 0, -1002),
        line("WHERE", 0, -1476),
        line("LONG", 0, 0),
        line("LONG", 3, 0),
        line("NOTABLE", 0, -942),
    ]
    .concat();
    let programs = [
        Shows::new("fuablock", &[], &program("CBL_FUB", blocks), &blocks_out),
        Shows::new("fuablock2", &["--precompiler-option", "PREFETCH=5"], &program("CBL_FUB", blocks), &blocks_out),
        Shows::new("fuatwo", &[], &program("CBL_FUC", several), &one.repeat(2)),
        Shows::new("fuaother", &[], &program("CBL_FUD", elsewhere), &(line("AT DB1", 3, 0) + &line("PROGRAM", 3, -1002))).followed_by(ends),
        Shows::new("fuasave", &[], &program("CBL_FUS", savepoint), &line("BACK", 2, -1002)),
        Shows::new("fuaerror", &[], &program("CBL_FUR", errors), &errors_out),
        Shows::new("fuaprep", &[], &program("CBL_FUP2", prepared), &line("PREPARED", 1, -1002)),
        Shows::new("fuanamed", &[], &program("CBL_FUW", named), &line("NAMED", 1, -1002)).followed_by(names_it),
        Shows::new("fuavar", &[], &program("CBL_FUV", variable), &line("VARIABLE", 1, -1002)),
        Shows::new("fuadyn", &[], &program("CBL_FUY", dynamic), &(line("DYNAMIC", 1, -3001) + &line("DYNAMIC", 2, 0))),
        Shows::new("fuascrol", &[], &program("CBL_FUZ", scrolls), &scrolls_out),
    ];
    let wrong = shown_wrong("for-update-answered", "AL32UTF8", &at, &data, &programs, &[ojdbc()]);
    assert!(wrong.is_empty(), "{}", wrong.join("\n\n"));
}

/// Java keeps the rows of a cursor FOR UPDATE with SCROLL in the driver, which gives them after the transaction ended too, where the database has
/// ORA-01002 (Pro*COBOL Programmer's Guide 10.2, 3-16; design/probes/procobol-sqlca/jdbc-12.txt). After a statement of which only the database
/// knows whether it ended the transaction, a procedure or ROLLBACK TO, the FETCH of a row which the driver has is refused in Java; `run` asks the
/// database, also for the row which it got last. PHV-238.
#[test]
#[ignore = "needs an Oracle database: set COBALTITE_ORACLE, see tools/oracle-test.sh"]
fn a_scrollable_cursor_for_update_after_a_procedure_in_java_3_16() {
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("oracle-scroll-for-update-{}", std::process::id()));
    fs::create_dir_all(&work).unwrap();
    let at = std::env::var("COBALTITE_ORACLE").expect("COBALTITE_ORACLE is the connect string of the database");
    let data = ["01 K PIC S9(9) COMP.", "01 K-ED PIC Z9.", "01 C-ED PIC -(6)9."];
    let ends = [
        ("BLOCK", "EXECUTE BEGIN CBL_FSP; END;"),
        ("CALL", "CALL CBL_FSP()"),
        ("BACK", "ROLLBACK TO SAVEPOINT A8"),
    ];
    let mut wrong = Vec::new();
    for (name, end) in ends {
        let statements: Vec<String> = [
            "    EXEC SQL EXECUTE BEGIN EXECUTE IMMEDIATE",
            "      'CREATE OR REPLACE PROCEDURE CBL_FSP IS ' ||",
            "      'BEGIN COMMIT; END;'; END; END-EXEC.",
            "    EXEC SQL EXECUTE BEGIN EXECUTE IMMEDIATE",
            "      'DROP TABLE CBL_FST'; EXCEPTION WHEN OTHERS THEN NULL;",
            "      END; END-EXEC.",
            "    EXEC SQL CREATE TABLE CBL_FST (K NUMBER) END-EXEC.",
            "    EXEC SQL INSERT INTO CBL_FST SELECT LEVEL FROM DUAL",
            "      CONNECT BY LEVEL < 7 END-EXEC.",
            "    EXEC SQL COMMIT END-EXEC.",
            "    EXEC SQL SAVEPOINT A8 END-EXEC.",
            "    EXEC SQL DECLARE C7 SCROLL CURSOR FOR",
            "      SELECT K FROM CBL_FST ORDER BY K FOR UPDATE END-EXEC.",
            "    EXEC SQL OPEN C7 END-EXEC.",
            "    EXEC SQL FETCH C7 INTO :K END-EXEC.",
            "    PERFORM SHOW-IT.",
            &format!("    EXEC SQL {end} END-EXEC."),
            "    EXEC SQL FETCH NEXT C7 INTO :K END-EXEC.",
            "    PERFORM SHOW-IT.",
            "    EXEC SQL FETCH FIRST C7 INTO :K END-EXEC.",
            "    PERFORM SHOW-IT.",
            "    GO TO THE-END.",
            "SHOW-IT.",
            "    MOVE K TO K-ED. MOVE SQLCODE TO C-ED.",
            "    DISPLAY K-ED C-ED.",
            "THE-END.",
        ]
        .map(String::from)
        .to_vec();
        let ran = at_a_database("AL32UTF8", &at, &format!("run{name}"), &data, &statements, &[], false, &work);
        // The driver has the first row still, and asks the database for the second.
        let first = "BEFORE\n 1      0\n 1  -1002\n";
        if !ran.status.success() || String::from_utf8_lossy(&ran.stdout) != format!("{first} 1  -1002\n") {
            wrong.push(format!("{name} run:\n{}", shown(&ran)));
        }
        let java = at_a_database("AL32UTF8", &at, &format!("java{name}"), &data, &statements, &[], true, &work);
        let errors = String::from_utf8_lossy(&java.stderr);
        if java.status.success() || String::from_utf8_lossy(&java.stdout) != first || !errors.contains("with a cursor FOR UPDATE and SCROLL: if that ended the transaction, the FETCH is ORA-01002") {
            wrong.push(format!("{name} java:\n{}", shown(&java)));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    let _ = fs::remove_dir_all(&work);
}

/// A value of the database which is longer than its host variable without an indicator is refused with MODE=ORACLE (Pro*COBOL
/// Programmer's Guide 10.2, 4-20 against 5-5), in a host table too: the message names the database, which gave it, not a description of the input. By run, compiled and Java.
#[test]
#[ignore = "needs an Oracle database: set COBALTITE_ORACLE, see tools/oracle-test.sh"]
fn a_longer_value_of_the_database_is_refused_by_its_name_4_20() {
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("oracle-longer-value-{}", std::process::id()));
    fs::create_dir_all(&work).unwrap();
    let at = std::env::var("COBALTITE_ORACLE").expect("COBALTITE_ORACLE is the connect string of the database");
    let data = ["01 V PIC X(4).", "01 TB.", "   05 T PIC X(4) OCCURS 2."];
    let programs: [(&str, &[&str], &[&str], &str); 2] = [
        ("SCALAR", &["    EXEC SQL SELECT 'ABCDE' INTO :V FROM DUAL END-EXEC."], &[], "not supported: the database has \"ABCDE\" for :V, which has 4 "),
        ("TABLE", &["    EXEC SQL SELECT 'ABCDE' INTO :T FROM DUAL", "      CONNECT BY LEVEL < 3 END-EXEC."], &[], "not supported: the database has \"ABCDE\" for :T(1), which has 4 "),
    ];
    let mut wrong = Vec::new();
    for (name, statements, options, why) in programs {
        let statements: Vec<String> = statements.iter().map(|s| s.to_string()).chain(["    DISPLAY \"NOT REFUSED\".".to_string()]).collect();
        for how in ["run", "java", "compiled"] {
            let o = if how == "compiled" {
                let program = work.join(name);
                let options = options.iter().flat_map(|o| ["--precompiler-option", o]);
                let made = cobaltite().args(["compile", "--dialect", "ibm", "--sql", "oracle"]).args(native::options().unwrap_or_else(|why| panic!("{why}"))).args(options).arg(work.join(format!("AL32UTF8-run{name}.cbl"))).arg("-o").arg(&program).output().unwrap();
                assert!(made.status.success(), "not compiled: {}", shown(&made));
                Command::new(&program).env("COBALTITE_INPUT", work.join("AL32UTF8.toml")).current_dir(&work).output().unwrap()
            } else {
                at_a_database("AL32UTF8", &at, &format!("{how}{name}"), &data, &statements, options, how == "java", &work)
            };
            if o.status.success() || String::from_utf8_lossy(&o.stdout) != "BEFORE\n" || !String::from_utf8_lossy(&o.stderr).contains(why) {
                wrong.push(format!("{name} {how}:\n{}", shown(&o)));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    let _ = fs::remove_dir_all(&work);
}

/// INSERT INTO T VALUES (:G) with a group whose packed item of an even number of digits has a digit in the unused half byte: the
/// statement ends with the point UAR020 and nothing is sent, with the database and with answers, each way.
#[test]
#[ignore]
fn an_unused_half_byte_in_a_group_ends_insert() {
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("oracle-it28-{}", std::process::id()));
    let _ = fs::remove_dir_all(&work);
    fs::create_dir_all(&work).unwrap();
    let options = native::options().unwrap_or_else(|why| panic!("{why}"));
    for (n, t) in [("make28", r##"       IDENTIFICATION DIVISION.
       PROGRAM-ID. MAKE28.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 SQLCA.
          05 SQLCAID PIC X(8).
          05 SQLCABC PIC S9(9) COMP-5.
          05 SQLCODE PIC S9(9) COMP-5.
          05 SQLERRM.
             49 SQLERRML PIC S9(4) COMP-5.
             49 SQLERRMC PIC X(70).
          05 SQLERRP PIC X(8).
          05 SQLERRD OCCURS 6 TIMES PIC S9(9) COMP-5.
          05 SQLWARN PIC X(8).
          05 SQLEXT PIC X(8).
       01 USR PIC X(9) VALUE "COBALTITE".
       01 PWD PIC X(9) VALUE "COBALTITE".
       01 C-ED PIC -(6)9.
       01 NN PIC S9(9) COMP.
       01 G.
          05 GK PIC S9(4) COMP-3.
          05 GV PIC X(2) VALUE "ab".
       01 GR REDEFINES G.
          05 GX PIC X(3).
          05 FILLER PIC X(2).
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           EXEC SQL CREATE TABLE IT28 (K NUMBER, V VARCHAR2(10))
             END-EXEC.
           MOVE SQLCODE TO C-ED. DISPLAY "CREATE " C-ED.
           GOBACK.
"##), ("case28", r##"       IDENTIFICATION DIVISION.
       PROGRAM-ID. CASE28.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 SQLCA.
          05 SQLCAID PIC X(8).
          05 SQLCABC PIC S9(9) COMP-5.
          05 SQLCODE PIC S9(9) COMP-5.
          05 SQLERRM.
             49 SQLERRML PIC S9(4) COMP-5.
             49 SQLERRMC PIC X(70).
          05 SQLERRP PIC X(8).
          05 SQLERRD OCCURS 6 TIMES PIC S9(9) COMP-5.
          05 SQLWARN PIC X(8).
          05 SQLEXT PIC X(8).
       01 USR PIC X(9) VALUE "COBALTITE".
       01 PWD PIC X(9) VALUE "COBALTITE".
       01 C-ED PIC -(6)9.
       01 NN PIC S9(9) COMP.
       01 G.
          05 GK PIC S9(4) COMP-3.
          05 GV PIC X(2) VALUE "ab".
       01 GR REDEFINES G.
          05 GX PIC X(3).
          05 FILLER PIC X(2).
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           MOVE X"02345C" TO GX.
           EXEC SQL INSERT INTO IT28 VALUES (:G) END-EXEC.
           MOVE SQLCODE TO C-ED. DISPLAY "INSERT " C-ED.
           EXEC SQL COMMIT END-EXEC.
           MOVE X"12345C" TO GX.
           EXEC SQL INSERT INTO IT28 VALUES (:G) END-EXEC.
           MOVE SQLCODE TO C-ED. DISPLAY "INSERT " C-ED.
           DISPLAY "AFTER".
           GOBACK.
"##), ("mock28", r##"       IDENTIFICATION DIVISION.
       PROGRAM-ID. MOCK28.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 SQLCA.
          05 SQLCAID PIC X(8).
          05 SQLCABC PIC S9(9) COMP-5.
          05 SQLCODE PIC S9(9) COMP-5.
          05 SQLERRM.
             49 SQLERRML PIC S9(4) COMP-5.
             49 SQLERRMC PIC X(70).
          05 SQLERRP PIC X(8).
          05 SQLERRD OCCURS 6 TIMES PIC S9(9) COMP-5.
          05 SQLWARN PIC X(8).
          05 SQLEXT PIC X(8).
       01 USR PIC X(9) VALUE "COBALTITE".
       01 PWD PIC X(9) VALUE "COBALTITE".
       01 C-ED PIC -(6)9.
       01 NN PIC S9(9) COMP.
       01 G.
          05 GK PIC S9(4) COMP-3.
          05 GV PIC X(2) VALUE "ab".
       01 GR REDEFINES G.
          05 GX PIC X(3).
          05 FILLER PIC X(2).
       PROCEDURE DIVISION.
           MOVE X"02345C" TO GX.
           EXEC SQL INSERT INTO IT28 VALUES (:G) END-EXEC.
           MOVE SQLCODE TO C-ED. DISPLAY "INSERT " C-ED.
           MOVE X"12345C" TO GX.
           EXEC SQL INSERT INTO IT28 VALUES (:G) END-EXEC.
           MOVE SQLCODE TO C-ED. DISPLAY "INSERT " C-ED.
           DISPLAY "AFTER".
           GOBACK.
"##), ("count28", r##"       IDENTIFICATION DIVISION.
       PROGRAM-ID. COUNT28.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 SQLCA.
          05 SQLCAID PIC X(8).
          05 SQLCABC PIC S9(9) COMP-5.
          05 SQLCODE PIC S9(9) COMP-5.
          05 SQLERRM.
             49 SQLERRML PIC S9(4) COMP-5.
             49 SQLERRMC PIC X(70).
          05 SQLERRP PIC X(8).
          05 SQLERRD OCCURS 6 TIMES PIC S9(9) COMP-5.
          05 SQLWARN PIC X(8).
          05 SQLEXT PIC X(8).
       01 USR PIC X(9) VALUE "COBALTITE".
       01 PWD PIC X(9) VALUE "COBALTITE".
       01 C-ED PIC -(6)9.
       01 NN PIC S9(9) COMP.
       01 G.
          05 GK PIC S9(4) COMP-3.
          05 GV PIC X(2) VALUE "ab".
       01 GR REDEFINES G.
          05 GX PIC X(3).
          05 FILLER PIC X(2).
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           EXEC SQL SELECT COUNT(*) INTO :NN FROM IT28 END-EXEC.
           MOVE NN TO C-ED. DISPLAY "ROWS " C-ED.
           EXEC SQL SELECT MIN(K) INTO :NN FROM IT28 END-EXEC.
           MOVE NN TO C-ED. DISPLAY "K " C-ED.
           EXEC SQL DROP TABLE IT28 END-EXEC.
           MOVE SQLCODE TO C-ED. DISPLAY "DROP " C-ED.
           GOBACK.
"##)] { fs::write(work.join(format!("{n}.cbl")), t).unwrap(); }
    let database = with_database(&work, "case28", false);
    let mock = work.join("mock.toml");
    fs::write(&mock, "format = 1\n[[sql]]\nstatement = \"INSERT INTO IT28 VALUES (:G)\"\nsqlcode = 0\nrepeat = true\n").unwrap();
    let run = |name: &str, input: &Path, log: &str| cobaltite().arg("run").arg("--input").arg(input).args(["--dialect", "mf", "--sql", "oracle"]).arg(work.join(format!("{name}.cbl"))).current_dir(&work).env("COBALTITE_DATABASE_LOG", work.join(log)).output().unwrap();
    let mf = ["--dialect", "mf"].map(String::from);
    for (way, name, input) in [("run", "case28", &database), ("compiled", "case28", &database), ("java", "case28", &database), ("run", "mock28", &mock), ("compiled", "mock28", &mock), ("java", "mock28", &mock)] {
        let real = name == "case28";
        if real {
            let made = run("make28", &database, "m.log");
            assert_eq!(String::from_utf8_lossy(&made.stdout), "CREATE       0\n", "{}", shown(&made));
        }
        let log = format!("{name}-{way}.log");
        let source = work.join(format!("{name}.cbl"));
        let o = match way {
            "run" => run(name, input, &log),
            "compiled" => {
                let c = cobaltite().arg("compile").args(options).args(["--dialect", "mf", "--sql", "oracle"]).arg(&source).arg("-o").arg(work.join(name)).output().unwrap();
                assert!(c.status.success(), "{}", shown(&c));
                Command::new(work.join(name)).env("COBALTITE_INPUT", input).env("COBALTITE_DATABASE_LOG", work.join(&log)).current_dir(&work).output().unwrap()
            }
            _ => java_one_logged(name, &source, &mf, input, &work, Some(&work.join(&log))).unwrap(),
        };
        let told = format!("{name} {way}: {}", shown(&o));
        assert!(!o.status.success() && String::from_utf8_lossy(&o.stderr).contains("UAR020"), "{told}");
        assert_eq!(String::from_utf8_lossy(&o.stdout), "INSERT       0\n", "{told}");
        if real {
            let sent = fs::read_to_string(work.join(&log)).unwrap();
            assert_eq!(sent.matches("INSERT INTO IT28").count(), 1, "{told}\n{sent}");
            let left = run("count28", &database, "c.log");
            assert_eq!(String::from_utf8_lossy(&left.stdout), "ROWS       1\nK    2345\nDROP       0\n", "{told}\n{}", shown(&left));
        }
    }
    let _ = fs::remove_dir_all(&work);
}

/// The SQLCA, the user and items for numbers of the programs of [`records_at_addresses_with_the_database`].
const OF_ADDRESSES: &str = r##"       01 SQLCA.
          05 SQLCAID PIC X(8).
          05 SQLCABC PIC S9(9) COMP-5.
          05 SQLCODE PIC S9(9) COMP-5.
          05 SQLERRM.
             49 SQLERRML PIC S9(4) COMP-5.
             49 SQLERRMC PIC X(70).
          05 SQLERRP PIC X(8).
          05 SQLERRD OCCURS 6 TIMES PIC S9(9) COMP-5.
          05 SQLWARN PIC X(8).
          05 SQLEXT PIC X(8).
       01 USR PIC X(9) VALUE "COBALTITE".
       01 PWD PIC X(9) VALUE "COBALTITE".
       01 C-ED PIC -(6)9.
       01 NN PIC S9(9) COMP.
"##;

/// PHV-413 and PHV-414: a group as host variable (Pro*COBOL Programmer's Guide 10.2, 4-17) whose record is on memory of CBL_ALLOC_MEM
/// (HRCLRHCALL1B), where what is not filled is no value and nothing is sent, with SQLNUL and SQLGLM beside it (11-15, 8-9); and one which
/// redefines the item whose address is set (HRLHLHPDFC03): the row is that of the item at the address. In run, compiled and Java.
#[test]
#[ignore = "needs an Oracle database: set COBALTITE_ORACLE, see tools/oracle-test.sh"]
fn records_at_addresses_with_the_database_4_17_hrclrhcall1b_hrlhlhpdfc03() {
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("oracle-it29-{}", std::process::id()));
    let _ = fs::remove_dir_all(&work);
    fs::create_dir_all(&work).unwrap();
    let options = native::options().unwrap_or_else(|why| panic!("{why}"));
    let fixed = |text: &str| text.lines().map(|l| format!("       {l}\n")).collect::<String>();
    let program = |name: &str, storage: &str, linkage: &str, statements: &str| {
        fixed(&format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. {name}.\nDATA DIVISION.\nWORKING-STORAGE SECTION.")) + OF_ADDRESSES + &fixed(&format!("{storage}\n{linkage}\n    EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.\n{statements}\n    GOBACK."))
    };
    let show = "    MOVE SQLCODE TO C-ED. DISPLAY \"SQL \" C-ED.";
    let memory = "LINKAGE SECTION.\n01 L.\n   05 G.\n      10 GK PIC S9(4) COMP-3.\n      10 GV PIC X(2).\n   05 TC PIC S9(4) COMP.\n   05 NS PIC S9(4) COMP.\n   05 M-LEN PIC S9(9) COMP.\n   05 M-TEXT PIC X(99).\nPROCEDURE DIVISION.";
    let allocated = "    CALL \"CBL_ALLOC_MEM\" USING P BY VALUE 200 0.\n    SET ADDRESS OF L TO P.\n    MOVE 2345 TO GK.";
    let own = "01 P POINTER.\n01 VB PIC X(2) VALUE X\"8001\".\n01 VT REDEFINES VB PIC S9(4) COMP.\n01 M-SIZE PIC S9(9) COMP VALUE 99.";
    let insert = "    EXEC SQL INSERT INTO IT29 VALUES (:G) END-EXEC.";
    let filled = format!("{allocated}\n    MOVE \"ab\" TO GV.\n{insert}\n{show}\n    EXEC SQL COMMIT END-EXEC.\n    CALL \"CBL_ALLOC_MEM\" USING P BY VALUE 200 0.\n    SET ADDRESS OF L TO P.\n    EXEC SQL SELECT K, V INTO :G FROM IT29 END-EXEC.\n{show}\n    MOVE GK TO C-ED. DISPLAY C-ED GV.\n\
        \u{20}   CALL \"SQLNUL\" USING VT TC NS.\n    MOVE TC TO C-ED. DISPLAY C-ED. MOVE NS TO C-ED. DISPLAY C-ED.\n    EXEC SQL DELETE FROM NO_SUCH_IT29 END-EXEC.\n    CALL \"SQLGLM\" USING M-TEXT M-SIZE M-LEN.\n    DISPLAY M-TEXT(1:9).\n    IF M-LEN > 9 DISPLAY \"LENGTH\" END-IF.");
    let part = format!("{allocated}\n    DISPLAY \"START\".\n{insert}\n{show}\n    EXEC SQL COMMIT END-EXEC.");
    let table = |name: &str, statements: &str| program(name, "01 VV PIC X(2).", "PROCEDURE DIVISION.", statements);
    let main = fixed("IDENTIFICATION DIVISION.\nPROGRAM-ID. CASE30.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 X.\n   05 XK PIC S9(4) COMP-3 VALUE 1.\n   05 XV PIC X(2) VALUE \"xx\".\n01 Y PIC X.\n01 X-ED PIC -(6)9.\n\
        PROCEDURE DIVISION.\n    CALL \"S30\" USING X Y.\n    MOVE XK TO X-ED. DISPLAY X-ED XV.\n    STOP RUN.\nEND PROGRAM CASE30.");
    let called = program(
        "S30",
        "01 VV PIC X(2).\n01 W.\n   05 WK PIC S9(4) COMP-3 VALUE 7.\n   05 WV PIC X(2) VALUE \"ww\".",
        "LINKAGE SECTION.\n01 A PIC X(5).\n01 B REDEFINES A.\n   05 BK PIC S9(4) COMP-3.\n   05 BV PIC X(2).\n01 C PIC X.\nPROCEDURE DIVISION USING B C.",
        &format!("    SET ADDRESS OF A TO ADDRESS OF W.\n    EXEC SQL INSERT INTO IT29 VALUES (:B) END-EXEC.\n{show}\n    EXEC SQL SELECT K, V INTO :NN, :VV FROM IT29 END-EXEC.\n    MOVE NN TO C-ED. DISPLAY C-ED VV.\n\
            \u{20}   EXEC SQL UPDATE IT29 SET K = 8, V = 'yy' END-EXEC.\n    EXEC SQL SELECT K, V INTO :B FROM IT29 END-EXEC.\n    EXEC SQL COMMIT END-EXEC.\n    MOVE WK TO C-ED. DISPLAY C-ED WV."),
    ) + &fixed("END PROGRAM S30.");
    for (name, text) in [
        ("make29", table("MAKE29", &format!("    EXEC SQL CREATE TABLE IT29 (K NUMBER, V VARCHAR2(10))\n      END-EXEC.\n{show}"))),
        ("count29", table("COUNT29", &format!("    EXEC SQL SELECT COUNT(*) INTO :NN FROM IT29 END-EXEC.\n    MOVE NN TO C-ED. DISPLAY \"ROWS \" C-ED.\n    EXEC SQL DROP TABLE IT29 END-EXEC.\n{show}"))),
        ("filled29", program("FILLED29", own, memory, &filled)),
        ("part29", program("PART29", own, memory, &part)),
        ("case30", main + &called),
    ] {
        fs::write(work.join(format!("{name}.cbl")), text).unwrap();
    }
    let database = with_database(&work, "case29", false);
    let run = |name: &str, log: &str| cobaltite().arg("run").arg("--input").arg(&database).args(["--dialect", "mf", "--sql", "oracle"]).arg(work.join(format!("{name}.cbl"))).current_dir(&work).env("COBALTITE_DATABASE_LOG", work.join(log)).output().unwrap();
    let mf = ["--dialect", "mf"].map(String::from);
    let mut wrong = Vec::new();
    for (name, expected, told, sent) in [
        ("filled29", "SQL       0\nSQL       0\n   2345ab\n      1\n      1\nORA-00942\nLENGTH\n", None, 1),
        ("part29", "START\n", Some("(UCA072 "), 0),
        ("case30", "SQL       0\n      7ww\n      8yy\n      1xx\n", None, 1),
    ] {
        for way in ["run", "compiled", "java"] {
            let made = run("make29", "m.log");
            assert_eq!(String::from_utf8_lossy(&made.stdout), "SQL       0\n", "{}", shown(&made));
            let log = format!("{name}-{way}.log");
            let source = work.join(format!("{name}.cbl"));
            let o = match way {
                "run" => Ok(run(name, &log)),
                "compiled" => {
                    let c = cobaltite().arg("compile").args(options).args(["--dialect", "mf", "--sql", "oracle"]).arg(&source).arg("-o").arg(work.join(name)).output().unwrap();
                    if c.status.success() { Ok(Command::new(work.join(name)).env("COBALTITE_INPUT", &database).env("COBALTITE_DATABASE_LOG", work.join(&log)).current_dir(&work).output().unwrap()) } else { Err(shown(&c)) }
                }
                _ => java_one_logged(name, &source, &mf, &database, &work, Some(&work.join(&log))),
            };
            let left = run("count29", "c.log");
            let rows = format!("ROWS       {sent}\nSQL       0\n");
            let inserts = fs::read_to_string(work.join(&log)).unwrap_or_default().matches("INSERT INTO IT29").count();
            let is_right = |o: &Output| String::from_utf8_lossy(&o.stdout) == expected && o.status.success() == told.is_none() && told.is_none_or(|t| String::from_utf8_lossy(&o.stderr).contains(t));
            match &o {
                Ok(o) if is_right(o) && inserts == sent && String::from_utf8_lossy(&left.stdout) == rows => {}
                Ok(o) => wrong.push(format!("{name} {way}: {}\n{inserts} INSERT sent; {}", shown(o), shown(&left))),
                Err(why) => wrong.push(format!("{name} {way}: {why}")),
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n\n"));
    let _ = fs::remove_dir_all(&work);
}

/// PHC-090 and PHC-091 at the database: a CONSTANT which is only read is a host variable as any other (Pro*COBOL Programmer's Guide 26, GUID-0499C071), and
/// WHENEVER SQLERROR DO CALL "sub" with CASE settles the name of PROGRAM-ID sub for the CALL "SUB" behind it (10.2, 8-12, 8-13; HRCDRHCDIR1R).
#[test]
#[ignore = "needs an Oracle database: set COBALTITE_ORACLE, see tools/oracle-test.sh"]
fn constants_and_letters_with_the_database_guid_0499c071_8_12() {
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("oracle-it48-{}", std::process::id()));
    let _ = fs::remove_dir_all(&work);
    fs::create_dir_all(&work).unwrap();
    let options = native::options().unwrap_or_else(|why| panic!("{why}"));
    fs::write(work.join("PICM.cpy"), "           PIC X(5) VALUE \"hello\".\n").unwrap();
    let database = with_database(&work, "it48", false);
    // Java takes no answer of [[calls]]: without it the run ends where SUB is not found (CALLS-1358).
    let of_java = work.join("java.toml");
    fs::copy(&database, &of_java).unwrap();
    let told = fs::read_to_string(&database).unwrap();
    fs::write(&database, format!("{told}\n[[calls]]\nprogram = \"SUB\"\nmissing = true\n")).unwrap();
    let more: Vec<String> = ["--dialect", "mf", "--sql", "oracle", "--preprocess", "-I"].map(String::from).into_iter().chain([work.display().to_string()]).collect();
    let mut wrong = Vec::new();
    for (name, source, expected) in [("const48", r##"       IDENTIFICATION DIVISION.
       PROGRAM-ID. CONST48.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
           EXEC SQL INCLUDE SQLCA END-EXEC.
       01 USR PIC X(9) VALUE "COBALTITE".
       01 PWD PIC X(9) VALUE "COBALTITE".
       01 N PIC X(5).
       01 K PIC X(5) VALUE "hello" CONSTANT.
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           EXEC SQL CREATE TABLE IT48 (V VARCHAR2(5)) END-EXEC.
           EXEC SQL INSERT INTO IT48 VALUES ('other') END-EXEC.
           EXEC SQL INSERT INTO IT48 VALUES ('hello') END-EXEC.
           EXEC SQL SELECT V INTO :N FROM IT48 WHERE V = :K
           END-EXEC.
           DISPLAY N.
           EXEC SQL DROP TABLE IT48 END-EXEC.
           IF SQLCODE = 0 DISPLAY "DROPPED" END-IF.
           GOBACK.
"##, "hello\nDROPPED\n"), ("call49", r##"      $SET CASE
       IDENTIFICATION DIVISION.
       PROGRAM-ID. CALL49.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
           EXEC SQL INCLUDE SQLCA END-EXEC.
       01 USR PIC X(9) VALUE "COBALTITE".
       01 PWD PIC X(9) VALUE "COBALTITE".
       01 P COPY PICM.
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           EXEC SQL WHENEVER SQLERROR DO CALL "sub" USING P
           END-EXEC.
           EXEC SQL DELETE FROM NO_SUCH_IT49 END-EXEC.
           EXEC SQL WHENEVER SQLERROR CONTINUE END-EXEC.
           CALL "SUB" USING P ON EXCEPTION DISPLAY "none" END-CALL.
           GOBACK.
       END PROGRAM CALL49.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. sub.
       DATA DIVISION.
       LINKAGE SECTION.
       01 L PIC X(5).
       PROCEDURE DIVISION USING L.
           DISPLAY L.
           EXIT PROGRAM.
       END PROGRAM sub.
"##, "hello\nnone\n")] {
        let file = work.join(format!("{name}.cbl"));
        fs::write(&file, source).unwrap();
        let ran = cobaltite().arg("run").arg("--input").arg(&database).args(&more).arg(&file).current_dir(&work).output().unwrap();
        let made = cobaltite().arg("compile").args(options).args(&more).arg(&file).arg("-o").arg(work.join(name)).output().unwrap();
        let compiled = if made.status.success() { Command::new(work.join(name)).env("COBALTITE_INPUT", &database).current_dir(&work).output().unwrap() } else { made };
        let java = java_one_logged(name, &file, &more, &of_java, &work, None);
        for (way, o) in [("run", Ok(ran)), ("compiled", Ok(compiled)), ("java", java)] {
            match o {
                Ok(o) if o.status.success() && String::from_utf8_lossy(&o.stdout) == expected => {}
                Ok(o) if way == "java" && name == "call49" && String::from_utf8_lossy(&o.stdout) == "hello\n" && String::from_utf8_lossy(&o.stderr).contains("there is no program \"SUB\"") => {}
                Ok(o) => wrong.push(format!("{name} {way}: {}", shown(&o))),
                Err(why) => wrong.push(format!("{name} {way}: {why}")),
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n\n"));
    let _ = fs::remove_dir_all(&work);
}

/// The items of the rows of design/cases/procobol-calls-and-nulls.tsv at a database.
const CALL_ITEMS: [&str; 27] = [
    "01 V PIC X(4) VALUE \"zz\".",
    "01 I PIC S9(4) COMP VALUE 0.",
    "01 N PIC S9(4) COMP VALUE 7.",
    "01 M PIC S9(4) COMP VALUE 5.",
    "01 DT PIC X(30) VALUE \"zz\".",
    "01 NT PIC N(4).",
    "01 C3 PIC S9(3)V99 COMP-3 VALUE 0.",
    "01 D9 PIC S9(3)V99 VALUE 0.",
    "01 C5 PIC S9(9) COMP-5 VALUE 0.",
    "01 VC PIC X(4) VARYING.",
    "01 R2 PIC X(2).",
    "    EXEC SQL VAR R2 IS RAW(2) END-EXEC.",
    "01 VR.",
    "   05 VR-LEN PIC S9(4) COMP-5 VALUE 2.",
    "   05 VR-ARR PIC X(2).",
    "    EXEC SQL VAR VR IS VARRAW(2) END-EXEC.",
    "01 TS.",
    "   05 T PIC X(4) OCCURS 2 VALUE \"zz\".",
    "   05 TI PIC S9(4) COMP OCCURS 2 VALUE 0.",
    "01 LOC SQL-CLOB.",
    "01 CUR SQL-CURSOR.",
    "01 TY PIC S9(9) COMP VALUE 1.",
    "01 LE PIC S9(9) COMP VALUE 4.",
    "01 Q PIC X(60).",
    "01 STMT PIC X(600).",
    "01 E PIC -(5)9.",
    "01 E2 PIC -(3)9.99.",
];

/// CREATE OR REPLACE of the units `units`, each with its text.
fn makes(units: &[&str]) -> String {
    let mut out = String::new();
    for text in units {
        out += "    MOVE SPACES TO STMT.\n    STRING\n";
        let mut rest = *text;
        while !rest.is_empty() {
            let (one, more) = rest.split_at(rest.len().min(50));
            out += &format!("      \"{one}\"\n");
            rest = more;
        }
        out += "      DELIMITED BY SIZE INTO STMT.\n    EXEC SQL EXECUTE IMMEDIATE :STMT END-EXEC.\n    IF SQLCODE NOT = 0 DISPLAY SQLERRMC.\n";
    }
    out
}

/// PREPARE of `text`, and `how`, EXECUTE S1 or OPEN C1, USING `using`.
fn prepared_call(text: &str, how: &str, using: &str) -> String {
    format!("    MOVE \"{text}\" TO Q.\n    EXEC SQL PREPARE S1 FROM :Q END-EXEC.\n    EXEC SQL DECLARE C1 CURSOR FOR S1 END-EXEC.\n    EXEC SQL {how} USING {using} END-EXEC.\n")
}

/// PREPARE of `text`, and an ANSI descriptor with the DATA of V for each of its `items` place-holders.
fn prepared_with_descriptor(text: &str, items: usize) -> String {
    let mut out = format!("    MOVE \"{text}\" TO Q.\n    EXEC SQL PREPARE S1 FROM :Q END-EXEC.\n    EXEC SQL DECLARE C1 CURSOR FOR S1 END-EXEC.\n    EXEC SQL ALLOCATE DESCRIPTOR 'D' END-EXEC.\n    EXEC SQL SET DESCRIPTOR 'D' COUNT = {items} END-EXEC.\n");
    for n in 1..=items {
        out += &format!("    EXEC SQL SET DESCRIPTOR 'D' VALUE {n} TYPE = :TY,\n      LENGTH = :LE, INDICATOR = :I, DATA = :V END-EXEC.\n");
    }
    out
}

/// Shows V, N, M, I and SQLCODE.
const SHOW_CALL: &str = "
    DISPLAY \"[\" V \"]\" WITH NO ADVANCING.
    MOVE N TO E. DISPLAY E WITH NO ADVANCING.
    MOVE M TO E. DISPLAY E WITH NO ADVANCING.
    MOVE I TO E. DISPLAY E WITH NO ADVANCING.
    MOVE SQLCODE TO E. DISPLAY E.";

/// The message for a CHARF which a CALL gives a value, in Java (`CobolDatabase.refuseCharfGiven`), with what to write.
const CHARF_OF_CALL: &str = "for which the JDBC driver has no CHAR bind of a size in bytes; write the block BEGIN ...; END; in its place";
const DESCRIPTOR_OF_CALL: &str = "a CALL with a descriptor or an SQLDA which gives the place-holder :A a value, or may give it one: name the host variables in USING";
/// A CALL whose text has a function which only SQL has, as DECODE (PCN-072): the question, a block of PL/SQL, has PLS-00204, and the CALL of
/// SQL takes it. Refused before the CALL runs, with CASE as the remedy, as measured at Oracle Database Free 23.26.4
/// (design/probes/procobol-calls/call-parse.txt).
const DESCRIPTOR_OF_CALL_SQL_ONLY: &str = "a CALL with a descriptor or an SQLDA whose text has a function which only SQL has, as DECODE, so that the database does not tell its parameters: write the function in PL/SQL, as CASE for DECODE, and name the host variables in USING";
const UNKNOWN_SQL_ONLY: &str = "not supported in Java: whether CALL gives the bind variable 1 a value, which the database does not tell, as its text has a function which only SQL has, as DECODE: write the function in PL/SQL, as CASE for DECODE";
const CHARF_SQL_ONLY: &str = "for which the JDBC driver has no CHAR bind of a size in bytes; write the function in PL/SQL, as CASE for DECODE, and write the block BEGIN ...; END; in its place";
const SQL_ONLY_READ: &str = "not supported with a database yet: whether the CALL only reads a host variable, which the database does not tell, as its text has a function which only SQL has, as DECODE: write the function in PL/SQL, as CASE for DECODE";

/// A CALL in dynamic SQL is the CALL of EXEC SQL (Pro*COBOL Programmer's Guide 10.2, 6-16, 9-22): what the database gives goes to the host variables
/// of USING, by EXECUTE and by OPEN (11-22); and a host variable of a parameter IN keeps its value. By run, compiled and in Java, which asks the
/// database for the parameter before the CALL. With both PICX; `precall` of tests/oracle has more, with the answers and the interpreter too.
#[test]
#[ignore = "needs an Oracle database: set COBALTITE_ORACLE, see tools/oracle-test.sh"]
fn a_prepared_call_with_the_database_6_16_9_22() {
    const VARCHAR2: &[&str] = &["--precompiler-option", "PICX=VARCHAR2"];
    const ANSI: &[&str] = &["--precompiler-option", "DYNAMIC=ANSI"];
    let at = std::env::var("COBALTITE_ORACLE").expect("COBALTITE_ORACLE is the connect string of the database");
    let start = makes(&[
        "CREATE OR REPLACE PROCEDURE CBL_PD_SET(A OUT VARCHAR2) IS BEGIN A := 'new'; END;",
        "CREATE OR REPLACE PROCEDURE CBL_PD_IN(A VARCHAR2) IS BEGIN NULL; END;",
        "CREATE OR REPLACE PROCEDURE CBL_PD_ADD(A IN OUT VARCHAR2) IS BEGIN A := RTRIM(A) || 'x'; END;",
        "CREATE OR REPLACE PROCEDURE CBL_PD_KEEP(A IN OUT VARCHAR2) IS BEGIN NULL; END;",
        "CREATE OR REPLACE PROCEDURE CBL_PD_LONG(A OUT VARCHAR2) IS BEGIN A := 'abcdefg'; END;",
        "CREATE OR REPLACE PROCEDURE CBL_PD_NUL(A OUT NUMBER) IS BEGIN A := NULL; END;",
        "CREATE OR REPLACE PROCEDURE CBL_PD_NUM(A OUT NUMBER) IS BEGIN A := 1.555; END;",
        "CREATE OR REPLACE PROCEDURE CBL_PD_N(A NUMBER, B OUT NUMBER) IS BEGIN B := A + 1; END;",
        "CREATE OR REPLACE PROCEDURE CBL_PD_TWO(A OUT NUMBER, B OUT NUMBER) IS BEGIN A := 1; B := 2; END;",
        "CREATE OR REPLACE PROCEDURE CBL_PD_LIT(A OUT NUMBER, B VARCHAR2) IS BEGIN A := 1; END;",
        "CREATE OR REPLACE PROCEDURE CBL_PD_DEC(A NUMBER, B OUT VARCHAR2) IS BEGIN B := 'new'; END;",
        "CREATE OR REPLACE PROCEDURE CBL_PD_IN2(A NUMBER, B VARCHAR2) IS BEGIN NULL; END;",
        "CREATE OR REPLACE PROCEDURE CBL_PD_RAWIN(A NUMBER, B RAW) IS BEGIN NULL; END;",
        "CREATE OR REPLACE PACKAGE CBL_PD_K AS TYPE R IS RECORD (A NUMBER); TYPE S IS REF CURSOR RETURN R; PROCEDURE STRONG(N NUMBER, C IN OUT S); PROCEDURE STRONG_OUT(N OUT NUMBER, C OUT S); PROCEDURE WEAK(N NUMBER, C IN OUT SYS_REFCURSOR); END;",
        "CREATE OR REPLACE PACKAGE BODY CBL_PD_K AS PROCEDURE STRONG(N NUMBER, C IN OUT S) IS BEGIN OPEN C FOR SELECT N FROM DUAL; END; PROCEDURE STRONG_OUT(N OUT NUMBER, C OUT S) IS BEGIN N := 9; OPEN C FOR SELECT 1 FROM DUAL; END; PROCEDURE WEAK(N NUMBER, C IN OUT SYS_REFCURSOR) IS BEGIN OPEN C FOR SELECT N FROM DUAL; END; END;",
        "CREATE OR REPLACE PROCEDURE CBL_PD_DATE(A OUT DATE) IS BEGIN A := DATE '2024-01-31'; END;",
        "CREATE OR REPLACE PROCEDURE CBL_PD_RAW(A OUT RAW) IS BEGIN A := HEXTORAW('4142'); END;",
        "CREATE OR REPLACE PROCEDURE CBL_PD_LOB(A CLOB, B OUT NUMBER) IS BEGIN B := DBMS_LOB.GETLENGTH(A); END;",
        "CREATE OR REPLACE FUNCTION CBL_PD_F(A NUMBER) RETURN NUMBER IS BEGIN RETURN A * 2; END;",
    ]);
    let program = |name: &'static str, args: &'static [&'static str], statements: String, out: &str| Shows::new(name, args, &format!("{start}{statements}"), out);
    let row = |name: &'static str, args: &'static [&'static str], statements: String, out: &str| program(name, args, statements + SHOW_CALL, out);
    let descriptor = |text: &str, how: &str| format!("{}    EXEC SQL {how} USING DESCRIPTOR 'D' END-EXEC.\n", prepared_with_descriptor(text, 1));
    let with_cursor = |name: &str| format!("    EXEC SQL ALLOCATE :CUR END-EXEC.\n    EXEC SQL CALL CBL_PD_K.{name}(:N, :CUR) END-EXEC.\n    IF SQLCODE = 0 EXEC SQL FETCH :CUR INTO :M END-EXEC.\n");
    let new = "[new ]     7     5     0     0\n";
    let kept = "[zz  ]     7     5     0     0\n";
    let no_name = "[zz  ]     7     5     0 -6576\n";
    let programs = [
        // PICX=CHARF, the default. PCN-002, PCN-009, PCN-029.
        row("pcn-002-charf", &[], prepared_call("CALL CBL_PD_SET(:A)", "EXECUTE S1", ":V:I"), new).stops_java(CHARF_OF_CALL),
        row("pcn-009-charf", &[], prepared_call("CALL CBL_PD_SET(:A)", "OPEN C1", ":V:I"), new).stops_java(CHARF_OF_CALL),
        row("pcn-029-static", &[], "    EXEC SQL CALL CBL_PD_SET(:V:I) END-EXEC.\n".into(), new).stops_java(CHARF_OF_CALL),
        row("pcn-029-in-out", &[], "    EXEC SQL CALL CBL_PD_ADD(:V:I) END-EXEC.\n".into(), "[zzx ]     7     5     0     0\n").stops_java(CHARF_OF_CALL),
        // PCN-030: the remedy.
        row("pcn-030-static", &[], "    EXEC SQL EXECUTE BEGIN CBL_PD_SET(:V:I); END; END-EXEC.\n".into(), new),
        row("pcn-030", &[], prepared_call("BEGIN CBL_PD_SET(:A); END;", "EXECUTE S1", ":V:I"), new),
        // PCN-026, PCN-027: a parameter IN.
        row("pcn-027", &[], prepared_call("CALL CBL_PD_IN(:A)", "EXECUTE S1", ":V:I"), kept),
        row("pcn-027-open", &[], prepared_call("CALL CBL_PD_IN(:A)", "OPEN C1", ":V:I"), kept),
        row("pcn-027-static", &[], "    EXEC SQL CALL CBL_PD_IN(:V:I) END-EXEC.\n".into(), kept),
        row("pcn-026", &[], prepared_call("CALL CBL_PD_IN(:A)", "EXECUTE S1", ":N"), kept),
        row("pcn-026-open", VARCHAR2, prepared_call("CALL CBL_PD_IN(:A)", "OPEN C1", ":V:I"), kept),
        // PCN-028: NULL over a value; PCN-005.
        row("pcn-028", &[], prepared_call("CALL CBL_PD_NUL(:A)", "EXECUTE S1", ":N:I"), "[zz  ]     7     5    -1     0\n"),
        row("pcn-028-static", &[], "    EXEC SQL CALL CBL_PD_NUL(:N:I) END-EXEC.\n".into(), "[zz  ]     7     5    -1     0\n"),
        program("pcn-028-1405", &[], format!("{}    MOVE SQLCODE TO E. DISPLAY E.", prepared_call("CALL CBL_PD_NUL(:A)", "EXECUTE S1", ":N")), " -1405\n"),
        // PCN-023.
        row("pcn-023", VARCHAR2, prepared_call("/* a */ call cbl_pd_set(:A) -- b", "EXECUTE S1", ":V:I"), new),
        row("pcn-023-into", &[], prepared_call("call cbl_pd_f(:A)  into :B", "EXECUTE S1", ":N, :M"), "[zz  ]     7    14     0     0\n"),
        // PCN-016, PCN-065: a descriptor with parameters IN; PCN-015, PCN-034: with OUT and IN OUT; PCN-032: a CALL which does not compile.
        row("pcn-016", ANSI, descriptor("CALL CBL_PD_IN(:A)", "EXECUTE S1"), kept),
        row("pcn-034-in", ANSI, descriptor("CALL CBL_PD_IN(:A)", "OPEN C1"), kept),
        row("pcn-065", ANSI, descriptor("CALL CBL_PD_IN(UPPER(:A))", "EXECUTE S1"), kept),
        row("pcn-015", ANSI, descriptor("CALL CBL_PD_SET(:A)", "EXECUTE S1"), "").stops(DESCRIPTOR_OF_CALL),
        row("pcn-015-in-out", ANSI, descriptor("CALL CBL_PD_ADD(:A)", "EXECUTE S1"), "").stops(DESCRIPTOR_OF_CALL),
        row("pcn-034-out", ANSI, descriptor("CALL CBL_PD_SET(:A)", "OPEN C1"), "").stops(DESCRIPTOR_OF_CALL),
        row("pcn-065-into", ANSI, format!("{}    EXEC SQL EXECUTE S1 USING DESCRIPTOR 'D' END-EXEC.\n", prepared_with_descriptor("CALL CBL_PD_F(:A) INTO :B", 2)), "").stops("which gives the place-holder :B a value"),
        row("pcn-032", ANSI, descriptor("CALL CBL_PD_NOSUCH(:A)", "EXECUTE S1"), no_name),
        row("pcn-032-open", ANSI, descriptor("CALL CBL_PD_NOSUCH(:A)", "OPEN C1"), no_name),
        row("pcn-032-value", VARCHAR2, "    EXEC SQL CALL CBL_PD_NOSUCH(:V:I) END-EXEC.\n".into(), no_name),
        program("pcn-032-count", ANSI, format!("{}    IF SQLCODE < 0 DISPLAY \"FAILED\".", descriptor("CALL CBL_PD_IN(:A, 1)", "EXECUTE S1")), "FAILED\n"),
        // PCN-071: a value beside a cursor variable, whose parameter is of a weak or a strong type; M has the row.
        row("pcn-071-weak", &[], with_cursor("WEAK"), "[zz  ]     7     7     0     0\n"),
        row("pcn-071-strong", &[], with_cursor("STRONG"), "[zz  ]     7     7     0     0\n"),
        row("pcn-071-strong-out", &[], with_cursor("STRONG_OUT"), "[zz  ]     9     1     0     0\n"),
        // PCN-072: a function which only SQL has, as DECODE, in a CALL: the question, a block of PL/SQL, has PLS-00204, so that the database
        // does not tell the parameters. A descriptor, a value in Java, and a NULL text are refused before the CALL runs, with CASE as the
        // remedy; with CASE the CALL runs, as at Oracle.
        row("pcn-072-descriptor", ANSI, descriptor("CALL CBL_PD_DEC(DECODE(1, 1, 2), :A)", "EXECUTE S1"), "").stops(DESCRIPTOR_OF_CALL_SQL_ONLY),
        row("pcn-072-descriptor-in", ANSI, descriptor("CALL CBL_PD_IN2(DECODE(1, 1, 2), :A)", "EXECUTE S1"), "").stops(DESCRIPTOR_OF_CALL_SQL_ONLY),
        row("pcn-072-descriptor-case", ANSI, descriptor("CALL CBL_PD_IN2(CASE WHEN 1 = 1 THEN 2 END, :A)", "EXECUTE S1"), kept),
        row("pcn-072-value", VARCHAR2, prepared_call("CALL CBL_PD_DEC(DECODE(1, 1, 2), :A)", "EXECUTE S1", ":V"), new).stops_java(UNKNOWN_SQL_ONLY),
        row("pcn-072-value-case", VARCHAR2, prepared_call("CALL CBL_PD_DEC(CASE WHEN 1 = 1 THEN 2 END, :A)", "EXECUTE S1", ":V"), new),
        row("pcn-072-charf", &[], prepared_call("CALL CBL_PD_DEC(DECODE(1, 1, 2), :A)", "EXECUTE S1", ":V"), new).stops_java(CHARF_SQL_ONLY),
        row("pcn-072-charf-case", &[], "    EXEC SQL EXECUTE BEGIN CBL_PD_DEC(CASE WHEN 1 = 1 THEN 2 END,\n      :V:I); END; END-EXEC.\n".into(), new),
        row("pcn-072-read", VARCHAR2, format!("    MOVE -1 TO I.\n{}", prepared_call("CALL CBL_PD_IN2(DECODE(1, 1, 2), :A)", "EXECUTE S1", ":V:I")), "").stops(SQL_ONLY_READ),
        row("pcn-072-read-case", VARCHAR2, format!("    MOVE -1 TO I.\n{}", prepared_call("CALL CBL_PD_IN2(CASE WHEN 1 = 1 THEN 2 END, :A)", "EXECUTE S1", ":V:I")), "[zz  ]     7     5    -1     0\n"),
        row("pcn-072-raw", &[], format!("    MOVE 1 TO VR-LEN.\n{}", prepared_call("CALL CBL_PD_RAWIN(DECODE(1, 1, 2), :A)", "EXECUTE S1", ":VR")), "").stops(SQL_ONLY_READ),
        row("pcn-072-raw-case", &[], format!("    MOVE 1 TO VR-LEN.\n{}", prepared_call("CALL CBL_PD_RAWIN(CASE WHEN 1 = 1 THEN 2 END, :A)", "EXECUTE S1", ":VR")), kept),
        // PCN-066: a literal at a parameter OUT, so that the CALL does not compile: its SQLCODE, by a descriptor, and in Java with a CHARF too.
        program("pcn-066", ANSI, format!("{}    IF SQLCODE < 0 DISPLAY \"FAILED\".", descriptor("CALL CBL_PD_LIT(1, :A)", "EXECUTE S1")), "FAILED\n"),
        program("pcn-066-open", ANSI, format!("{}    IF SQLCODE < 0 DISPLAY \"FAILED\".", descriptor("CALL CBL_PD_LIT(1, :A)", "OPEN C1")), "FAILED\n"),
        program("pcn-066-charf", &[], format!("{}    IF SQLCODE < 0 DISPLAY \"FAILED\".", prepared_call("CALL CBL_PD_LIT(1, :A)", "EXECUTE S1", ":V")), "FAILED\n"),
        program("pcn-066-static", &[], "    EXEC SQL CALL CBL_PD_LIT(1, :V) END-EXEC.\n    IF SQLCODE < 0 DISPLAY \"FAILED\".".into(), "FAILED\n"),
        // PCN-067: a VARYING whose length field is 0, and the remedy.
        program("pcn-067", VARCHAR2, format!("    MOVE 0 TO VC-LEN.\n{}    DISPLAY VC-LEN.", prepared_call("CALL CBL_PD_SET(:A)", "EXECUTE S1", ":VC")), "").stops("USQ096"),
        program("pcn-067-length", VARCHAR2, format!("    MOVE 4 TO VC-LEN.\n{}    DISPLAY VC-LEN VC-ARR(1:3).", prepared_call("CALL CBL_PD_SET(:A)", "EXECUTE S1", ":VC")), "0003new\n"),
        // PCN-012: one host variable for a parameter IN and one OUT has the value of the one OUT; for two OUT no page says which.
        row("pcn-012", &[], prepared_call("CALL CBL_PD_N(:A,:B)", "EXECUTE S1", ":N, :N"), "[zz  ]     8     5     0     0\n"),
        row("pcn-012-open", &[], prepared_call("CALL CBL_PD_N(:A,:B)", "OPEN C1", ":N, :N"), "[zz  ]     8     5     0     0\n"),
        row("pcn-012-two", &[], prepared_call("CALL CBL_PD_TWO(:A,:B)", "EXECUTE S1", ":N, :N"), "").stops("USQ125"),
        // PCN-008, PCN-013, PCN-014, PCN-021, PCN-022.
        row("pcn-008", &[], prepared_call("CALL CBL_PD_F(:A) INTO :B", "EXECUTE S1", ":N"), "").stops("USQ123"),
        row("pcn-013", &[], prepared_call("CALL CBL_PD_SET(:A)", "EXECUTE S1", ":T:TI"), "").stops("and blocks of PL/SQL; for a CALL write the block BEGIN ...; END; in its place"),
        program("pcn-014", &[], format!("{}    DISPLAY \"[\" T(1) T(2) \"]\".", prepared_call("BEGIN CBL_PD_SET(:A); END;", "EXECUTE S1", ":T:TI")), "[new new ]\n"),
        program("pcn-021", VARCHAR2, format!("{}    MOVE SQLERRD(3) TO E. DISPLAY E.", prepared_call("CALL CBL_PD_SET(:A)", "EXECUTE S1", ":V:I")), "").stops("USQ119"),
        program("pcn-022", VARCHAR2, format!("{}    EXEC SQL FETCH C1 INTO :DT END-EXEC.", prepared_call("CALL CBL_PD_SET(:A)", "OPEN C1", ":V:I")), "").stops("as OPEN executed the statement of the cursor C1, which is no query"),
        // PCN-037, PCN-038, PCN-039.
        program(
            "pcn-037",
            VARCHAR2,
            format!(
                "{}    DISPLAY VC-LEN VC-ARR(1:3).\n{}    MOVE C3 TO E2. DISPLAY E2.\n    EXEC SQL EXECUTE S1 USING :D9 END-EXEC.\n    MOVE D9 TO E2. DISPLAY E2.\n    EXEC SQL EXECUTE S1 USING :C5 END-EXEC.\n    MOVE C5 TO E. DISPLAY E.\n{}    DISPLAY DT(1:9).\n{}    DISPLAY R2.\n    EXEC SQL EXECUTE S1 USING :VR END-EXEC.\n    MOVE VR-LEN TO E. DISPLAY E VR-ARR(1:2).",
                prepared_call("CALL CBL_PD_SET(:A)", "EXECUTE S1", ":VC").replace("    MOVE \"CALL", "    MOVE 4 TO VC-LEN.\n    MOVE \"CALL"),
                again("CALL CBL_PD_NUM(:A)", ":C3"),
                again("CALL CBL_PD_DATE(:A)", ":DT"),
                again("CALL CBL_PD_RAW(:A)", ":R2")
            ),
            "0003new\n   1.55\n   1.56\n     1\n31-JAN-24\nAB\n     2AB\n",
        ),
        program("pcn-037-picn", &[], format!("{}    IF NT = N\"new\" DISPLAY \"national\".", prepared_call("CALL CBL_PD_SET(:A)", "EXECUTE S1", ":NT")), "national\n"),
        row("pcn-038", VARCHAR2, prepared_call("CALL CBL_PD_LONG(:A)", "EXECUTE S1", ":V:I"), "[abcd]     7     5     7     0\n"),
        row("pcn-038-charf", &[], prepared_call("CALL CBL_PD_LONG(:A)", "EXECUTE S1", ":V:I"), "").stops("USQ051").stops_java(CHARF_OF_CALL),
        row("pcn-039", &[], format!("    EXEC SQL ALLOCATE :LOC END-EXEC.\n    EXEC SQL SELECT TO_CLOB('abc') INTO :LOC FROM DUAL END-EXEC.\n{}", prepared_call("CALL CBL_PD_LOB(:A, :B)", "EXECUTE S1", ":LOC, :N")), "[zz  ]     3     5     0     0\n"),
        // PCN-052, PCN-053.
        program(
            "pcn-052",
            VARCHAR2,
            "    MOVE -1 TO TI(2).\n    EXEC SQL EXECUTE BEGIN CBL_PD_IN(:T:TI(2));\n      CBL_PD_KEEP(:T:TI(1)); END; END-EXEC.\n    DISPLAY \"[\" T(1) T(2) \"]\".".into(),
            "[zz      ]\n",
        ),
        row("pcn-053", &[], "    MOVE -1 TO I.\n    EXEC SQL EXECUTE BEGIN CBL_PD_IN(:V:I); END; END-EXEC.\n".into(), "[zz  ]     7     5    -1     0\n"),
        row("pcn-053-number", VARCHAR2, "    MOVE -1 TO I.\n    EXEC SQL CALL CBL_PD_IN(:N:I) END-EXEC.\n".into(), "[zz  ]     7     5    -1     0\n"),
        // PCN-050.
        program("pcn-050", VARCHAR2, "    MOVE SPACES TO V.\n    EXEC SQL EXECUTE BEGIN CBL_PD_KEEP(:V); END; END-EXEC.\n    MOVE SQLCODE TO E. DISPLAY E.".into(), " -1405\n"),
    ];
    let jars = [ojdbc()];
    let mut wrong = shown_wrong("prepared-call", "AL32UTF8", &at, &CALL_ITEMS, &programs, &jars);
    // PCN-020: plsql = "mock" has the blocks and the stored units of the program, so these come from the database; the procedures are there.
    let by_mock = [Shows::new("pcn-020", VARCHAR2, &(prepared_call("CALL CBL_PD_SET(:A)", "EXECUTE S1", ":V:I") + SHOW_CALL), new)];
    wrong.extend(shown_wrong_by("mock", "prepared-call-mock", "AL32UTF8", &at, &CALL_ITEMS, &by_mock, &jars));
    assert!(wrong.is_empty(), "{}", wrong.join("\n\n"));
}

/// `prepared_call` of another text, whose cursor is declared already.
fn again(text: &str, using: &str) -> String {
    prepared_call(text, "EXECUTE S1", using).replace("    EXEC SQL DECLARE C1 CURSOR FOR S1 END-EXEC.\n", "")
}

/// A database which does not tell the parameters of a CALL, or tells it wrong (Pro*COBOL Programmer's Guide 10.2, 6-16, 9-23): a package DBMS_SQL in the
/// schema of CBL_PLAIN hides that of SYS, which the question uses, as for a user without the right to execute it. It is made after PREPARE, which
/// needs that of SYS in Java. With `NONE` no question can be asked; with `DOUBT` one with an expression fails, though the CALL compiles; with `LIAR`
/// each fails but `BEGIN NULL; END;`, as where the procedure is made between the question and the CALL. By run, compiled and in Java: a descriptor is
/// refused before the CALL runs, and with `LIAR` after it, as is a value in Java.
#[test]
#[ignore = "needs an Oracle database: set COBALTITE_ORACLE, see tools/oracle-test.sh"]
fn parameters_of_a_call_which_the_database_does_not_tell_9_23() {
    const VARCHAR2: &[&str] = &["--precompiler-option", "PICX=VARCHAR2"];
    const ANSI: &[&str] = &["--precompiler-option", "DYNAMIC=ANSI"];
    const NOT_TOLD: &str = "not supported in Java: whether CALL gives the bind variable 1 a value, which the database does not tell, as where the user may not call DBMS_SQL: write the block BEGIN ...; END; in its place";
    let _alone = PLAIN_DBMS_SQL.lock().unwrap_or_else(|e| e.into_inner());
    let at = std::env::var("COBALTITE_ORACLE").expect("COBALTITE_ORACLE is the connect string of the database");
    let start = format!(
        "    EXEC SQL COMMIT WORK RELEASE END-EXEC.\n    MOVE \"CBL_PLAIN\" TO USR PWD.\n    EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.\n    EXEC SQL EXECUTE IMMEDIATE 'DROP PACKAGE DBMS_SQL'\n      END-EXEC.\n{}",
        makes(&[
            "CREATE OR REPLACE PROCEDURE CBL_PQ_SET(A OUT VARCHAR2) IS BEGIN A := 'new'; END;",
            "CREATE OR REPLACE PROCEDURE CBL_PQ_IN(A VARCHAR2) IS BEGIN NULL; END;",
            "CREATE OR REPLACE PROCEDURE CBL_PQ_ADD(A IN OUT VARCHAR2) IS BEGIN A := RTRIM(A) || 'x'; END;",
        ])
    );
    let none = makes(&["CREATE OR REPLACE PACKAGE DBMS_SQL AS N NUMBER; END;"]);
    // Its PARSE fails with ORA-06550 where `fails` holds for the text T.
    let package = |fails: &str| {
        makes(&[
            "CREATE OR REPLACE PACKAGE DBMS_SQL AS NATIVE CONSTANT INTEGER := 1; FUNCTION OPEN_CURSOR RETURN INTEGER; PROCEDURE PARSE(C INTEGER, T VARCHAR2, L INTEGER); PROCEDURE CLOSE_CURSOR(C IN OUT INTEGER); END;",
            &format!("CREATE OR REPLACE PACKAGE BODY DBMS_SQL AS FUNCTION OPEN_CURSOR RETURN INTEGER IS BEGIN RETURN 1; END; PROCEDURE PARSE(C INTEGER, T VARCHAR2, L INTEGER) IS BEGIN IF {fails} THEN EXECUTE IMMEDIATE 'BEGIN NOT_THERE; END;'; END IF; END; PROCEDURE CLOSE_CURSOR(C IN OUT INTEGER) IS BEGIN C := NULL; END; END;"),
        ])
    };
    let doubt = package("INSTR(T, '''0''') + INSTR(T, 'TO_CHAR(0)') > 0");
    let liar = package("INSTR(T, 'BEGIN NULL;') = 0");
    let end = format!("{SHOW_CALL}\n    EXEC SQL EXECUTE IMMEDIATE 'DROP PACKAGE DBMS_SQL'\n      END-EXEC.");
    let descriptor = |text: &str, own: &str, how: &str| format!("{start}{}{own}    EXEC SQL {how} USING DESCRIPTOR 'D' END-EXEC.\n{end}", prepared_with_descriptor(text, 1));
    let of_static = |own: &str, statement: &str| format!("{start}{own}    EXEC SQL {statement} END-EXEC.\n{end}");
    let prepared = |text: &str| {
        let text = prepared_call(text, "EXECUTE S1", ":V:I");
        let (prepare, execute) = text.split_at(text.find("    EXEC SQL EXECUTE S1").unwrap());
        format!("{start}{prepare}{none}{execute}{end}")
    };
    let new = "[new ]     7     5     0     0\n";
    let kept = "[zz  ]     7     5     0     0\n";
    let ran = |remedy: &str| format!("not supported: what the CALL gave its parameters, as the database compiled it when it ran, but not when it was asked: {remedy}; the CALL was executed: what it committed stays in the database, and its other changes are rolled back, as the program ends here without COMMIT");
    let by_name: &'static str = Box::leak(ran("name the host variables in USING").into_boxed_str());
    let by_block: &'static str = Box::leak(ran("write the block BEGIN ...; END; in its place").into_boxed_str());
    let programs = [
        Shows::new("pcn-060-out", ANSI, &descriptor("CALL CBL_PQ_SET(:A)", &none, "EXECUTE S1"), "").stops(DESCRIPTOR_OF_CALL),
        Shows::new("pcn-060-in-out", ANSI, &descriptor("CALL CBL_PQ_ADD(:A)", &none, "EXECUTE S1"), "").stops(DESCRIPTOR_OF_CALL),
        Shows::new("pcn-060-in", ANSI, &descriptor("CALL CBL_PQ_IN(:A)", &none, "EXECUTE S1"), "").stops(DESCRIPTOR_OF_CALL),
        Shows::new("pcn-060-open", ANSI, &descriptor("CALL CBL_PQ_IN(:A)", &none, "OPEN C1"), "").stops(DESCRIPTOR_OF_CALL),
        Shows::new("pcn-061-in", VARCHAR2, &of_static(&none, "CALL CBL_PQ_IN(:V:I)"), kept).stops_java(NOT_TOLD),
        Shows::new("pcn-061-out", VARCHAR2, &of_static(&none, "CALL CBL_PQ_SET(:V:I)"), new).stops_java(NOT_TOLD),
        Shows::new("pcn-061-charf", &[], &of_static(&none, "CALL CBL_PQ_IN(:V:I)"), kept).stops_java(CHARF_OF_CALL),
        // The remedies: USING with host variables by run and compiled, the block in Java too.
        Shows::new("pcn-062", VARCHAR2, &prepared("CALL CBL_PQ_SET(:A)"), new).stops_java(NOT_TOLD),
        Shows::new("pcn-062-block", &[], &of_static(&none, "EXECUTE BEGIN CBL_PQ_SET(:V:I); END;"), new),
        Shows::new("pcn-062-block-in", &[], &of_static(&none, "EXECUTE BEGIN CBL_PQ_IN(:V:I); END;"), kept),
        Shows::new("pcn-063", ANSI, &descriptor("CALL CBL_PQ_NOSUCH(:A)", &none, "EXECUTE S1"), "").stops(DESCRIPTOR_OF_CALL),
        Shows::new("pcn-065", ANSI, &descriptor("CALL CBL_PQ_IN(UPPER(:A))", &none, "EXECUTE S1"), kept),
        Shows::new("pcn-064", ANSI, &descriptor("CALL CBL_PQ_SET(:A)", &liar, "EXECUTE S1"), "").stops(by_name),
        Shows::new("pcn-064-value", VARCHAR2, &of_static(&liar, "CALL CBL_PQ_SET(:V:I)"), new).stops_java(by_block),
        Shows::new("pcn-031", ANSI, &descriptor("CALL CBL_PQ_IN(:A)", &doubt, "EXECUTE S1"), "").stops(DESCRIPTOR_OF_CALL),
        Shows::new("pcn-031-value", VARCHAR2, &of_static(&doubt, "CALL CBL_PQ_IN(:V:I)"), kept).stops_java(NOT_TOLD),
        Shows::new("pcn-031-charf", &[], &of_static(&doubt, "CALL CBL_PQ_IN(:V:I)"), kept).stops_java(CHARF_OF_CALL),
    ];
    let wrong = shown_wrong("call-not-told", "AL32UTF8", &at, &CALL_ITEMS, &programs, &[ojdbc()]);
    assert!(wrong.is_empty(), "{}", wrong.join("\n\n"));
}
