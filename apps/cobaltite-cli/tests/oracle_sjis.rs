//! Pro*COBOL with an Oracle Database in JA16SJIS, and NLS_LANG in JA16SJIS too: what happens to
//! codes of Shift-JIS which JA16SJIS reads as the same character, X'8790' and X'81E0' (U+2252),
//! X'ED40' and X'FA5C' (U+7E8A), from host variables into the database and back
//! (`tests/oracle-sjis`). With NLS_LANG in the character set of the database Oracle converts
//! nothing and keeps the bytes as they are (Database Globalization Support Guide 19, "Should the
//! NLS_LANG Setting Match the Database Character Set?", GUID-372A5104), and Pro*COBOL gives host
//! variables the bytes of that set (Pro*COBOL Programmer's Guide 12.2, 4.9, 4-31).
//!
//! Each program `<name>.cbl` does with `run` and compiled what `<name>.out` has: the lines it
//! displays, and after a line `--- refused` the texts which its message has, if it is refused;
//! with the options of `<name>.args` if there is one. In Java it does `<name>.java.out` if there
//! is one, else `<name>.out`, or it is in `JAVA_NOT_YET` with why; without orai18n.jar it does
//! `<name>.without-orai18n.out` if there is one.
//!
//! - From host variables and host tables, by RETURNING, from SQL (`stored-*`), into a CLOB
//!   column, in a message (SQLERRMC, SQLGLM) and in the name of a column (ANSI descriptor):
//!   the bytes are kept, X'8790' as X'8790'. A CLOB column is the exception: it stores U+2252,
//!   which comes back as X'81E0' in `run` and compiled (measured with Oracle Free 23.26.4; the
//!   Globalization Support Guide 19, "Programming with Unicode", says of NCLOB that it is kept in
//!   a form compatible with UCS-2 and converted); Java gets the character from JDBC and gives
//!   X'81E0' too, as for an NVARCHAR2 (`held-8790`, T0323). A message whose X'8790' comes
//!   after the 70 bytes of SQLERRMC is not refused in Java (`glm-long`).
//! - Text of statements, static (from the source in Shift_JIS) and dynamic: X'8790' is sent and
//!   kept; two codes of one character in one text are refused (docs/using/input/sqlca.md, "The same
//!   character set as the database"). Java refuses a text with such a code (`codesKept`).
//! - A block of PL/SQL gets the bytes of its host variables; Java refuses them, as it sends them
//!   as characters, naming the first which would change, as `run` does with the interpreter of
//!   PL/SQL (`block_with_the_interpreter_names_the_first_host_variable`).
//! - The codes where tables of Shift-JIS differ (`round-*`: the wave dash X'8160', X'815F',
//!   X'817C', X'8191', X'8192', X'81CA', the characters of users X'F040' and X'F9FC'), and
//!   bytes which are no character (`invalid-*`), put in by SQL (UTL_RAW) and from a host
//!   variable: `run` and compiled keep the bytes of each, as the database does. Java gets the
//!   CHAR and VARCHAR2 columns of queries from the server as their bytes (UTL_RAW.CAST_TO_RAW,
//!   `jdbc_gets_the_stored_bytes_from_the_server_only_guid_e837a246`, T0337), and sends the bytes
//!   of a host variable as a RAW in UTL_RAW.CAST_TO_VARCHAR2 (T0350): the same as `run`, also for
//!   rows of a host table beside a row of X'8790' (`table-82a0`). Refused in Java: a RAW has at
//!   most 2000 bytes (`long-8790`, `table-long`), and CALL, whose parameters may give values
//!   back, gets characters (`call-8790`); a character which converts to itself goes into a block
//!   as characters (`block-82a0`). A CHARF goes as that RAW cast to CHAR, to be compared blank-padded
//!   (`charf-82a0`, T0352); refused in Java where its bytes end with a first byte alone, which
//!   Oracle drops in that cast (`invalid-82`, `invalid-4182`).
//! - What comes back as text, with X'4182', a first byte at the end, which the driver would lose
//!   (T0353): RETURNING as the pieces of DUMP, with X'8790' where two pieces meet, a CHAR, a
//!   NUMBER and a DATE (`returning-4182`, `returning-8790`), and a block as UTL_RAW.CAST_TO_RAW
//!   of the variables of its wrap (`block-4182`): the same in Java as in `run`, but that `run`
//!   binds a CHARF in a block as a CHAR of its bytes (T0387), whose X'82' alone at the end Oracle
//!   drops, which Java refuses as not yet (`block-4182.java.out`). A LONG column
//!   (`longcolumn-4182`) and the columns of a cursor variable (`curvar-4182`), which no wrap of
//!   SQL reaches, Java reads through DBMS_SQL, each text as a RAW (T0357): the same as `run`,
//!   also with a bind variable, NULLs, NOT FOUND and a LONG with X'8790' (`dbms-4182`), but a
//!   cursor variable with a column of another type than CHAR, VARCHAR2, LONG and NUMBER is
//!   refused in Java (`dbms-4182.java.out`), as are a LONG of a scrollable cursor or beside a DATE
//!   (`longscroll-4182`, `longdate-4182`) and a LONG of more than 32767 bytes, the text of a view
//!   (`longbig-4182`); a LONG into PIC N is refused only with a row (`picn-long-4182`), and an
//!   error at a FETCH has the SQLERRMC of `run`, without the lines ORA-06512 of DBMS_SQL but with
//!   that of a function which the query calls, written as JDBC writes a message
//!   (`dbms-error-4182.java.out`), and a line ORA-06512 of a function of a WITH, which names no
//!   unit, stays (`curvar-with-4182`, T0358); a LONG of a query with such a function is refused
//!   in Java (`longwith-4182.java.out`). A host table of texts in a block goes in and comes back
//!   as its bytes, X'4182' and X'8790' too, through a local table of the wrap of the block whose
//!   elements go as hexadecimal characters (T0358, `blocktable-4182`, `blocktable-8790`); a block
//!   which uses the table whole and a host table of CHARF in a block (`blocktable-charf`) are
//!   refused in Java (`blocktable-whole.java.out`); elements of more than 16383 bytes go in two
//!   parts (T0569, `blocktable-long`). Two cursor variables of one block stay readable when one is
//!   closed (`curvar-shared`) or opened again by a block after COMMIT WORK (`curvar-commit`).
//!   Refused in Java,
//!   as the driver gives them only as characters and no wrap reaches them: CALL with a text,
//!   static, dynamic and beside a cursor variable (`call-82a0`, `call-dynamic-82a0`,
//!   `call-curvar-82a0`, `.java.out`); a NULL before them is not refused.
//!   RETURNING takes texts of up to 32767 bytes in 33 pieces, so it refuses nothing
//!   after the statement ran (`raw_route_returning_and_block_wrap_t0353`).
//! - The wrap of the query for those bytes (T0337): DUMP pieces above 2000 bytes (`raw-long`),
//!   FOR UPDATE OF with CURRENT OF, CHAR, two columns of one name and `SELECT *` (`raw-cursor`),
//!   an ANSI descriptor (`raw-dynamic`), FOR UPDATE OF a column not selected and comments in the
//!   text (`raw-forupdate`); refused in Java: FOR UPDATE of a join (`raw-forupdate.java.out`) and
//!   functions of a WITH (`raw-withfunction`). A RAW beside a NULL LONG into an ANSI descriptor
//!   item without DATA of TYPE RAW keeps that wrap, as DBMS_SQL takes no RAW, and gets the bytes
//!   (`raw-descriptor-long`, T0525).
//! - Descriptors and the length field of a VARCHAR, whose lengths are in bytes of JA16SJIS, two for
//!   each character: items of an ANSI descriptor (`ansinchar-82a0`, `indminus2-ansi-82a0`, T0561,
//!   T0644), the indicators and SQLWARN1 of Method 4 (`method4ind-82a0`, T0632, T0645), and a block
//!   which gives a VARCHAR more than its length field (`varchar-short-82a0`, USQ096, T0634).
//! - Two connections (`second-logon`): refused in Java without orai18n.jar, as the JDBC driver
//!   then fails a second logon in the same JVM at a database in JA16SJIS (ORA-17056, T0350).
//! - LOB WRITE of X'4182' into a CLOB (`lobwrite-4182`): `run` reads the buffer as the one character A,
//!   which Oracle reads it as and Java's `decode` too (T0454), so AMOUNT 1 writes A and AMOUNT 2 is
//!   refused as more than the buffer has (Pro*COBOL Programmer's Guide 10.2, 13-17). Java refuses the
//!   WRITE, as the driver takes a CLOB only as characters, in which X'4182' would not go as it is.
//! - LOB WRITE of X'822041' with AMOUNT 2 (`lobwrite-822041`): two characters, U+FFFD A, so all three bytes go,
//!   and the database gives ORA-22921 and stores nothing (measured, T0471); Java refuses the WRITE.
//!
//! The database is that of COBALTITE_ORACLE_JA16SJIS, such as `//localhost:1522/FREEPDB1`, with
//! the user COBALTITE and the password COBALTITE, as `COBALTITE_ORACLE_CHARSET=JA16SJIS
//! tools/oracle-db.sh` makes it (from oracle/docker-images, as gvenzl/oracle-free has AL32UTF8
//! only). Without it the test is ignored, and with `--include-ignored` it says it is skipped. It
//! needs the cargo feature `oracle`, and for compiling also clang, as `tests/native` tells.

