//! The order of the bytes behind an SQLDA of OpenESQL and Db2: the rows of `design/cases/openesql-sqlda.tsv` (design/openesql-sqlda.md).
//! Their programs are in `openesql_sqlda_cases.txt`, in the form of `library/mod.rs`, whose `--- warned` has the warnings of the run here:
//! each a whole one, or after `~` a part of the notice of a point. Pages: cck1742952470485, xmk1742952487196 and fnw1742952544182 of Visual
//! COBOL 12.0, BKDBDBDATAS021 and BKDBDBDATAS022 of 11.0, and db2a0179.htm and db2a0180.htm of the Db2 7 Application Development Guide.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

mod library;
mod native;
mod parallel;
mod selection;

use library::{cases, cobaltite, folder, shown, work, Case, Java};

const FILES: &[&str] = &["openesql_sqlda_cases.txt"];
const TEST: &str = "apps/cobaltite-cli/tests/openesql_sqlda.rs::order_of_bytes_behind_an_sqlda";

/// The word which names a case: `osd-008-comp-send`.
fn id(case: &Case) -> &str {
    case.title.split(' ').next().unwrap()
}

/// Lines with one space between their words, as numbers are displayed with blanks before them.
fn lines(text: &str) -> Vec<String> {
    text.lines().map(|l| l.split_whitespace().collect::<Vec<_>>().join(" ")).filter(|l| !l.is_empty()).collect()
}

/// Whether a run ended, displayed and warned as the case says.
fn is_right(case: &Case, o: &Output) -> bool {
    let errors = String::from_utf8_lossy(&o.stderr);
    let warned: Vec<&str> = errors.lines().filter_map(|l| l.strip_prefix("warning: ")).filter(|l| l.contains("SQLVAR(") || l.contains("USQ14")).collect();
    let expected: Vec<&str> = case.warned.iter().flat_map(|w| w.lines()).collect();
    let is_it = |(w, e): (&&str, &&str)| e.strip_prefix('~').map_or(w == e, |part| w.contains(part));
    o.status.success() == case.ends_well
        && lines(&String::from_utf8_lossy(&o.stdout)) == lines(&case.out)
        && case.told.as_ref().is_none_or(|t| errors.contains(t.as_str()))
        && warned.len() == expected.len()
        && warned.iter().zip(&expected).all(is_it)
}

fn javac(folder: &Path, runtime: Option<&Path>, files: &[String]) -> Output {
    let mut c = Command::new("javac");
    c.args(["-J-XX:TieredStopAtLevel=1", "-J-XX:+UseSerialGC", "-J-XX:-UsePerfData", "-encoding", "UTF-8", "-nowarn", "-d", "."]);
    if let Some(classes) = runtime {
        c.arg("-cp").arg(classes);
    }
    c.args(files).current_dir(folder).output().expect("javac has to be on the PATH")
}

fn java_files(folder: &Path) -> Vec<String> {
    fs::read_dir(folder).unwrap().flatten().filter_map(|e| e.file_name().into_string().ok()).filter(|n| n.ends_with(".java")).collect()
}

/// The classes of the runtime, which are the same for all programs: compiled once, with the first case.
fn runtime(work: &Path, case: &Case) -> PathBuf {
    let runtime = work.join("runtime");
    fs::create_dir_all(&runtime).unwrap();
    fs::write(runtime.join("m.cbl"), &case.source).unwrap();
    let made = cobaltite("java", case, &runtime).args(["-o", "."]).output().unwrap();
    assert!(made.status.success(), "{}", shown(&made));
    let made = javac(&runtime, None, &java_files(&runtime));
    assert!(made.status.success(), "{}", shown(&made));
    fs::remove_file(runtime.join("M.class")).unwrap();
    runtime
}

/// What is wrong with a case in Java.
fn in_java(case: &Case, here: &Path, runtime: &Path) -> Option<String> {
    let made = cobaltite("java", case, here).args(["-o", "java"]).output().unwrap();
    if case.java == Java::Refused {
        let why = case.told_by_java.as_ref().expect("it is told why it is refused");
        return (made.status.success() || !shown(&made).contains(why.as_str())).then(|| format!("translated: {}", shown(&made)));
    }
    if !made.status.success() {
        return Some(format!("translated: {}", shown(&made)));
    }
    let own = here.join("java");
    let files: Vec<String> = java_files(&own).into_iter().filter(|n| !runtime.join(n).with_extension("class").exists()).collect();
    let made = javac(&own, Some(runtime), &files);
    if !made.status.success() {
        return Some(format!("javac: {}", shown(&made)));
    }
    let classes = std::env::join_paths([own.as_path(), runtime]).unwrap();
    let mut java = Command::new("java");
    java.args(["-XX:TieredStopAtLevel=1", "-XX:+UseSerialGC", "-XX:-UsePerfData", "-cp"]).arg(classes).arg("M").current_dir(here).stdin(Stdio::null());
    let ran = java.env("COBALTITE_INPUT", here.join("in.toml")).output().unwrap();
    let _ = fs::remove_dir_all(&own);
    (!is_right(case, &ran)).then(|| format!("java: {}", shown(&ran)))
}

