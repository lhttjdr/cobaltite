//! `COBALTITE_CASES=<id>,…` runs only these cases of a table, `NUM-024,NUM-199`: for work on a few of them. The id is that of the row in
//! `design/cases` or of the program, in capitals or not, with the hyphen before its number or without; `IXF-012` is also `IXF-012a`, and `MLT-009` also
//! `mlt-009-lower`.
//!
//! One list can go to several tables: each runs the cases which it has. A selected run says `n of m cases`, and names the ids which are
//! of other tables, also when it has none of them. An id which no table has is an error, and so is a selection in the full test
//! (`COBALTITE_GOLDEN=full`). The checks which compare a table with its programs look at the selected cases only.
#![allow(dead_code, reason = "Not every test which has a table has all of its checks.")]

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

/// The ids given; none for all cases.
#[derive(Debug)]
pub struct Selection(Option<Vec<String>>);

impl Selection {
    /// What the environment says.
    pub fn given() -> Selection {
        let value = |name: &str| std::env::var_os(name).map(|v| v.to_string_lossy().into_owned());
        Selection::of(value("COBALTITE_CASES").as_deref(), value("COBALTITE_GOLDEN").as_deref()).unwrap_or_else(|why| panic!("{why}"))
    }

    fn of(cases: Option<&str>, golden: Option<&str>) -> Result<Selection, String> {
        let Some(cases) = cases else { return Ok(Selection(None)) };
        if golden == Some("full") {
            return Err(format!("COBALTITE_CASES={cases} with COBALTITE_GOLDEN=full: the full test has all cases"));
        }
        let ids: Vec<String> = cases.split(',').map(|id| id.trim().to_string()).collect();
        if ids.iter().any(String::is_empty) {
            return Err(format!("COBALTITE_CASES={cases:?} has an empty id"));
        }
        Ok(Selection(Some(ids)))
    }

    pub fn is_whole(&self) -> bool {
        self.0.is_none()
    }

    /// Whether the case or the row of this id is taken.
    pub fn has(&self, id: &str) -> bool {
        self.0.as_ref().is_none_or(|ids| ids.iter().any(|given| is_of(given, id)))
    }

    /// The cases which are taken, and the ids given which none of them has. An id which `is_known` does not have either is an error.
    fn taken<C>(&self, cases: Vec<C>, id: impl Fn(&C) -> &str, mut is_known: impl FnMut(&str) -> bool) -> Result<(Vec<C>, Vec<&str>), String> {
        let others: Vec<&str> = self.0.iter().flatten().map(String::as_str).filter(|given| !cases.iter().any(|c| is_of(given, id(c)))).collect();
        let unknown: Vec<&str> = others.iter().copied().filter(|given| !is_known(given)).collect();
        if !unknown.is_empty() {
            return Err(format!("COBALTITE_CASES: there is no case {} in this table or another", unknown.join(", ")));
        }
        Ok((cases.into_iter().filter(|c| self.has(id(c))).collect(), others))
    }

    /// The rows with those of the taken cases as they are now; the others stay as they are. `made` has the id and the row of every case.
    fn merged(&self, rows: &[&str], made: &[(String, String)]) -> Vec<String> {
        if self.is_whole() {
            return made.iter().map(|(_, row)| row.clone()).collect();
        }
        let mut all: Vec<String> = rows.iter().map(|r| r.to_string()).collect();
        let place = |all: &[String], id: &str| all.iter().position(|r| id_of(r) == id);
        for (at, (id, row)) in made.iter().enumerate().filter(|(_, (id, _))| self.has(id)) {
            match place(&all, id) {
                Some(i) => all[i] = row.clone(),
                // A new one goes behind the row of the nearest case before it which has one.
                None => {
                    let before = made[..at].iter().rev().find_map(|(id, _)| place(&all, id));
                    all.insert(before.map_or(0, |i| i + 1), row.clone());
                }
            }
        }
        all
    }