#![cfg(feature = "oracle")]

mod jdbc;
mod native;
mod parallel;

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const PROGRAMS: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/oracle-sjis");

/// The client in JA16SJIS, the character set of the database.
const NLS_LANG: &str = "JAPANESE_JAPAN.JA16SJIS";

/// How many programs `tests/oracle-sjis` has.
const PROGRAM_COUNT: usize = 75;

/// The programs which Java does not do yet, with why. None: the conversion of the server to
/// UTF-8, which the thin driver gets (Database Globalization Support Guide 19, Table 7-6,
/// GUID-B53EF51C), drops a first byte of JA16SJIS at the end of a text (invalid-4182, invalid-82),
/// so the runtime fetches CHAR and VARCHAR2 columns by UTL_RAW.CAST_TO_RAW of the server
/// (`jdbc_gets_the_stored_bytes_from_the_server_only_guid_e837a246`, T0334, T0337).
const JAVA_NOT_YET: &[(&str, &str)] = &[];

/// The programs which tests of this file other than `two_codes_of_one_character_in_ja16sjis` run
/// too (`block_with_the_interpreter_names_the_first_host_variable`,
/// `a_first_byte_at_the_end_with_the_interpreter_t0335`): their tables (CBL_SJIS_BLK2,
/// CBL_SJIS_R4182, CBL_SJIS_R82, CBL_SJIS_R8220) are dropped and made again by each run, so one
/// run of such a program at a time, under [`SHARED`].
const SHARED_PROGRAMS: &[&str] = &["block-two", "invalid-4182", "invalid-82", "invalid-8220"];

/// Held while one of [`SHARED_PROGRAMS`] runs. A test which failed holding it leaves it poisoned,
/// which the others ignore: it guards the database, not data of the test.
static SHARED: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn shared() -> std::sync::MutexGuard<'static, ()> {
    SHARED.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

fn shown(o: &Output) -> String {
    format!("exit {:?}\n--- out\n{}--- errors\n{}", o.status.code(), String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr))
}

/// What `<name>.out` says: the lines the program displays, and the texts of its refusal if it
/// is refused.
struct Expected {
    out: String,
    refused: Option<Vec<String>>,
}

fn expected(name: &str, suffix: &str) -> Expected {
    let text = fs::read_to_string(Path::new(PROGRAMS).join(format!("{name}.{suffix}"))).unwrap().replace("\r\n", "\n");
    match text.split_once("--- refused\n") {
        Some((out, why)) => Expected { out: out.to_string(), refused: Some(why.lines().filter(|l| !l.is_empty()).map(String::from).collect()) },
        None => Expected { out: text, refused: None },
    }
}

/// What is wrong with `o`, the program `name` executed `how`, if anything.
fn differs(name: &str, how: &str, o: &Output, e: &Expected) -> Option<String> {
    let out = String::from_utf8_lossy(&o.stdout);
    let errors = String::from_utf8_lossy(&o.stderr);
    let right = match &e.refused {
        Some(why) => !o.status.success() && out == e.out && why.iter().all(|w| errors.contains(w.as_str())),
        None => o.status.success() && out == e.out && errors.is_empty(),
    };
    (!right).then(|| format!("{name} {how}:\n{}", shown(o)))
}

/// The options of `<name>`: those of `<name>.args`, or the dialect and Pro*COBOL.
fn args(name: &str) -> Vec<String> {
    match fs::read_to_string(Path::new(PROGRAMS).join(format!("{name}.args"))) {
        Ok(text) => text.split_whitespace().map(String::from).collect(),
        Err(_) => ["--dialect", "ibm", "--sql", "oracle"].map(String::from).to_vec(),
    }
}

/// The Java runtime, at this database: the JDBC driver keeps no bytes of CHAR data in JA16SJIS
/// (`jdbc_converts_the_bytes_in_ja16sjis_guid_cfa6bcb6`), so the runtime sends and gets texts as
/// characters there, not as an oracle.sql.CHAR (`CobolDatabase.DRIVER_KEEPS`), and refuses where
/// their bytes would change or are not known: a host variable whose code is not the one which its
/// character goes back to (X'8790', X'ED40'), and a character of more than one code in a column,
/// a message (SQLERRMC, SQLGLM) or the name of a column (`CobolSql.charactersOfTheDatabase`). So
/// each program does what `run` does or is refused (`<name>.java.out`), with orai18n.jar and
/// without it alike (but `second-logon`), as no oracle.sql.CHAR of JA16SJIS is made (docs/translation/java.md, "A database
/// through JDBC").