/// What is wrong with a case compiled.
fn compiled(case: &Case, here: &Path, options: &[String]) -> Option<String> {
    let made = cobaltite("compile", case, here).args(options).args(["-o", "program"]).output().unwrap();
    if !case.compiled {
        return (made.status.success() || !shown(&made).contains(case.told.as_ref().unwrap().as_str())).then(|| format!("compile: {}", shown(&made)));
    }
    if !made.status.success() {
        return Some(format!("compile: {}", shown(&made)));
    }
    let ran = Command::new(here.join("program")).current_dir(here).stdin(Stdio::null()).env("COBALTITE_INPUT", here.join("in.toml")).output().unwrap();
    (!is_right(case, &ran)).then(|| format!("compiled: {}", shown(&ran)))
}

/// Each program with `run`, compiled and in Java: what it displays, how it ends, its warnings and the words of a refusal.
#[test]
fn order_of_bytes_behind_an_sqlda() {
    let work = work("openesql-sqlda");
    let options = native::options();
    if let Err(why) = options {
        eprintln!("Skipped: compiled programs: {why}.");
    }
    let all = cases(FILES);
    let runtime = runtime(&work, &all[0]);
    let cases = selection::selected(all, id);
    let wrong: Vec<String> = parallel::each(&cases, || (), |_, case| {
        let here = folder(&work, case);
        let ran = cobaltite("run", case, &here).args(["--input", "in.toml"]).output().unwrap();
        let mut wrong: Vec<String> = (!is_right(case, &ran)).then(|| format!("run: {}", shown(&ran))).into_iter().collect();
        if let Ok(options) = options {
            wrong.extend(compiled(case, &here, options));
        }
        wrong.extend(in_java(case, &here, &runtime));
        fs::remove_dir_all(&here).unwrap();
        (!wrong.is_empty()).then(|| format!("{}\n{}", case.title, wrong.join("\n")))
    })
    .into_iter()
    .flatten()
    .collect();
    assert!(wrong.is_empty(), "{} of {} cases differ:\n{}", wrong.len(), cases.len(), wrong.join("\n\n"));
    fs::remove_dir_all(&work).unwrap();
}

/// The table and the programs have the same rows, and a row says of each way what its programs say.
#[test]
fn rows_and_programs() {
    let selection = selection::Selection::given();
    let table = fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../design/cases/openesql-sqlda.tsv")).unwrap().replace("\r\n", "\n");
    let mut programs: BTreeMap<String, Vec<Case>> = BTreeMap::new();
    for case in cases(FILES) {
        assert!(case.ends_well || case.told.is_some(), "{}", case.title);
        programs.entry(id(&case)[..7].to_uppercase()).or_default().push(case);
    }
    let mut ids: Vec<&str> = programs.values().flatten().map(id).collect();
    let all = ids.len();
    ids.sort_unstable();
    ids.dedup();
    assert_eq!(ids.len(), all, "an id twice");
    for line in table.lines().skip(1) {
        let row: Vec<&str> = line.split('\t').collect();
        let Some(of) = programs.remove(row[0]) else {
            assert!(!row[7].contains(TEST), "{} has no program", row[0]);
            continue;
        };
        if !selection.has(row[0]) {
            continue;
        }
        let java = if of.iter().all(|c| c.java == Java::Refused) { "no" } else { "yes" };
        assert_eq!(row[4..7], ["yes", "yes", java], "{}", row[0]);
        assert!(row[7].split("; ").any(|t| t == TEST), "{}", row[0]);
        let is_refused = of.iter().all(|c| c.told.is_some());
        assert_eq!(row[8] == "refused", is_refused, "{}", row[0]);
    }
    assert!(programs.is_empty(), "programs without a row: {:?}", programs.keys());
}

