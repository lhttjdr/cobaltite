//! Host variables of Pro*COBOL described with JUSTIFIED: the rows PHV-420 to PHV-458 and PHV-460 to PHV-463 of `design/cases/procobol-host-variables.tsv`, each
//! with its programs in `host_variable_cases.txt`. PCB-00214 of Database Error Messages 8.0.5 to 11.2 refuses them, the release notes of
//! 12.1 (bug 9266470) allow them.
//!
//! A case starts with `=== <id> <what it is> (<page>)`; `phv-424-where` is one of PHV-424. The line behind it has the values of `--sql`
//! and the dialects, each with each, and `options`, further options of every command. Then comes the program without its first lines
//! (`expanded`), and, where it has them, `--- file <name>`, `--- input` (the answers of the description), `--- out`, `--- told` (how often
//! each text is told by a command; the program is refused), `--- java` (why the translation refuses it, not yet) and `--- check` for a
//! refusal which check and lint do not tell.
//!
//! A line `@fill.code` is a part of the guide, docs/using/input/sqlca.md#justified-host-variables (`Guide`), with ` | old => new` for what
//! the guide says to write in its place: so the programs of what to do are those of the guide.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

mod native;
mod parallel;
mod selection;

/// The page in each language, with the heading of the part and that behind it.
const PAGES: [(&str, &str, &str); 3] = [
    (include_str!("../../../docs/using/input/sqlca.md"), "### Host variables with JUSTIFIED\n", "\n## Programs whose numbers and texts change\n"),
    (include_str!("../../../docs/zh/using/input/sqlca.md"), "### 带 JUSTIFIED 的宿主变量\n", "\n## 数字和文本结果有变化的程序\n"),
    (include_str!("../../../docs/ja/using/input/sqlca.md"), "### JUSTIFIED の付いたホスト変数\n", "\n## 数値とテキストの結果が変わるプログラム\n"),
];

/// The texts between the fences of the part, in their order.
fn blocks((page, from, to): (&str, &str, &str)) -> Vec<String> {
    let page = page.replace('\r', "");
    let part = page.split_once(from).unwrap_or_else(|| panic!("no {from}")).1.split_once(to).unwrap_or_else(|| panic!("no {to}")).0;
    part.split("```").skip(1).step_by(2).map(|b| b.split_once('\n').unwrap().1.to_string()).collect()
}

/// The parts of the examples of the guide by their names: `data` is before the line `...`, `code` behind it, `if` what is behind the
/// statement of SQL, `move` what is before it.
fn guide() -> BTreeMap<String, String> {
    let blocks = blocks(PAGES[0]);
    let [refused, _, read, fill, block, table, varchar] = &blocks[..] else { panic!("{blocks:?}") };
    let mut parts = BTreeMap::from([("block".to_string(), block.clone())]);
    for (name, text) in [("refused", refused), ("read", read), ("fill", fill), ("table", table), ("varchar", varchar)] {
        let (data, code) = text.split_once("...\n").unwrap();
        parts.insert(format!("{name}.data"), data.to_string());
        parts.insert(format!("{name}.code"), code.to_string());
    }
    for name in ["fill", "table"] {
        let code = &parts[&format!("{name}.code")];
        let after = code[code.find("           IF ").unwrap()..].to_string();
        parts.insert(format!("{name}.if"), after);
    }
    let read = &parts["read.code"];
    let before = read[..read.find("           EXEC SQL").unwrap()].to_string();
    parts.insert("read.move".to_string(), before);
    parts
}

/// The whole program: its first lines, and what the lines with `@` stand for.
fn expanded(source: &str, guide: &BTreeMap<String, String>) -> String {
    const DATA: &str = "       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n";
    let head = |name: &str| format!("       IDENTIFICATION DIVISION.\n       PROGRAM-ID. {name}.\n");
    let mut out = format!("{}{DATA}           EXEC SQL INCLUDE SQLCA END-EXEC.\n       01 CODE-SHOWN PIC -(5)9.\n", head("J"));
    for line in source.lines() {
        let Some(what) = line.strip_prefix('@') else {
            out += &format!("{line}\n");
            continue;
        };
        if let Some(entry) = what.strip_prefix('@') {
            out += &format!("       {entry}\n");
            continue;
        }
        let mut changes = what.split(" | ");
        let first = changes.next().unwrap();
        out += &match first.split_once(' ').unwrap_or((first, "")) {
            ("label", name) => format!("       {name}.\n"),
            ("program", name) => head(name),
            ("end", name) => format!("       END PROGRAM {name}.\n"),
            ("data", _) => DATA.to_string(),
            ("procedure", _) => "       PROCEDURE DIVISION.\n".to_string(),
            (part, _) => changes.fold(guide.get(part).unwrap_or_else(|| panic!("no part {part}")).clone(), |text, change| {
                let (old, new) = change.split_once(" => ").unwrap();
                assert!(text.contains(old), "{old} is not in the guide:\n{text}");
                text.replace(old, new)
            }),
        };
    }
    assert!(out.lines().all(|l| l.chars().count() <= 72), "{out}");
    out
}