/// The program `name` translated to Java and compiled by javac into `folder`: the class with main.
fn in_java(name: &str, source: &Path, folder: &Path) -> Result<String, String> {
    let translated = Command::new(env!("CARGO_BIN_EXE_cobaltite")).arg("java").args(args(name)).arg(source).arg("-o").arg(folder).output().unwrap();
    if !translated.status.success() {
        return Err(format!("{name}: not translated to Java\n{}", shown(&translated)));
    }
    let sources: Vec<PathBuf> = fs::read_dir(folder).unwrap().flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|e| e == "java")).collect();
    let main = sources.iter().find(|p| fs::read_to_string(p).unwrap().contains("public static void main(")).and_then(|p| p.file_stem()).map(|s| s.to_string_lossy().into_owned());
    let main = main.ok_or(format!("{name}: no class with main"))?;
    let made = Command::new("javac").args(["-encoding", "UTF-8", "-nowarn", "-d"]).arg(folder).args(&sources).output().expect("javac has to be on the PATH");
    if !made.status.success() {
        return Err(format!("{name}: not compiled by javac\n{}", shown(&made)));
    }
    Ok(main)
}

/// The class `main` in `folder` run with the jars `jars`, the database of `input`, and the log of
/// the database into `log`.
fn java(main: &str, folder: &Path, jars: &[PathBuf], input: &Path, log: &Path, work: &Path) -> Output {
    let mut classpath = folder.display().to_string();
    for jar in jars {
        classpath = format!("{classpath}{}{}", jdbc::SEPARATOR, jar.display());
    }
    let _ = fs::remove_file(log);
    Command::new("java")
        .arg("-cp")
        .arg(&classpath)
        .arg(format!("-Dcobaltite.input={}", input.display()))
        .arg(format!("-Dcobaltite.database.log={}", log.display()))
        .arg(main)
        .current_dir(work)
        .env_remove("COBALTITE_INPUT")
        .output()
        .unwrap()
}

/// Each program of `tests/oracle-sjis` with `run`, compiled, and translated to Java (whose
/// runtime goes through JDBC, crates/cobaltite-java/src/CobolDatabase.java), at the database in
/// JA16SJIS with NLS_LANG in JA16SJIS. Each does `<name>.out`; Java does `<name>.java.out` where
/// it refuses what `run` executes, and asks the database what `run` asks through ODPI-C, as both
/// write it into their log of the database (COBALTITE_DATABASE_LOG, cobaltite.database.log); a
/// refused program what it asked before it was refused. Java runs with orai18n.jar
/// ([`jdbc::ORAI18N_URL`]) and without it, alike.
#[test]
#[ignore = "needs an Oracle database in JA16SJIS: set COBALTITE_ORACLE_JA16SJIS, see tools/oracle-db.sh"]
fn two_codes_of_one_character_in_ja16sjis() {
    let Ok(at) = std::env::var("COBALTITE_ORACLE_JA16SJIS") else {
        eprintln!("Skipped: no database in JA16SJIS (COBALTITE_ORACLE_JA16SJIS), see tools/oracle-db.sh");
        return;
    };
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("oracle-sjis-{}", std::process::id()));
    fs::create_dir_all(&work).unwrap();
    let options = native::options().unwrap_or_else(|why| panic!("{why}"));
    let (ojdbc, orai18n) = (jdbc::ojdbc(), jdbc::orai18n());
    let database = work.join("database.toml");
    // NLS_NCHAR in AL16UTF16, as PIC N holds UTF-16 (picn-8790; Pro*COBOL Programmer's Guide 12.2, 4-33, 4-34).
    fs::write(&database, format!("format = 1\nenvironment = {{ NLS_LANG = \"{NLS_LANG}\", NLS_NCHAR = \"AL16UTF16\" }}\n\n[database]\nkind = \"oracle:23\"\nconnect = \"{at}\"\n")).unwrap();
    let mut names: Vec<String> = fs::read_dir(PROGRAMS).unwrap().flatten().filter_map(|e| e.file_name().to_str()?.strip_suffix(".cbl").map(String::from)).collect();
    names.sort();
    assert_eq!(names.len(), PROGRAM_COUNT, "the programs of tests/oracle-sjis: {names:?}");
    for (name, _) in JAVA_NOT_YET {
        assert!(names.iter().any(|n| n == name), "{name} of JAVA_NOT_YET is no program of tests/oracle-sjis");
    }
    for name in SHARED_PROGRAMS {
        assert!(names.iter().any(|n| n == name), "{name} of SHARED_PROGRAMS is no program of tests/oracle-sjis");
    }
    let checked = parallel::each(&names, || (), |_, name| one_program(name, &work, &database, options, &ojdbc, &orai18n));
    let wrong: Vec<String> = checked.into_iter().flatten().collect();
    assert!(wrong.is_empty(), "{} of {} runs differ from what they should do:\n{}", wrong.len(), 4 * names.len(), wrong.join("\n\n"));
    fs::remove_dir_all(&work).unwrap();
}

/// What is wrong with the program `name` of `tests/oracle-sjis`, with `run`, compiled and in Java
/// with and without orai18n.jar, at `database`, in its own folder of `work`. The programs run on
/// several threads (`tests/parallel`): no name of a table, view or function is in two programs
/// (`CBL_SJIS_*`), and a program which makes none (`curvar-commit`, `second-logon`, `blocktable-*`,
/// `raw-withfunction`) touches no object of another. The programs which other tests of this file
/// run too, at the same time and in the same schema, wait for them on [`SHARED`].
fn one_program(name: &str, work: &Path, database: &Path, options: &[String], ojdbc: &Path, orai18n: &Path) -> Vec<String> {
    let mut wrong = Vec::new();
    let _shared = SHARED_PROGRAMS.contains(&name).then(shared);
    let work = work.join(name);
    fs::create_dir_all(&work).unwrap();
    let e = expected(name, "out");
    let source = Path::new(PROGRAMS).join(format!("{name}.cbl"));
    let ours = work.join(format!("{name}-odpi.log"));
    let _ = fs::remove_file(&ours);
    let ran = Command::new(env!("CARGO_BIN_EXE_cobaltite")).arg("run").arg("--input").arg(database).args(args(name)).arg(&source).current_dir(&work).env("COBALTITE_DATABASE_LOG", &ours).output().unwrap();
    wrong.extend(differs(name, "run", &ran, &e));
    let program = work.join(name);
    let compiled = Command::new(env!("CARGO_BIN_EXE_cobaltite")).arg("compile").args(options).args(args(name)).arg(&source).arg("-o").arg(&program).current_dir(&work).output().unwrap();
    if !compiled.status.success() {
        wrong.push(format!("{name}: not compiled\n{}", shown(&compiled)));
    } else {
        let executed = Command::new(&program).env("COBALTITE_INPUT", database).current_dir(&work).output().unwrap();
        wrong.extend(differs(name, "compiled", &executed, &e));
    }
    let folder = work.join(format!("{name}-java"));
    let main = match in_java(name, &source, &folder) {
        Ok(main) => main,
        Err(why) => {
            wrong.push(why);
            return wrong;
        }
    };
    if let Some((_, why)) = JAVA_NOT_YET.iter().find(|(n, _)| *n == name) {
        eprintln!("not yet in Java: {name}: {why}");
        return wrong;
    }
    let in_java = if Path::new(PROGRAMS).join(format!("{name}.java.out")).exists() { expected(name, "java.out") } else { e };
    let theirs = work.join(format!("{name}-jdbc.log"));
    let o = java(&main, &folder, &[ojdbc.to_path_buf(), orai18n.to_path_buf()], database, &theirs, &work);
    wrong.extend(differs(name, "in Java", &o, &in_java));
    // The ROWIDs of CURRENT OF are others each time the tables are made (raw-cursor).
    let (sent, sent_by_java) = (jdbc::without_rowids(&fs::read_to_string(&ours).unwrap_or_default()), jdbc::without_rowids(&fs::read_to_string(&theirs).unwrap_or_default()));
    let compared = match in_java.refused {
        Some(_) => sent.lines().take(sent_by_java.lines().count()).eq(sent_by_java.lines()),
        None => sent == sent_by_java,
    };
    if !compared {
        let first = sent.lines().zip(sent_by_java.lines()).position(|(a, b)| a != b).unwrap_or_else(|| sent.lines().count().min(sent_by_java.lines().count()));
        let line = |t: &str| t.lines().nth(first).unwrap_or("(nothing)").to_string();
        wrong.push(format!("{name}: Java sends the database otherwise than ODPI-C, first in line {}:\n  ODPI-C {}\n  JDBC   {}", first + 1, line(&sent), line(&sent_by_java)));
    }
    // Without orai18n.jar the driver fails a second logon in the JVM at a database in JA16SJIS (ORA-17056), which Java
    // refuses: `<name>.without-orai18n.out` (`second-logon`, T0350).
    let without_expected = if Path::new(PROGRAMS).join(format!("{name}.without-orai18n.out")).exists() { expected(name, "without-orai18n.out") } else { in_java };
    let without = java(&main, &folder, &[ojdbc.to_path_buf()], database, &theirs, &work);
    wrong.extend(differs(name, "in Java without orai18n.jar", &without, &without_expected));
    wrong
}

