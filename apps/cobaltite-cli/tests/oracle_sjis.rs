//! Pro*COBOL with an Oracle Database in JA16SJIS, and NLS_LANG in JA16SJIS too: what happens to
//! codes of Shift-JIS which JA16SJIS reads as the same character, X'8790' and X'81E0' (U+2252),
//! X'ED40' and X'FA5C' (U+7E8A), from host variables into the database and back
//! (`tests/oracle-sjis`). With NLS_LANG in the character set of the database Oracle converts
//! nothing and keeps the bytes as they are (Database Globalization Support Guide 19, "Should the
//! NLS_LANG Setting Match the Database Character Set?", GUID-372A5104), and Pro*COBOL gives host
//! variables the bytes of that set (Pro*COBOL Programmer's Guide 12.2, 4.9, 4-31).
//!
//! Each program `<name>.cbl` does with `run` and compiled what `<name>.out` has: the lines it
//! displays, and after a line `--- refused` the texts which its message has, if it is refused.
//! Where the runtime takes characters rather than bytes it cannot keep such bytes, and refuses;
//! where it passes the bytes as they are, `<name>.out` has the lines up to `FETCHED X'....'`
//! and no `--- refused`, so that each case changes in that file alone.
//!
//! The database is that of COBALTITE_ORACLE_JA16SJIS, such as `//localhost:1522/FREEPDB1`, with
//! the user COBALTITE and the password COBALTITE, as `COBALTITE_ORACLE_CHARSET=JA16SJIS
//! tools/oracle-db.sh` makes it (from oracle/docker-images, as gvenzl/oracle-free has AL32UTF8
//! only). Without it the test is ignored, and with `--include-ignored` it says it is skipped. It
//! needs the cargo feature `oracle`, and for compiling also clang, as `tests/native` tells.

#![cfg(feature = "oracle")]

mod native;

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const PROGRAMS: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/oracle-sjis");

/// The client in JA16SJIS, the character set of the database.
const NLS_LANG: &str = "JAPANESE_JAPAN.JA16SJIS";

fn shown(o: &Output) -> String {
    format!("exit {:?}\n--- out\n{}--- errors\n{}", o.status.code(), String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr))
}

/// What `<name>.out` says: the lines the program displays, and the texts of its refusal if it
/// is refused.
struct Expected {
    out: String,
    refused: Option<Vec<String>>,
}

fn expected(name: &str) -> Expected {
    let text = fs::read_to_string(Path::new(PROGRAMS).join(format!("{name}.out"))).unwrap().replace("\r\n", "\n");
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
    let database = work.join("database.toml");
    fs::write(&database, format!("format = 1\nenvironment = {{ NLS_LANG = \"{NLS_LANG}\" }}\n\n[database]\nkind = \"oracle:23\"\nconnect = \"{at}\"\n")).unwrap();
    let mut names: Vec<String> = fs::read_dir(PROGRAMS).unwrap().flatten().filter_map(|e| e.file_name().to_str()?.strip_suffix(".cbl").map(String::from)).collect();
    names.sort();
    assert_eq!(names.len(), 6, "the programs of tests/oracle-sjis: {names:?}");
    let mut wrong = Vec::new();
    for name in &names {
        let e = expected(name);
        let source = Path::new(PROGRAMS).join(format!("{name}.cbl"));
        let dialect = ["--dialect", "ibm", "--sql", "oracle"];
        let ran = Command::new(env!("CARGO_BIN_EXE_cobaltite")).arg("run").arg("--input").arg(&database).args(dialect).arg(&source).current_dir(&work).output().unwrap();
        wrong.extend(differs(name, "run", &ran, &e));
        let program = work.join(name);
        let compiled = Command::new(env!("CARGO_BIN_EXE_cobaltite")).arg("compile").args(options).args(dialect).arg(&source).arg("-o").arg(&program).output().unwrap();
        if !compiled.status.success() {
            wrong.push(format!("{name}: not compiled\n{}", shown(&compiled)));
            continue;
        }
        let executed = Command::new(&program).env("COBALTITE_INPUT", &database).current_dir(&work).output().unwrap();
        wrong.extend(differs(name, "compiled", &executed, &e));
    }
    assert!(wrong.is_empty(), "{} of {} runs differ from what they should do:\n{}", wrong.len(), 2 * names.len(), wrong.join("\n\n"));
    fs::remove_dir_all(&work).unwrap();
}