struct Case {
    id: String,
    title: String,
    sql: Vec<String>,
    dialects: Vec<String>,
    options: Vec<String>,
    source: String,
    /// The sections behind the program, by their names.
    sections: BTreeMap<String, String>,
}

impl Case {
    fn section(&self, name: &str) -> Option<&str> {
        self.sections.get(name).map(String::as_str)
    }

    /// The row of the table: `PHV-424` of `phv-424-where`.
    fn row(&self) -> String {
        self.id.splitn(3, '-').take(2).collect::<Vec<_>>().join("-").to_uppercase()
    }
}

fn cases() -> Vec<Case> {
    let text = include_str!("host_variable_cases.txt").replace('\r', "");
    let guide = guide();
    text.strip_prefix("=== ").unwrap().split("\n=== ").map(|case| {
        let mut lines = case.lines();
        let title = lines.next().unwrap();
        let facts = lines.next().unwrap().strip_prefix("--- sql ").unwrap();
        let (facts, options) = facts.split_once(" options ").unwrap_or((facts, ""));
        let (sql, dialects) = facts.split_once(" dialects ").unwrap();
        let mut sections: BTreeMap<String, String> = BTreeMap::new();
        let mut name = String::new();
        for line in lines {
            match line.strip_prefix("--- ") {
                Some(next) => {
                    name = next.to_string();
                    assert!(sections.insert(name.clone(), String::new()).is_none(), "{title}: {next} twice");
                }
                None => *sections.entry(name.clone()).or_default() += &format!("{line}\n"),
            }
        }
        let list = |text: &str| text.split(',').map(str::to_string).collect();
        assert!(sections.contains_key("out") != sections.contains_key("told"), "{title}: it shows something or is refused");
        Case {
            id: title.split(' ').next().unwrap().to_string(),
            title: title.to_string(),
            sql: list(sql),
            dialects: list(dialects),
            options: options.split_whitespace().map(str::to_string).collect(),
            source: expanded(&sections.remove("").unwrap(), &guide),
            sections,
        }
    }).collect()
}

/// `{version}` and `{book}` of the message: the book which has PCB-00214, and for 10.1 and 11.1, whose books do not have it, those before
/// and behind them.
fn said_for(text: &str, sql: &str) -> String {
    let version = sql.split_once(':').map_or("", |s| s.1);
    let book = match version {
        "10.1" => "Database Error Messages 9.2 and 10.2, before and after it".to_string(),
        "11.1" => "Database Error Messages 10.2 and 11.2, before and after it".to_string(),
        v => format!("Database Error Messages {v}"),
    };
    text.replace("{version}", version).replace("{book}", &book)
}

fn output(command: &mut Command, folder: &Path) -> Output {
    command.current_dir(folder).env("COBALTITE_INPUT", "in.toml").env_remove("ORACLE_HOME").stdin(Stdio::null()).output().unwrap()
}

fn told(o: &Output) -> String {
    String::from_utf8_lossy(&o.stdout).into_owned() + &String::from_utf8_lossy(&o.stderr)
}

fn trimmed(text: &str) -> String {
    text.trim_end().lines().map(str::trim_end).collect::<Vec<_>>().join("\n")
}