/// What the Oracle JDBC driver does with the bytes of CHAR data at the database in JA16SJIS
/// (T0292, T0314, T0271 S4b), with the ojdbc11 of [`jdbc::OJDBC_URL`], without and with
/// orai18n.jar ([`jdbc::ORAI18N_URL`]), measured with Oracle AI Database Free 23.26.4:
///
/// - An oracle.sql.CHAR of JA16SJIS needs orai18n.jar even at a database of that set (ORA-17056
///   without; JDBC Developer's Guide 19, "Globalization Support", GUID-CE02B998).
/// - With it the driver converts the bytes through their characters, as the guide says that
///   oracle.sql.CHAR "does not prevent conversions" (4.4.3, "Class oracle.sql.CHAR",
///   GUID-CFA6BCB6): X'8790' and X'81E0' are both stored as X'81E0', X'ED40' as X'FA5C'.
/// - getBytes and getCHAR give the column in UTF-8 (X'E28992' for X'81E0'), with orai18n.jar or
///   without, so the codes of the column are not known.
///
/// So at a database in JA16SJIS the driver keeps neither the bytes of host variables nor those
/// of the column, unlike at a database in AL32UTF8 (`jdbc_keeps_the_bytes_of_the_set_of_the_database`
/// of `tests/oracle.rs`), which `CobolDatabase.setChars` and its fetch by getBytes (T0292, T0314)
/// rest on; Pro*COBOL keeps them at a database of the character set of NLS_LANG (Database
/// Globalization Support Guide 19, GUID-372A5104), as `run` does (`two_codes_of_one_character_in_ja16sjis`).
#[test]
#[ignore = "needs an Oracle database in JA16SJIS: set COBALTITE_ORACLE_JA16SJIS, see tools/oracle-db.sh"]
fn jdbc_converts_the_bytes_in_ja16sjis_guid_cfa6bcb6() {
    let Ok(at) = std::env::var("COBALTITE_ORACLE_JA16SJIS") else {
        eprintln!("Skipped: no database in JA16SJIS (COBALTITE_ORACLE_JA16SJIS), see tools/oracle-db.sh");
        return;
    };
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("oracle-sjis-jdbc-{}", std::process::id()));
    fs::create_dir_all(&work).unwrap();
    let probe = r#"import java.sql.*;
import oracle.jdbc.*;
import oracle.sql.*;

public class SjisBytes {
    static String hex(byte[] b) {
        if (b == null) return "null";
        StringBuilder s = new StringBuilder();
        for (byte x : b) s.append(String.format("%02X", x));
        return s.toString();
    }

    public static void main(String[] a) throws Exception {
        Connection c = DriverManager.getConnection("jdbc:oracle:thin:@" + a[0], a[1], a[2]);
        try (Statement s = c.createStatement()) {
            try { s.execute("DROP TABLE CBL_SJIS_JDBC"); } catch (SQLException e) { }
            s.execute("CREATE TABLE CBL_SJIS_JDBC (K NUMBER, V VARCHAR2(20))");
        }
        byte[][] sent = {{(byte) 0x87, (byte) 0x90}, {(byte) 0x81, (byte) 0xE0}, {(byte) 0xED, (byte) 0x40}};
        for (int k = 0; k < sent.length; k++) {
            try (PreparedStatement p = c.prepareStatement("INSERT INTO CBL_SJIS_JDBC VALUES (?, ?)")) {
                p.setInt(1, k);
                ((OraclePreparedStatement) p).setCHAR(2, new CHAR(sent[k], CharacterSet.make(CharacterSet.JA16SJIS_CHARSET)));
                p.execute();
            } catch (SQLException e) {
                System.out.println(k + " CHAR ORA-" + e.getErrorCode());
            }
        }
        try (PreparedStatement p = c.prepareStatement("INSERT INTO CBL_SJIS_JDBC VALUES (?, ?)")) {
            p.setInt(1, 3);
            p.setString(2, "\u2252");
            p.execute();
        }
        try (Statement s = c.createStatement(); ResultSet r = s.executeQuery("SELECT K, DUMP(V, 16), V, V FROM CBL_SJIS_JDBC ORDER BY K")) {
            while (r.next()) {
                System.out.println(r.getInt(1) + " " + r.getString(2) + " getBytes " + hex(r.getBytes(3)) + " getCHAR "
                        + hex(((OracleResultSet) r).getCHAR(4).getBytes()));
            }
        }
        try (Statement s = c.createStatement()) {
            s.execute("DROP TABLE CBL_SJIS_JDBC");
        }
        c.close();
    }
}
"#;
    fs::write(work.join("SjisBytes.java"), probe).unwrap();
    let ojdbc = jdbc::ojdbc();
    let made = Command::new("javac").args(["-encoding", "UTF-8", "-nowarn", "-cp"]).arg(&ojdbc).arg("-d").arg(&work).arg(work.join("SjisBytes.java")).output().expect("javac has to be on the PATH");
    assert!(made.status.success(), "{}", shown(&made));
    let run = |jars: &[PathBuf]| {
        let mut classpath = work.display().to_string();
        for jar in jars {
            classpath = format!("{classpath}{}{}", jdbc::SEPARATOR, jar.display());
        }
        shown(&Command::new("java").arg("-cp").arg(&classpath).args(["SjisBytes", &at, "COBALTITE", "COBALTITE"]).output().unwrap())
    };
    let without = ["0 CHAR ORA-17056", "1 CHAR ORA-17056", "2 CHAR ORA-17056", "3 Typ=1 Len=2: 81,e0 getBytes E28992 getCHAR E28992"];
    assert_eq!(run(std::slice::from_ref(&ojdbc)), format!("exit Some(0)\n--- out\n{}\n--- errors\n", without.join("\n")), "without orai18n.jar");
    let with = [
        "0 Typ=1 Len=2: 81,e0 getBytes E28992 getCHAR E28992",
        "1 Typ=1 Len=2: 81,e0 getBytes E28992 getCHAR E28992",
        "2 Typ=1 Len=2: fa,5c getBytes E7BA8A getCHAR E7BA8A",
        "3 Typ=1 Len=2: 81,e0 getBytes E28992 getCHAR E28992",
    ];
    assert_eq!(run(&[ojdbc.clone(), jdbc::orai18n()]), format!("exit Some(0)\n--- out\n{}\n--- errors\n", with.join("\n")), "with orai18n.jar");
    let _ = fs::remove_dir_all(&work);
}

