//! The case tables of the detailed design, `design/cases/*.tsv` (format: `design/README.md`): the header,
//! ids which are there once, known words in the columns with fixed ones, a source for every row whose
//! page is in the edition it names, and a test which is where the row says and runs what the row says.
//! So a test which is renamed or removed takes its rows with it. The pages, `design/*.md`: files, page
//! IDs and tables which are there, and no table without a page.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

mod pages;

const COLUMNS: [&str; 9] = ["id", "situation", "expected", "source", "run", "compiled", "java", "test", "state"];
/// More columns, for the rows of an area which check and graph have a part in, and for the forms of the
/// syntax diagrams which a row answers.
const MORE: [&str; 3] = ["forms", "check", "graph"];
const WAYS: [&str; 5] = ["yes", "read", "no", "n/a", "not looked at"];
const STATES: [&str; 5] = ["ok", "defect", "no-test", "refused", "unsettled"];

/// The tests which run whatever is in a folder: a row names the file, and in a `.toml` the case.
const OF_A_FOLDER: [(&str, &str); 8] = [
    ("crates/cobaltite-plsql/tests/cases.rs::cases", "crates/cobaltite-plsql/tests/cases"),
    ("crates/cobaltite-description/src/sql/oracle.rs::cases_of_plsql_by_oracle", "crates/cobaltite-plsql/tests/cases"),
    ("crates/cobaltite-description/src/sql/interpreted.rs::cases_in_ja16sjis", "crates/cobaltite-plsql/tests/cases-ja16sjis"),
    ("apps/cobaltite-cli/tests/compile.rs::compiled_programs_do_what_run_does", "apps/cobaltite-cli/tests/compile"),
    ("apps/cobaltite-cli/tests/oracle.rs::with_the_database_and_with_the_answers", "apps/cobaltite-cli/tests/oracle"),
    ("apps/cobaltite-cli/tests/oracle.rs::in_java_with_the_database", "apps/cobaltite-cli/tests/oracle"),
    ("apps/cobaltite-cli/tests/oracle.rs::refused_with_the_database", "apps/cobaltite-cli/tests/oracle-refused"),
    ("apps/cobaltite-cli/tests/oracle.rs::defects_with_the_database", "apps/cobaltite-cli/tests/oracle-defects"),
];

/// The products of Micro Focus and Rocket Software, as an edition begins, and their folders in `reference/micro-focus`. VCM: the error messages of
/// Visual COBOL and Enterprise Developer, which are one set of pages.
const PRODUCTS: [(&str, &str); 6] =
    [("VC", "visual-cobol"), ("ED", "enterprise-developer"), ("SE", "server-express"), ("NE", "net-express"), ("OC", "object-cobol"), ("VCM", "vcedmessages")];

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// What the tables are checked against.
struct Repository<'a> {
    /// A file of the repository.
    read: &'a dyn Fn(&str) -> Option<String>,
    /// The page IDs of each edition of Micro Focus: the folder, and the ID (a GUID with its first 8 digits).
    editions: &'a BTreeMap<String, BTreeSet<String>>,
}

/// `FBR-012`: capitals, a hyphen and digits.
fn is_id(id: &str) -> bool {
    id.split_once('-').is_some_and(|(area, number)| {
        !area.is_empty() && area.chars().all(|c| c.is_ascii_uppercase()) && !number.is_empty() && number.chars().all(|c| c.is_ascii_digit())
    })
}

/// The attributes of a function with `#[test]` in the text of a Rust file.
fn test_of(text: &str, name: &str) -> Option<Vec<String>> {
    let lines: Vec<&str> = text.lines().map(str::trim).collect();
    let head = format!("fn {name}(");
    lines.iter().enumerate().filter(|(_, line)| line.starts_with(&head)).find_map(|(at, _)| {
        let before = lines[..at].iter().rev().take_while(|l| l.starts_with("#[") || l.starts_with("//"));
        let attributes: Vec<String> = before.filter(|l| l.starts_with("#[")).map(|l| l.to_string()).collect();
        attributes.iter().any(|a| a == "#[test]").then_some(attributes)
    })
}