/// What is wrong with a case for one value of `--sql` and one dialect. `builds`: a program which runs is compiled and translated too.
fn faults(case: &Case, folder: &Path, sql: &str, dialect: &str, builds: bool) -> Vec<String> {
    let _ = fs::remove_dir_all(folder);
    fs::create_dir_all(folder.join("java")).unwrap();
    fs::write(folder.join("a.cbl"), &case.source).unwrap();
    fs::write(folder.join("in.toml"), format!("format = 1\n{}", case.section("input").unwrap_or_default())).unwrap();
    for (name, text) in case.sections.iter().filter_map(|(n, t)| Some((n.strip_prefix("file ")?, t))) {
        fs::write(folder.join(name), text).unwrap();
    }
    let ask = |command: &str, more: &[&str]| {
        let mut c = Command::new(env!("CARGO_BIN_EXE_cobaltite"));
        output(c.args([command, "a.cbl", "--dialect", dialect, "--preprocess", "-I", ".", "--sql", sql]).args(&case.options).args(more), folder)
    };
    let mut wrong = Vec::new();
    let mut hold = |way: &str, holds: bool, o: &Output| {
        if !holds {
            wrong.push(format!("{} --sql {sql} {dialect} {way}: {:?}\n{}", case.id, o.status.code(), told(o)));
        }
    };
    let classes = || fs::read_dir(folder.join("java")).unwrap().map(|e| e.unwrap().path()).collect::<Vec<PathBuf>>();
    // lint has no --unspecified.
    let analyses: Vec<&str> = ["check", "lint"].into_iter().filter(|c| *c == "check" || !case.options.iter().any(|o| o == "--unspecified")).collect();
    let native = native::options();

    if let Some(texts) = case.section("told") {
        let is_told = |o: &Output| {
            let all = told(o);
            texts.lines().map(|l| l.split_once(' ').unwrap()).all(|(n, t)| all.matches(&said_for(t, sql)).count() == n.parse::<usize>().unwrap())
        };
        let run = ask("run", &["--input", "in.toml"]);
        hold("run", run.status.code().is_some_and(|c| c != 0) && run.stdout.is_empty() && is_told(&run), &run);
        // It is refused before clang is needed.
        let compiled = ask("compile", &["-o", "made"]);
        hold("compiled", compiled.status.code() == Some(1) && !folder.join("made").exists() && is_told(&compiled), &compiled);
        let java = ask("java", &["-o", "java"]);
        hold("java", java.status.code() == Some(1) && classes().is_empty() && is_told(&java), &java);
        for command in analyses {
            let o = ask(command, &[]);
            let holds = if case.section("check").is_some() { !told(&o).contains("not supported") } else { is_told(&o) };
            hold(command, holds, &o);
        }
        return wrong;
    }

    let shows = trimmed(case.section("out").unwrap());
    let fits = |o: &Output| o.status.code() == Some(0) && trimmed(&String::from_utf8_lossy(&o.stdout)) == shows;
    let run = ask("run", &["--input", "in.toml"]);
    hold("run", fits(&run), &run);
    for command in analyses {
        let o = ask(command, &[]);
        hold(command, !["cannot be a host variable", "PCB-00214", "not supported"].iter().any(|t| told(&o).contains(t)), &o);
    }
    if !builds {
        return wrong;
    }
    if let Ok(options) = native {
        let given: Vec<&str> = options.iter().map(String::as_str).chain(["-o", "made"]).collect();
        let made = ask("compile", &given);
        let o = if made.status.success() { output(&mut Command::new(folder.join("made")), folder) } else { made };
        hold("compiled", fits(&o), &o);
    }
    let mut o = ask("java", &["-o", "java"]);
    if let Some(why) = case.section("java") {
        hold("java", o.status.code() == Some(1) && classes().is_empty() && told(&o).contains(why.trim_end()), &o);
        return wrong;
    }
    if o.status.success() {
        o = output(Command::new("javac").args(["-J-XX:TieredStopAtLevel=1", "-J-XX:-UsePerfData", "-encoding", "UTF-8", "-nowarn", "-d", "java"]).args(classes()), folder);
        if o.status.success() {
            o = output(Command::new("java").args(["-XX:TieredStopAtLevel=1", "-XX:-UsePerfData", "-cp", "java", "J"]), folder);
        }
    }
    hold("java", fits(&o), &o);
    wrong
}

/// Each case with each release and dialect it names, with `run`, compiled, in Java, and by check and lint. A program which runs is compiled
/// and translated for the first release of its case, one which is refused for each.
#[test]
fn host_variable_cases() {
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("host-variables-{}", std::process::id()));
    if let Err(why) = native::options() {
        eprintln!("Skipped: compiled programs which run: {why}.");
    }
    let cases = selection::selected(cases(), |c| &c.id);
    let runs: Vec<(&Case, &String, &String, bool)> =
        cases.iter().flat_map(|c| c.sql.iter().enumerate().flat_map(move |(n, sql)| c.dialects.iter().map(move |d| (c, sql, d, n == 0)))).collect();
    let wrong: Vec<String> = parallel::each(&runs, || (), |_, (case, sql, dialect, builds)| {
        let folder = work.join(format!("{}-{}-{dialect}", case.id, sql.replace([':', '.'], "-")));
        faults(case, &folder, sql, dialect, *builds)
    })
    .into_iter()
    .flatten()
    .collect();
    assert!(wrong.is_empty(), "{} of {} runs:\n{}", wrong.len(), runs.len(), wrong.join("\n\n"));
    println!("{} cases, {} runs", cases.len(), runs.len());
    let _ = fs::remove_dir_all(&work);
}