/// What the JDBC thin driver gets for the bytes of a VARCHAR2 column at the database in
/// JA16SJIS: the database converts them to UTF-8, as JA16SJIS is none of the "selected character
/// sets" (Database Globalization Support Guide 19, "Data Conversion for Thin Drivers", Table 7-6,
/// GUID-B53EF51C), so getString has the characters of the server's conversion, measured with
/// Oracle AI Database Free 23.26.4 and the ojdbc11 of [`jdbc::OJDBC_URL`], with orai18n.jar and
/// without it alike.
#[test]
#[ignore = "needs an Oracle database in JA16SJIS: set COBALTITE_ORACLE_JA16SJIS, see tools/oracle-db.sh"]
fn jdbc_gets_what_the_server_converts_guid_b53ef51c() {
    let Ok(at) = std::env::var("COBALTITE_ORACLE_JA16SJIS") else {
        eprintln!("Skipped: no database in JA16SJIS (COBALTITE_ORACLE_JA16SJIS), see tools/oracle-db.sh");
        return;
    };
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("oracle-sjis-server-{}", std::process::id()));
    fs::create_dir_all(&work).unwrap();
    let codes = ["8160", "815F", "817C", "8191", "8192", "81CA", "F040", "F9FC", "8540", "81AD", "EAA7", "4182", "82", "8220", "418241", "8790", "ED40"];
    let probe = format!(
        r#"import java.sql.*;

public class SjisServer {{
    public static void main(String[] a) throws Exception {{
        String[] codes = {{{}}};
        Connection c = DriverManager.getConnection("jdbc:oracle:thin:@" + a[0], a[1], a[2]);
        try (Statement s = c.createStatement()) {{
            try {{ s.execute("DROP TABLE CBL_SJIS_SERVER"); }} catch (SQLException e) {{ }}
            s.execute("CREATE TABLE CBL_SJIS_SERVER (K NUMBER, V VARCHAR2(20))");
            for (int k = 0; k < codes.length; k++) {{
                s.execute("INSERT INTO CBL_SJIS_SERVER VALUES (" + k + ", UTL_RAW.CAST_TO_VARCHAR2(HEXTORAW('" + codes[k] + "')))");
            }}
        }}
        try (Statement s = c.createStatement(); ResultSet r = s.executeQuery("SELECT K, RAWTOHEX(UTL_RAW.CAST_TO_RAW(V)), V FROM CBL_SJIS_SERVER ORDER BY K")) {{
            while (r.next()) {{
                StringBuilder b = new StringBuilder(r.getString(2) + " ->");
                String v = r.getString(3);
                if (v == null) b.append(" null"); else v.codePoints().forEach(p -> b.append(String.format(" U+%04X", p)));
                System.out.println(b);
            }}
        }}
        try (Statement s = c.createStatement()) {{
            s.execute("DROP TABLE CBL_SJIS_SERVER");
        }}
        c.close();
    }}
}}
"#,
        codes.iter().map(|c| format!("\"{c}\"")).collect::<Vec<_>>().join(", ")
    );
    fs::write(work.join("SjisServer.java"), probe).unwrap();
    let ojdbc = jdbc::ojdbc();
    let made = Command::new("javac").args(["-encoding", "UTF-8", "-nowarn", "-cp"]).arg(&ojdbc).arg("-d").arg(&work).arg(work.join("SjisServer.java")).output().expect("javac has to be on the PATH");
    assert!(made.status.success(), "{}", shown(&made));
    let run = |jars: &[PathBuf]| {
        let mut classpath = work.display().to_string();
        for jar in jars {
            classpath = format!("{classpath}{}{}", jdbc::SEPARATOR, jar.display());
        }
        shown(&Command::new("java").arg("-cp").arg(&classpath).args(["SjisServer", &at, "COBALTITE", "COBALTITE"]).output().unwrap())
    };
    // Each code of Shift-JIS which is a character gets that character, as UTL_I18N gives it
    // (`sql/nls.rs`); bytes which are none U+FFFD, a lone byte for itself and the code of no
    // character, X'8220' too, for both bytes; X'EAA7' a character which is no mapping; and a first
    // byte at the end of the text is dropped, X'82' alone giving NULL.
    let measured = [
        "8160 -> U+301C",
        "815F -> U+FF3C",
        "817C -> U+FF0D",
        "8191 -> U+FFE0",
        "8192 -> U+FFE1",
        "81CA -> U+FFE2",
        "F040 -> U+E000",
        "F9FC -> U+E757",
        "8540 -> U+FFFD U+0040",
        "81AD -> U+FFFD",
        "EAA7 -> U+4953",
        "4182 -> U+0041",
        "82 -> null",
        "8220 -> U+FFFD",
        "418241 -> U+0041 U+FFFD",
        "8790 -> U+2252",
        "ED40 -> U+7E8A",
    ];
    let expected = format!("exit Some(0)\n--- out\n{}\n--- errors\n", measured.join("\n"));
    assert_eq!(run(std::slice::from_ref(&ojdbc)), expected, "without orai18n.jar");
    assert_eq!(run(&[ojdbc.clone(), jdbc::orai18n()]), expected, "with orai18n.jar");
    let _ = fs::remove_dir_all(&work);
}

