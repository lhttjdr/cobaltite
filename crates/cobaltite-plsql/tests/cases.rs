//! The cases of tests/cases/*.toml, run by the interpreter without a database. Oracle Database
//! runs the same cases (cobaltite-description, tests/plsql_oracle.rs, with the feature `oracle`).

use std::fs;
use std::path::Path;

use cobaltite_plsql::cases::{check, read};
use cobaltite_plsql::{run, NoSql, Options, Session};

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
