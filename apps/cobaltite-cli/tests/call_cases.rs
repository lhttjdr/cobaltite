//! CALL, parameters, return values, state, ENTRY, EXTERNAL, scope and recursion of Micro Focus: the rows of `design/cases/calls.tsv`
//! which are right, each a program in `call_cases.txt` with the page it rests on. `run`, the compiled program and Java have to
//! show the same, end with the same status of the process, and tell the same where the run stops.
//!
//! `linkage_part_cases.txt` has those of `design/cases/mf-linkage-parts.tsv` in the same form: parts of items of LINKAGE which go
//! beyond their end. `address_cases.txt` has more programs of the rows on the address of an item which a parameter redefines: `calls-1114-group`
//! is one of CALLS-1114, whose first one is in `call_cases.txt`. `shared_storage_cases.txt` has those of `design/cases/shared-storage.tsv`,
//! each for Micro Focus and IBM; `-reached` is the same program where the statement comes to the operand which is not there.
//! `own_part_cases.txt` has those of `design/cases/own-part.tsv`: `owp-001-ibm` is OWP-001 for IBM.
//! `string_turn_cases.txt` has those on operands of STRING and UNSTRING which are not there: `calls-1720-mf` is CALLS-1720 for Micro Focus.
//! `mixed_dialects_cases.txt` has those with programs of two dialects: `called IBM` behind the dialect is that of the files in `sub`, which a
//! program of Micro Focus can name only by a call prototype or a prototype with AS (HRLHLHPDF804). `contained_cases.txt` has those of
//! `design/cases/calls.tsv` on programs within another one. `chain_values_cases.txt` has those on the values of CHAIN USING, and `level_66_cases.txt`
//! those of `design/cases/move-arithmetic.tsv` on MOVE of a level 66 in several dialects.
//!
//! A case starts with `=== <id> <what it is> (<page>)`; `calls-012` is the row CALLS-012 of the table. The line after it has the status (`stops`: any but that of a program which ended
//! well; with `windows` behind it that of Windows, which takes all of the number, where the others keep its low 8 bits), the dialect, and for compiled programs and Java `yes`, `no` (refused there, not yet, with the words of `--- not yet`: `not_yet/mod.rs`) or `wrong` (a known defect,
//! `defect` in the table: what the case has is what the page tells, and the test fails when that way does it; who corrects it writes `yes`)
//! `stops` is such a defect whose run stops, with the words of `--- not yet (<way>)`,
//! or `open` (`unsettled` in the table: not run here). `run` can have them too, and is `yes` without. `unspecified URR061` is a point of
//! `docs/unspecified-behaviour.md` which stops the program by default: each way is run so first, and then with the point accepted,
//! which is what the case has; with several, as `UCA078,UCA067`, the first one stops it by default, and all are accepted then. A line `*>file <name>` starts another file, given to the command after the first.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

mod native;
mod not_yet;
mod parallel;
mod selection;

use not_yet::NotYet;

/// Addresses of 4 bytes, but for the cases with `$SET P64`, which is the default without the rule (micro_focus_p64.rs of cobaltite-interp).
const RULES: &str = "format = 1\nname = 'unix-mf'\nextends = ['MF']\nplatform = 'unix'\n[storage]\naddress = 4\n";

struct Case {
    title: String,
    status: Option<i32>,
    /// Both statuses as the row tells them, where that of Windows is another one: `status 7 (Windows: 263)`.
    on_both: Option<String>,
    /// `GC+IBM` is GC with `--rules GC,GC+IBM`, and with a name which ends in `.toml` it has that rule file of this folder.
    dialect: String,
    /// The encoding of the source, where it is not UTF-8.
    encoding: Option<String>,
    /// The dialect of the files in `sub`, where that is another one, and their rule file.
    called: Option<String>,
    rules: Option<String>,
    run: String,
    compiled: String,
    java: String,
    source: String,
    /// The other files, by their names.
    others: Vec<(String, String)>,
    out: String,
    told: Option<String>,
    /// The codes of points, of which the first one stops the program by default: the case is what it does where all are accepted.
    unspecified: Vec<String>,
}

fn cases(file: &str) -> Vec<Case> {
    let text = not_yet::cases_of(file);
    let mut all = Vec::new();
    for case in text.split("=== ").skip(1) {
        let (title, rest) = case.split_once('\n').unwrap();
        let (facts, rest) = rest.split_once('\n').unwrap();
        let facts: Vec<&str> = facts.strip_prefix("--- ").unwrap().split(' ').collect();
        let fact = |name: &str| facts[facts.iter().position(|f| *f == name).unwrap_or_else(|| panic!("{title}: no {name}")) + 1].to_string();
        let (source, rest) = rest.split_once("--- out\n").unwrap();
        let (out, told) = rest.split_once("--- told\n").map_or((rest, None), |(out, told)| (out, Some(told.trim_end().to_string())));
        let mut files = source.split("*>file ");
        let source = files.next().unwrap();
        let others = files.map(|f| f.split_once('\n').unwrap()).map(|(name, text)| (name.to_string(), text.to_string())).collect();
        all.push(Case {
            title: title.to_string(),
            status: match facts.iter().position(|f| *f == "windows").filter(|_| cfg!(windows)) {
                Some(at) => Some(facts[at + 1].parse().unwrap()),
                None => fact("status").parse().ok(),
            },
            on_both: facts.contains(&"windows").then(|| format!("status {} (Windows: {})", fact("status"), fact("windows"))),
            dialect: fact("dialect"),
            encoding: facts.contains(&"encoding").then(|| fact("encoding")),
            called: facts.contains(&"called").then(|| fact("called")),
            rules: facts.contains(&"rules").then(|| fact("rules")),
            run: if facts.contains(&"run") { fact("run") } else { "yes".to_string() },
            compiled: fact("compiled"),
            java: fact("java"),
            source: source.to_string(),
            others,
            out: out.trim_end_matches('\n').to_string(),
            told,
            unspecified: facts.iter().position(|f| *f == "unspecified").map_or(Vec::new(), |at| facts[at + 1].split(',').map(str::to_string).collect()),
        });
    }
    all
}