/// An id of the ledger (`T` and four digits) in a text.
fn names_a_task(text: &str) -> bool {
    text.split(|c: char| !c.is_ascii_alphanumeric()).any(|w| {
        w.len() == 5 && w.starts_with('T') && w[1..].chars().all(|c| c.is_ascii_digit())
    })
}

/// `VC 2.3 U2 ja`: the folder `visual-cobol-2.3-u2-ja`.
fn edition(text: &str) -> Option<String> {
    let (product, rest) = text.split_once(' ')?;
    let folder = PRODUCTS.iter().find(|(short, _)| *short == product)?.1;
    rest.starts_with(|c: char| c.is_ascii_digit()).then(|| format!("{folder}-{}", rest.to_lowercase().replace(' ', "-")))
}

/// Whether the ID of a page is of Micro Focus or Rocket Software; a `GUID-` can be of Oracle too.
fn of_micro_focus(id: &str) -> bool {
    !id.starts_with("PCBL") && !id.starts_with("TCPI") && !id.starts_with("GUID-")
}

/// What is wrong with the pages of a source: `HRLHLHPDFA07, HRLHLHPDF209 (VC 11.0 ja)`, the edition behind the pages
/// it is of. A page of Micro Focus needs one, as an ID can be another page in another edition.
fn faults_of_pages(source: &str, editions: &BTreeMap<String, BTreeSet<String>>) -> Vec<String> {
    let mut out = Vec::new();
    for part in source.split_inclusive(')') {
        let (before, inside) = part.split_once('(').unwrap_or((part, ""));
        let named = pages::ids(before);
        match edition(inside.trim_end_matches(')')) {
            Some(folder) => match editions.get(&folder) {
                None => out.push(format!("there is no edition {inside:?} (reference/micro-focus/{folder})")),
                Some(has) => out.extend(named.iter().filter(|id| !has.contains(*id)).map(|id| format!("{id} is no page of {folder}"))),
            },
            None => {
                out.extend(named.iter().filter(|id| of_micro_focus(id)).map(|id| format!("{id} has no edition, as `(VC 11.0 ja)`")));
                let guids = named.iter().filter(|id| id.starts_with("GUID-") && !inside.starts_with("Oracle"));
                out.extend(guids.map(|id| format!("{id} has neither an edition nor `(Oracle …)`")));
            }
        }
        out.extend(pages::ids(inside).iter().filter(|id| of_micro_focus(id)).map(|id| format!("{id} is inside brackets, without an edition")));
    }
    out
}

/// The tests of a cell: `; ` between them, but not inside `[...]`, as the name of a case can have one.
fn tests_of(cell: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for part in cell.split("; ").filter(|t| !t.is_empty()) {
        match out.last_mut().filter(|last| last.contains('[') && !last.contains(']')) {
            Some(last) => *last = format!("{last}; {part}"),
            None => out.push(part.to_string()),
        }
    }
    out
}

