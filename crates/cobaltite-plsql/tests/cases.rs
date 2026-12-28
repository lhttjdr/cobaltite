//! The cases of tests/cases/*.toml, run by the interpreter without a database. Oracle Database
//! runs the same cases (cobaltite-description, tests/plsql_oracle.rs, with the feature `oracle`).

use std::fs;
use std::path::Path;
use std::sync::Arc;

use cobaltite_plsql::cases::{check, read};
use cobaltite_plsql::{run, Bind, BindKind, DatabaseCharset, Failed, NoSql, Options, Session};

#[test]
fn cases() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/cases");
    let mut files: Vec<_> = fs::read_dir(&folder).unwrap().flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|e| e == "toml")).collect();
    files.sort();
    assert!(!files.is_empty());
    let mut wrong = Vec::new();
    let mut count = 0;
    for file in &files {
        let cases = read(&fs::read_to_string(file).unwrap().replace("\r\n", "\n")).unwrap_or_else(|e| panic!("{}: {e}", file.display()));
        for case in cases {
            // Those run with Oracle Database (cobaltite-description, the feature `oracle`).
            if case.database {
                continue;
            }
            count += 1;
            let mut binds = case.binds.clone();
            let result = run(&case.block, &mut binds, &mut NoSql, &mut Session::default(), &Options::default());
            if let Err(why) = check(&case, &result, &binds) {
                wrong.push(format!("{} / {} ({}): {why}", file.file_name().unwrap().to_string_lossy(), case.name, case.manual));
            }
        }
    }
    assert!(wrong.is_empty(), "{} of {count} cases are wrong:\n{}", wrong.len(), wrong.join("\n\n"));
}

/// LENGTHB and INSTRB of a CLOB in a database character set other than AL32UTF8 and JA16SJIS
/// (US7ASCII here) are refused as not measured; in those two they are ORA-22998.
#[test]
fn lengthb_and_instrb_of_a_clob_in_us7ascii_are_refused() {
    let set = DatabaseCharset::new("US7ASCII", Arc::new(|s: &str| -> Result<Vec<u8>, char> { Ok(s.as_bytes().to_vec()) }));
    let options = Options { charset: Some(set), ..Options::default() };
    for block in [
        "DECLARE C CLOB := 'ab'; BEGIN :1 := LENGTHB(C); END;",
        "DECLARE C CLOB := 'ab'; BEGIN :1 := INSTRB(C, 'a'); END;",
        "DECLARE C CLOB := 'ab'; BEGIN :1 := SUBSTRB(C, 1); END;",
    ] {
        let mut binds = vec![Bind { value: None, kind: BindKind::Text }];
        let result = run(block, &mut binds, &mut NoSql, &mut Session::default(), &options);
        match result {
            Err(Failed::Refused(why)) => assert!(why.contains("which was not measured"), "{why}"),
            other => panic!("{block}: {other:?}"),
        }
    }
}