    /// What is wrong with the rows of the taken cases.
    fn differences(&self, rows: &[&str], made: &[(String, String)]) -> Vec<String> {
        let mut wrong = Vec::new();
        for (id, row) in made.iter().filter(|(id, _)| self.has(id)) {
            let found: Vec<&str> = rows.iter().copied().filter(|r| id_of(r) == id).collect();
            if found != [row.as_str()] {
                wrong.push(format!("{id}: the table has\n{}\nand the program\n{row}", found.join("\n")));
            }
        }
        wrong.extend(rows.iter().map(|r| id_of(r)).filter(|id| self.has(id) && !made.iter().any(|(m, _)| m == id)).map(|id| format!("{id}: a row without a program")));
        if self.is_whole() && wrong.is_empty() && !rows.iter().zip(made).all(|(r, (_, m))| r == m) {
            wrong.push("the rows are not in the order of the programs".into());
        }
        wrong
    }
}

/// Without the hyphen between the letters at the start and the number: `PST009` for the row `PST-009`, as some programs are named.
fn plain(id: &str) -> String {
    match id.split_once('-') {
        Some((area, rest)) if area.chars().all(char::is_alphabetic) && rest.starts_with(|c: char| c.is_ascii_digit()) => format!("{area}{rest}"),
        _ => id.to_string(),
    }
}

/// Whether `id` is the one given, or one of its parts, which have a small letter or a hyphen and a word behind its number.
fn is_of(given: &str, id: &str) -> bool {
    let (given, id) = (plain(given), plain(id));
    let given = given.as_str();
    let (Some(start), Some(rest)) = (id.get(..given.len()), id.get(given.len()..)) else { return false };
    let is_part = given.ends_with(|c: char| c.is_ascii_digit()) && (rest.starts_with('-') || rest.chars().all(|c| c.is_ascii_lowercase()));
    start.eq_ignore_ascii_case(given) && (rest.is_empty() || is_part)
}

/// The first cell of a row.
fn id_of(row: &str) -> &str {
    row.split('\t').next().unwrap()
}

/// The ids of all tables: the programs of `*_cases.txt` in the tests of each crate, those of the folders whose files are cases, and the
/// rows of `design/cases`, as some tests have their programs in Rust.
fn ids_of_all_tables(root: &Path) -> Vec<String> {
    let files = |folder: &Path| -> Vec<PathBuf> { fs::read_dir(folder).into_iter().flatten().flatten().map(|e| e.path()).collect() };
    let text = |file: &Path| fs::read_to_string(file).unwrap_or_else(|why| panic!("{}: {why}", file.display()));
    let mut ids = Vec::new();
    for tests in ["apps", "crates"].iter().flat_map(|top| files(&root.join(top))).map(|package| package.join("tests")) {
        for file in files(&tests).iter().filter(|f| f.to_string_lossy().ends_with("_cases.txt")) {
            ids.extend(text(file).lines().filter_map(|l| l.strip_prefix("=== ")?.split_whitespace().next().map(String::from)));
        }
        for file in ["compile", "flow/programs"].iter().flat_map(|folder| files(&tests.join(folder))).filter(|f| f.extension().is_some_and(|e| e == "cbl")) {
            ids.extend(file.file_stem().and_then(|stem| stem.to_str()).map(String::from));
        }
    }
    for file in files(&root.join("design/cases")).iter().filter(|f| f.extension().is_some_and(|e| e == "tsv")) {
        ids.extend(text(file).lines().skip(1).map(|row| id_of(row).to_string()));
    }
    ids
}

/// What a selected run says. `tools/dev/precheck.py` reads it (`not_run`).
fn told(taken: usize, all: usize, others: &[&str]) -> String {
    let others = others.join(", ");
    match taken {
        0 => format!("0 of {all} cases (COBALTITE_CASES), this table has none of: {others}\n"),
        _ if others.is_empty() => format!("{taken} of {all} cases (COBALTITE_CASES)\n"),
        _ => format!("{taken} of {all} cases (COBALTITE_CASES), not in this table: {others}\n"),
    }
}