/// What is wrong with a test which a row names: `file::function`, `file::function[case]` for one of a
/// folder, `script.sh::text` or `script.py::text` for a script and a text which it has at the case, and ` (ignored)` or ` (windows)` behind it if a plain `cargo test` on Linux does not run it.
fn faults_of_test(named: &str, repository: &Repository) -> Vec<String> {
    let (plain, mark) = match named.strip_suffix(')').and_then(|n| n.rsplit_once(" (")) {
        Some((plain, mark)) if !mark.contains(']') => (plain, mark),
        _ => (named, ""),
    };
    let (path, case) = match plain.strip_suffix(']').and_then(|n| n.split_once('[')) {
        Some((path, case)) => (path, Some(case)),
        None => (plain, None),
    };
    let Some((file, function)) = path.split_once("::") else {
        return vec![format!("\"{named}\" is not a file, `::` and the name of a test")];
    };
    let Some(text) = (repository.read)(file) else { return vec![format!("there is no file {file}")] };
    if file.ends_with(".sh") || file.ends_with(".py") {
        return if !function.is_empty() && text.contains(function) { Vec::new() } else { vec![format!("{file} has no text \"{function}\"")] };
    }
    let Some(attributes) = test_of(&text, function) else { return vec![format!("{file} has no test {function}")] };
    let mut out = Vec::new();
    let has = |start: &str| attributes.iter().any(|a| a.starts_with(start));
    let wanted = if has("#[ignore") { "ignored" } else if has("#[cfg(windows)]") { "windows" } else { "" };
    if mark != wanted {
        let form = if wanted.is_empty() { "no mark".to_string() } else { format!("the mark ` ({wanted})`") };
        out.push(format!("{function} needs {form}, not \"{mark}\""));
    }
    match (OF_A_FOLDER.iter().find(|(test, _)| *test == path), case) {
        (None, None) => {}
        (None, Some(_)) => out.push(format!("{function} is not of a folder (OF_A_FOLDER), so it has no `[…]`")),
        (Some(_), None) => out.push(format!("{function} runs a whole folder: name the file and case, `{function}[file]`")),
        (Some((_, folder)), Some(case)) => {
            let (file, name) = case.split_once(".toml/").map_or((case.to_string(), None), |(f, n)| (format!("{f}.toml"), Some(n)));
            match (repository.read)(&format!("{folder}/{file}")) {
                None => out.push(format!("there is no file {folder}/{file}")),
                Some(_) if file.ends_with(".toml") && name.is_none() => out.push(format!("{file} has many cases: name one, `[{file}/its name]`")),
                Some(text) => {
                    if let Some(name) = name.filter(|n| !text.lines().any(|l| l.trim_end() == format!("name = \"{n}\""))) {
                        out.push(format!("{file} has no case \"{name}\""));
                    }
                }
            }
        }
    }
    out
}

