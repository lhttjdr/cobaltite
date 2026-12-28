//! The case tables of the detailed design, `design/cases/*.tsv` (format: `design/README.md`): the header,
//! ids which are there once, known words in the columns with fixed ones, a source for every row, and a
//! test which is where the row says. So a test which is renamed or removed takes its rows with it.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

const COLUMNS: [&str; 9] = ["id", "situation", "expected", "source", "run", "compiled", "java", "test", "state"];
const WAYS: [&str; 4] = ["yes", "read", "no", "n/a"];
const STATES: [&str; 5] = ["ok", "defect", "no-test", "refused", "unsettled"];

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// `FBR-012`: capitals, a hyphen and digits.
fn is_id(id: &str) -> bool {
    id.split_once('-').is_some_and(|(area, number)| {
        !area.is_empty() && area.chars().all(|c| c.is_ascii_uppercase()) && !number.is_empty() && number.chars().all(|c| c.is_ascii_digit())
    })
}

/// Whether the text of a Rust file has a function of this name with `#[test]` among its attributes.
fn has_test(text: &str, name: &str) -> bool {
    let lines: Vec<&str> = text.lines().map(str::trim).collect();
    let head = format!("fn {name}(");
    lines.iter().enumerate().any(|(at, line)| {
        line.starts_with(&head)
            && lines[..at].iter().rev().take_while(|l| l.starts_with("#[") || l.starts_with("//")).any(|l| *l == "#[test]")
    })
}

/// An id of the ledger (`T` and four digits) in a text.
fn names_a_task(text: &str) -> bool {
    text.split(|c: char| !c.is_ascii_alphanumeric()).any(|w| {
        w.len() == 5 && w.starts_with('T') && w[1..].chars().all(|c| c.is_ascii_digit())
    })
}

/// What is wrong in a table. `ids` has the ids of all tables read so far, `read` gives a file of the repository.
fn faults(name: &str, text: &str, ids: &mut BTreeMap<String, String>, read: &dyn Fn(&str) -> Option<String>) -> Vec<String> {
    let mut out = Vec::new();
    let mut lines = text.lines();
    if lines.next() != Some(COLUMNS.join("\t").as_str()) {
        out.push(format!("{name}: the first line is not the header of design/README.md"));
    }
    for (n, line) in lines.enumerate() {
        let place = format!("{name}:{}", n + 2);
        let cells: Vec<&str> = line.split('\t').collect();
        let [id, situation, expected, source, run, compiled, java, test, state] = cells[..] else {
            out.push(format!("{place}: {} columns, not {}", cells.len(), COLUMNS.len()));
            continue;
        };
        let mut fault = |what: String| out.push(format!("{place} ({id}): {what}"));
        if cells.iter().any(|c| *c != c.trim()) {
            fault("a cell begins or ends with a space".into());
        }
        if !is_id(id) {
            fault("the id is not a prefix in capitals, a hyphen and a number".into());
        }
        if let Some(before) = ids.insert(id.to_string(), place.clone()) {
            fault(format!("the id is at {before} too"));
        }
        for (column, cell) in [("situation", situation), ("expected", expected), ("source", source)] {
            if cell.is_empty() {
                fault(format!("no {column}"));
            }
        }
        if [situation, expected, source].iter().any(|c| names_a_task(c)) {
            fault("names a task of the ledger".into());
        }
        // A measurement names its file: the first word after `measured:`.
        for measured in source.split("measured:").skip(1) {
            let file = measured.split_whitespace().next().unwrap_or("").trim_end_matches([',', ';']);
            if file.is_empty() || read(file).is_none() {
                fault(format!("measured in \"{file}\", which is not a file of the repository"));
            }
        }
        for (column, cell) in [("run", run), ("compiled", compiled), ("java", java)] {
            if !WAYS.contains(&cell) {
                fault(format!("{column} is \"{cell}\", not one of {WAYS:?}"));
            }
        }
        if !STATES.contains(&state) {
            fault(format!("the state is \"{state}\", not one of {STATES:?}"));
        }
        // `no-test` tells that there is none; what is unsettled or a defect can have none yet.
        match (state, test) {
            ("no-test", "") | ("unsettled" | "defect", "") => {}
            ("no-test", _) => fault("no-test, but a test is named".into()),
            (_, "") => fault("no test is named".into()),
            _ => {}
        }
        for named in test.split("; ").filter(|t| !t.is_empty()) {
            let Some((file, function)) = named.split_once("::") else {
                fault(format!("\"{named}\" is not a file, `::` and the name of a test"));
                continue;
            };
            match read(file) {
                None => fault(format!("there is no file {file}")),
                Some(text) if !has_test(&text, function) => fault(format!("{file} has no test {function}")),
                Some(_) => {}
            }
        }
    }
    out
}