/// Each row of the table which names this file has a case, and each case its row; no id is there twice, and each names its page.
#[test]
fn every_row_has_its_case() {
    let table = fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../design/cases/procobol-host-variables.tsv")).unwrap();
    let rows: Vec<Vec<&str>> = table.lines().skip(1).map(|l| l.split('\t').collect()).collect();
    let cases = cases();
    let ids: BTreeSet<&str> = cases.iter().map(|c| c.id.as_str()).collect();
    assert_eq!(ids.len(), cases.len(), "an id is there twice");
    let with_case: BTreeSet<String> = cases.iter().map(Case::row).collect();
    let mut wrong: Vec<String> = with_case.iter().filter(|c| !rows.iter().any(|r| r[0] == **c)).map(|c| format!("{c} has no row")).collect();
    wrong.extend(rows.iter().filter(|r| r[7].contains("host_variable_cases.rs::host_variable_cases") && !with_case.contains(r[0])).map(|r| format!("{} has no case", r[0])));
    wrong.extend(cases.iter().filter(|c| !c.title.ends_with(')')).map(|c| format!("{} names no page", c.title)));
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// The guide has the same programs and the same message in the three languages; the message is that of its first program with
/// `--sql oracle:11.2`, whose lines are in the case PHV-420 too.
#[test]
fn the_guide_in_three_languages_pcb_00214() {
    let [english, chinese, japanese] = PAGES.map(blocks);
    assert_eq!(english, chinese);
    assert_eq!(english, japanese);
    let (guide, cases) = (guide(), cases());
    let case = cases.iter().find(|c| c.id == "phv-420").unwrap();
    let said = said_for(case.section("told").unwrap().lines().next().unwrap().strip_prefix("1 ").unwrap(), "oracle:11.2");
    assert_eq!(english[1].trim(), said);
    let clause = guide["refused.data"].trim().trim_end_matches('.');
    assert!(case.source.contains(clause) && case.source.contains(guide["refused.code"].trim()), "{}", case.source);
}

/// The graph of a program which is refused is that of the release which takes it, and tells no refusal, as for one of COPY: PHV-420
/// (Database Error Messages 11.2, PCB-00214). So is that of a VARCHAR of level 49, PHV-458: the statement uses A, which it writes, and
/// defines its two items.
#[test]
fn the_graph_is_that_of_12_1_pcb_00214() {
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("host-variables-graph-{}", std::process::id()));
    let _ = fs::remove_dir_all(&work);
    let cases = cases();
    for id in ["phv-420", "phv-424-values", "phv-424-cursor", "phv-447-into"] {
        let case = cases.iter().find(|c| c.id == id).unwrap();
        // One folder for both, as the graph has the paths of the files.
        let folder = work.join(id);
        fs::create_dir_all(&folder).unwrap();
        fs::write(folder.join("a.cbl"), &case.source).unwrap();
        // `--precompiler-option A=B` of the case, as the project has it.
        let options: Vec<&str> = case.options.iter().filter(|o| *o != "--precompiler-option").map(String::as_str).collect();
        let graph = |version: &str| {
            fs::write(folder.join("cobaltite.toml"), format!("[source]\ndialect = \"mf\"\nsql = \"oracle\"\npro-cobol = \"{version}\"\nprecompiler-options = {options:?}\n")).unwrap();
            let name = format!("../graph-{id}-{version}");
            let o = output(Command::new(env!("CARGO_BIN_EXE_cobaltite")).args(["analyze", "--project", ".", "--compress", "none", "-o", &name]), &folder);
            assert!(o.status.success(), "{id} {version}: {}", told(&o));
            let read = |file: &str| fs::read_to_string(folder.join(&name).join(file)).unwrap();
            let manifest: serde_json::Value = serde_json::from_str(&read("manifest.json")).unwrap();
            assert!(manifest["units"]["a.cbl"].is_object(), "{manifest}");
            assert!(!manifest.to_string().contains("PCB-00214"), "{manifest}");
            (read("graph.ndjson"), read("links.jsonl"), read("shared.jsonl"), manifest["units"]["a.cbl"]["warnings"].clone())
        };
        let (refused, taken) = (graph("11.2"), graph("12.1"));
        assert!(refused.0.contains("\"A\""), "{id}: {}", refused.0);
        assert_eq!(refused, taken, "{id}");
        if id == "phv-447-into" {
            let has = |label: &str, to: &str| refused.0.lines().any(|l| l.contains(&format!("\"label\":\"{label}\"")) && l.contains(to));
            assert!(refused.0.lines().any(|l| l.contains("statement:J//#2 USES data:J/A\"") && l.contains("\"access\":\"write\"")), "{}", refused.0);
            assert!(has("DEFINES_INTO", "statement:J//#2 DEFINES_INTO definitions:J/A.A-L#") && has("DEFINES_INTO", "statement:J//#2 DEFINES_INTO definitions:J/A.A-T#"), "{}", refused.0);
            // The second statement is the SELECT.
            assert!(!refused.0.contains("statement:J//#2 USES data:J/A.A-"), "{}", refused.0);
        }
    }
    let _ = fs::remove_dir_all(&work);
}