/// What is wrong in a table. `ids` has the ids of all tables read so far.
fn faults(name: &str, text: &str, ids: &mut BTreeMap<String, String>, repository: &Repository) -> Vec<String> {
    let mut out = Vec::new();
    let mut lines = text.lines();
    let header = lines.next().unwrap_or("");
    let columns = [&COLUMNS[..], &MORE[..]].concat();
    let with_more = header == columns.join("\t");
    if !with_more && header != COLUMNS.join("\t") {
        out.push(format!("{name}: the first line is not the header of design/README.md"));
    }
    let width = if with_more { columns.len() } else { COLUMNS.len() };
    for (n, line) in lines.enumerate() {
        let place = format!("{name}:{}", n + 2);
        let cells: Vec<&str> = line.split('\t').collect();
        if cells.len() != width {
            out.push(format!("{place}: {} columns, not {width}", cells.len()));
            continue;
        }
        let [id, situation, expected, source, _, _, _, test, state] = cells[..COLUMNS.len()] else { unreachable!() };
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
            if file.is_empty() || (repository.read)(file).is_none() {
                fault(format!("measured in \"{file}\", which is not a file of the repository"));
            }
        }
        faults_of_pages(source, repository.editions).into_iter().for_each(&mut fault);
        let ways: Vec<(&str, &str)> = columns.iter().copied().zip(cells.iter().copied()).filter(|(c, _)| ["run", "compiled", "java", "check", "graph"].contains(c)).collect();
        for (column, cell) in &ways {
            if !WAYS.contains(cell) {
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
        // `yes` is what a test runs, so it does not go with `no-test`, and a test runs at least one way,
        // unless the row is about no program at all: a script, a command.
        let run = ways.iter().any(|(_, cell)| *cell == "yes");
        let of_none = ways.iter().all(|(_, cell)| *cell == "n/a");
        match state {
            "no-test" if run => fault("no-test, but a way is `yes`: without a test it is `read`".into()),
            "ok" | "refused" if !run && !of_none => fault(format!("{state}, but no way is `yes`: the test runs none")),
            _ => {}
        }
        for named in tests_of(test) {
            faults_of_test(&named, repository).into_iter().for_each(&mut fault);
        }
    }
    out
}

/// What is wrong in a page: a file, link or page ID which is not there. Files are looked for where a name in
/// backquotes has a folder and an extension; `<…>`, `*` and `…` make it a pattern.
fn faults_of_design_page(name: &str, text: &str, repository: &Repository) -> Vec<String> {
    let mut out = Vec::new();
    for quoted in text.split('`').skip(1).step_by(2) {
        let file = quoted.split("::").next().unwrap();
        let is_file = file.contains('/')
            && !file.contains(|c: char| c.is_whitespace() || "<>*…{}$\"".contains(c))
            && ["crates/", "apps/", "docs/", "design/", "tools/", "reference/"].iter().any(|f| file.starts_with(f))
            && Path::new(file).extension().is_some();
        if is_file && (repository.read)(file).is_none() {
            out.push(format!("{name}: there is no file {file}"));
        }
    }
    for link in text.split("](").skip(1).map(|l| l.split(')').next().unwrap()).filter(|l| !l.contains("://") && !l.starts_with('#')) {
        let mut path: Vec<&str> = vec!["design"];
        for step in link.split('#').next().unwrap().split('/') {
            if step == ".." { path.pop(); } else { path.push(step) }
        }
        if (repository.read)(&path.join("/")).is_none() {
            out.push(format!("{name}: the link {link} goes nowhere"));
        }
    }
    // `…IMG` is a diagram, a key of the test `every_form`.
    let known = |id: &String| repository.editions.values().any(|has| has.contains(id));
    out.extend(pages::ids(text).iter().filter(|id| of_micro_focus(id) && !id.ends_with("IMG") && !known(id)).map(|id| format!("{name}: {id} is no page of an edition")));
    out
}

/// The pages of each edition of Micro Focus: `pages/editions.tsv`, which `tools/dev/editions.py` writes from the list of
/// the files in `reference/`.
fn editions() -> BTreeMap<String, BTreeSet<String>> {
    let mut out: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for line in fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pages/editions.tsv")).unwrap().lines() {
        let (of, has) = line.split_once('\t').unwrap();
        for folder in of.split(',') {
            out.entry(folder.to_string()).or_default().extend(has.split(' ').map(String::from));
        }
    }
    assert!(out.len() > 50, "{} editions", out.len());
    out
}

fn read(file: &str) -> Option<String> {
    let path = root().join(file);
    path.is_file().then(|| String::from_utf8_lossy(&fs::read(&path).unwrap()).into_owned())
}

/// The files of a folder with an extension, by their names.
fn files(folder: &str, extension: &str) -> Vec<(String, String)> {
    let mut paths: Vec<PathBuf> = fs::read_dir(root().join(folder)).unwrap().flatten().map(|e| e.path()).collect();
    paths.retain(|p| p.extension().is_some_and(|e| e == extension));
    paths.sort();
    paths.iter().map(|p| (p.file_name().unwrap().to_string_lossy().into_owned(), fs::read_to_string(p).unwrap())).collect()
}

#[test]
fn case_tables_name_tests_which_are_there() {
    let tables = files("design/cases", "tsv");
    assert!(tables.iter().any(|(name, _)| name == "TEMPLATE.tsv"), "{} tables", tables.len());
    let editions = editions();
    let repository = Repository { read: &read, editions: &editions };
    let (mut ids, mut out) = (BTreeMap::new(), Vec::new());
    for (name, text) in &tables {
        out.extend(faults(name, text, &mut ids, &repository));
    }
    assert!(out.is_empty(), "design/cases, {}:\n{}", out.len(), out.join("\n"));
}