#[test]
fn case_tables_name_tests_which_are_there() {
    let folder = root().join("design/cases");
    let mut tables: Vec<PathBuf> = fs::read_dir(&folder).unwrap().flatten().map(|e| e.path()).collect();
    tables.sort();
    assert!(tables.iter().any(|t| t.ends_with("TEMPLATE.tsv")), "{tables:?}");
    let read = |file: &str| {
        let path = root().join(file);
        path.is_file().then(|| String::from_utf8_lossy(&fs::read(&path).unwrap()).into_owned())
    };
    let (mut ids, mut out) = (BTreeMap::new(), Vec::new());
    for table in &tables {
        let name = table.file_name().unwrap().to_string_lossy().into_owned();
        out.extend(faults(&name, &fs::read_to_string(table).unwrap(), &mut ids, &read));
    }
    assert!(out.is_empty(), "design/cases:\n{}", out.join("\n"));
}

#[test]
fn design_pages_name_no_tasks() {
    let mut out = Vec::new();
    for entry in fs::read_dir(root().join("design")).unwrap().flatten() {
        let path = entry.path();
        if path.extension().is_some_and(|e| e == "md") {
            for (n, line) in fs::read_to_string(&path).unwrap().lines().enumerate() {
                if names_a_task(line) {
                    out.push(format!("{}:{}: {line}", path.file_name().unwrap().to_string_lossy(), n + 1));
                }
            }
        }
    }
    assert!(out.is_empty(), "{}", out.join("\n"));
}

/// Each fault is found, and a right row has none.
#[test]
fn faults_of_a_case_table_are_found() {
    let read = |file: &str| match file {
        "a.rs" => Some("/// Doc.\n#[test]\n#[ignore]\nfn holds() {\n}\n\nfn helper() {\n}\n".to_string()),
        "probe.txt" => Some(String::new()),
        _ => None,
    };
    let check = |rows: &str| faults("x.tsv", &format!("{}\n{rows}", COLUMNS.join("\t")), &mut BTreeMap::new(), &read);
    let row = |cells: &str| check(&cells.replace('|', "\t"));
    for right in [
        "X-1|s|e|HRX|yes|no|n/a|a.rs::holds|ok",
        "X-1|s|e|measured: probe.txt|yes|yes|yes|a.rs::holds; a.rs::holds|refused",
        "X-1|s|e|HRX|yes|read|read|a.rs::holds|ok",
        "X-1|s|e|HRX|yes|yes|yes||no-test",
        "X-1|s|e|HRX|yes|yes|yes||unsettled",
        "",
    ] {
        assert_eq!(row(right), Vec::<String>::new(), "{right}");
    }
    for (wrong, message) in [
        ("X-1|s|e|HRX|yes|yes|yes|a.rs::holds", "8 columns"),
        ("x1|s|e|HRX|yes|yes|yes|a.rs::holds|ok", "the id is not"),
        ("X-1|s|e|HRX|yes|yes|yes|a.rs::holds|ok\nX-1|s|e|HRX|yes|yes|yes|a.rs::holds|ok", "the id is at x.tsv:2 too"),
        ("X-1||e|HRX|yes|yes|yes|a.rs::holds|ok", "no situation"),
        ("X-1|s||HRX|yes|yes|yes|a.rs::holds|ok", "no expected"),
        ("X-1|s|e||yes|yes|yes|a.rs::holds|ok", "no source"),
        ("X-1|s|e, T0001|HRX|yes|yes|yes|a.rs::holds|ok", "names a task"),
        ("X-1|s |e|HRX|yes|yes|yes|a.rs::holds|ok", "a space"),
        ("X-1|s|e|measured: gone.txt|yes|yes|yes|a.rs::holds|ok", "\"gone.txt\", which is not a file"),
        ("X-1|s|e|measured:|yes|yes|yes|a.rs::holds|ok", "which is not a file"),
        ("X-1|s|e|HRX|maybe|yes|yes|a.rs::holds|ok", "run is \"maybe\""),
        ("X-1|s|e|HRX|yes|yes|yes|a.rs::holds|done", "the state is \"done\""),
        ("X-1|s|e|HRX|yes|yes|yes||ok", "no test is named"),
        ("X-1|s|e|HRX|yes|yes|yes||refused", "no test is named"),
        ("X-1|s|e|HRX|yes|yes|yes|a.rs::holds|no-test", "but a test is named"),
        ("X-1|s|e|HRX|yes|yes|yes|a.rs holds|ok", "is not a file, `::`"),
        ("X-1|s|e|HRX|yes|yes|yes|b.rs::holds|ok", "there is no file b.rs"),
        ("X-1|s|e|HRX|yes|yes|yes|a.rs::hold|ok", "has no test hold"),
        ("X-1|s|e|HRX|yes|yes|yes|a.rs::helper|ok", "has no test helper"),
    ] {
        let found = row(wrong);
        assert!(found.len() == 1 && found[0].contains(message), "{wrong}: {found:?}");
    }
    assert!(faults("x.tsv", "id\n", &mut BTreeMap::new(), &read)[0].contains("the first line"));
}