/// OSD-027: `check`, `lint` and the graph take the SQLDA as a whole, as SQLTYPE is a value of the run: they neither warn of the order of
/// the bytes nor refuse the points USQ142 and USQ143.
#[test]
fn check_lint_and_graph_do_not_read_sqltype() {
    let work = work("openesql-sqlda-check");
    for wanted in ["osd-008-comp-send", "osd-017-448-comp-0", "osd-022-comp-send", "osd-037-none-500-comp-send"] {
        let case = cases(FILES).into_iter().find(|c| id(c) == wanted).unwrap();
        let here = folder(&work, &case);
        for (command, more) in [("check", &["--json", "--for", "run,compile,java"][..]), ("lint", &[])] {
            let o = cobaltite(command, &case, &here).args(more).output().unwrap();
            let all = shown(&o);
            assert!(o.status.code().is_some_and(|c| c < 2) && !all.contains("USQ14") && !all.contains("8192") && !all.contains("COMP-5 item"), "{wanted}, {command}: {all}");
        }
        // analyze reads a project: its [source] has the precompiler of the case.
        let sql = case.sql.as_ref().map_or(String::new(), |s| format!("sql = \"{s}\"\n"));
        fs::write(here.join("cobaltite.toml"), format!("[project]\nname = \"t\"\nsources = [\".\"]\n\n[source]\nformat = \"free\"\ndialect = \"mf\"\n{sql}")).unwrap();
        let o = run_in(&here, &["analyze", "--compress", "none", "-o", "graph"]);
        let all = shown(&o);
        assert!(o.status.success() && !all.contains("USQ14") && !all.contains("8192") && !all.contains("COMP-5 item"), "{wanted}, analyze: {all}");
    }
    fs::remove_dir_all(&work).unwrap();
}

/// The case of this word, in a folder of its own.
fn one(work: &Path, wanted: &str) -> (Case, PathBuf) {
    let case = cases(FILES).into_iter().find(|c| id(c) == wanted).unwrap();
    let here = folder(work, &case);
    (case, here)
}

fn run_in(here: &Path, arguments: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_cobaltite")).args(arguments).current_dir(here).stdin(Stdio::null()).env_remove("COBALTITE_INPUT").output().unwrap()
}

/// The precompiler of a project file reaches the run as that of `--sql` does (OSD-020, OSD-013, OSD-037; Table 33, db2a0180.htm): a COMP-5
/// item with SQLTYPE 500 is the number with Db2 and OpenESQL, and the point USQ142 without a precompiler; also compiled.
#[test]
fn precompiler_of_the_project_file_db2a0180() {
    let work = work("openesql-sqlda-project");
    let (_, here) = one(&work, "osd-023");
    for (sql, is_told) in [("sql = \"db2\"\n", true), ("sql = \"openesql\"\n", true), ("", false)] {
        fs::write(here.join("cobaltite.toml"), format!("[source]\nformat = \"free\"\ndialect = \"mf\"\n{sql}")).unwrap();
        let mut all = vec![run_in(&here, &["run", "--project", ".", "--input", "in.toml", "m.cbl"])];
        if let Ok(options) = native::options() {
            let options: Vec<&str> = options.iter().map(String::as_str).collect();
            let made = run_in(&here, &[&["compile", "--project", ".", "-o", "program"], &options[..], &["m.cbl"]].concat());
            assert!(made.status.success(), "{sql}: {}", shown(&made));
            all.push(Command::new(here.join("program")).current_dir(&here).stdin(Stdio::null()).env("COBALTITE_INPUT", here.join("in.toml")).output().unwrap());
        }
        for o in &all {
            let errors = String::from_utf8_lossy(&o.stderr);
            match is_told {
                true => assert!(o.status.success() && lines(&String::from_utf8_lossy(&o.stdout)) == ["sent 11"] && !errors.contains("SQLVAR("), "{sql}: {}", shown(o)),
                false => assert!(!o.status.success() && errors.contains("(USQ142 "), "{sql}: {}", shown(o)),
            }
        }
    }
    fs::remove_dir_all(&work).unwrap();
}