/// Where a JDBC program can get the bytes of CHAR data at the database in JA16SJIS, which the
/// thin driver gets converted to UTF-8 (`jdbc_gets_what_the_server_converts_guid_b53ef51c`), so
/// that X'4182' comes as A and X'82' as NULL (T0334). Measured with Oracle AI Database Free
/// 23.26.4 and the ojdbc11 of [`jdbc::OJDBC_URL`], without and with orai18n.jar, by the probe
/// `tests/jdbc/SjisRaw.java`:
///
/// - Not from the driver: getBytes, getBinaryStream, getAsciiStream and defineColumnType to
///   VARBINARY, BINARY or RAW give the server's conversion (JDBC Developer's Guide 19, 21.2.3
///   "About Defining Column Types", Table 21-1, GUID-4E1011BD, defines CHAR and VARCHAR2 as CHAR
///   or VARCHAR only). Of the properties of OracleConnection with CHAR, NLS or CONVER in their
///   names none is the character set of the client; the one not in the documentation,
///   JDBCDriverCharSetId, needs orai18n.jar and changes nothing.
/// - From the server: UTL_RAW.CAST_TO_RAW, which leaves "the data itself ... not modified in any
///   way" (PL/SQL Packages and Types Reference 19, UTL_RAW, "CAST_TO_RAW Function",
///   GUID-E837A246), gives the stored bytes of every code, X'8790' and X'ED40' too, and a CHAR
///   with its blanks; so do UTL_I18N.STRING_TO_RAW and DUMP (SQL Language Reference 19, DUMP,
///   GUID-A05793C9). A RAW has at most 2000 bytes in SQL, so CAST_TO_RAW of more is ORA-06502;
///   SUBSTRB, which counts bytes (SQL Language Reference 19, SUBSTR, GUID-C8A20B57), makes the
///   half of a character at its ends a blank; DUMP with a start and a length
///   takes bytes, but its text ends silently at 3996 characters, so some 1300 bytes at a time.
/// - A query whose columns are not known can be wrapped in a WITH whose column aliases name its
///   columns (SQL Language Reference 19, SELECT, subquery_factoring_clause, GUID-CFA006CA), each
///   CHAR and VARCHAR2 of them through CAST_TO_RAW, as getMetaData describes them before the
///   query runs: with two columns of one name, ORDER BY (whose order the rows keep), a WITH of its
///   own, UNION ALL, `SELECT *`, FETCH FIRST and bind variables; FOR UPDATE has to follow the
///   outer query (ORA-00907 inside).
/// - RETURNING with CAST_TO_RAW, and CAST_TO_RAW in a block, give the bytes; an OUT bind of a
///   VARCHAR2 as VARBINARY is converted from hexadecimal (ORA-06502). Bytes sent by setBytes to
///   UTL_RAW.CAST_TO_VARCHAR2 are stored as they are, X'8790', X'4182' and X'82' alike.
#[test]
#[ignore = "needs an Oracle database in JA16SJIS: set COBALTITE_ORACLE_JA16SJIS, see tools/oracle-db.sh"]
fn jdbc_gets_the_stored_bytes_from_the_server_only_guid_e837a246() {
    let Ok(at) = std::env::var("COBALTITE_ORACLE_JA16SJIS") else {
        eprintln!("Skipped: no database in JA16SJIS (COBALTITE_ORACLE_JA16SJIS), see tools/oracle-db.sh");
        return;
    };
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("oracle-sjis-raw-{}", std::process::id()));
    fs::create_dir_all(&work).unwrap();
    fs::write(work.join("SjisRaw.java"), include_str!("jdbc/SjisRaw.java")).unwrap();
    let ojdbc = jdbc::ojdbc();
    let made = Command::new("javac").args(["-encoding", "UTF-8", "-nowarn", "-cp"]).arg(&ojdbc).arg("-d").arg(&work).arg(work.join("SjisRaw.java")).output().expect("javac has to be on the PATH");
    assert!(made.status.success(), "{}", shown(&made));
    let run = |jars: &[PathBuf]| {
        let mut classpath = work.display().to_string();
        for jar in jars {
            classpath = format!("{classpath}{}{}", jdbc::SEPARATOR, jar.display());
        }
        shown(&Command::new("java").arg("-cp").arg(&classpath).args(["SjisRaw", &at, "COBALTITE", "COBALTITE"]).output().unwrap())
    };
    let measured = |property: &str| {
        let lines = [
            // The driver.
            "4182 getBytes: 41",
            "4182 define VARBINARY: 41",
            "4182 define BINARY: 41",
            "4182 define RAW: 41",
            "4182 getBinaryStream: 41",
            "4182 getAsciiStream: 41",
            "82 getBytes: null",
            "82 define VARBINARY: null",
            "82 define BINARY: null",
            "82 define RAW: null",
            "82 getBinaryStream: null",
            "82 getAsciiStream: null",
            "properties: [JDBCDriverCharSetId, defaultNChar, mapStringParameterToCHAR, oracle.jdbc.convertNcharLiterals, oracle.jdbc.strictASCIIConversion]",
            property,
            // The server.
            "4182 CAST_TO_RAW: 4182",
            "4182 CHAR(4) CAST_TO_RAW: 41822020",
            "4182 STRING_TO_RAW: 4182",
            "4182 DUMP: Typ=1 Len=2: 41,82",
            "82 CAST_TO_RAW: 82",
            "82 CHAR(4) CAST_TO_RAW: 82202020",
            "82 STRING_TO_RAW: 82",
            "82 DUMP: Typ=1 Len=1: 82",
            "418241 CAST_TO_RAW: 418241",
            "418241 CHAR(4) CAST_TO_RAW: 41824120",
            "418241 STRING_TO_RAW: 418241",
            "418241 DUMP: Typ=1 Len=3: 41,82,41",
            "8220 CAST_TO_RAW: 8220",
            "8220 CHAR(4) CAST_TO_RAW: 82202020",
            "8220 STRING_TO_RAW: 8220",
            "8220 DUMP: Typ=1 Len=2: 82,20",
            "8790 CAST_TO_RAW: 8790",
            "8790 CHAR(4) CAST_TO_RAW: 87902020",
            "8790 STRING_TO_RAW: 8790",
            "8790 DUMP: Typ=1 Len=2: 87,90",
            "ED40 CAST_TO_RAW: ED40",
            "ED40 CHAR(4) CAST_TO_RAW: ED402020",
            "ED40 STRING_TO_RAW: ED40",
            "ED40 DUMP: Typ=1 Len=2: ed,40",
            "NULL CAST_TO_RAW: null",
            "NUMBER CAST_TO_RAW: 31322E35",
            // More than 2000 bytes.
            "2002 LENGTHB: 2002",
            "2002 CAST_TO_RAW: ORA-06502 PL/SQL: value or conversion error: raw variable length too long",
            "2002 UTL_RAW.SUBSTR: ORA-06502 PL/SQL: value or conversion error: raw variable length too long",
            "2002 SUBSTRB to 2000: 4120",
            "2002 SUBSTRB from 2001: 2042",
            "2002 DUMP 1999 4: Typ=1 Len=2002: 41,87,90,42",
            "2002 DUMP 2002 1000: Typ=1 Len=2002: 42",
            "2002 DUMP 2003 1000: null",
            "4000 getBytes: 3999 bytes ..41414141",
            "4000 DUMP 3999 1000: Typ=1 Len=4000: 41,82",
            "4000 DUMP 1 1300 length: 3915",
            "4000 DUMP 1 1400 length: 3996",
            // A query wrapped in a WITH with column aliases.
            "WITH 0: 4182 4182 0;",
            "WITH 1: 418241;82;4182;",
            "WITH 2: 82;",
            "WITH 3: 4182;82;",
            "WITH 4: 4 8790 87902020;",
            "WITH 5: 4182;82;",
            "WITH 6: ORA-00907 missing right parenthesis",
            "WITH 7: 4182;",
            "described: NUMBER(0) VARCHAR2(4000) CHAR(4)",
            "WITH bound: 82 1",
            // Blocks, RETURNING, and bytes sent.
            "block CAST_TO_RAW: 4182",
            "block VARCHAR2 as VARBINARY: ORA-06502 PL/SQL: value or conversion error: hex to raw conversion error",
            "RETURNING CAST_TO_RAW: 82",
            "sent CAST_TO_VARCHAR2: 8790 4182 82",
        ];
        format!("exit Some(0)\n--- out\n{}\n--- errors\n", lines.join("\n"))
    };
    assert_eq!(run(std::slice::from_ref(&ojdbc)), measured("JDBCDriverCharSetId 832: ORA-17056 Non-supported character set (add orai18n.jar in the classpath): JA16SJIS"), "without orai18n.jar");
    assert_eq!(run(&[ojdbc.clone(), jdbc::orai18n()]), measured("JDBCDriverCharSetId 832: 41"), "with orai18n.jar");
    let _ = fs::remove_dir_all(&work);
}