/// `pro-cobol` of a project counts as `--sql oracle:V` does, in every command: PHV-420 with 11.2 and with 8.1.6, whose third number is in
/// the message, and PHV-421 with 12.1 (Database Error Messages 8.1.6 and 11.2, PCB-00214; release notes of 12.1, bug 9266470). At 12.1
/// each command exits 0 (lint reports only its SQL005 warning on this program) and Java is translated into classes.
#[test]
fn the_version_of_a_project_pcb_00214() {
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("host-variables-project-{}", std::process::id()));
    let _ = fs::remove_dir_all(&work);
    let cases = cases();
    let find = |id: &str| cases.iter().find(|c| c.id == id).unwrap();
    let said = find("phv-420").section("told").unwrap().lines().next().unwrap().strip_prefix("1 ").unwrap();
    let native = native::options();
    if let Err(why) = native {
        eprintln!("Skipped: the compiled program which runs: {why}.");
    }
    for version in ["8.1.6", "11.2", "12.1"] {
        let refused = version != "12.1";
        let case = find(if refused { "phv-420" } else { "phv-421" });
        let folder = work.join(version);
        fs::create_dir_all(folder.join("java")).unwrap();
        fs::write(folder.join("a.cbl"), &case.source).unwrap();
        fs::write(folder.join("in.toml"), format!("format = 1\n{}", case.section("input").unwrap())).unwrap();
        fs::write(folder.join("cobaltite.toml"), format!("[source]\ndialect = \"mf\"\nsql = \"oracle\"\npro-cobol = \"{version}\"\n")).unwrap();
        let ask = |command: &str, more: &[&str]| output(Command::new(env!("CARGO_BIN_EXE_cobaltite")).args([command, "--project", ".", "a.cbl"]).args(more), &folder);
        let count = |o: &Output| told(o).matches(&said_for(said, &format!("oracle:{version}"))).count();
        for (command, more) in [("run", &["--input", "in.toml"][..]), ("compile", &["-o", "made"]), ("java", &["-o", "java"]), ("check", &[]), ("lint", &[])] {
            if refused {
                let o = ask(command, more);
                assert_eq!(count(&o), 1, "{version} {command}: {}", told(&o));
                assert!(o.status.code() != Some(0) || matches!(command, "check" | "lint"), "{version} {command}: {}", told(&o));
                assert!(command != "run" || o.stdout.is_empty(), "{version}: {}", told(&o));
                continue;
            }
            let given: Vec<&str> = if command == "compile" { native.unwrap_or_default().iter().map(String::as_str).chain(more.iter().copied()).collect() } else { more.to_vec() };
            if command == "compile" && native.is_err() {
                continue;
            }
            let mut o = ask(command, &given);
            if command == "lint" {
                // lint reports SQL005 (no WHENEVER, SQLCODE not tested) on this program and exits 1.
                let text = told(&o);
                assert!(o.status.code() == Some(0) || (o.status.code() == Some(1) && text.contains("[SQL005]")), "{version} lint: {text}");
                assert!(!text.contains("error:"), "{version} lint: {text}");
            } else {
                assert_eq!(o.status.code(), Some(0), "{version} {command}: {}", told(&o));
            }
            assert!(!told(&o).contains("PCB-00214"), "{version} {command}: {}", told(&o));
            if command == "java" {
                assert!(fs::read_dir(folder.join("java")).unwrap().next().is_some(), "{version} java made no class: {}", told(&o));
            }
            if command == "compile" {
                o = output(&mut Command::new(folder.join("made")), &folder);
            }
            if matches!(command, "run" | "compile") {
                assert_eq!((o.status.code(), trimmed(&String::from_utf8_lossy(&o.stdout))), (Some(0), trimmed(case.section("out").unwrap())), "{version} {command}: {}", told(&o));
            }
        }
        assert!(!refused || !folder.join("made").exists() && fs::read_dir(folder.join("java")).unwrap().next().is_none(), "{version}: something was made");
    }
    let _ = fs::remove_dir_all(&work);
}