/// OSD-033: a rule file which does not tell the order of the bytes: refused before the run, and the remedy of the guide, `byte-order` in
/// that file, runs the program.
#[test]
fn rule_file_without_the_order_of_the_bytes() {
    let work = work("openesql-sqlda-rules");
    let (_, here) = one(&work, "osd-009-comp5");
    for (order, is_told) in [("unknown", false), ("little-endian", true)] {
        fs::write(here.join("own.toml"), format!("format = 1\nname = 'own'\nextends = ['MF']\n\n[run]\nbyte-order = \"{order}\"\n")).unwrap();
        let o = run_in(&here, &["run", "--format", "FREE", "--dialect", "MF", "--rules", "own.toml", "--sql", "openesql", "--input", "in.toml", "m.cbl"]);
        match is_told {
            true => assert!(o.status.success() && lines(&String::from_utf8_lossy(&o.stdout)) == ["sent 11"], "{}", shown(&o)),
            false => assert!(!o.status.success() && o.stdout.is_empty() && shown(&o).contains("there is no rule for run.byte-order"), "{}", shown(&o)),
        }
    }
    fs::remove_dir_all(&work).unwrap();
}

/// The warning in the document of `run --json` (docs/using/json.md, "IDs"): one diagnostic for the item, with the ID which the runtime
/// and the list of IDs have.
#[test]
fn warning_in_the_document_cck1742952470485() {
    assert_eq!(cobaltite_semantics::ids::RUN_SQLDA_ORDER, cobaltite_runtime::sql::SQLDA_ORDER);
    let work = work("openesql-sqlda-json");
    for (wanted, line) in [("osd-008-odd-and-even", "SQLVAR(1) is at X, which is COMP"), ("osd-039-values", "the indicator of SQLVAR(1) is at I, which is COMP")] {
        let (_, here) = one(&work, wanted);
        let o = run_in(&here, &["run", "--json", "--format", "FREE", "--dialect", "MF", "--sql", "openesql", "--input", "in.toml", "m.cbl"]);
        let document: serde_json::Value = serde_json::from_slice(&o.stdout).unwrap_or_else(|e| panic!("{e}: {}", shown(&o)));
        let told: Vec<&serde_json::Value> = document["diagnostics"].as_array().unwrap().iter().filter(|d| d["id"] == "run.sql.sqlda-order").collect();
        assert!(told.len() == 1 && told[0]["severity"] == "warning" && told[0]["kind"] == "uncertain" && told[0]["text"].as_str().unwrap().starts_with(line), "{wanted}: {document:#}");
    }
    fs::remove_dir_all(&work).unwrap();
}

/// OSD-058: big-endian rules with MF:VC-2.3-U2: 448 with a COMP and with a COMP-5 length give the text, with no warning and no point
/// (HRDBRHESQL18 of Enterprise Developer 2.3, rhesql18.htm of Server Express 5.1; our rule file says the order of the bytes).
#[test]
fn big_endian_rules_with_mf_vc_2_3_u2() {
    let work = work("openesql-sqlda-big-endian");
    let all = cases(FILES);
    let options = native::options();
    if let Err(why) = &options {
        eprintln!("Skipped: compiled programs: {why}.");
    }
    let runtime = runtime(&work, &all[0]);
    let rules = "format = 1\nname = 'own'\nextends = ['MF']\nsyntax = 'MF:VC-2.3-U2'\n\n[run]\nbyte-order = \"big-endian\"\n";
    let input = "format = 1\nother-sql = { sqlcode = 0 }\n[[sql]]\nstatement = \"SELECT B FROM T\"\nrows = [[\"abc\"]]\n";
    for usage in ["comp", "comp-5"] {
        let mut case = all[0].clone();
        case.title = format!("osd-058-448-{usage} Big-endian rules with MF:VC-2.3-U2");
        case.dialect = "MF".into();
        case.sql = Some("openesql".into());
        case.rules = Some("own.toml".into());
        case.source = format!(
            "identification division.\nprogram-id. M.\ndata division.\nworking-storage section.\n\
01 SQLCODE pic s9(9) comp-5.\n01 Q pic x(60).\n01 E pic -(19)9.\n01 SQLDA.\n  05 SQLDAID pic x(8).\n\
  05 SQLDABC pic s9(9) comp-5.\n  05 SQLN pic s9(4) comp-5 value 3.\n  05 SQLD pic s9(4) comp-5 value 1.\n\
  05 SQLVAR occurs 3.\n    10 SQLTYPE pic s9(4) comp-5.\n    10 SQLLEN pic s9(4) comp-5.\n    10 SQLDATA pointer.\n\
    10 SQLIND pointer.\n    10 SQLNAME.\n      49 SQLNAMEL pic s9(4) comp-5 value 0.\n      49 SQLNAMEC pic x(30).\n\
01 X.\n  49 XL pic s9(4) {usage}.\n  49 XT pic x(20).\n01 I pic s9(4) comp-5 value 0.\nprocedure division.\n\
move 448 to SQLTYPE(1)\nmove 20 to SQLLEN(1)\nset SQLDATA(1) to address of X\nset SQLIND(1) to address of I\n\
exec sql declare C1 cursor for select B from T end-exec\nexec sql open C1 end-exec\n\
exec sql fetch C1 using descriptor :SQLDA end-exec\nmove XL to E display E display XT(1:3).\nstop run.\n"
        );
        case.input = Some(input.to_string());
        case.out = "3\nabc".into();
        case.warned = None;
        case.told = None;
        case.ends_well = true;
        case.compiled = true;
        case.java = Java::Runs;
        let here = folder(&work, &case);
        fs::write(here.join("own.toml"), rules).unwrap();
        let ran = cobaltite("run", &case, &here).args(["--input", "in.toml"]).output().unwrap();
        assert!(is_right(&case, &ran), "run, {usage}: {}", shown(&ran));
        if let Ok(options) = &options {
            if let Some(wrong) = compiled(&case, &here, options) {
                panic!("compiled, {usage}: {wrong}");
            }
        }
        if let Some(wrong) = in_java(&case, &here, &runtime) {
            panic!("java, {usage}: {wrong}");
        }
        fs::remove_dir_all(&here).unwrap();
    }
    fs::remove_dir_all(&work).unwrap();
}