/// `tests/oracle-sjis/block-two.cbl` with the interpreter of PL/SQL beside the database
/// (`plsql = "interpreter"`), which has the characters of host variables: it refuses the block, as
/// X'8790' would be stored as X'81E0' (GUID-372A5104), and names the first host variable which
/// would change, FIRST-TXT, as Java does (`block-two.java.out`; T0292), not the second.
#[test]
#[ignore = "needs an Oracle database in JA16SJIS: set COBALTITE_ORACLE_JA16SJIS, see tools/oracle-db.sh"]
fn block_with_the_interpreter_names_the_first_host_variable() {
    let Ok(at) = std::env::var("COBALTITE_ORACLE_JA16SJIS") else {
        eprintln!("Skipped: no database in JA16SJIS (COBALTITE_ORACLE_JA16SJIS), see tools/oracle-db.sh");
        return;
    };
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("oracle-sjis-plsql-{}", std::process::id()));
    fs::create_dir_all(&work).unwrap();
    let database = work.join("database.toml");
    fs::write(&database, format!("format = 1\nenvironment = {{ NLS_LANG = \"{NLS_LANG}\" }}\n\n[database]\nkind = \"oracle:23\"\nconnect = \"{at}\"\nplsql = \"interpreter\"\n")).unwrap();
    let _shared = shared();
    let source = Path::new(PROGRAMS).join("block-two.cbl");
    let ran = Command::new(env!("CARGO_BIN_EXE_cobaltite")).arg("run").arg("--input").arg(&database).args(args("block-two")).arg(&source).current_dir(&work).output().unwrap();
    let e = expected("block-two", "java.out");
    assert!(differs("block-two", "run with the interpreter", &ran, &e).is_none(), "{}", shown(&ran));
    assert!(!String::from_utf8_lossy(&ran.stderr).contains("SECOND-TXT"), "{}", shown(&ran));
    let _ = fs::remove_dir_all(&work);
}

/// The interpreter of PL/SQL beside the database in JA16SJIS (`plsql = "interpreter"`), with a
/// block which gives a CHARF host variable a value (T0391). The database binds it as a CHAR of the
/// bytes of the item (Pro*COBOL Programmer's Guide 19c, 4.1.2.2 GUID-C6E97CC3; T0387), and the
/// interpreter counts the bytes of a CHAR in the database character set (PL/SQL Language Reference
/// 23, 3-1 and 4-23; T0455):
/// - NLS_LANG in JA16SJIS, the set of the database: the sets are the same, so no USQ051, and the
///   interpreter runs the block as the database does, at every level: U+30A2 of UNISTR in a PIC
///   X(4) is X'8341' and two blanks, three characters (T0391 refused it before T0455);
/// - NLS_LANG in AL32UTF8 at this database: the sets differ, so USQ051 refuses before the block by
///   default, and with `measured` the interpreter, naming the database in JA16SJIS.
/// A block which only reads the variable runs with the interpreter.
#[test]
#[ignore = "needs an Oracle database in JA16SJIS: set COBALTITE_ORACLE_JA16SJIS, see tools/oracle-db.sh"]
fn a_charf_given_a_value_with_the_interpreter_at_this_database_t0391() {
    let Ok(at) = std::env::var("COBALTITE_ORACLE_JA16SJIS") else {
        eprintln!("Skipped: no database in JA16SJIS (COBALTITE_ORACLE_JA16SJIS), see tools/oracle-db.sh");
        return;
    };
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("oracle-sjis-t0391-{}", std::process::id()));
    fs::create_dir_all(&work).unwrap();
    let source = work.join("t0391.cbl");
    let lines = [
        "IDENTIFICATION DIVISION.",
        "PROGRAM-ID. T0391SJ.",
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
        "01 NM PIC X(4) VALUE \"AB\".",
        "01 L1 PIC 9 VALUE 0.",
        "PROCEDURE DIVISION.",
        "    EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.",
        "    EXEC SQL EXECUTE BEGIN :L1 := LENGTH(:NM); END; END-EXEC.",
        "    DISPLAY \"READ \" L1.",
        "    EXEC SQL EXECUTE BEGIN :NM := 'Q'; NULL; NULL; END;",
        "    END-EXEC.",
        "    DISPLAY \"GIVEN [\" NM \"]\".",
        "    EXEC SQL EXECUTE BEGIN :NM := UNISTR('\\30A2');",
        "    :L1 := LENGTH(:NM); END;",
        "    END-EXEC.",
        "    DISPLAY \"KANA [\" NM \"] \" L1.",
        "    EXEC SQL COMMIT WORK RELEASE END-EXEC.",
        "    STOP RUN.",
    ];
    fs::write(&source, lines.map(|l| format!("       {l}\n")).concat()).unwrap();
    let _shared = shared();
    let run = |nls_lang: &str, interpreter: bool, level: Option<&str>| {
        let database = work.join("database.toml");
        let plsql = if interpreter { "plsql = \"interpreter\"\n" } else { "" };
        fs::write(&database, format!("format = 1\nenvironment = {{ NLS_LANG = \"{nls_lang}\" }}\n\n[database]\nkind = \"oracle:23\"\nconnect = \"{at}\"\n{plsql}")).unwrap();
        let mut c = Command::new(env!("CARGO_BIN_EXE_cobaltite"));
        c.args(["run", "--dialect", "ibm", "--sql", "oracle"]);
        if let Some(level) = level {
            c.args(["--unspecified", level]);
        }
        c.arg("--input").arg(&database).arg(&source).current_dir(&work).output().unwrap()
    };
    let out = |o: &Output| (String::from_utf8_lossy(&o.stdout).into_owned(), String::from_utf8_lossy(&o.stderr).into_owned());
    // The database, in the set of NLS_LANG: a CHAR of the 4 bytes, and the interpreter the same.
    let given: &[u8] = b"READ 4\nGIVEN [Q   ]\nKANA [\x83\x41  ] 3\n";
    let ran = run(NLS_LANG, false, None);
    assert_eq!(ran.stdout, given, "{}", shown(&ran));
    assert_eq!(ran.status.code(), Some(0), "{}", shown(&ran));
    for level in [None, Some("USQ051=measured")] {
        let ran = run(NLS_LANG, true, level);
        assert_eq!(ran.stdout, given, "{level:?}: {}", shown(&ran));
        assert_eq!(ran.status.code(), Some(0), "{level:?}: {}", shown(&ran));
    }
    let utf8 = "AMERICAN_AMERICA.AL32UTF8";
    let refused = run(utf8, true, None);
    let (o, e) = out(&refused);
    assert_eq!(o, "READ 4\n", "{}", shown(&refused));
    assert!(e.contains("with NLS_LANG in another character set than the database") && e.contains("USQ051"), "{}", shown(&refused));
    let refused = run(utf8, true, Some("USQ051=measured"));
    let (o, e) = out(&refused);
    assert_eq!(o, "READ 4\n", "{}", shown(&refused));
    assert!(e.contains("with NLS_LANG in AL32UTF8 and a database in JA16SJIS"), "{}", shown(&refused));
    let _ = fs::remove_dir_all(&work);
}