/// Each row of the host variables of Pro*COBOL with the state `defect` has its program with what the page says, which
/// `defects_with_the_database` of cobaltite-cli runs at a database, and each program its row: one which is right goes.
#[test]
fn defects_of_host_variables_have_their_programs() {
    let table = read("design/cases/procobol-host-variables.tsv").unwrap();
    let rows: Vec<Vec<&str>> = table.lines().skip(1).map(|l| l.split('\t').collect()).collect();
    let defects: BTreeMap<String, &str> = rows.iter().filter(|r| r[8] == "defect").map(|r| (r[0].replace('-', "").to_lowercase(), r[7])).collect();
    let programs: BTreeSet<String> = files("apps/cobaltite-cli/tests/oracle-defects", "cbl").into_iter().map(|(name, _)| name.trim_end_matches(".cbl").to_string()).collect();
    assert_eq!(defects.keys().cloned().collect::<BTreeSet<_>>(), programs);
    for (name, test) in defects {
        assert_eq!(test, format!("apps/cobaltite-cli/tests/oracle.rs::defects_with_the_database[{name}.cbl] (ignored)"));
        // What it displays, or why it is refused.
        let folder = "apps/cobaltite-cli/tests/oracle-defects";
        assert!(read(&format!("{folder}/{name}.out")).is_some() != read(&format!("{folder}/{name}.why")).is_some(), "{name}");
    }
}

#[test]
fn design_pages_name_what_is_there_and_no_tasks() {
    let editions = editions();
    let repository = Repository { read: &read, editions: &editions };
    let tables: Vec<String> = files("design/cases", "tsv").into_iter().map(|(name, _)| name).filter(|n| n != "TEMPLATE.tsv").collect();
    let designs: Vec<(String, String)> = files("design", "md").into_iter().filter(|(name, _)| name != "README.md").collect();
    let mut out = Vec::new();
    for (name, text) in files("design", "md") {
        out.extend(text.lines().enumerate().filter(|(_, line)| names_a_task(line)).map(|(n, line)| format!("{name}:{}: {line}", n + 1)));
        out.extend(faults_of_design_page(&name, &text, &repository));
    }
    let linked = |text: &str, table: &String| text.contains(&format!("(cases/{table})"));
    out.extend(designs.iter().filter(|(_, text)| !tables.iter().any(|t| linked(text, t))).map(|(name, _)| format!("{name} links to no table of cases")));
    out.extend(tables.iter().filter(|t| !designs.iter().any(|(_, text)| linked(text, t))).map(|t| format!("no page links to cases/{t}")));
    assert!(out.is_empty(), "{}", out.join("\n"));
}