/// The cases which `COBALTITE_CASES` has, all without it; none if all its ids are of other tables. To be called with all which the test
/// runs, right before it runs them: what counts them, takes one of them for all or leaves some out comes before, so that an id of which
/// nothing would run is told.
pub fn selected<C>(cases: Vec<C>, id: impl Fn(&C) -> &str) -> Vec<C> {
    let (selection, all) = (Selection::given(), cases.len());
    let mut known = None;
    let is_known = |given: &str| known.get_or_insert_with(|| ids_of_all_tables(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."))).iter().any(|id| is_of(given, id));
    let (taken, others) = selection.taken(cases, id, is_known).unwrap_or_else(|why| panic!("{why}"));
    if !selection.is_whole() {
        // Not by a macro, whose output the harness keeps when the test passes.
        std::io::stderr().write_all(told(taken.len(), all, &others).as_bytes()).unwrap();
    }
    taken
}

/// Every row of the table `design/cases/<name>` is that of its program, in their order. `COBALTITE_WRITE_CASES=1` writes the rows from
/// the programs; with a selection only those of the selected.
pub fn table_is_of(name: &str, made: &[(String, String)]) {
    table_is_of_test(name, made, None);
}

/// The same for the rows of `name` whose test cell names `test`, as `test::function` or `file.rs::function`. Rows tested by
/// another test file are not compared with the programs of this one.
pub fn table_is_of_test(name: &str, made: &[(String, String)], test: Option<&str>) {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../design/cases").join(name);
    let table = fs::read_to_string(&path).unwrap().replace("\r\n", "\n");
    let all_rows: Vec<&str> = table.lines().skip(1).collect();
    let rows: Vec<&str> = match test {
        Some(test) => all_rows.iter().copied().filter(|r| r.split('\t').nth(7).is_some_and(|t| t.contains(test))).collect(),
        None => all_rows.clone(),
    };
    let selection = Selection::given();
    if std::env::var_os("COBALTITE_WRITE_CASES").is_some() {
        let kept: Vec<String> = selection.merged(&rows, made);
        let mut out = vec![table.lines().next().unwrap().to_string()];
        let mut at = 0;
        for original in all_rows {
            if rows.contains(&original) {
                out.push(kept[at].clone());
                at += 1;
            } else {
                out.push(original.to_string());
            }
        }
        fs::write(&path, out.join("\n") + "\n").unwrap();
        return;
    }
    let wrong = selection.differences(&rows, made);
    assert!(wrong.is_empty(), "{} of {name} differ:\n{}", wrong.len(), wrong.join("\n\n"));
}

#[test]
fn selection_of_cases() {
    let of = |cases: &str| Selection::of(Some(cases), None);
    let table = || vec!["NUM-001", "NUM-002", "NUM-0021", "calls-003", "IXF-012a", "IXF-012b", "mlt-009-lower"];
    let of_table = |cases: &str, table: Vec<&'static str>| of(cases).unwrap().taken(table, |c| c, |_| false).map(|(taken, _)| taken);
    let taken = |cases: &str| of_table(cases, table());
    // All without a selection, in the full test too.
    let whole = Selection::of(None, Some("full")).unwrap();
    assert!(whole.is_whole() && whole.has("NUM-002"));
    assert_eq!(whole.taken(table(), |c| c, |_| false), Ok((table(), vec![])));
    // In the order of the table; an id is not the start of a longer number.
    assert_eq!(taken("NUM-002,NUM-001"), Ok(vec!["NUM-001", "NUM-002"]));
    assert_eq!(taken("CALLS-003, num-002"), Ok(vec!["NUM-002", "calls-003"]));
    assert_eq!(taken("IXF-012"), Ok(vec!["IXF-012a", "IXF-012b"]));
    assert_eq!(taken("IXF-012b"), Ok(vec!["IXF-012b"]));
    assert_eq!(taken("MLT-009"), Ok(vec!["mlt-009-lower"]));
    assert_eq!(of_table("sort", vec!["sort", "sorts"]), Ok(vec!["sort"]));
    // With and without the hyphen, as the row and the program have it.
    assert_eq!(taken("num001"), Ok(vec!["NUM-001"]));
    assert_eq!(taken("MLT009"), Ok(vec!["mlt-009-lower"]));
    assert_eq!(of_table("PST-009", vec!["PST009", "PST0091"]), Ok(vec!["PST009"]));
    // What no table has is named.
    assert_eq!(taken("NUM-001,NUM-9,NUM-00"), Err("COBALTITE_CASES: there is no case NUM-9, NUM-00 in this table or another".into()));
    assert!(of("").unwrap_err().contains("an empty id") && of("NUM-001,").unwrap_err().contains("an empty id"));
    assert!(Selection::of(Some("NUM-001"), Some("full")).unwrap_err().contains("the full test has all cases"));
    assert!(Selection::of(Some("NUM-001"), Some("1")).is_ok());

    // The rows: only those of the selected are compared and written.
    let made: Vec<(String, String)> = ["A-1", "A-2", "A-3"].iter().map(|id| (id.to_string(), format!("{id}\tnew"))).collect();
    let rows = ["A-1\told", "A-3\told", "A-4\told"];
    let only = of("A-2,A-3").unwrap();
    assert_eq!(only.merged(&rows, &made), ["A-1\told", "A-2\tnew", "A-3\tnew", "A-4\told"]);
    assert_eq!(whole.merged(&rows, &made), ["A-1\tnew", "A-2\tnew", "A-3\tnew"]);
    assert_eq!((only.differences(&rows, &made).len(), whole.differences(&rows, &made).len()), (2, 4));
    assert!(of("A-3").unwrap().differences(&["A-1\told", "A-3\tnew"], &made).is_empty());
    assert_eq!(of("A-4").unwrap().differences(&rows, &made), ["A-4: a row without a program"]);
    let turned = ["A-2\tnew", "A-1\tnew", "A-3\tnew"];
    assert_eq!((whole.differences(&turned, &made).len(), only.differences(&turned, &made).len()), (1, 0));
}

/// Two tables of one test file get one list: each takes the ids which it has and tells the others. An id of no table is an error in both.
#[test]
fn selection_for_several_tables() {
    let tables = [vec!["calls-001", "calls-002"], vec!["adr-001-mf", "adr-001-gc"]];
    let taken = |cases: &str, at: usize| {
        let selection = Selection::of(Some(cases), None).unwrap();
        let is_known = |given: &str| tables.iter().flatten().any(|id| is_of(given, id));
        selection.taken(tables[at].clone(), |c| c, is_known).map(|(taken, others)| (taken.clone(), told(taken.len(), tables[at].len(), &others)))
    };
    assert_eq!(taken("calls-002,ADR-001", 0), Ok((vec!["calls-002"], "1 of 2 cases (COBALTITE_CASES), not in this table: ADR-001\n".into())));
    assert_eq!(taken("calls-002,ADR-001", 1), Ok((vec!["adr-001-mf", "adr-001-gc"], "2 of 2 cases (COBALTITE_CASES), not in this table: calls-002\n".into())));
    assert_eq!(taken("calls-002", 0), Ok((vec!["calls-002"], "1 of 2 cases (COBALTITE_CASES)\n".into())));
    // None of them: it says so.
    assert_eq!(taken("calls-001,calls-002", 1), Ok((vec![], "0 of 2 cases (COBALTITE_CASES), this table has none of: calls-001, calls-002\n".into())));
    // A mistyped one, also beside one which is there.
    for at in [0, 1] {
        assert_eq!(taken("calls-002,ADR-0001", at), Err("COBALTITE_CASES: there is no case ADR-0001 in this table or another".into()));
    }
}

/// The ids of the repository: a program of a `*_cases.txt`, one of each folder and a row whose program is in Rust; and not a mistyped one.
#[test]
fn ids_of_the_tables_of_the_repository() {
    let ids = ids_of_all_tables(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."));
    let is_known = |given: &str| ids.iter().any(|id| is_of(given, id));
    for given in ["calls-605", "NUM-712", "screens-time-out-mf", "address-beside", "WHN-330"] {
        assert!(is_known(given), "{given}");
    }
    for given in ["calls-6050000", "NUM-712-x", "screens-time-out", "id", ""] {
        assert!(!is_known(given), "{given:?}");
    }
}