/// The example of docs/using/input/openesql.md, "The order of bytes behind an SQLDA": the program as it was gives the warning which the page
/// quotes, and the number with its bytes swapped; with the line of the page, or with COMP-5, it gives the number (cck1742952470485). The
/// messages which the page quotes are those of the programs of `order_of_bytes_behind_an_sqlda`.
#[test]
fn example_of_the_guide() {
    let docs = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs");
    let work = work("openesql-sqlda-guide");
    let mut blocks_before = None;
    for page in ["using/input/openesql.md", "zh/using/input/openesql.md", "ja/using/input/openesql.md"] {
        let text = fs::read_to_string(docs.join(page)).unwrap().replace('\r', "");
        let part = text.split("<a id=\"sqlda-order-of-bytes\"></a>").nth(1).unwrap_or_else(|| panic!("{page} has no part on it"));
        let part = part.split("\n## ").nth(1).unwrap();
        let blocks: Vec<String> = part.split("```").skip(1).step_by(2).map(|b| b.split_once('\n').unwrap().1.to_string()).collect();
        let [program, input, command, warning, line] = &blocks[..] else { panic!("{page}: {} blocks", blocks.len()) };
        // The same in each language.
        assert!(blocks_before.as_ref().is_none_or(|b| *b == blocks), "{page}");
        fs::write(work.join("EMPNO.cbl"), program).unwrap();
        fs::write(work.join("answers.toml"), input).unwrap();
        let run = |file: &str| {
            let words: Vec<&str> = command.trim().split(' ').collect();
            assert_eq!((words[0], words[words.len() - 1]), ("cobaltite", "EMPNO.cbl"), "{command}");
            let own = &words[1..words.len() - 1];
            Command::new(env!("CARGO_BIN_EXE_cobaltite")).args(own).arg(file).current_dir(&work).stdin(Stdio::null()).env_remove("COBALTITE_INPUT").output().unwrap()
        };
        let o = run("EMPNO.cbl");
        assert!(o.status.success() && String::from_utf8_lossy(&o.stdout).trim() == "1792" && String::from_utf8_lossy(&o.stderr).contains(warning.trim()), "{page}: {}", shown(&o));
        // The line goes behind that which sets SQLTYPE.
        let set = program.lines().find(|l| l.contains("TO SQLTYPE(1)")).unwrap();
        for changed in [program.replace(set, &format!("{set}\n{}", line.trim_end())), program.replace("PIC S9(4) COMP.", "PIC S9(4) COMP-5.")] {
            assert_ne!(changed, *program);
            fs::write(work.join("CHANGED.cbl"), &changed).unwrap();
            let o = run("CHANGED.cbl");
            assert!(o.status.success() && String::from_utf8_lossy(&o.stdout).trim() == "7" && !String::from_utf8_lossy(&o.stderr).contains("SQLVAR("), "{page}: {}", shown(&o));
        }
        blocks_before = Some(blocks);
    }
    fs::remove_dir_all(&work).unwrap();
}
