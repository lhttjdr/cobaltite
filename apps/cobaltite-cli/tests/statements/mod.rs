//! The cases of `design/cases/procobol-statements.tsv`: each has its program `tests/oracle-statements/<id>.cbl`, with
//! `<id>.out`, what the page has it display, or `<id>.why`, a text of the message with which it is refused before
//! anything runs. `<id>.args` has its options (`{dir}` is the folder), and `<id>-after.cbl` runs after it, in the same
//! way, and shows what it left in the database, also where it was refused at the database. `<id>.err` is a text of the message of a refusal or of a warning,
//! and `<id>.quiet` has the ways which do not give that warning.

use std::fs;
use std::path::Path;

pub const PROGRAMS: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/oracle-statements");
const TABLE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../design/cases/procobol-statements.tsv");
const HEADER: &str = "id\tsituation\texpected\tsource\trun\tcompiled\tjava\ttest\tstate";

// `tests/oracle.rs` does not read the texts, the test without a database does not run the ways.
#[allow(dead_code)]
pub struct Case {
    pub id: String,
    pub situation: String,
    pub expected: String,
    pub source: String,
    /// `run`, `compiled` and `java`: `yes` where it is executed, `no` where it is refused with `<id>.err`.
    pub ways: [bool; 3],
    pub test: String,
    pub state: String,
}

/// The rows of the table whose programs the two tests here run, `statements_of_pro_cobol` and `programs_which_are_refused`; the others name a
/// test of another file, which `design_cases` looks for, and have no program in the folder. All of them, or those whose id, without its hyphen, starts with COBALTITE_STATEMENTS.
pub fn cases() -> Vec<Case> {
    let text = fs::read_to_string(TABLE).unwrap();
    let mut lines = text.lines();
    assert_eq!(lines.next(), Some(HEADER));
    let only = std::env::var("COBALTITE_STATEMENTS").unwrap_or_default();
    lines
        .map(|line| {
            let f: Vec<&str> = line.split('\t').collect();
            assert_eq!(f.len(), 9, "{line}");
            f
        })
        .filter(|f| ["::statements_of_pro_cobol", "::programs_which_are_refused"].iter().any(|t| f[7].contains(t)) || file(&f[0].replace('-', ""), "cbl").is_some())
        .map(|f| {
            let way = |i: usize| match f[i] {
                "yes" => true,
                "no" => false,
                other => panic!("{}: {other} is neither yes nor no", f[0]),
            };
            // The files and programs have the id without its hyphen. A refused row which ends at the database has `.err`: it is
            // refused in all three ways, and `yes` tells that the test runs them.
            let id = f[0].replace('-', "");
            let refused = f[8] == "refused" && file(&id, "err").is_some();
            let way = |i: usize| way(i) && !refused;
            Case { id, situation: f[1].into(), expected: f[2].into(), source: f[3].into(), ways: [way(4), way(5), way(6)], test: f[7].into(), state: f[8].into() }
        })
        .filter(|c| c.id.starts_with(&only))
        .collect()
}

/// The file `<name>.<extension>` of a case, if it is there.
pub fn file(name: &str, extension: &str) -> Option<String> {
    fs::read_to_string(Path::new(PROGRAMS).join(format!("{name}.{extension}"))).ok()
}

/// The options of a case, without the dialect: all have the SQLCA by EXEC SQL INCLUDE.
pub fn options(id: &str) -> Vec<String> {
    std::iter::once("--preprocess".to_string()).chain(file(id, "args").unwrap_or_default().split_whitespace().map(|a| a.replace("{dir}", PROGRAMS))).collect()
}