/// `invalid-4182`, `invalid-82` and `invalid-8220` with the interpreter of PL/SQL beside the
/// database, which has the characters of host variables: Cobaltite reads X'4182' as A, as Oracle
/// converts a first byte of JA16SJIS at the end of a text (tests/oracle `sjisend`, T0335), and
/// refuses it, as the database in the character set of NLS_LANG keeps X'4182' while A would be
/// stored as X'41' (GUID-372A5104); X'82' alone, which Oracle makes NULL, is refused as well.
/// Before, the fetch of the row which SQL put in gives ORA-29275, as the database gives the
/// interpreter characters. In `invalid-8220` that row has X'8220', which the database gives the
/// interpreter as one U+FFFD, so that its bytes are not known and that fetch is refused
/// (GUID-372A5104), before the send of X'8220' from PIC X(2), which loses its blank first
/// (PICX=VARCHAR2, 14-25, T0342); that send is in `blanks_go_before_the_characters_are_read_14_25`
/// (cobaltite-interp).
#[test]
#[ignore = "needs an Oracle database in JA16SJIS: set COBALTITE_ORACLE_JA16SJIS, see tools/oracle-db.sh"]
fn a_first_byte_at_the_end_with_the_interpreter_t0335() {
    let Ok(at) = std::env::var("COBALTITE_ORACLE_JA16SJIS") else {
        eprintln!("Skipped: no database in JA16SJIS (COBALTITE_ORACLE_JA16SJIS), see tools/oracle-db.sh");
        return;
    };
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("oracle-sjis-end-{}", std::process::id()));
    fs::create_dir_all(&work).unwrap();
    let database = work.join("database.toml");
    fs::write(&database, format!("format = 1\nenvironment = {{ NLS_LANG = \"{NLS_LANG}\" }}\n\n[database]\nkind = \"oracle:23\"\nconnect = \"{at}\"\nplsql = \"interpreter\"\n")).unwrap();
    let _shared = shared();
    let fetched = "SQLCODE   -29275\nFETCHED 20202020\n";
    for (name, why, out_ends) in [
        ("invalid-4182", "not supported: the bytes X'4182' in TXT, which JA16SJIS reads as U+0041, which Cobaltite sends, and which the database stores as X'41'", fetched),
        ("invalid-82", "TXT has a text which is not of JA16SJIS, the character set of NLS_LANG: the byte X'82' is a first byte of a character alone, which Oracle converts to no character, so that the text is NULL", fetched),
        ("invalid-8220", "not supported: what the database has for :BACK: bytes which are no character of it, which Cobaltite gets as U+FFFD, so that the bytes are not known", "STORED 1 8220    \n"),
    ] {
        let source = Path::new(PROGRAMS).join(format!("{name}.cbl"));
        let ran = Command::new(env!("CARGO_BIN_EXE_cobaltite")).arg("run").arg("--input").arg(&database).args(args(name)).arg(&source).current_dir(&work).output().unwrap();
        let out = String::from_utf8_lossy(&ran.stdout);
        assert!(!ran.status.success() && String::from_utf8_lossy(&ran.stderr).contains(why), "{name}: {}", shown(&ran));
        assert!(out.ends_with(out_ends), "{name}: {}", shown(&ran));
    }
    let _ = fs::remove_dir_all(&work);
}

/// A first byte of JA16SJIS before the blanks which a CHARF `PIC X` sends (Pro*COBOL Programmer's
/// Guide 10.2, 4-23, 14-25), with the interpreter of PL/SQL beside the database in JA16SJIS:
/// Cobaltite reads X'8220' of X'41822020' as one U+FFFD, as Oracle converts it at a database of
/// another set (tests/oracle `sjiscut`, T0453), but this database keeps the bytes (GUID-372A5104),
/// while U+FFFD would be stored as X'8148'. So the statement is refused before it is sent
/// (`as_they_are` of sql.rs), with what the bytes would become; nothing is displayed after it.
#[test]
#[ignore = "needs an Oracle database in JA16SJIS: set COBALTITE_ORACLE_JA16SJIS, see tools/oracle-db.sh"]
fn a_first_byte_before_sent_blanks_with_the_interpreter_t0453() {
    let Ok(at) = std::env::var("COBALTITE_ORACLE_JA16SJIS") else {
        eprintln!("Skipped: no database in JA16SJIS (COBALTITE_ORACLE_JA16SJIS), see tools/oracle-db.sh");
        return;
    };
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("oracle-sjis-t0453-{}", std::process::id()));
    fs::create_dir_all(&work).unwrap();
    let database = work.join("database.toml");
    fs::write(&database, format!("format = 1\nenvironment = {{ NLS_LANG = \"{NLS_LANG}\" }}\n\n[database]\nkind = \"oracle:23\"\nconnect = \"{at}\"\nplsql = \"interpreter\"\n")).unwrap();
    let lines = [
        "IDENTIFICATION DIVISION.",
        "PROGRAM-ID. SJIST453.",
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
        "01 H4 PIC X(4).",
        "PROCEDURE DIVISION.",
        "    EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.",
        "    DISPLAY \"CONNECTED\".",
        "    MOVE X\"41822020\" TO H4.",
        "    EXEC SQL INSERT INTO CBL_SJIS_T0453 VALUES (:H4) END-EXEC.",
        "    DISPLAY \"SENT\".",
        "    STOP RUN.",
    ];
    let source = work.join("sjist453.cbl");
    fs::write(&source, lines.iter().map(|l| format!("       {l}\n")).collect::<String>()).unwrap();
    let ran = Command::new(env!("CARGO_BIN_EXE_cobaltite")).arg("run").arg("--input").arg(&database).args(["--dialect", "ibm", "--sql", "oracle"]).arg(&source).current_dir(&work).output().unwrap();
    let why = "not supported: the bytes X'8220' in H4, which JA16SJIS reads as U+FFFD, which Cobaltite sends, and which the database stores as X'8148'";
    assert!(!ran.status.success() && String::from_utf8_lossy(&ran.stderr).contains(why), "{}", shown(&ran));
    assert_eq!(String::from_utf8_lossy(&ran.stdout), "CONNECTED\n", "{}", shown(&ran));
    let _ = fs::remove_dir_all(&work);
}