/// Each fault is found, and a right row has none.
#[test]
fn faults_of_a_case_table_are_found() {
    let read = |file: &str| match file {
        "a.rs" => Some("/// Doc.\n#[test]\nfn holds() {\n}\n\n#[test]\n#[ignore = \"x\"]\nfn asleep() {\n}\n\n#[cfg(windows)]\n#[test]\nfn there() {\n}\n\nfn helper() {\n}\n".to_string()),
        "apps/cobaltite-cli/tests/compile.rs" => Some("#[test]\nfn compiled_programs_do_what_run_does() {\n}\n".to_string()),
        "crates/cobaltite-plsql/tests/cases.rs" => Some("#[test]\nfn cases() {\n}\n".to_string()),
        "crates/cobaltite-plsql/tests/cases/b.toml" => Some("[[case]]\nname = \"One; and (two)\"\n".to_string()),
        "t.sh" => Some("# No place: it waits.\n".to_string()),
        "apps/cobaltite-cli/tests/compile/p.cbl" | "probe.txt" => Some(String::new()),
        _ => None,
    };
    let editions = BTreeMap::from([("visual-cobol-2.3-u2-ja".to_string(), BTreeSet::from(["HRLHLHPDFB03".to_string(), "GUID-0123ABCD".to_string()]))]);
    let repository = Repository { read: &read, editions: &editions };
    let check = |columns: &str, rows: &str| faults("x.tsv", &format!("{columns}\n{rows}", ).replace('|', "\t"), &mut BTreeMap::new(), &repository);
    let row = |cells: &str| check(&COLUMNS.join("|"), cells);
    let folder = "crates/cobaltite-plsql/tests/cases.rs::cases";
    for right in [
        "X-1|s|e|HRX|yes|no|n/a|a.rs::holds|ok",
        "X-1|s|e|measured: probe.txt|yes|yes|yes|a.rs::holds; a.rs::holds|refused",
        "X-1|s|e|HRX|yes|read|read|a.rs::holds|ok",
        "X-1|s|e|HRX|read|read|n/a||no-test",
        "X-1|s|e|HRX|yes|yes|yes||unsettled",
        "X-1|s|e|HRX|yes|yes|yes||defect",
        "X-1|s|e|HRLHLHPDFB03, GUID-0123ABCD (VC 2.3 U2 ja) are silent (UFI001); GUID-99999999 (Oracle X 19); PCBL0114|yes|no|n/a|a.rs::holds|ok",
        "X-1|s|e|HRX|yes|no|n/a|a.rs::asleep (ignored); a.rs::there (windows)|ok",
        "X-1|s|e|HRX|n/a|n/a|n/a|t.sh::No place; a.rs::holds|ok",
        &format!("X-1|s|e|HRX|yes|no|n/a|{folder}[b.toml/One; and (two)]; a.rs::holds|ok"),
        "X-1|s|e|HRX|yes|no|n/a|apps/cobaltite-cli/tests/compile.rs::compiled_programs_do_what_run_does[p.cbl]|ok",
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
        ("X-1|s|e|HRX|read|read|read|a.rs::holds|no-test", "but a test is named"),
        ("X-1|s|e|HRX|read|yes|read||no-test", "but a way is `yes`"),
        ("X-1|s|e|HRX|read|no|n/a|a.rs::holds|ok", "ok, but no way is `yes`"),
        ("X-1|s|e|HRX|n/a|no|n/a|a.rs::holds|refused", "refused, but no way is `yes`"),
        ("X-1|s|e|HRLHLHPDFB03|yes|yes|yes|a.rs::holds|ok", "HRLHLHPDFB03 has no edition"),
        ("X-1|s|e|HRLHLHPDFB03 is silent (UFI001)|yes|yes|yes|a.rs::holds|ok", "HRLHLHPDFB03 has no edition"),
        ("X-1|s|e|ours: so (HRLHLHPDFB03)|yes|yes|yes|a.rs::holds|ok", "HRLHLHPDFB03 is inside brackets"),
        ("X-1|s|e|HRLHLHPDFB04 (VC 2.3 U2 ja)|yes|yes|yes|a.rs::holds|ok", "HRLHLHPDFB04 is no page of visual-cobol-2.3-u2-ja"),
        ("X-1|s|e|HRLHLHPDFB03 (VC 99 ja)|yes|yes|yes|a.rs::holds|ok", "there is no edition"),
        ("X-1|s|e|GUID-99999999|yes|yes|yes|a.rs::holds|ok", "neither an edition nor"),
        ("X-1|s|e|HRX|yes|yes|yes|a.rs holds|ok", "is not a file, `::`"),
        ("X-1|s|e|HRX|yes|yes|yes|b.rs::holds|ok", "there is no file b.rs"),
        ("X-1|s|e|HRX|yes|yes|yes|a.rs::hold|ok", "has no test hold"),
        ("X-1|s|e|HRX|yes|yes|yes|t.sh::Some place|ok", "t.sh has no text \"Some place\""),
        ("X-1|s|e|HRX|yes|yes|yes|t.sh::|ok", "t.sh has no text"),
        ("X-1|s|e|HRX|yes|yes|yes|a.rs::helper|ok", "has no test helper"),
        ("X-1|s|e|HRX|yes|yes|yes|a.rs::asleep|ok", "needs the mark ` (ignored)`"),
        ("X-1|s|e|HRX|yes|yes|yes|a.rs::there|ok", "needs the mark ` (windows)`"),
        ("X-1|s|e|HRX|yes|yes|yes|a.rs::holds (ignored)|ok", "needs no mark"),
        ("X-1|s|e|HRX|yes|yes|yes|a.rs::holds[p.cbl]|ok", "is not of a folder"),
        (&format!("X-1|s|e|HRX|yes|yes|yes|{folder}|ok"), "runs a whole folder"),
        (&format!("X-1|s|e|HRX|yes|yes|yes|{folder}[c.toml/One]|ok"), "there is no file crates/cobaltite-plsql/tests/cases/c.toml"),
        (&format!("X-1|s|e|HRX|yes|yes|yes|{folder}[b.toml]|ok"), "has many cases"),
        (&format!("X-1|s|e|HRX|yes|yes|yes|{folder}[b.toml/One]|ok"), "has no case \"One\""),
    ] {
        let found = row(wrong);
        assert!(found.len() == 1 && found[0].contains(message), "{wrong}: {found:?}");
    }
    assert!(faults("x.tsv", "id\n", &mut BTreeMap::new(), &repository)[0].contains("the first line"));

    let long = |row: &str| check(&[&COLUMNS[..], &MORE[..]].concat().join("|"), row);
    assert_eq!(long("X-1|s|e|HRX|n/a|n/a|not looked at|a.rs::holds|ok||read|yes"), Vec::<String>::new());
    for (wrong, message) in [
        ("X-1|s|e|HRX|yes|no|n/a|a.rs::holds|ok", "9 columns, not 12"),
        ("X-1|s|e|HRX|yes|no|n/a|a.rs::holds|ok||maybe|yes", "check is \"maybe\""),
        ("X-1|s|e|HRX|yes|no|n/a|a.rs::holds|ok||yes|", "graph is \"\""),
        ("X-1|s|e|HRX|n/a|n/a|n/a|a.rs::holds|ok||read|no", "no way is `yes`"),
        ("X-1|s|e|HRX|n/a|n/a|n/a|a.rs::holds|ok||n/a|read", "no way is `yes`"),
    ] {
        let found = long(wrong);
        assert!(found.len() == 1 && found[0].contains(message), "{wrong}: {found:?}");
    }
}

/// Each fault of a page is found, and a right one has none.
#[test]
fn faults_of_a_design_page_are_found() {
    let read = |file: &str| ["crates/a.rs", "design/b.md", "docs/c.md"].contains(&file).then(String::new);
    let editions = BTreeMap::from([("visual-cobol-2.3-u2-ja".to_string(), BTreeSet::from(["HRLHLHPDFB03".to_string()]))]);
    let repository = Repository { read: &read, editions: &editions };
    let of = |text: &str| faults_of_design_page("p.md", text, &repository);
    assert_eq!(of("`crates/a.rs::name`, `crates/<x>.rs`, `a/b`, [b](b.md#x), [c](../docs/c.md), [w](https://x.y/z), HRLHLHPDFB03, PCBL0114"), Vec::<String>::new());
    for (wrong, message) in [
        ("`crates/b.rs`", "no file crates/b.rs"),
        ("[b](c.md)", "the link c.md goes nowhere"),
        ("[b](../b.md)", "the link ../b.md goes nowhere"),
        ("HRLHLHPDFB99", "HRLHLHPDFB99 is no page"),
    ] {
        let found = of(wrong);
        assert!(found.len() == 1 && found[0].contains(message), "{wrong}: {found:?}");
    }
}