/// Each row of the table which names this test has its case, and each case its row, and both tell the same of it.
#[test]
fn table_and_cases() {
    let table = fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../design/cases/calls.tsv")).unwrap();
    let cases = cases("call_cases.txt");
    let id = |c: &Case| c.title.split(' ').next().unwrap().to_uppercase();
    let mut wrong = Vec::new();
    let mut rows = Vec::new();
    for line in table.lines().skip(1) {
        let row: Vec<&str> = line.split('\t').collect();
        assert_eq!(row.len(), 9, "{line}");
        rows.push(row[0].to_string());
        let Some(case) = cases.iter().find(|c| id(c) == row[0]) else {
            // A row of another test, or of a form which nobody looked at.
            if row[7].contains("call_cases.rs::call_cases") {
                wrong.push(format!("{} has no case", row[0]));
            }
            continue;
        };
        // Seen on every system, as the status of the other one is compared only there.
        if row[2].contains("(Windows: ") != case.on_both.is_some() || case.on_both.as_ref().is_some_and(|both| !row[2].contains(both.as_str())) {
            wrong.push(format!("{} has \"{}\", and its case {:?}", row[0], row[2], case.on_both));
        }
        let marks = [&case.run, &case.compiled, &case.java];
        let state = match () {
            _ if marks.iter().any(|m| *m == "open") => "unsettled",
            _ if marks.iter().any(|m| *m == "wrong") => "defect",
            _ => "ok",
        };
        // What Java does not do yet can be a defect of it, and what no page settles can be what the three ways agree on.
        let is_other = row[8] == "refused" || row[8] == "unsettled" || row[8] == "defect" && marks.iter().any(|m| *m == "no");
        if state != row[8] && !(state == "ok" && is_other) {
            wrong.push(format!("{} is {} in the table, and {state} by its case", row[0], row[8]));
        }
        // One which is open is not run here.
        if row[7].contains("apps/cobaltite-cli/tests/call_cases.rs::call_cases") == (state == "unsettled") {
            wrong.push(format!("{} names another test", row[0]));
        }
        let known = ["yes", "no", "wrong", "open"];
        wrong.extend(marks.iter().filter(|m| !known.contains(&m.as_str())).map(|m| format!("{}: {m}", row[0])));
    }
    let ids: Vec<String> = cases.iter().map(id).collect();
    wrong.extend(ids.iter().filter(|i| !rows.contains(i)).map(|i| format!("{i} has no row")));
    for all in [&ids, &rows] {
        wrong.extend((1..all.len()).filter(|&i| all[..i].contains(&all[i])).map(|i| format!("{} is there twice", all[i])));
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// What is wrong with what a program did, by the mark of its case.
fn compared(case: &Case, how: &str, mark: &str, o: &Output, accepts: bool) -> Option<String> {
    match (mark, fits(case, how, o, accepts)) {
        ("wrong" | "stops", true) => Some(format!("{how}: right now; write `yes` in the case and change its row in the table")),
        ("wrong" | "stops", false) | (_, true) => None,
        (_, false) => Some(format!("{how}: {}", shown(o))),
    }
}

fn shown(o: &Output) -> String {
    format!("{:?}\n{}{}", o.status.code(), String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr))
}

/// Whether the program did what the case has.
///
/// `way`: `run`, `compiled` or `java`. `accepts`: with the point accepted which stops it by default.
fn fits(case: &Case, way: &str, o: &Output, accepts: bool) -> bool {
    if let (Some(code), false) = (case.unspecified.first(), accepts) {
        return !o.status.success() && o.stdout.is_empty() && String::from_utf8_lossy(&o.stderr).contains(&format!("({code} "));
    }
    let is_status = match case.status {
        Some(status) => o.status.code() == Some(status),
        None => !o.status.success(),
    };
    let out = String::from_utf8_lossy(&o.stdout).replace("\r\n", "\n");
    let errors = String::from_utf8_lossy(&o.stderr);
    // Java does not name the record (`three_ways/messages.tsv`).
    let is_told = |t: &String| errors.contains(t.as_str()) || way == "java" && t.split_once(" is used, but ").is_some_and(|(_, why)| errors.contains(&format!("a record is used, but {why}")));
    // Nor which of the items of a line with several subscripts it is.
    let is_one_of = |t: &String| way == "java" && t.strip_prefix("a subscript of ").and_then(|t| t.split_once(" is ")).is_some_and(|(name, why)| errors.lines().filter_map(|l| l.split_once("a subscript of ")).filter_map(|(_, l)| l.split_once(" is ")).any(|(names, w)| w == why && names.split(" or ").any(|n| n == name)));
    let is_told = |t: &String| is_told(t) || is_one_of(t);
    is_status && out.trim_end_matches('\n') == case.out && case.told.as_ref().is_none_or(is_told)
}

/// The class of the first program, which starts the run where none is called M: `Sub` for `PROGRAM-ID. "sub"`.
fn first_class(source: &str) -> String {
    let source = source.to_ascii_lowercase();
    let name = source.split_once("program-id.").map_or("m", |(_, rest)| rest.trim_start().trim_start_matches(['"', '\'']));
    let name = name.split(|c: char| !c.is_ascii_alphanumeric()).next().unwrap();
    name[..1].to_ascii_uppercase() + &name[1..]
}

fn javac(folder: &Path, classes: Option<&Path>, files: &[String]) -> Output {
    let mut c = Command::new("javac");
    c.args(["-J-XX:TieredStopAtLevel=1", "-J-XX:+UseSerialGC", "-J-XX:-UsePerfData", "-encoding", "UTF-8", "-nowarn", "-d", "."]);
    if let Some(classes) = classes {
        c.arg("-cp").arg(classes);
    }
    c.args(files).current_dir(folder).output().expect("javac has to be on the PATH")
}

#[test]
fn call_cases() {
    all_ways("call_cases.txt", 150);
}

/// [MF] `L(1:N)` of an item of LINKAGE takes what stands behind it in the storage which the program is given (HRLHLHEXAM04,
/// HRLHLHCLANU045F005), but not with SSRANGE"2" and "3" (HRCDRHCDIR6Q).
#[test]
fn linkage_part_cases() {
    all_ways("linkage_part_cases.txt", 60);
}

/// [IBM, MF] A statement stops for two operands which share storage only if both are there, and an operand which is not there is told only
/// if the statement comes to it: the rows of design/cases/shared-storage.tsv which name this test (HRLHLHDPF60RU031; Enterprise COBOL 6.4
/// Language Reference, PDF p. 327, for STRING p. 487).
#[test]
fn shared_storage_cases() {
    let table = fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../design/cases/shared-storage.tsv")).unwrap();
    let named: Vec<&str> = table.lines().filter(|l| l.contains("call_cases.rs::shared_storage_cases")).map(|l| l.split('\t').next().unwrap()).collect();
    let rows: Vec<String> = cases("shared_storage_cases.txt").iter().map(|c| c.title[..7].to_uppercase()).collect();
    let wrong: Vec<&str> = rows.iter().map(String::as_str).filter(|r| !named.contains(r)).chain(named.iter().copied().filter(|n| !rows.iter().any(|r| r == n))).collect();
    assert!(wrong.is_empty(), "only in the cases or only in the table: {wrong:?}");
    all_ways("shared_storage_cases.txt", 50);
}

/// [IBM, MF] More programs on the address of an item which a parameter redefines (Enterprise COBOL 6.4 Language Reference, pp. 261,
/// 264; HRLHLHPDF40K, HRLHLHPDFC03): groups, tables, the other dialect, one argument or two. Each belongs to a row which names this test.
#[test]
fn address_cases() {
    each_has_its_row("address_cases.txt", "call_cases.rs::address_cases");
    all_ways("address_cases.txt", 80);
}

/// The rows which name this test are those whose cases are in the file.
fn each_has_its_row(file: &str, test: &str) {
    rows_are_those_of(file, "calls.tsv", test);
}

fn rows_are_those_of(file: &str, table: &str, test: &str) {
    let table = fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../design/cases").join(table)).unwrap();
    let named: Vec<&str> = table.lines().filter(|l| l.contains(test)).map(|l| l.split('\t').next().unwrap()).collect();
    let row = |c: &Case| c.title.split(' ').next().unwrap().split('-').take(2).collect::<Vec<_>>().join("-").to_uppercase();
    let rows: Vec<String> = cases(file).iter().map(row).collect();
    let wrong: Vec<&str> = rows.iter().map(String::as_str).filter(|r| !named.contains(r)).chain(named.iter().copied().filter(|n| !rows.iter().any(|r| r == n))).collect();
    assert!(wrong.is_empty(), "only in the cases or only in the table: {wrong:?}");
}

/// [MF] More programs on the letters of the names of programs with CASE and FOLD-CALL-NAME (HRCDRHCDIR1R, HRCDRHCDIR3F, HRLHLHPDFX02):
/// `calls-1318-item` is one of CALLS-1318. Each belongs to a row which names this test.
#[test]
fn name_letters_cases() {
    each_has_its_row("name_letters_cases.txt", "call_cases.rs::name_letters_cases");
    all_ways("name_letters_cases.txt", 10);
}

/// [MF] A program called by the name of its file, whatever its PROGRAM-ID (prcall and cycomp of Server Express 2.0; HRLHLHPDF804): `calls-1560-item` is
/// one of CALLS-1560. Each belongs to a row which names this test.
#[test]
fn file_name_cases() {
    each_has_its_row("file_name_cases.txt", "call_cases.rs::file_name_cases");
    all_ways("file_name_cases.txt", 50);
    // The guide has the words with which CHAIN by the name of a file is refused, not yet (CALLS-1905).
    for page in [include_str!("../../../docs/using/calls.md"), include_str!("../../../docs/zh/using/calls.md"), include_str!("../../../docs/ja/using/calls.md")] {
        assert!(page.contains("`CHAIN of FOO, the file name of the program BAR, is not yet executed`"));
    }
}

/// A reference modification in a subscript is not one of the operand (HRLHLHCLANU045F005): the rows of design/cases/own-part.tsv which name
/// this test, for Micro Focus, IBM and GnuCOBOL. What `check` tells of the other rows is in `lint.rs`.
#[test]
fn own_part_cases() {
    rows_are_those_of("own_part_cases.txt", "own-part.tsv", "call_cases.rs::own_part_cases");
    all_ways("own_part_cases.txt", 120);
}

/// STRING and UNSTRING ask whether an operand is there when they come to it: behind an overflow, for a receiver without a piece and with a
/// POINTER which is not in the text they go on (HRLHLHPDFC07, HRLHLHPDFC0B; Enterprise COBOL 6.4 Language Reference, pp. 459, 460 and
/// 468; X3.23-1985, VI-133 and VI-138). `calls-1727-a-mf` is one of CALLS-1727, where the statement comes to the operand and the run stops.
/// Each belongs to a row which names this test.
#[test]
fn string_turn_cases() {
    each_has_its_row("string_turn_cases.txt", "call_cases.rs::string_turn_cases");
    all_ways("string_turn_cases.txt", 95);
    // The guide has the message with which Java stops, not yet, for characters which are not known (CALLS-1730).
    for page in [include_str!("../../../docs/using/string-subscripts.md"), include_str!("../../../docs/zh/using/string-subscripts.md"), include_str!("../../../docs/ja/using/string-subscripts.md")] {
        assert!(page.contains("`B is used, but what is in it is not known`") && page.contains("`the result of the function is used, but what is in it is not known`") && page.contains("`STRING FUNCTION TRIM(B) DELIMITED BY SIZE INTO R POINTER P`") && page.contains("`STRING W DELIMITED BY SIZE B DELIMITED BY SIZE INTO A`") && page.contains("`UNSTRING W DELIMITED BY \",\" INTO A T`") && page.contains("`IF P > 0`"));
    }
}

/// A program calls one of another dialect without RETURNING: RETURN-CODE goes to it as a number ("set to the value of the RETURN-CODE special
/// register in the called program", Enterprise COBOL 6.4 Language Reference, p. 24), and one of Micro Focus stops at the CALL of a program
/// without a system area (HRLHLHPDF804). `calls-1740-a` is one of CALLS-1740. Each belongs to a row which names this test.
#[test]
fn mixed_dialects_cases() {
    each_has_its_row("mixed_dialects_cases.txt", "call_cases.rs::mixed_dialects_cases");
    all_ways("mixed_dialects_cases.txt", 50);
}

/// Programs within another one: an item of the container in the header of a contained one, which is no parameter of it, and [MF] RETURNING
/// there (HRLHLHDPF602, HRLHLHPDF403; not for IBM, Enterprise COBOL 6.4 Language Reference, PDF p. 292). `calls-1520-num` is one of CALLS-1520.
/// Each belongs to a row which names this test.
#[test]
fn contained_cases() {
    each_has_its_row("contained_cases.txt", "call_cases.rs::contained_cases");
    all_ways("contained_cases.txt", 90);
}

/// [MF] CHAIN USING does what MOVE from the item to the parameter does, by the directives of the chaining program (HRLHLHPDF806, HRLHLHPDFA02):
/// `calls-2010-packed` is one of CALLS-2010. Each belongs to a row which names this test.
#[test]
fn chain_values_cases() {
    each_has_its_row("chain_values_cases.txt", "call_cases.rs::chain_values_cases");
    // The guide has the messages with which it stops, up to what a point adds and to the reasons.
    let all: String = cases("chain_values_cases.txt").iter().filter_map(|c| c.told.clone()).collect::<Vec<_>>().join("\n");
    for page in [include_str!("../../../docs/using/calls.md"), include_str!("../../../docs/zh/using/calls.md"), include_str!("../../../docs/ja/using/calls.md")] {
        let table = page.split_once("(`HRLHLHPDFA02`)").or(page.split_once("（`HRLHLHPDFA02`）")).unwrap().1.split("\n\n").find(|p| p.starts_with("| ")).unwrap();
        let rows: Vec<&str> = table.lines().skip(2).map(|l| l.split(" | ").nth(2).unwrap().split('`').nth(1).unwrap().trim_end_matches(['…', ' '])).collect();
        assert_eq!(rows.len(), 12);
        for message in rows {
            assert!(all.contains(message), "{message}");
        }
    }
    all_ways("chain_values_cases.txt", 120);
}

/// A level 66 of several items, or of a group, is a group for MOVE (HRLHLHPDF40L; Enterprise COBOL 6.4 Language Reference, PDF p. 257; X3.23-1985,
/// FIPS 21-2 PDF p. 271), but not for GnuCOBOL (cobc 3.2, measured): `num-786-ibm` is one of NUM-786. Each belongs to a row which names this test.
#[test]
fn level_66_cases() {
    rows_are_those_of("level_66_cases.txt", "move-arithmetic.tsv", "call_cases.rs::level_66_cases");
    // The guide has the program of one of them.
    let example = cases("level_66_cases.txt").into_iter().find(|c| c.title.starts_with("num-786-guide-mf ")).unwrap().source;
    for page in [include_str!("../../../docs/using/move.md"), include_str!("../../../docs/zh/using/move.md"), include_str!("../../../docs/ja/using/move.md")] {
        assert!(page.replace('\r', "").contains(&format!("```cobol\n{example}```")));
    }
    all_ways("level_66_cases.txt", 15);
}

/// Each case of a file, of which there are more than `least`, in each way.
fn all_ways(file: &str, least: usize) {
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("{}-{}", file.trim_end_matches(".txt"), std::process::id()));
    let _ = fs::remove_dir_all(&work);
    let runtime = work.join("runtime");
    fs::create_dir_all(&runtime).unwrap();
    let rules = work.join("unix-mf.toml");
    fs::write(&rules, RULES).unwrap();
    let more = cases("call_cases.txt");
    let cases = cases(file);
    assert!(cases.len() > least, "{} cases", cases.len());
    if file == "call_cases.txt" {
        // The guide has the messages of a REDEFINES longer than an EXTERNAL record.
        for id in ["calls-660 ", "calls-661 "] {
            let told = cases.iter().find(|c| c.title.starts_with(id)).and_then(|c| c.told.clone()).unwrap();
            for page in [include_str!("../../../docs/using/status.md"), include_str!("../../../docs/zh/using/status.md"), include_str!("../../../docs/ja/using/status.md")] {
                assert!(page.contains(&format!("`{told}`")), "{told}");
            }
        }
        // And that of a program which calls itself without end.
        let told = cases.iter().find(|c| c.title.starts_with("calls-665 ")).and_then(|c| c.told.clone()).unwrap();
        let message = told.strip_prefix("R ").unwrap();
        for page in [include_str!("../../../docs/using/control-flow.md"), include_str!("../../../docs/zh/using/control-flow.md"), include_str!("../../../docs/ja/using/control-flow.md")] {
            assert!(page.contains(&format!("`… {message}: …`")), "{message}");
        }
    }
    let cobaltite = |command: &str, case: &Case, folder: &Path, accepts: bool| {
        let mut c = Command::new(env!("CARGO_BIN_EXE_cobaltite"));
        c.arg(command);
        match case.called {
            Some(_) => c.args(["--project", ".."]),
            None => c.args(["--format", "FREE", "--dialect"]).arg(case.dialect.split('+').next().unwrap()),
        };
        match case.dialect.split_once('+') {
            Some((_, file)) if file.ends_with(".toml") => drop(c.arg("--rules").arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests").join(file))),
            Some((dialect, _)) => drop(c.args(["--rules", &format!("{dialect},{}", case.dialect)])),
            None => {}
        }
        if let Some(encoding) = &case.encoding {
            c.args(["--encoding", encoding]);
        }
        // A release, as MF:SX-2.2, whose storage pages were not read runs only with storage rules given.
        if case.called.is_none() && (case.dialect == "MF" || case.dialect.starts_with("MF:")) {
            c.arg("--rules").arg(&rules);
        }
        for code in case.unspecified.iter().filter(|_| accepts) {
            c.args(["--unspecified", &format!("{code}=unguaranteed")]);
        }
        let others = case.others.iter().filter(|(name, _)| !name.ends_with(".toml"));
        c.arg("../m.cbl").args(others.map(|(name, _)| format!("../{name}"))).current_dir(folder).stdin(Stdio::null());
        c
    };
    // The runtime of Java is the same for all: it is compiled once, from the first case which writes files. A part which
    // that case has no use for, as CobolSort, is compiled with the case which has it.
    let is_runtime = |name: &str| ["Cobol", "Functions.java", "HexFloat.java", "Unspecified.java"].iter().any(|r| name.starts_with(r));
    let with_files = cases.iter().chain(&more).find(|c| c.java == "yes" && c.called.is_none() && c.told.is_none() && c.source.contains("file-control")).expect("a case with files");
    let folder = runtime.join("j");
    fs::create_dir_all(&folder).unwrap();
    fs::write(runtime.join("m.cbl"), &with_files.source).unwrap();
    let made = cobaltite("java", with_files, &folder, true).args(["-o", "."]).output().unwrap();
    assert!(made.status.success(), "{}", shown(&made));
    let files: Vec<String> = fs::read_dir(&folder).unwrap().flatten().filter_map(|e| e.file_name().into_string().ok()).filter(|n| n.ends_with(".java") && is_runtime(n)).collect();
    let made = javac(&folder, None, &files);
    assert!(made.status.success(), "{}", shown(&made));
    let not_yet = NotYet::of(&[file]);
    let options = native::options();
    if let Err(why) = options {
        eprintln!("Skipped: compiled programs: {why}.");
    }

    let cases = selection::selected(cases, |c| c.title.split(' ').next().unwrap());
    let wrong: Vec<String> = parallel::each(&cases, || (), |_, case| {
        if case.run == "open" {
            return None;
        }
        let mut wrong = Vec::new();
        // A refusal which is what the case has is `yes`.
        let holds = |way: &str, o: &Output| fits(case, way, o, true).then(|| format!("{way}, which is no in the case, holds"));
        // A known defect whose words the case has.
        let stops = |way: &str, mark: &str, o: &Output| if mark == "stops" { not_yet.stops_otherwise(case.title.split(' ').next().unwrap(), way, o) } else { None };
        // By default a way which refuses the program anyway can tell the point first.
        let refused = |way: &str, o: &Output, accepts: bool| {
            let is_point = !accepts && fits(case, way, o, false);
            if is_point { None } else { not_yet.differs(case.title.split(' ').next().unwrap(), way, o).or_else(|| holds(way, o)) }
        };
        let here = work.join(case.title.split(' ').next().unwrap());
        fs::create_dir_all(&here).unwrap();
        fs::write(here.join("m.cbl"), &case.source).unwrap();
        if let Some(called) = &case.called {
            fs::create_dir_all(here.join("sub")).unwrap();
            let rules = case.rules.as_ref().map_or(String::new(), |r| format!("rules = [\"{r}\"]\n"));
            let (own, called) = (case.dialect.to_lowercase(), called.to_lowercase());
            let project = format!("[source]\nformat = \"free\"\ndialect = \"{own}\"\n[[override]]\nfiles = \"sub/**\"\ndialect = \"{called}\"\n{rules}");
            fs::write(here.join("cobaltite.toml"), project).unwrap();
        }
        for (name, text) in &case.others {
            let file = here.join(name);
            fs::create_dir_all(file.parent().unwrap()).unwrap();
            fs::write(file, text).unwrap();
        }
        let levels: &[bool] = if !case.unspecified.is_empty() { &[false, true] } else { &[true] };
        for &accepts in levels {
            let [run, compiled, java] = ["r", "c", "j"].map(|f| here.join(if accepts { f.to_string() } else { format!("{f}-refused") }));
            [&run, &compiled, &java].iter().for_each(|f| fs::create_dir_all(f).unwrap());
            let ran = cobaltite("run", case, &run, accepts).output().unwrap();
            wrong.extend(compared(case, "run", &case.run, &ran, accepts));
            if let Ok(options) = options {
                let made = cobaltite("compile", case, &compiled, accepts).args(options).args(["-o", "program"]).output().unwrap();
                // What run refuses before anything is executed, compile refuses too.
                let ran = if made.status.success() { Command::new(compiled.join("program")).current_dir(&compiled).stdin(Stdio::null()).output().unwrap() } else { made };
                if case.compiled == "no" {
                    wrong.extend(refused("compiled", &ran, accepts));
                } else {
                    wrong.extend(compared(case, "compiled", &case.compiled, &ran, accepts));
                    wrong.extend(stops("compiled", &case.compiled, &ran));
                }
            }
            let made = cobaltite("java", case, &java, accepts).args(["-o", "."]).output().unwrap();
            if case.java == "no" {
                wrong.extend(refused("java", &made, accepts));
            } else if !made.status.success() {
                // What run refuses before anything is executed, java refuses too.
                wrong.extend(compared(case, "java", &case.java, &made, accepts));
            } else {
                let files: Vec<String> = fs::read_dir(&java).unwrap().flatten().filter_map(|e| e.file_name().into_string().ok()).filter(|n| n.ends_with(".java") && !folder.join(n).with_extension("class").exists()).collect();
                let made = javac(&java, Some(&folder), &files);
                let ran = if made.status.success() {
                    let classes = std::env::join_paths([java.as_path(), folder.as_path()]).unwrap();
                    Command::new("java").args(["-XX:TieredStopAtLevel=1", "-XX:+UseSerialGC", "-XX:-UsePerfData", "-cp"]).arg(classes).arg(if java.join("M.class").exists() { "M".to_string() } else { first_class(&case.source) }).current_dir(&java).stdin(Stdio::null()).output().unwrap()
                } else {
                    made
                };
                wrong.extend(compared(case, "java", &case.java, &ran, accepts));
                wrong.extend(stops("java", &case.java, &ran));
            }
        }
        (!wrong.is_empty()).then(|| format!("{}\n{}", case.title, wrong.join("\n")))
    })
    .into_iter()
    .flatten()
    .collect();
    assert!(wrong.is_empty(), "{} of {} cases differ:\n{}", wrong.len(), cases.len(), wrong.join("\n\n"));
    fs::remove_dir_all(&work).unwrap();
}

/// The programs of docs/using/move.md are the cases CALLS-605, CALLS-617 and CALLS-615, which `call_cases` runs in the three ways, in each
/// language, and the page has what they show (measured with cobc 3.2).
#[test]
fn the_guide_on_move_measured() {
    let cases = cases("call_cases.txt");
    let case = |id: &str| cases.iter().find(|c| c.title.starts_with(&format!("{id} "))).unwrap();
    for page in [include_str!("../../../docs/using/move.md"), include_str!("../../../docs/zh/using/move.md"), include_str!("../../../docs/ja/using/move.md")] {
        let page = page.replace("\r\n", "\n");
        let programs: Vec<&str> = page.split("```cobol\n").skip(1).map(|b| b.split("```").next().unwrap()).collect();
        let expected = [case("calls-605"), case("calls-617"), case("calls-615")];
        assert_eq!(programs, expected.map(|c| c.source.as_str()));
        assert!(expected.iter().flat_map(|c| c.out.lines()).all(|line| page.contains(&format!("`{line}`"))));
    }
}

/// The last program of docs/using/returning.md, the same in the three languages: the item after RETURNING is the storage of the one of the
/// header (HRLHLHDPF602), so without an address the program called writes no file, in each way. With the remedy of the page it does.
#[test]
fn a_program_called_does_nothing_without_an_address_for_returning_hrlhlhdpf602() {
    let pages = [include_str!("../../../docs/using/returning.md"), include_str!("../../../docs/zh/using/returning.md"), include_str!("../../../docs/ja/using/returning.md")];
    let program = |page: &str| page.replace('\r', "").rsplit_once("```cobol\n").unwrap().1.split_once("```").unwrap().0.to_string();
    let source = program(pages[0]);
    let (old, new) = ("SET ADDRESS OF L TO NULL", "SET ADDRESS OF L TO ADDRESS OF W");
    for page in pages {
        assert!(program(page) == source && ["`L is used, but it has no address`", "`SET ADDRESS OF L TO ADDRESS OF W`", "`TO NULL`", "`007`"].iter().all(|t| page.contains(t)));
    }
    assert!(source.contains(old));
    let options = native::options();
    if let Err(why) = &options {
        eprintln!("Skipped: compiled programs: {why}.");
    }
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("returning-address-{}", std::process::id()));
    let _ = fs::remove_dir_all(&work);
    // An item with storage of its own, in an area as its address is taken, needs no look: its Java stays short.
    let look = "Cobol.behind(";
    fs::create_dir_all(&work).unwrap();
    fs::write(work.join("own.cbl"), source.replace(old, new).replace("RETURNING L.", "RETURNING W.")).unwrap();
    let made = Command::new(env!("CARGO_BIN_EXE_cobaltite")).args(["java", "--dialect", "MF", "-o", "own", "own.cbl"]).current_dir(&work).output().unwrap();
    assert!(made.status.success() && !fs::read_to_string(work.join("own/Main.java")).unwrap().contains(look), "{}", shown(&made));
    for (name, source, is_there) in [("without", source.clone(), false), ("with", source.replace(old, new), true)] {
        let folders = ["run", "compiled", "java"].map(|w| work.join(name).join(w));
        folders.iter().for_each(|f| fs::create_dir_all(f).unwrap());
        fs::write(work.join(name).join("m.cbl"), source).unwrap();
        let cobaltite = |command: &str, folder: &Path| {
            let mut c = Command::new(env!("CARGO_BIN_EXE_cobaltite"));
            c.args([command, "--dialect", "MF", "../m.cbl"]).current_dir(folder).stdin(Stdio::null());
            c
        };
        let mut all = vec![(0, cobaltite("run", &folders[0]).output().unwrap())];
        if let Ok(options) = &options {
            let made = cobaltite("compile", &folders[1]).args(*options).args(["-o", "program"]).output().unwrap();
            assert!(made.status.success(), "{}", shown(&made));
            all.push((1, Command::new(folders[1].join("program")).current_dir(&folders[1]).stdin(Stdio::null()).output().unwrap()));
        }
        let made = cobaltite("java", &folders[2]).args(["-o", "."]).output().unwrap();
        assert!(made.status.success(), "{}", shown(&made));
        assert!(fs::read_to_string(folders[2].join("Main.java")).unwrap().contains(look), "{name}");
        let files: Vec<String> = fs::read_dir(&folders[2]).unwrap().flatten().filter_map(|e| e.file_name().into_string().ok()).filter(|n| n.ends_with(".java")).collect();
        let made = javac(&folders[2], None, &files);
        assert!(made.status.success(), "{}", shown(&made));
        all.push((2, Command::new("java").args(["-XX:TieredStopAtLevel=1", "-XX:+UseSerialGC", "-XX:-UsePerfData", "-cp", ".", "Main"]).current_dir(&folders[2]).stdin(Stdio::null()).output().unwrap()));
        for (way, o) in all {
            let text = shown(&o);
            assert_eq!(o.status.success(), is_there, "{way}: {text}");
            assert_eq!(String::from_utf8_lossy(&o.stdout).trim_end(), if is_there { "007" } else { "" }, "{way}: {text}");
            assert_eq!(folders[way].join("number.dat").exists(), is_there, "{way}: {text}");
            assert!(is_there || text.contains("L is used, but it has no address"), "{way}: {text}");
        }
    }
    fs::remove_dir_all(&work).unwrap();
}

/// The section of docs/using/calls.md on RETURN-CODE of a program of another dialect, the same programs in the three languages (Enterprise
/// COBOL 6.4 Language Reference, p. 24; HRLHLHPDF804): each way shows what the page has, the CALL without RETURNING stops with its message,
/// its remedy runs, and a caller of Micro Focus stops at the CALL.
#[test]
fn the_guide_on_return_code_of_another_dialect() {
    let pages = [include_str!("../../../docs/using/calls.md"), include_str!("../../../docs/zh/using/calls.md"), include_str!("../../../docs/ja/using/calls.md")];
    let [english, chinese, japanese] = pages.map(|page| {
        let page = page.replace('\r', "");
        let part = page.split_once("<a id=\"return-code-of-a-program-of-another-dialect\"></a>\n").expect("the section").1;
        let part = part.split("\n## ").next().unwrap();
        part.split("```").skip(1).step_by(2).map(|b| b.split_once('\n').unwrap().1.to_string()).collect::<Vec<_>>()
    });
    assert_eq!((&english, &english), (&chinese, &japanese));
    let [project, orders, stock, shown_by_orders, asks, price, stops, remedy, no_area] = &english[..] else { panic!("{english:?}") };
    let results = [include_str!("../../../docs/using/other-results.md"), include_str!("../../../docs/zh/using/other-results.md"), include_str!("../../../docs/ja/using/other-results.md")];
    let named = ["`the size of the system area of … is not known`", "`… has RETURNING in its header, and is called without it`"];
    assert!(results.iter().all(|page| named.iter().all(|words| page.contains(words))));
    let options = native::options();
    if let Err(why) = &options {
        eprintln!("Skipped: compiled programs: {why}.");
    }
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("guide-return-code-{}", std::process::id()));
    let _ = fs::remove_dir_all(&work);
    // What each way does; compile and java which refuse the programs give that.
    let ways = |name: &str, project: &str, files: [(&str, &str); 2]| {
        let here = work.join(name);
        fs::create_dir_all(here.join("ibm")).unwrap();
        fs::write(here.join("cobaltite.toml"), project).unwrap();
        files.iter().for_each(|(file, text)| fs::write(here.join(file), text).unwrap());
        let cobaltite = |command: &str, more: &[&str]| {
            let mut c = Command::new(env!("CARGO_BIN_EXE_cobaltite"));
            c.args([command, "--project", "."]).args(more).args(files.map(|(file, _)| file)).current_dir(&here).stdin(Stdio::null());
            c
        };
        let mut all = vec![("run", cobaltite("run", &[]).output().unwrap())];
        if let Ok(options) = &options {
            let made = cobaltite("compile", &["-o", "program"]).args(*options).output().unwrap();
            all.push(("compiled", if made.status.success() { Command::new(here.join("program")).current_dir(&here).stdin(Stdio::null()).output().unwrap() } else { made }));
        }
        let mut made = cobaltite("java", &["-o", "java"]).output().unwrap();
        if made.status.success() {
            let java = here.join("java");
            let sources: Vec<String> = fs::read_dir(&java).unwrap().flatten().filter_map(|e| e.file_name().into_string().ok()).filter(|n| n.ends_with(".java")).collect();
            made = javac(&java, None, &sources);
            if made.status.success() {
                made = Command::new("java").args(["-XX:TieredStopAtLevel=1", "-XX:+UseSerialGC", "-XX:-UsePerfData", "-cp", ".", &first_class(files[0].1)]).current_dir(&java).stdin(Stdio::null()).output().unwrap();
            }
        }
        all.push(("java", made));
        all
    };
    let is = |o: &Output, status: i32, out: &str, told: &str| {
        let (shown, errors) = (String::from_utf8_lossy(&o.stdout).replace("\r\n", "\n"), String::from_utf8_lossy(&o.stderr));
        o.status.code() == Some(status) && shown == *out && errors.contains(told.trim_end())
    };
    for (way, o) in ways("orders", project, [("ORDERS.cbl", orders), ("ibm/STOCK.cbl", stock)]) {
        assert!(is(&o, 0, shown_by_orders, ""), "{way}: {}", shown(&o));
    }
    // Without DYNAM `compile` refuses the two together.
    for (way, o) in ways("static", project, [("ORDERS.cbl", orders), ("ibm/STOCK.cbl", &stock.replace("       CBL DYNAM\n", ""))]) {
        let is_right = if way == "compiled" { is(&o, 1, "", "different rules for CALL") } else { is(&o, 0, shown_by_orders, "") };
        assert!(is_right, "{way}: {}", shown(&o));
    }
    for (way, o) in ways("without", project, [("ASKS.cbl", asks), ("ibm/PRICE.cbl", price)]) {
        let is_right = match way {
            "run" => is(&o, 3, "", stops),
            "compiled" => is(&o, 0, "DONE\n", ""),
            _ => is(&o, 1, "", "where its header has something else"),
        };
        assert!(is_right, "{way}: {}", shown(&o));
    }
    let with = asks.replace("           CALL 'PRICE'\n", remedy);
    assert!(with != *asks);
    for (way, o) in ways("with", project, [("ASKS.cbl", &with), ("ibm/PRICE.cbl", price)]) {
        assert!(is(&o, 0, "DONE\n", ""), "{way}: {}", shown(&o));
    }
    let of_mf = project.replacen("\"gc\"", "\"mf\"", 1);
    for (way, o) in ways("mf", &of_mf, [("ORDERS.cbl", orders), ("ibm/STOCK.cbl", stock)]) {
        assert!(is(&o, 3, "", no_area), "{way}: {}", shown(&o));
    }
    fs::remove_dir_all(&work).unwrap();
}
