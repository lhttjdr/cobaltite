//! `check --json --for run,compile,java` (docs/using/json.md, "What run, compile and java refuse"): everything which
//! these commands refuse before anything is executed, in one document, as they tell it themselves.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use cobaltite_semantics::ids;
use serde_json::{json, Value};

mod native;

fn folder<T: AsRef<str>>(name: &str, files: &[(&str, T)]) -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("check-for-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    for (file, text) in files {
        std::fs::write(dir.join(file), text.as_ref()).unwrap();
    }
    dir
}

fn cobaltite(dir: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_cobaltite")).args(args).current_dir(dir).output().unwrap()
}

/// The document of a command, which writes nothing else, and its exit code.
fn document(dir: &Path, args: &[&str]) -> (Value, Option<i32>) {
    let out = cobaltite(dir, args);
    let errors = String::from_utf8_lossy(&out.stderr);
    assert_eq!(errors, "", "{args:?}");
    let document: Value = serde_json::from_slice(&out.stdout).unwrap_or_else(|e| panic!("{args:?}: {e}"));
    assert_eq!(document["exit"].as_i64(), out.status.code().map(i64::from), "{document}");
    (document, out.status.code())
}

fn check(dir: &Path, asked: &str, more: &[&str]) -> (Value, Option<i32>) {
    document(dir, &[&["check", "--json", "--dialect", "mf", "--for", asked][..], more].concat())
}

/// The refusals of a document of check.
fn refusals(document: &Value) -> Vec<&Value> {
    document["diagnostics"].as_array().unwrap().iter().filter(|d| !d["refused_by"].is_null()).collect()
}

/// A program in fixed format, after the directives `set`.
fn program(set: &str, name: &str, data: &str, procedure: &str) -> String {
    format!("{set}       IDENTIFICATION DIVISION.\n       PROGRAM-ID. {name}.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n{data}       PROCEDURE DIVISION.\n{procedure}")
}

const TEXTS: &str = "       01 X PIC X(4) VALUE 'AB'.\n       01 Y PIC X(4) VALUE 'AB'.\n       01 N PIC 9(4).\n";

/// Refusals in three paragraphs, one of them in a branch of an IF which is refused itself: alphanumeric items in
/// parentheses (UDT042, HRLHLHPDF60A) and STRING INTO a number (UDT043, HRLHLHPDFC07).
const SEVERAL: &str = "       FIRST-ONE.\n           IF (X) = (Y)\n               STRING X DELIMITED BY SIZE INTO N\n           END-IF.\n       SECOND-ONE.\n           DISPLAY X.\n\
                       \x20      THIRD-ONE.\n           IF (Y) = (X) DISPLAY 'EQ' END-IF.\n           STOP RUN.\n";

/// The number of a table in the element which has the table, whose place has no end (Enterprise COBOL 6.4 Language Reference, PDF p. 233; HRLHLHPDF40F for
/// ODOSLIDE; RM/COBOL 12 Language Reference, message 0438, PDF p. 527): run, compile, java and check for each of them refuse it at the name, and make nothing; check alone and analyze come to their end.
#[test]
fn a_number_in_the_element_of_its_table_hrlhlhpdf40f() {
    let data = "       01 G.\n          05 T OCCURS 3.\n             10 N PIC 9.\n             10 C PIC X OCCURS 1 TO 3 DEPENDING ON N.\n";
    let procedure = "           DISPLAY 'RUNS'.\n           DISPLAY T(2).\n           STOP RUN.\n";
    let text = "N cannot have a number of occurrences, as it is in a table whose occurrences differ in length by an OCCURS DEPENDING ON";
    for (dialect, set, line) in [("ibm", "", 8), ("gc", "", 8), ("rm", "", 8), ("mf", "      $SET ODOSLIDE\n", 9)] {
        let dir = folder(&format!("own-number-{dialect}"), &[("T.cbl", &program(set, "T", data, procedure))]);
        for command in [&["run"][..], &["compile", "-o", "made"], &["java", "-o", "made"]] {
            let out = cobaltite(&dir, &[command, &["--dialect", dialect, "T.cbl"]].concat());
            let errors = String::from_utf8_lossy(&out.stderr);
            assert_eq!((out.status.code(), out.stdout.len()), (Some(1), 0), "{dialect} {command:?}: {errors}");
            assert!(errors.contains(&format!("T.cbl:{line}:")) && errors.contains(text), "{dialect} {command:?}: {errors}");
            assert!(!dir.join("made").exists(), "{dialect} {command:?}");
        }
        let (all, code) = document(&dir, &["check", "--json", "--dialect", dialect, "--for", "run,compile,java", "T.cbl"]);
        assert_eq!(code, Some(1), "{dialect}: {all}");
        assert!(refusals(&all).iter().any(|d| d["text"].as_str().is_some_and(|m| m.contains(text))), "{dialect}: {all}");
        assert_eq!(cobaltite(&dir, &["check", "--dialect", dialect, "T.cbl"]).status.code(), Some(0), "{dialect}");
        // analyze reads a project.
        std::fs::write(dir.join("cobaltite.toml"), format!("[project]\nname = \"t\"\nsources = [\".\"]\n\n[source]\nformat = \"fixed\"\ndialect = \"{dialect}\"\n")).unwrap();
        let graph = cobaltite(&dir, &["analyze", "-o", "graph"]);
        assert_eq!(graph.status.code(), Some(0), "{dialect}: {}", String::from_utf8_lossy(&graph.stderr));
    }
}

/// The graph of `text` in GnuCOBOL or another dialect, line by line; analyze reads a project, in a folder of its own.
fn graph_of(name: &str, dialect: &str, text: &str) -> Vec<String> {
    let toml = format!("[project]\nname = \"t\"\nsources = [\".\"]\n\n[source]\nformat = \"free\"\ndialect = \"{dialect}\"\n");
    let dir = folder(name, &[("P.cbl", text), ("cobaltite.toml", toml.as_str())]);
    let made = cobaltite(&dir, &["analyze", "--compress", "none", "-o", "graph"]);
    assert_eq!(made.status.code(), Some(0), "{dialect}: {}", String::from_utf8_lossy(&made.stderr));
    let graph = std::fs::read_to_string(dir.join("graph/graph.ndjson")).unwrap();
    let _ = std::fs::remove_dir_all(&dir);
    graph.lines().map(str::to_string).collect()
}

/// cobc 3.2 does not compile the subscript ALL, so nothing tells whether the unused half byte of the items counts in a comparison with a packed
/// number: run, compile and java refuse it before the run, and check tells it for each of them. check alone and lint say nothing, and the
/// graph is that of a comparison with one element.
#[test]
fn a_refused_comparison_with_all_gnucobol() {
    let program = |compared: &str| {
        format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 N PIC 9(4) COMP-3 VALUE 1.\n01 T.\n   02 U PIC 9(4) COMP-3 OCCURS 3 VALUE 1.\n\
             PROCEDURE DIVISION.\n    IF N = {compared}\n        DISPLAY 'SAME'\n    END-IF\n    GOBACK.\n"
        )
    };
    for compared in ["FUNCTION MAX(U(ALL))", "FUNCTION MIN(9 FUNCTION MAX(U(ALL)))"] {
        let dir = folder("half-all", &[("P.cbl", &program(compared))]);
        let options = ["--format", "free", "--dialect", "gc", "P.cbl"];
        for command in ["check", "lint"] {
            let out = cobaltite(&dir, &[&[command][..], &options].concat());
            assert_eq!((out.status.code(), out.stdout.len(), out.stderr.len()), (Some(0), 0, 0), "{command} {compared}: {}", String::from_utf8_lossy(&out.stdout));
        }
        let (all, code) = document(&dir, &[&["check", "--json", "--for", "run,compile,java"][..], &options].concat());
        assert_eq!(code, Some(1), "{compared}: {all}");
        let told = refusals(&all);
        for command in ["run", "compile", "java"] {
            let is_told = |d: &&&Value| {
                let text = d["text"].as_str().unwrap();
                d["refused_by"].as_array().unwrap().contains(&json!(command)) && text.contains("MEAN or MEDIAN of U with the subscript ALL") && d["position"]["line"] == 9
            };
            assert_eq!(told.iter().filter(is_told).count(), 1, "{command} {compared}: {all}");
        }
        let _ = std::fs::remove_dir_all(&dir);
        // Without the statement, whose text and columns differ, but not what it uses.
        let one = compared.replace("ALL", "1");
        let [of_all, of_one] = [("half-all-graph", compared), ("half-one-graph", one.as_str())]
            .map(|(name, compared)| graph_of(name, "gc", &program(compared)).into_iter().filter(|l| !l.contains(r#""verb":"IF""#)).collect::<Vec<_>>());
        assert_eq!(of_all, of_one, "{compared}");
        assert!(of_all.iter().any(|l| l.contains(r#""label":"USES""#) && l.contains("data:P/T.U") && l.contains(r#""access":"read""#)), "{compared}: {of_all:#?}");
    }
}

/// A digit in the half byte of COMP-3 which no digit uses (UAR020, HRLHLHCLANU942; UAR027, Enterprise COBOL 6.5 Programming Guide, PDF pp. 451
/// and 464) is found where the program runs: check, lint and the graph read no contents and say the same as for a half byte of zero. Java
/// refuses RM/COBOL for its signs in digits, whatever is in the item.
#[test]
fn contents_of_an_unused_half_byte_are_not_told_uar020_uar027() {
    let program = |bytes: &str| {
        format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 G.\n   02 N PIC 9(4) COMP-3.\n01 Z PIC 9(5).\n\
             PROCEDURE DIVISION.\n    MOVE X'{bytes}' TO G\n    IF N IS NUMERIC DISPLAY 'NUMERIC' END-IF\n    MOVE N TO Z\n    DISPLAY Z\n    STOP RUN.\n"
        )
    };
    for dialect in ["gc", "ibm", "mf", "rm"] {
        for bytes in ["12345F", "02345F"] {
            let dir = folder(&format!("half-{dialect}"), &[("P.cbl", &program(bytes))]);
            let options = ["--format", "free", "--dialect", dialect, "P.cbl"];
            for command in ["check", "lint"] {
                let out = cobaltite(&dir, &[&[command][..], &options].concat());
                assert_eq!((out.status.code(), out.stdout.len(), out.stderr.len()), (Some(0), 0, 0), "{dialect} {command}: {}", String::from_utf8_lossy(&out.stdout));
            }
            let (all, _) = document(&dir, &[&["check", "--json", "--for", "run,compile,java"][..], &options].concat());
            let told: Vec<(&Value, bool)> = refusals(&all).into_iter().map(|d| (&d["refused_by"], d["text"].as_str().unwrap().contains("signs in digits other than those of SIGN\"ASCII\""))).collect();
            let of_java = json!(["java"]);
            assert_eq!(told, if dialect == "rm" { vec![(&of_java, true)] } else { Vec::new() }, "{dialect} {bytes}: {all}");
            let _ = std::fs::remove_dir_all(&dir);
        }
        let [digit, zero] = ["12345F", "02345F"].map(|bytes| graph_of(&format!("half-graph-{dialect}"), dialect, &program(bytes)));
        assert_eq!(digit.into_iter().map(|l| l.replace("12345F", "02345F")).collect::<Vec<_>>(), zero, "{dialect}");
    }
}

/// ODOSLIDE: "data-name-1 must have a fixed location" (HRLHLHPDF40F). An element of a table whose elements differ in length has none, also with a subscript and
/// in another record; one of a table whose elements are all of one length has.
#[test]
fn a_number_with_a_subscript_for_odoslide_hrlhlhpdf40f() {
    let text = "N(2) cannot have a number of occurrences, as it is in a table whose occurrences differ in length by an OCCURS DEPENDING ON";
    let after = "       01 G.\n          05 C PIC X OCCURS 1 TO 3 DEPENDING ON N(2).\n";
    let varying = format!("       01 K PIC 9 VALUE 2.\n       01 W.\n          05 V OCCURS 2.\n             10 N PIC 9.\n             10 E PIC X OCCURS 1 TO 3 DEPENDING ON K.\n{after}");
    let fixed = format!("       01 W.\n          05 N PIC 9 OCCURS 2.\n{after}");
    let procedure = "           MOVE 2 TO N(2).\n           MOVE 'abc' TO G.\n           DISPLAY G.\n           STOP RUN.\n";
    let set = "      $SET ODOSLIDE\n";
    let dir = folder("number-odoslide", &[("V.cbl", &program(set, "V", &varying, procedure)), ("F.cbl", &program(set, "F", &fixed, procedure))]);
    for command in [&["run"][..], &["compile", "-o", "made"], &["java", "-o", "made"]] {
        let out = cobaltite(&dir, &[command, &["--dialect", "mf", "V.cbl"]].concat());
        let errors = String::from_utf8_lossy(&out.stderr);
        assert_eq!((out.status.code(), out.stdout.len()), (Some(1), 0), "{command:?}: {errors}");
        assert!(errors.contains("V.cbl:12:") && errors.contains(text), "{command:?}: {errors}");
    }
    let out = cobaltite(&dir, &["run", "--dialect", "mf", "F.cbl"]);
    assert_eq!((out.status.code(), String::from_utf8_lossy(&out.stdout).trim_end()), (Some(0), "ab"), "{}", String::from_utf8_lossy(&out.stderr));
}

/// READY TRACE and RESET TRACE with their full stop alone on a line are refused with TRACE by all three commands (HRCDRHCDIR71, HRLHLHDEBU08,
/// HRLHLHDEBU09), and by none without it.
#[test]
fn trace_on_a_line_of_its_own_hrcdrhcdir71_hrlhlhdebu08_hrlhlhdebu09() {
    let procedure = "           READY TRACE.\n           DISPLAY X.\n           RESET TRACE.\n           STOP RUN.\n";
    let dir = folder("trace", &[("T.cbl", &program("      $SET TRACE\n", "T", TEXTS, procedure)), ("N.cbl", &program("", "N", TEXTS, procedure))]);
    let (with, code) = check(&dir, "run,compile,java", &["T.cbl"]);
    let found: Vec<_> = refusals(&with).iter().map(|d| (d["position"]["line"].as_i64().unwrap(), d["refused_by"].clone())).collect();
    assert_eq!((code, found), (Some(1), vec![(10, json!(["run", "compile", "java"])), (12, json!(["run", "compile", "java"]))]), "{with}");
    let (without, code) = check(&dir, "run,compile,java", &["N.cbl"]);
    assert!(code == Some(0) && refusals(&without).is_empty(), "{without}");
}

/// All refusals of a program in one run, with the kind, ID, text, level and place which `run --json` gives them, each
/// once with the commands which refuse it; without the option check says nothing of them, and its exit code is 0.
#[test]
fn all_refusals_of_a_program_udt042_hrlhlhpdf60a_udt043_hrlhlhpdfc07() {
    let dir = folder("several", &[("P.cbl", &program("", "P", TEXTS, SEVERAL))]);
    let (plain, code) = document(&dir, &["check", "--json", "--dialect", "mf", "P.cbl"]);
    assert_eq!((code, &plain["for"], refusals(&plain).len(), &plain["summary"]["errors"]), (Some(0), &Value::Null, 0, &json!(0)), "{plain}");
    let (all, code) = check(&dir, "run,compile,java", &["P.cbl"]);
    assert_eq!(code, Some(1), "{all}");
    let told = refusals(&all);
    let ids: Vec<(&str, i64)> = told.iter().map(|d| (d["id"].as_str().unwrap(), d["position"]["line"].as_i64().unwrap())).collect();
    assert_eq!(ids.len(), 3, "{all}");
    for expected in [("UDT042", 10), ("UDT043", 11), ("UDT042", 16)] {
        assert!(ids.contains(&expected), "{expected:?}: {all}");
    }
    for d in &told {
        assert_eq!(d["refused_by"], json!(["run", "compile", "java"]), "{d}");
        assert_eq!((&d["severity"], &d["kind"], &d["level"]), (&json!("error"), &json!("unspecified"), &json!("refuse")), "{d}");
    }
    let count = json!({ "refused": 3, "withheld": 0, "complete": false });
    assert_eq!(all["for"], json!({ "run": count, "compile": count, "java": count }), "{all}");
    assert_eq!(all["summary"]["errors"], 3, "{all}");
    // As run tells them.
    let (run, _) = document(&dir, &["run", "--json", "--dialect", "mf", "P.cbl"]);
    let mut same: Vec<Value> = told.into_iter().cloned().collect();
    same.iter_mut().for_each(|d| drop(d.as_object_mut().unwrap().remove("refused_by")));
    let of_run: Vec<Value> = run["diagnostics"].as_array().unwrap().iter().filter(|d| d["severity"] == "error").cloned().collect();
    assert_eq!(same, of_run, "{run}");
    // UAR012 with ARITHMETIC"MF": MEAN(1 2 4) is accepted, SQRT(2) is the point UAR012 and SIN(1) is refused as not
    // executable at every level, as its result is COMP-2 (pzm1742953020927, HRLHLHCLANU038).
    let functions = program("", "F", "       01 N PIC 9(4).\n", "           COMPUTE N ROUNDED = FUNCTION MEAN(1 2 4).\n           COMPUTE N ROUNDED = FUNCTION SQRT(2).\n           COMPUTE N ROUNDED = FUNCTION SIN(1).\n           STOP RUN.\n");
    let fdir = folder("uar012", &[("F.cbl", &functions)]);
    let sqrt_text = "not supported: SQRT, as no page tells how many of its 39 digits are right for Micro Focus (UAR012 ";
    let sin_text = "not supported: SIN, whose result for Micro Focus is COMP-2 (pzm1742953020927, HRLHLHCLANU038), which is not implemented yet";
    for (level, more) in [("refuse", &[][..]), ("measured", &["--unspecified", "UAR012=measured"][..])] {
        let (all, code) = check(&fdir, "run,compile,java", &[more, &["F.cbl"]].concat());
        assert_eq!(code, Some(1), "{level}: {all}");
        let told = refusals(&all);
        assert_eq!(told.len(), 2, "{level}: {all}");
        let sqrt = told.iter().find(|d| d["text"].as_str().unwrap().starts_with("not supported: SQRT")).unwrap_or_else(|| panic!("{level}: {all}"));
        assert!(sqrt["text"].as_str().unwrap().starts_with(sqrt_text), "{level}: {sqrt}");
        assert_eq!(
            (&sqrt["severity"], &sqrt["kind"], &sqrt["id"], &sqrt["level"], &sqrt["refused_by"]),
            (&json!("error"), &json!("unspecified"), &json!("UAR012"), &json!(level), &json!(["run", "compile", "java"])),
            "{level}: {all}"
        );
        let sin = told.iter().find(|d| d["text"].as_str().unwrap().starts_with("not supported: SIN")).unwrap_or_else(|| panic!("{level}: {all}"));
        assert_eq!(
            (&sin["severity"], &sin["kind"], &sin["id"], &sin["refused_by"]),
            (&json!("error"), &json!("not-executable"), &json!(ids::RUN_NOT_EXECUTABLE), &json!(["run", "compile", "java"])),
            "{level}: {all}"
        );
        assert!(sin["text"].as_str().unwrap().starts_with(sin_text), "{level}: {sin}");
        // MEAN, on line 7, is refused by nothing.
        assert!(all["diagnostics"].as_array().unwrap().iter().filter(|d| d["severity"] == "error").all(|d| d["position"]["line"] != 7), "{level}: {all}");
    }
    let (accepted, code) = check(&fdir, "run,compile,java", &["--unspecified", "UAR012=unguaranteed", "F.cbl"]);
    assert_eq!(code, Some(1), "{accepted}");
    let told = refusals(&accepted);
    assert_eq!(told.len(), 1, "{accepted}");
    assert_eq!(
        (&told[0]["severity"], &told[0]["kind"], &told[0]["id"], &told[0]["refused_by"]),
        (&json!("error"), &json!("not-executable"), &json!(ids::RUN_NOT_EXECUTABLE), &json!(["run", "compile", "java"])),
        "{accepted}"
    );
    let warning: Vec<&Value> = accepted["diagnostics"].as_array().unwrap().iter().filter(|d| d["id"] == "UAR012").collect();
    assert_eq!(warning.len(), 1, "{accepted}");
    assert_eq!((&warning[0]["severity"], &warning[0]["kind"], &warning[0]["level"]), (&json!("warning"), &json!("unspecified"), &json!("unguaranteed")), "{accepted}");
    assert!(warning[0]["text"].as_str().unwrap().contains("39-digits is used, which no manual guarantees"), "{accepted}");
    assert!(accepted["diagnostics"].as_array().unwrap().iter().filter(|d| d["severity"] == "error").all(|d| d["position"]["line"] != 7), "{accepted}");
    // check alone reports nothing at any level and ends 0; lint has no --unspecified and no UAR012.
    for more in [&[][..], &["--unspecified", "UAR012=measured"][..], &["--unspecified", "UAR012=unguaranteed"][..]] {
        let (plain, code) = document(&fdir, &[&["check", "--json", "--dialect", "mf", "F.cbl"][..], more].concat());
        assert_eq!((code, &plain["for"], refusals(&plain).len(), &plain["summary"]["errors"]), (Some(0), &Value::Null, 0, &json!(0)), "{more:?}: {plain}");
        assert!(plain["diagnostics"].as_array().unwrap().iter().all(|d| d["id"] != "UAR012" && d["id"] != ids::RUN_NOT_EXECUTABLE && d["severity"] != "error"), "{more:?}: {plain}");
    }
    let lint = cobaltite(&fdir, &["lint", "--json", "--dialect", "mf", "F.cbl"]);
    assert_ne!(lint.status.code(), Some(2), "{}", String::from_utf8_lossy(&lint.stderr));
    let lint: Value = serde_json::from_slice(&lint.stdout).unwrap();
    assert_eq!(lint["summary"]["errors"], 0, "{lint}");
    assert!(lint["diagnostics"].as_array().unwrap().iter().all(|d| d["id"] != "UAR012" && d["kind"] != "not-executable"), "{lint}");
    let refused = cobaltite(&fdir, &["lint", "--dialect", "mf", "--unspecified", "UAR012=unguaranteed", "F.cbl"]);
    assert_eq!(refused.status.code(), Some(2), "{}", String::from_utf8_lossy(&refused.stderr));
    assert!(String::from_utf8_lossy(&refused.stderr).contains("--unspecified is only for check, run, test, ir, java and compile."));
    // analyze: the graph has the same nodes and uses at the default and with UAR012=unguaranteed in cobaltite.toml.
    let graph_of = |name: &str, rules: &str| {
        let toml = format!("[project]\nname = \"t\"\nsources = [\".\"]\n\n[source]\nformat = \"fixed\"\ndialect = \"mf\"\n{rules}");
        let dir = folder(name, &[("F.cbl", functions.as_str()), ("cobaltite.toml", toml.as_str())]);
        let made = cobaltite(&dir, &["analyze", "--compress", "none", "-o", "graph"]);
        assert_eq!(made.status.code(), Some(0), "{name}: {}", String::from_utf8_lossy(&made.stderr));
        let graph = std::fs::read_to_string(dir.join("graph/graph.ndjson")).unwrap();
        let _ = std::fs::remove_dir_all(&dir);
        graph
    };
    assert_eq!(
        graph_of("uar012-graph-unguaranteed", "\n[unspecified]\nrules = { UAR012 = \"unguaranteed\" }\n"),
        graph_of("uar012-graph-default", "")
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// Without a refusal: exit code 0, the lists are complete, and the other diagnostics are those without the option. No
/// manual page: the option of the command line.
#[test]
fn a_program_which_nothing_refuses() {
    let dir = folder("none", &[("P.cbl", &program("", "P", TEXTS, "           DISPLAY X Y N.\n           STOP RUN.\n"))]);
    let (plain, _) = document(&dir, &["check", "--json", "--dialect", "mf", "P.cbl"]);
    let (mut all, code) = check(&dir, "java,run,compile", &["P.cbl"]);
    let count = json!({ "refused": 0, "withheld": 0, "complete": true });
    assert_eq!((code, &all["for"]), (Some(0), &json!({ "run": count, "compile": count, "java": count })), "{all}");
    all.as_object_mut().unwrap().remove("for");
    assert_eq!(all, plain);
    // Only the commands which were asked for.
    let (one, _) = check(&dir, "java", &["P.cbl"]);
    assert_eq!(one["for"], json!({ "java": count }), "{one}");
    let _ = std::fs::remove_dir_all(&dir);
}

/// The policy decides as for run: UDT042 (HRLHLHPDF60A) is refused at `refuse` and at `measured`, which has no value for
/// it, and at `unguaranteed` it is one warning, which run gives too, and refuses nothing.
#[test]
fn levels_of_a_point_udt042_hrlhlhpdf60a() {
    let text = program("", "P", TEXTS, "           IF (X) = (Y) DISPLAY 'EQ' END-IF.\n           STOP RUN.\n");
    let dir = folder("levels", &[("P.cbl", &text)]);
    for (level, asked) in [("refuse", &[][..]), ("measured", &["--unspecified", "UDT042=measured"][..])] {
        let (all, code) = check(&dir, "run,compile,java", &[asked, &["P.cbl"]].concat());
        let told = refusals(&all);
        assert_eq!((code, told.len()), (Some(1), 1), "{all}");
        assert_eq!((&told[0]["id"], &told[0]["level"], &told[0]["severity"]), (&json!("UDT042"), &json!(level), &json!("error")), "{all}");
    }
    let (all, code) = check(&dir, "run,compile,java", &["--unspecified", "UDT042=unguaranteed", "P.cbl"]);
    assert_eq!((code, refusals(&all).len()), (Some(0), 0), "{all}");
    let points: Vec<&Value> = all["diagnostics"].as_array().unwrap().iter().filter(|d| d["id"] == "UDT042").collect();
    assert_eq!(points.len(), 1, "{all}");
    assert_eq!((&points[0]["severity"], &points[0]["level"]), (&json!("warning"), &json!("unguaranteed")), "{all}");
    assert!(["run", "compile", "java"].iter().all(|c| all["for"][c]["complete"] == true), "{all}");
    let _ = std::fs::remove_dir_all(&dir);
}

/// NATIVE"EBCDIC" with ASCII data: the order of "1" and "[" (UDI084, HRLHLHACHA01) comes up only when the program runs, so
/// check tells nothing; a CLASS with THRU (HRLHLHPDF205) is refused for each command before it runs.
#[test]
fn native_ebcdic_before_the_run_hrlhlhacha01_hrlhlhpdf205() {
    let set = "      $SET NATIVE\"EBCDIC\"\n";
    let relation = program(set, "P", TEXTS, "           IF '1' > X AND X > '[' DISPLAY 'YES' END-IF.\n           STOP RUN.\n");
    let class = "       ENVIRONMENT DIVISION.\n       CONFIGURATION SECTION.\n       SPECIAL-NAMES.\n           CLASS DIGITS IS '0' THRU '9'.\n       DATA DIVISION.\n";
    let class = program(set, "Q", TEXTS, "           IF X IS DIGITS DISPLAY 'YES' END-IF.\n           STOP RUN.\n").replace("       DATA DIVISION.\n", class);
    let dir = folder("native-ebcdic", &[("P.cbl", &relation), ("Q.cbl", &class)]);
    let (all, code) = check(&dir, "run,compile,java", &["P.cbl"]);
    assert_eq!((code, refusals(&all).len()), (Some(0), 0), "{all}");
    assert!(all["diagnostics"].as_array().unwrap().iter().all(|d| d["id"] != "UDI084"), "{all}");
    let (all, code) = check(&dir, "run,compile,java", &["Q.cbl"]);
    let told = refusals(&all);
    assert_eq!((code, told.len()), (Some(1), 1), "{all}");
    assert_eq!(told[0]["refused_by"], json!(["run", "compile", "java"]), "{all}");
    assert!(told[0]["text"].as_str().unwrap().starts_with("not supported: the class DIGITS with NATIVE\"EBCDIC\", as its THROUGH or number goes by the native order"), "{all}");
    let _ = std::fs::remove_dir_all(&dir);
}

/// What only a back end refuses has its name: the directive COMP without a value (HRCDRHCDIR1Z), whose stores run checks
/// when they happen. It is in the second of two sources, whose name the refusals of both back ends have, `java` too.
#[test]
fn refusals_of_one_back_end_hrcdrhcdir1z() {
    let first = program("", "A", TEXTS, "           CALL 'B'.\n           STOP RUN.\n");
    let second = program("      $SET COMP\n", "B", "       01 C PIC 99 COMP.\n", "           ADD 1 TO C.\n           EXIT PROGRAM.\n");
    let dir = folder("back-ends", &[("A.cbl", &first), ("B.cbl", &second)]);
    let (all, code) = check(&dir, "run,compile,java", &["A.cbl", "B.cbl"]);
    assert_eq!((code, &all["for"]["run"]), (Some(1), &json!({ "refused": 0, "withheld": 0, "complete": true })), "{all}");
    let told = refusals(&all);
    let of = |command: &str| told.iter().filter(|d| d["refused_by"] == json!([command])).collect::<Vec<_>>();
    let (compile, java) = (of("compile"), of("java"));
    assert_eq!((compile.len(), java.len(), told.len()), (1, 1, 2), "{all}");
    assert!(compile[0]["text"].as_str().unwrap().starts_with("not supported when compiling: B with the directive COMP without a value"), "{all}");
    assert!(java[0]["text"].as_str().unwrap().starts_with("not supported in Java: the directive COMP without a value"), "{all}");
    for d in &told {
        assert_eq!((&d["kind"], &d["id"], &d["position"]["file"]), (&json!("not-executable"), &json!(ids::RUN_NOT_EXECUTABLE), &json!("B.cbl")), "{d}");
    }
    // It is about the whole program, which this back end refuses without a place in it.
    assert_eq!(compile[0]["position"], json!({ "file": "B.cbl", "copy": [] }), "{all}");
    let out = cobaltite(&dir, &["java", "--dialect", "mf", "A.cbl", "B.cbl"]);
    let errors = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(1), "{errors}");
    assert!(errors.lines().any(|l| l.starts_with("B.cbl:") && l.contains("the directive COMP without a value")), "{errors}");
    let _ = std::fs::remove_dir_all(&dir);
}

/// A name which is not defined is one diagnostic, that of check, which gets the names of the commands; a refusal which
/// names what it is about, UDT042 (HRLHLHPDF60A), is told beside it.
#[test]
fn an_error_of_check_is_not_told_twice_udt042_hrlhlhpdf60a() {
    let text = program("", "P", TEXTS, "           MOVE X TO NOT-THERE.\n           IF (X) = (Y) DISPLAY 'EQ' END-IF.\n           STOP RUN.\n");
    let dir = folder("twice", &[("P.cbl", &text)]);
    let (all, code) = check(&dir, "run", &["P.cbl"]);
    assert_eq!(code, Some(1), "{all}");
    let named: Vec<&Value> = all["diagnostics"].as_array().unwrap().iter().filter(|d| d["text"].as_str().unwrap().contains("NOT-THERE")).collect();
    assert_eq!(named.len(), 1, "{all}");
    assert_eq!((&named[0]["kind"], &named[0]["id"], &named[0]["refused_by"]), (&json!("problem"), &json!(ids::NAMES_UNDEFINED), &json!(["run"])), "{all}");
    assert!(refusals(&all).iter().any(|d| d["id"] == "UDT042"), "{all}");
    assert_eq!(all["for"]["run"], json!({ "refused": 2, "withheld": 0, "complete": false }), "{all}");
    let _ = std::fs::remove_dir_all(&dir);
}

/// What only follows is counted, not told: the length of an item with a wrong picture is refused at the item, and again
/// at each use. No manual page: the picture is wrong in every dialect.
#[test]
fn what_follows_is_withheld() {
    let text = program("", "P", "       01 A PIC 9S.\n", "           MOVE 1 TO A.\n           DISPLAY A.\n           STOP RUN.\n");
    let dir = folder("follows", &[("P.cbl", &text)]);
    let (all, code) = check(&dir, "run", &["P.cbl"]);
    assert_eq!(code, Some(1), "{all}");
    let lengths = refusals(&all).iter().filter(|d| d["text"].as_str().unwrap().starts_with("the length of A is not known")).count();
    assert_eq!((lengths, &all["for"]["run"]["complete"]), (1, &json!(false)), "{all}");
    assert_eq!(all["for"]["run"]["withheld"], 2, "{all}");
    let _ = std::fs::remove_dir_all(&dir);
}

/// A program which another one has to call, as its header has RETURNING (HRLHLHPDF307), is not refused when it is
/// checked alone, as check does not know which program starts the run; `compile` and `java` refuse it as the first of a run, as `run` does.
#[test]
fn a_program_which_is_called_hrlhlhpdf307() {
    let text = "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. S.\n       DATA DIVISION.\n       LINKAGE SECTION.\n       01 L PIC X.\n\
                \x20      PROCEDURE DIVISION RETURNING L.\n           MOVE 'A' TO L.\n           EXIT PROGRAM.\n";
    let dir = folder("called", &[("S.cbl", text)]);
    let (all, code) = check(&dir, "run,compile,java", &["S.cbl"]);
    assert_eq!((code, refusals(&all).len()), (Some(0), 0), "{all}");
    let expected = "S gives back L with RETURNING, so it has to be called by another program";
    for command in ["compile", "java"] {
        let out = cobaltite(&dir, &[command, "--dialect", "mf", "-o", "S", "S.cbl"]);
        let errors = String::from_utf8_lossy(&out.stderr);
        assert!(out.status.code() == Some(1) && errors.contains(expected), "{command}: {errors}");
        assert!(!dir.join("S").exists(), "{command}");
    }
    let out = cobaltite(&dir, &["run", "--dialect", "mf", "S.cbl"]);
    let errors = String::from_utf8_lossy(&out.stderr);
    assert!(!out.status.success() && out.stdout.is_empty() && errors.contains(expected), "{errors}");
    // The remedy of docs/using/calls.md: the calling program first, together with it.
    let main = "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. M.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n       01 R PIC X.\n\
                \x20      PROCEDURE DIVISION.\n           CALL 'S' RETURNING R.\n           DISPLAY R.\n           STOP RUN.\n";
    std::fs::write(dir.join("MAIN.cbl"), main).unwrap();
    // The called program before its caller, in two sources and in one, is refused too, though there is a caller.
    let end = |name: &str| format!("       END PROGRAM {name}.\n");
    std::fs::write(dir.join("BOTH.cbl"), format!("{text}{}{main}{}", end("S"), end("M"))).unwrap();
    for sources in [&["S.cbl", "MAIN.cbl"][..], &["BOTH.cbl"]] {
        for before in [&["run", "--dialect", "mf"][..], &["java", "--dialect", "mf", "-o", "S"]] {
            let out = cobaltite(&dir, &[before, sources].concat());
            let errors = String::from_utf8_lossy(&out.stderr);
            assert!(!out.status.success() && out.stdout.is_empty() && errors.contains(expected), "{before:?} {sources:?}: {errors}");
            assert!(!dir.join("S").exists(), "{sources:?}");
        }
    }
    // The caller first in one source.
    std::fs::write(dir.join("TURNED.cbl"), format!("{main}{}{text}{}", end("M"), end("S"))).unwrap();
    let out = cobaltite(&dir, &["run", "--dialect", "mf", "TURNED.cbl"]);
    assert_eq!((out.status.code(), String::from_utf8_lossy(&out.stdout).trim_end()), (Some(0), "A"), "{}", String::from_utf8_lossy(&out.stderr));
    let out = cobaltite(&dir, &["java", "--dialect", "mf", "-o", "T", "TURNED.cbl"]);
    assert!(out.status.success() && dir.join("T").exists(), "{}", String::from_utf8_lossy(&out.stderr));
    let out = cobaltite(&dir, &["run", "--dialect", "mf", "MAIN.cbl", "S.cbl"]);
    assert_eq!((out.status.code(), String::from_utf8_lossy(&out.stdout).trim_end()), (Some(0), "A"), "{}", String::from_utf8_lossy(&out.stderr));
    let out = cobaltite(&dir, &["java", "--dialect", "mf", "-o", "S", "MAIN.cbl", "S.cbl"]);
    assert!(out.status.success() && dir.join("S").exists(), "{}", String::from_utf8_lossy(&out.stderr));
    let _ = std::fs::remove_dir_all(&dir);
}

/// What --for does not take: another command, no --json, another name. No manual page: the option of the command line.
#[test]
fn usage_of_for() {
    let dir = folder("usage", &[("P.cbl", &program("", "P", TEXTS, "           STOP RUN.\n"))]);
    for (args, why) in [
        (&["check", "--for", "run", "P.cbl"][..], "--for is only for check --json."),
        (&["run", "--json", "--for", "run", "P.cbl"][..], "--for is only for check --json."),
        (&["check", "--json", "--for", "run,walk", "P.cbl"][..], "--for takes run, compile and java, separated by commas, not \"walk\"."),
    ] {
        let out = cobaltite(&dir, args);
        assert_eq!((out.status.code(), out.stdout.is_empty()), (Some(2), true), "{args:?}");
        assert!(String::from_utf8_lossy(&out.stderr).starts_with(why), "{args:?}: {}", String::from_utf8_lossy(&out.stderr));
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// The example of docs/using/json.md, and of zh and ja: its program and command give the object `for`, and the IDs,
/// lines and commands of the refusals which it shows.
#[test]
fn the_example_of_the_page_udt042_hrlhlhpdf60a() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    for page in ["docs/using/json.md", "docs/zh/using/json.md", "docs/ja/using/json.md"] {
        let text = std::fs::read_to_string(root.join(page)).unwrap().replace("\r\n", "\n");
        let section = &text[text.find("--for run,compile,java").unwrap_or_else(|| panic!("{page}: no example"))..];
        let block = |kind: &str| {
            let start = section.find(&format!("```{kind}\n")).unwrap_or_else(|| panic!("{page}: no {kind}")) + kind.len() + 4;
            &section[start..start + section[start..].find("```").unwrap()]
        };
        let dir = folder("page", &[("P.cbl", block("cobol"))]);
        let args: Vec<&str> = block("sh").trim().strip_prefix("cobaltite ").unwrap().split(' ').collect();
        let (all, _) = document(&dir, &args);
        let shown: Value = serde_json::from_str(block("json")).unwrap_or_else(|e| panic!("{page}: {e}"));
        assert_eq!((&all["for"], &all["exit"]), (&shown["for"], &shown["exit"]), "{page}: {all}");
        let told = |d: &Value| -> Vec<Value> { refusals(d).iter().map(|r| json!([r["severity"], r["kind"], r["id"], r["level"], r["position"], r["refused_by"]])).collect() };
        assert_eq!(told(&all), told(&shown), "{page}");
        let _ = std::fs::remove_dir_all(&dir);
    }
}

/// What a run refuses at its start because of the sources alone, which lowering does not see: each CALL of a routine of
/// the run-time system with the call convention 1024 (UCA021, HHMXCHMIXL19). `compile` tells the same in its own words,
/// so each is one diagnostic, with the text of run.
#[test]
fn a_call_refused_at_the_start_uca021_hhmxchmixl19() {
    let text = program("      $SET DEFAULTCALLS\"1024\"\n", "M", "       01 R PIC X(5).\n", "           DISPLAY \"start\"\n           CALL \"SQLADR\" USING R\n           CALL \"SQLADR\" USING R\n           STOP RUN.\n");
    let dir = folder("convention", &[("M.cbl", &text)]);
    let (all, code) = check(&dir, "run,compile", &["M.cbl"]);
    let told = refusals(&all);
    assert_eq!((code, told.len()), (Some(1), 2), "{all}");
    let (run, _) = document(&dir, &["run", "--json", "--dialect", "mf", "M.cbl"]);
    let of_run = run["diagnostics"].as_array().unwrap().iter().find(|d| d["severity"] == "error").unwrap_or(&run["failure"]);
    for (d, line) in told.iter().zip([9, 10]) {
        assert_eq!((&d["id"], &d["refused_by"], &d["position"]["line"]), (&json!("UCA021"), &json!(["run", "compile"]), &json!(line)), "{all}");
        assert_eq!(d["text"], of_run["text"], "{run}");
    }
    let count = json!({ "refused": 2, "withheld": 0, "complete": false });
    assert_eq!(all["for"], json!({ "run": count, "compile": count }), "{all}");
    let _ = std::fs::remove_dir_all(&dir);
}

/// The same for a record which READ can leave shorter, passed BY REFERENCE in a run which takes the address of a LINKAGE
/// item ("ADDRESS OF", p. 19, and "READ statement notes" of the Language Reference of 6.4).
#[test]
fn a_record_whose_address_can_be_kept_ibm_6_4() {
    let lines = [
        "IDENTIFICATION DIVISION.", "PROGRAM-ID. T.", "ENVIRONMENT DIVISION.", "INPUT-OUTPUT SECTION.", "FILE-CONTROL.", "    SELECT F ASSIGN TO 'k'.",
        "DATA DIVISION.", "FILE SECTION.", "FD F RECORD VARYING FROM 1 TO 6 DEPENDING ON L.", "01 R PIC X(6).", "WORKING-STORAGE SECTION.", "01 L PIC 9.",
        "PROCEDURE DIVISION.", "    CALL 'SUB' USING R", "    GOBACK.", "END PROGRAM T.",
        "IDENTIFICATION DIVISION.", "PROGRAM-ID. SUB.", "DATA DIVISION.", "WORKING-STORAGE SECTION.", "01 P USAGE POINTER.", "LINKAGE SECTION.", "01 K PIC X(3).",
        "PROCEDURE DIVISION USING K.", "    SET P TO ADDRESS OF K", "    GOBACK.", "END PROGRAM SUB.",
    ];
    let text: String = lines.iter().map(|l| format!("       {l}\n")).collect();
    let dir = folder("address", &[("T.cbl", &text)]);
    let (all, code) = document(&dir, &["check", "--json", "--dialect", "ibm", "--for", "run,compile", "T.cbl"]);
    let told = refusals(&all);
    assert_eq!((code, told.len()), (Some(1), 1), "{all}");
    assert!(told[0]["text"].as_str().unwrap().starts_with("not supported: R is passed BY REFERENCE, and a program of the run takes the address of a LINKAGE item"), "{all}");
    assert_eq!((&told[0]["position"]["line"], &told[0]["refused_by"]), (&json!(14), &json!(["run", "compile"])), "{all}");
    let _ = std::fs::remove_dir_all(&dir);
}

/// Programs of one run with different characters (CHARSET, prnals 8.11 of Server Express 2.0): run refuses them, told of
/// the first which differs, without a line. `compile` takes them, and the program ends at its start, as the page says.
#[test]
fn programs_with_different_characters_prnals_8_11() {
    let called = program("      $SET CHARSET\"EBCDIC\"\n", "S", TEXTS, "           GOBACK.\n");
    let dir = folder("charset", &[("M.cbl", &program("", "M", TEXTS, "           CALL 'S'.\n           STOP RUN.\n")), ("S.cbl", &called)]);
    let (all, code) = check(&dir, "run,compile", &["M.cbl", "S.cbl"]);
    let told = refusals(&all);
    assert_eq!((code, told.len()), (Some(1), 1), "{all}");
    assert_eq!(told[0]["text"], "M and S have different characters, CHARSET\"EBCDIC\" and CHARSET\"ASCII\", which programs of the same run cannot", "{all}");
    assert_eq!((&told[0]["position"]["file"], &told[0]["position"]["line"], &told[0]["refused_by"]), (&json!("S.cbl"), &Value::Null, &json!(["run"])), "{all}");
    assert_eq!((&all["for"]["run"]["complete"], &all["for"]["compile"]["complete"]), (&json!(false), &json!(true)), "{all}");
    let _ = std::fs::remove_dir_all(&dir);
}

/// What `java` refuses of all sources together has the file of the program which it is about, in check and in java
/// itself. No manual page: the class of a program has one object, so it cannot be called again before it came back.
#[test]
fn a_refusal_of_java_has_its_file() {
    let text = |name: &str, statements: &str| program("", name, TEXTS, &format!("{statements}           STOP RUN.\n"));
    let dir = folder("java-file", &[("A.cbl", &text("A", "")), ("B.cbl", &text("X", "           CALL 'X'.\n"))]);
    let (all, code) = check(&dir, "java", &["A.cbl", "B.cbl"]);
    let told = refusals(&all);
    assert_eq!((code, told.len()), (Some(1), 1), "{all}");
    assert_eq!((&told[0]["text"], &told[0]["position"]["file"]), (&json!("not supported in Java: X can be called again before it came back"), &json!("B.cbl")), "{all}");
    let out = cobaltite(&dir, &["java", "--dialect", "mf", "-o", "out", "A.cbl", "B.cbl"]);
    let errors = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(1), "{errors}");
    assert!(errors.lines().any(|l| l.starts_with("B.cbl:") && l.contains("X can be called again before it came back")), "{errors}");
    let _ = std::fs::remove_dir_all(&dir);
}

/// The files are read on threads, once for all commands; the document is byte for byte that of --jobs 1, which reads them
/// one after the other and again for java: with files which are refused, which nothing refuses, which cannot be parsed,
/// which only a back end refuses, and with points which are accepted.
#[test]
fn on_threads_as_one_after_the_other() {
    let point = |name: &str| program("", name, TEXTS, "           IF (X) = (Y) DISPLAY 'EQ' END-IF.\n           EXIT PROGRAM.\n");
    let clean = |name: &str, called: &str| program("", name, TEXTS, &format!("           DISPLAY X.\n           CALL '{called}'.\n           EXIT PROGRAM.\n"));
    let files = [
        ("A.cbl", clean("A", "B")),
        ("B.cbl", clean("B", "C")),
        ("C.cbl", program("      $SET COMP\n", "C", "       01 C PIC 99 COMP.\n", "           ADD 1 TO C.\n           EXIT PROGRAM.\n")),
        ("D.cbl", point("D")),
        ("E.cbl", program("", "E", TEXTS, SEVERAL)),
        ("F.cbl", program("", "F", TEXTS, "           MOVE X TO NOT-THERE.\n           COPY MISSING.\n           STOP RUN.\n")),
        ("G.cbl", program("", "G", "       01 A PIC 9S.\n", "           MOVE 1 TO A.\n           STOP RUN.\n")),
        ("H.cbl", "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. H.\n       PROCEDURE DIVISION.\n           IF ( ( .\n".to_string()),
        ("I.cbl", point("I")),
        ("cobaltite.toml", "[source]\nformat = \"fixed\"\ndialect = \"mf\"\n".to_string()),
    ];
    let dir = folder("threads", &files);
    let sets: [&[&str]; 6] = [
        &["A.cbl", "B.cbl"],
        &["A.cbl", "B.cbl", "C.cbl"],
        &["A.cbl", "D.cbl", "E.cbl", "I.cbl"],
        &["--unspecified", "UDT042=unguaranteed", "D.cbl", "A.cbl", "B.cbl", "I.cbl"],
        &["A.cbl", "F.cbl", "G.cbl", "D.cbl"],
        &["E.cbl", "H.cbl", "C.cbl", "D.cbl"],
    ];
    for (way, asks) in [(&["--dialect", "mf"][..], &["run,compile,java"][..]), (&["--project", "."][..], &["run,compile,java", "java"][..])] {
        for asked in asks {
            for set in sets {
                let start = [&["check", "--json", "--for", *asked][..], way].concat();
                let threads = cobaltite(&dir, &[&start[..], &["--jobs", "4"], set].concat());
                let one = cobaltite(&dir, &[&start[..], &["--jobs", "1"], set].concat());
                let text = |o: &Output| (o.status.code(), String::from_utf8_lossy(&o.stdout).into_owned(), String::from_utf8_lossy(&o.stderr).into_owned());
                assert_eq!(text(&threads), text(&one), "{way:?} {asked} {set:?}");
            }
        }
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// A point which is accepted while the lines are read, a tab in EXEC SQL (USQ052, GUID-776F3ADD), is told of the file which
/// has it, also when that file cannot be parsed, and not of the next one: by run, java and check, on threads and one after
/// the other.
#[test]
fn accepted_in_a_file_which_cannot_be_parsed_usq052_guid_776f3add() {
    let next = |name: &str| program("", name, TEXTS, "           DISPLAY X.\n           STOP RUN.\n");
    let tab = "           EXEC SQL DELETE FROM T WHERE NAME = 'A\tB' END-EXEC.\n           STOP RUN.\n";
    let broken = "       IDENTIFICATION DIVISION.\n       PROGRAM-ID BAD\n       XYZ.\n";
    let files = [("A.cbl", program("", "A", TEXTS, tab) + broken), ("B.cbl", next("B")), ("C.cbl", next("C"))];
    let dir = folder("reached", &files);
    let options = ["--dialect", "mf", "--preprocess", "--sql", "oracle", "--unspecified", "USQ052=unguaranteed"];
    let sources = ["A.cbl", "B.cbl", "C.cbl"];
    for asked in [&[][..], &["--for", "run"], &["--for", "java"], &["--for", "run,compile,java"]] {
        let of_jobs = ["1", "3"].map(|jobs| {
            let (all, code) = document(&dir, &[&["check", "--json", "--jobs", jobs], asked, &options, &sources].concat());
            assert_eq!(code, Some(1), "{all}");
            let told: Vec<&Value> = all["diagnostics"].as_array().unwrap().iter().filter(|d| d["id"] == "USQ052").collect();
            assert_eq!(told.iter().map(|d| (&d["severity"], &d["position"]["file"])).collect::<Vec<_>>(), [(&json!("warning"), &json!("A.cbl"))], "{asked:?} {jobs}: {all}");
            all
        });
        assert_eq!(of_jobs[0], of_jobs[1], "{asked:?}");
    }
    for command in ["run", "check"] {
        let out = cobaltite(&dir, &[&[command], &options[..], &sources].concat());
        let errors = String::from_utf8_lossy(&out.stderr);
        let told: Vec<&str> = errors.lines().filter(|l| l.contains("warning: USQ052")).collect();
        assert!(out.status.code() == Some(1) && told.len() == 1 && told[0].starts_with("A.cbl: "), "{command}: {errors}");
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// One reading serves run and java but where the source asks what it is compiled to: `__jvm` and `__native` (the page of
/// $IF of 9.0, HRLHLHCOMP0N), here in a copybook.
#[test]
fn what_only_java_reads_hrlhlhcomp0n() {
    let text = program("", "P", TEXTS, "           COPY LINES.\n           STOP RUN.\n");
    let lines = "      $IF __jvm DEFINED\n           IF (X) = (Y) DISPLAY 'EQ' END-IF.\n      $ELSE\n           STRING X DELIMITED BY SIZE INTO N.\n      $END\n";
    let dir = folder("target", &[("P.cbl", text.as_str()), ("LINES.cpy", lines)]);
    let (all, code) = check(&dir, "run,java", &["--preprocess", "-I", ".", "P.cbl"]);
    assert_eq!(code, Some(1), "{all}");
    let told: Vec<(&Value, &Value)> = refusals(&all).into_iter().map(|d| (&d["id"], &d["refused_by"])).collect();
    assert_eq!(told, [(&json!("UDT043"), &json!(["run"])), (&json!("UDT042"), &json!(["java"]))], "{all}");
    let _ = std::fs::remove_dir_all(&dir);
}

/// A class which inherits WITH DATA needs the source of the other before it (15.2.1 of Object COBOL 4.1), so these files
/// are lowered one after the other: nothing is said to be missing, by check neither, which takes it in any order.
#[test]
fn a_class_with_data_of_another_file_hrlhlhooxt02() {
    let class = |name: &str, head: &str, item: &str| {
        let lines = [
            &format!("CLASS-ID. {name} {head}."), "OBJECT SECTION.", "CLASS-CONTROL.", "    Account IS CLASS \"account\"", "    Savings IS CLASS \"savings\"",
            "    Base IS CLASS \"base\".", "OBJECT.", "OBJECT-STORAGE SECTION.", &format!("01 {item} PIC X(5) VALUE \"start\"."),
            "METHOD-ID. \"show\".", "PROCEDURE DIVISION.", "    DISPLAY Item", "    EXIT METHOD.", "END METHOD \"show\".", "END OBJECT.", &format!("END CLASS {name}."),
        ];
        lines.iter().map(|l| format!("       {l}\n")).collect::<String>()
    };
    let files = [
        ("Account.cbl", class("Account", "DATA IS PROTECTED INHERITS FROM Base", "Item")),
        ("Savings.cbl", class("Savings", "INHERITS FROM Account WITH DATA", "Own")),
        ("P.cbl", program("", "P", TEXTS, "           STOP RUN.\n")),
    ];
    let dir = folder("with-data", &files);
    let (all, code) = check(&dir, "run", &["P.cbl", "Account.cbl", "Savings.cbl"]);
    assert_eq!((code, &all["summary"]["errors"], &all["summary"]["warnings"]), (Some(0), &json!(0), &json!(0)), "{all}");
    assert_eq!(all["for"], json!({ "run": { "refused": 0, "withheld": 0, "complete": true } }), "{all}");
    // In the other order the source is not there yet.
    let (all, code) = check(&dir, "run", &["P.cbl", "Savings.cbl", "Account.cbl"]);
    assert_eq!((code, &all["summary"]["errors"]), (Some(1), &json!(1)), "{all}");
    assert!(refusals(&all).iter().any(|d| d["text"].as_str().unwrap().contains("whose source does not come before it")), "{all}");
    let _ = std::fs::remove_dir_all(&dir);
}

/// What only all classes of the run together tell, a method with the name of a PRIVATE one of the superclass (UDT058,
/// HRLHLHPDFX06), is told once, by all three commands, in the source which has the method and not in the first one.
#[test]
fn a_refusal_of_all_classes_together_has_its_file_udt058_hrlhlhpdfx06() {
    let text = std::fs::read_to_string(format!("{}/tests/compile/oo-method-private-mf.cbl", env!("CARGO_MANIFEST_DIR"))).unwrap();
    let (program, classes) = text.split_at(text.find("       CLASS-ID. Account").unwrap());
    let line = classes.lines().position(|l| l.contains("METHOD-ID. \"Own\".")).unwrap() + 1;
    let dir = folder("classes", &[("P.cbl", program), ("C.cbl", classes)]);
    let (all, code) = check(&dir, "run,compile,java", &["P.cbl", "C.cbl"]);
    let told = refusals(&all);
    assert_eq!((code, told.len()), (Some(1), 1), "{all}");
    assert_eq!((&told[0]["id"], &told[0]["position"]["file"], &told[0]["position"]["line"]), (&json!("UDT058"), &json!("C.cbl"), &json!(line)), "{all}");
    assert_eq!(told[0]["refused_by"], json!(["run", "compile", "java"]), "{all}");
    let _ = std::fs::remove_dir_all(&dir);
}

/// `docs/using/unused-values.md`: the remarks about the items of its programs are those which it tells, in each language (Pro*COBOL
/// Programmer's Guide 10.2, 6-3 to 6-9, 6-16 and 9-22; HRLHLHDPF602; RM/COBOL Language Reference 12, p. 283).
#[test]
fn unused_values_as_the_guide_tells() {
    let docs = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs");
    let pages = ["", "zh/", "ja/"].map(|l| std::fs::read_to_string(docs.join(l).join("using/unused-values.md")).unwrap().replace("\r\n", "\n"));
    // The examples of DAT002, of CURSOR IS, of ACCEPT, of INVOKE ... AS and of storage which is passed have tests of their own.
    let pages = pages.map(|p| p.split("\n## ").filter(|s| ["pays", "asks", "enters", "sends", "gives"].iter().all(|n| !s.contains(&format!("program-id. {n}.")))).collect::<Vec<_>>().join("\n## "));
    let programs = pages.each_ref().map(|p| p.split("```cobol\n").skip(1).map(|b| b.split_once("```").unwrap().0.to_string()).collect::<Vec<_>>());
    assert!(programs[0].len() == 7 && programs.iter().all(|p| *p == programs[0]));
    let work = std::env::temp_dir().join(format!("cobaltite-unused-values-{}", std::process::id()));
    std::fs::create_dir_all(&work).unwrap();
    let new = ["AMOUNT is used, but never given a value", "RESULT is given a value, but it is never used"];
    // `T(1)::E(2)` (HRLHLHCLANU045F001), and the statements after GETTER (GUID-DC9A6B61).
    let of_group = ["F is used, but never given a value", "E is given a value, but it is never used"];
    let of_getter = ["SEEN is given a value, but it is never used", "RATE is used, but never given a value"];
    let of: [(&str, &[&str]); 7] =
        [("--dialect MF --sql oracle", &new), ("--dialect MF --sql oracle", &[]), ("--dialect MF", &[]), ("--dialect RM", &[]), ("--dialect MF", &of_group), ("--dialect MF", &of_getter), ("--dialect IBM", &[])];
    for (i, (options, expected)) in of.into_iter().enumerate() {
        let file = work.join(format!("p{i}.cbl"));
        std::fs::write(&file, &programs[0][i]).unwrap();
        assert!(pages.iter().all(|p| p.contains(&format!("`cobaltite check {options}`"))), "{options}");
        assert!(expected.iter().all(|e| pages.iter().all(|p| p.contains(&format!("| `{e}` |")))), "{options}");
        for command in ["check", "lint"] {
            let out = std::process::Command::new(env!("CARGO_BIN_EXE_cobaltite")).arg(command).args(options.split(' ')).arg(&file).output().unwrap();
            let text = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
            let found: Vec<&str> = text.lines().filter(|l| l.contains("[DAT001]") || l.contains("[DAT003]")).collect();
            assert!(found.len() == expected.len() && expected.iter().all(|e| found.iter().any(|l| l.contains(e))), "{command} {options}: {text}");
            // `SELF::TOTAL` names the item (GUID-C5989ABA).
            assert!(!text.contains("TOTAL"), "{command} {options}: {text}");
        }
    }
    std::fs::remove_dir_all(&work).unwrap();
}

/// `docs/using/unused-values.md`: the item which one CALL has after USING and after RETURNING, and which the program uses, has the
/// remark which each language tells, and none with a value before the CALL (HRLHLHPDF804).
#[test]
fn item_twice_in_a_call_as_the_guide_tells_hrlhlhpdf804() {
    let docs = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs");
    let sections = ["", "zh/", "ja/"].map(|l| {
        let page = std::fs::read_to_string(docs.join(l).join("using/unused-values.md")).unwrap().replace("\r\n", "\n");
        page.split("\n## ").find(|s| s.contains("program-id. pays.")).unwrap().to_string()
    });
    let programs = sections.each_ref().map(|s| s.split_once("```cobol\n").unwrap().1.split_once("```").unwrap().0);
    assert!(programs.iter().all(|p| *p == programs[0]));
    let remark = "AMOUNT is used by SUB, but it is not given a value before that";
    assert!(sections.iter().all(|s| s.contains("`cobaltite check --dialect MF`") && s.contains(&format!("| `amount` | `{remark}` |"))));
    let call = "           call \"sub\"";
    assert!(programs[0].contains(call));
    let with_value = programs[0].replace(call, &format!("           move 1 to amount\n{call}"));
    let work = std::env::temp_dir().join(format!("cobaltite-item-twice-{}", std::process::id()));
    std::fs::create_dir_all(&work).unwrap();
    let file = work.join("pays.cbl");
    for (program, expected) in [(programs[0], &[remark][..]), (with_value.as_str(), &[][..])] {
        std::fs::write(&file, program).unwrap();
        for command in ["check", "lint"] {
            let out = std::process::Command::new(env!("CARGO_BIN_EXE_cobaltite")).arg(command).args(["--dialect", "MF"]).arg(&file).output().unwrap();
            let text = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
            let found: Vec<&str> = text.lines().filter(|l| ["[DAT001]", "[DAT002]", "[DAT003]"].iter().any(|c| l.contains(c))).collect();
            assert!(found.len() == expected.len() && expected.iter().zip(&found).all(|(e, l)| l.contains("[DAT002]") && l.contains(e)), "{command}: {text}");
        }
    }
    std::fs::remove_dir_all(&work).unwrap();
}

/// `docs/using/unused-values.md`: a program can reach the item beside the one which it gets, so the remark has the words which each
/// language tells, and none if nothing in the files can leave an item or the whole record is passed (HRLHLHEXAM04). An item which no
/// statement names has its remark DAT010 without the words (LKP-122 of design/cases/mf-linkage-parts.tsv).
#[test]
fn storage_beside_an_argument_as_the_guide_tells_hrlhlhexam04() {
    let docs = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs");
    let sections = ["", "zh/", "ja/"].map(|l| {
        let page = std::fs::read_to_string(docs.join(l).join("using/unused-values.md")).unwrap().replace("\r\n", "\n");
        page.split("\n## ").find(|s| s.contains("program-id. gives.")).unwrap().to_string()
    });
    let programs = sections.each_ref().map(|s| s.split_once("```cobol\n").unwrap().1.split_once("```").unwrap().0);
    assert!(programs.iter().all(|p| *p == programs[0]));
    let old = "REST is given a value, but it is never used";
    let new = format!("{old}, unless it is reached through FIRST-BYTE, which SHOWS gets");
    let (whole, within) = ("call \"shows\" using rec n", "display p n");
    let row = format!("| `rest` | `{new}` | `{old}` |");
    assert!(sections.iter().all(|s| ["`cobaltite check --dialect MF`", &row, &format!("`{whole}`"), &format!("`{within}`")].iter().all(|t| s.contains(t))));
    let changed = |from: &str, to: &str| {
        assert!(programs[0].contains(from), "{from}");
        programs[0].replace(from, to)
    };
    let not_named = changed("       01 n  pic 9(4) comp-5 value 8.", "          05 spare       pic x.\n       01 n  pic 9(4) comp-5 value 8.");
    let work = std::env::temp_dir().join(format!("cobaltite-storage-beside-{}", std::process::id()));
    std::fs::create_dir_all(&work).unwrap();
    let file = work.join("gives.cbl");
    let of: [(String, Option<&str>); 4] = [
        (programs[0].to_string(), Some(&new)),
        (changed("call \"shows\" using first-byte n", whole), None),
        (changed("display p(1:n)", within), Some(old)),
        (not_named, Some(&new)),
    ];
    for (i, (program, expected)) in of.iter().enumerate() {
        std::fs::write(&file, program).unwrap();
        for command in ["check", "lint"] {
            let out = std::process::Command::new(env!("CARGO_BIN_EXE_cobaltite")).arg(command).args(["--dialect", "MF"]).arg(&file).output().unwrap();
            let text = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
            let found: Vec<&str> = text.lines().filter(|l| ["[DAT001]", "[DAT002]", "[DAT003]"].iter().any(|c| l.contains(c))).collect();
            assert!(found.len() == expected.iter().len() && expected.iter().zip(&found).all(|(e, l)| l.ends_with(&format!("{e} [DAT001]"))), "{command} {i}: {text}");
            let is_told = text.lines().any(|l| l.ends_with("data item SPARE is never referenced [DAT010]"));
            assert_eq!(is_told, command == "lint" && i == 3, "{command} {i}: {text}");
        }
    }
    std::fs::remove_dir_all(&work).unwrap();
}

/// DFL-948. `check` and `lint` say nothing about the count of a table for what is behind it or named with ALL (Enterprise COBOL 6.4 Language
/// Reference SC27-8713-03, pp. 206 and 503; HRLHLHPDF40F): that read is implicit.
#[test]
fn counts_of_tables_in_check_and_lint_p206_hrlhlhpdf40f() {
    let work = std::env::temp_dir().join(format!("cobaltite-counts-{}", std::process::id()));
    std::fs::create_dir_all(&work).unwrap();
    let file = work.join("t.cbl");
    let data = "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 N PIC 9.\n01 G.\n   05 E PIC 9 OCCURS 1 TO 5 DEPENDING ON N.\n   05 TAIL PIC X(3).\nPROCEDURE DIVISION.\n";
    let never = ["TAIL is used, but never given a value", "E is used, but never given a value"];
    for (dialect, directives) in [("IBM", ""), ("MF", "$SET ODOSLIDE\n"), ("MF", "")] {
        for (statements, expected) in [("MOVE 4 TO N. MOVE '>>>' TO TAIL. DISPLAY TAIL.", &never[..0]), ("DISPLAY TAIL. IF FUNCTION SUM(E(ALL)) > 1 CONTINUE END-IF.", &never[..])] {
            std::fs::write(&file, format!("{directives}{data}{statements} STOP RUN.\n")).unwrap();
            for command in ["check", "lint"] {
                let out = std::process::Command::new(env!("CARGO_BIN_EXE_cobaltite")).arg(command).args(["--dialect", dialect, "--format", "free"]).arg(&file).output().unwrap();
                let text = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
                let found: Vec<&str> = text.lines().filter(|l| ["[DAT001]", "[DAT002]", "[DAT003]"].iter().any(|c| l.contains(c))).collect();
                assert!(found.len() == expected.len() && expected.iter().zip(&found).all(|(e, l)| l.contains(e)), "{command} {dialect} {directives}{statements}: {text}");
            }
        }
    }
    // A count which changes between a write of one item and a read of another puts the bytes of one where the other is
    // (SC27-8713-03, p. 206; HRLHLHPDF40F): DFL-993 to 1011, DFL-1081 to 1100 and DFL-1121 to 1134 of design/cases/dataflow.tsv.
    let program = |data: &str, statements: &str| format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{data}\nPROCEDURE DIVISION.\n{statements}\nSTOP RUN.\n");
    let g = "01 N PIC 9.\n01 G.\n 05 A PIC X.\n 05 T PIC X OCCURS 2 TO 5 DEPENDING ON N.\n 05 TAIL PIC XX.\n 05 TAIL2 PIC XX.";
    let uncovered = program(g, "MOVE 4 TO N. MOVE '1' TO T(1). MOVE '3' TO T(3). MOVE '4' TO T(4). MOVE 2 TO N. DISPLAY TAIL.");
    let behind = program(g, "MOVE 2 TO N. MOVE 'bb' TO TAIL. MOVE 5 TO N. DISPLAY T(3). DISPLAY T(1). DISPLAY A.");
    let two_behind = program(g, "MOVE 2 TO N. MOVE 'aa' TO TAIL2. MOVE 4 TO N. DISPLAY TAIL.");
    let in_a_loop = program(g, "PERFORM VARYING N FROM 5 BY -1 UNTIL N < 3 MOVE N TO T(N) DISPLAY TAIL END-PERFORM.");
    let in_elements = program(
        "01 M PIC 9.\n01 G.\n 05 E OCCURS 2.\n  10 C PIC X OCCURS 2 TO 4 DEPENDING ON M.\n  10 K PIC XX.",
        "MOVE 4 TO M. MOVE 'x' TO C(1 4). MOVE 2 TO M. DISPLAY K(1). MOVE 1 TO M. DISPLAY C(2 1).",
    );
    let numbers = "01 N PIC 9.\n01 G.\n 05 A PIC X.\n 05 T PIC 9 OCCURS 2 TO 5 DEPENDING ON N.\n 05 TAIL PIC 9.";
    let file_program = |environment: &str, file: &str, data: &str, linkage: &str, statements: &str| {
        format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n SELECT {environment} ASSIGN 'f'.\nDATA DIVISION.\nFILE SECTION.\n{file}\nWORKING-STORAGE SECTION.\n{data}\n{linkage}PROCEDURE DIVISION.\n{statements}\nSTOP RUN.\n")
    };
    let none: &[&str] = &[];
    let both: &[&str] = &["T DAT001", "TAIL DAT003"];
    let rows: Vec<(&str, &str, String, &[&str])> = vec![
        ("993 and 1011", "IBM", uncovered.clone(), none),
        ("994 and 1121", "MF", format!("$SET ODOSLIDE\n{uncovered}"), none),
        ("1081", "MF", uncovered.clone(), both),
        ("1082", "GC", uncovered.clone(), none),
        ("1083", "ISO:1985", uncovered.clone(), none),
        ("1007", "FUJITSU", uncovered.clone(), none),
        ("995 and 1084", "IBM", behind, &["A DAT003"]),
        ("1000 and 1085", "IBM", two_behind, none),
        ("1001 and 1086", "IBM", in_a_loop, none),
        ("1006 and 1087", "IBM", in_elements, none),
        ("1088", "IBM", program(g, "MOVE 'b' TO T(1). MOVE 2 TO N. MOVE 4 TO N. DISPLAY TAIL."), both),
        ("1089", "IBM", program(g, "MOVE 4 TO N. MOVE '3' TO T(3). DISPLAY TAIL."), both),
        (
            "1090",
            "IBM",
            program(
                "01 X PIC X(8).\n01 G.\n 05 N PIC 9.\n 05 T PIC X OCCURS 2 TO 5 DEPENDING ON N.\n 05 TAIL PIC XX.",
                "MOVE 4 TO N. MOVE '3' TO T(3). MOVE 'aa' TO TAIL. MOVE X TO G. DISPLAY TAIL.",
            ),
            &["T DAT001", "X DAT003"],
        ),
        (
            "1091",
            "IBM",
            program(
                "01 N PIC 9 VALUE 2.\n01 M PIC 9 VALUE 3.\n01 G.\n 05 T PIC X OCCURS 1 TO 3 DEPENDING ON N.\n 05 TG.\n  10 B PIC X.\n  10 T2 PIC X OCCURS 1 TO 3 DEPENDING ON M.\n 05 TAIL PIC XX.",
                "MOVE 'z' TO T2(3). MOVE 1 TO M. MOVE 'ab' TO TG. MOVE 3 TO M. DISPLAY TAIL.",
            ),
            none,
        ),
        (
            "1092",
            "IBM",
            program(
                "01 N1 PIC 9.\n01 N2 PIC 9.\n01 G1.\n 05 A1 PIC X.\n 05 T1 PIC X OCCURS 2 TO 4 DEPENDING ON N1.\n 05 TAIL1 PIC XX.\n01 G2.\n 05 A2 PIC X.\n 05 T2 PIC X OCCURS 2 TO 4 DEPENDING ON N2.\n 05 TAIL2 PIC XX.",
                "MOVE 'x' TO T1 OF G1 (1) (1:1). ACCEPT N1. DISPLAY TAIL1 OF G1. MOVE 'y' TO T2(3). ACCEPT N2. DISPLAY TAIL2.",
            ),
            &["T1 DAT001", "TAIL1 DAT003"],
        ),
        (
            "1093",
            "IBM",
            file_program("F", "FD F.\n01 R.\n 05 RN PIC 9.", "01 G.\n 05 T PIC X OCCURS 2 TO 5 DEPENDING ON RN.\n 05 TAIL PIC XX.", "", "OPEN INPUT F. MOVE '3' TO T(3). READ F. DISPLAY TAIL."),
            none,
        ),
        ("1094", "IBM", program(g, "DISPLAY TAIL. MOVE 4 TO N. MOVE '3' TO T(3). MOVE 2 TO N. DISPLAY TAIL."), &["TAIL DAT002"]),
        (
            "1095",
            "IBM",
            program(
                "01 R.\n 05 N PIC 9.\n 05 G1.\n  10 A PIC X.\n  10 T PIC X OCCURS 2 TO 5 DEPENDING ON N.\n 05 TAIL PIC XX.",
                "MOVE 'ab' TO G1. MOVE 'x' TO A. MOVE 4 TO N. DISPLAY TAIL.",
            ),
            none,
        ),
        ("1096", "IBM", program(g, "PERFORM VARYING N FROM 3 BY 1 UNTIL N > 4 MOVE TAIL TO T(3) END-PERFORM."), both),
        (
            "1097",
            "IBM",
            file_program(
                "H",
                "FD H.\n01 H1.\n 05 HE OCCURS 2.\n  10 C PIC X OCCURS 1 TO 3 DEPENDING ON M.\n01 H2.\n 05 P2 PIC XX.",
                "01 M PIC 9.\n01 N PIC 9.\n01 NE PIC 9 EXTERNAL.\n01 G.\n 05 T PIC X OCCURS 2 TO 5 DEPENDING ON N.\n 05 PW PIC X.\n 05 P REDEFINES PW USAGE POINTER.\n01 G2.\n 05 T2 PIC X OCCURS 2 TO 5 DEPENDING ON LN.\n 05 TAIL2 PIC XX.\n01 G3.\n 05 T3 PIC X OCCURS 2 TO 5 DEPENDING ON NE.\n 05 TAIL3 PIC XX.",
                "LINKAGE SECTION.\n01 LN PIC 9.\n",
                "MOVE 'z' TO C(2 1). DISPLAY P2. MOVE 'x' TO T(3). MOVE 2 TO N. IF P = NULL DISPLAY 'n' END-IF.\nMOVE 'y' TO T2(3). MOVE 2 TO LN. DISPLAY TAIL2. MOVE 'w' TO T3(3). MOVE 2 TO NE. DISPLAY TAIL3.",
            ),
            &["T DAT001"],
        ),
        ("1098", "IBM", program(numbers, "MOVE 4 TO N. MOVE 3 TO T(3). SUBTRACT 2 FROM TAIL N."), &["TAIL DAT001"]),
        (
            "1099",
            "IBM",
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 N PIC 9 GLOBAL.\n01 G1.\n 05 T1 PIC X OCCURS 2 TO 5 DEPENDING ON N.\n 05 TAIL1 PIC XX.\nPROCEDURE DIVISION.\nMOVE '3' TO T1(3). CALL 'SUB' USING N. CALL 'INNER'. DISPLAY TAIL1. STOP RUN.\nIDENTIFICATION DIVISION.\nPROGRAM-ID. INNER.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 G2.\n 05 T2 PIC X OCCURS 2 TO 5 DEPENDING ON N.\n 05 TAIL2 PIC XX.\nPROCEDURE DIVISION.\nMOVE '3' TO T2(3). MOVE 2 TO N. DISPLAY TAIL2. STOP RUN.\nEND PROGRAM INNER.\nEND PROGRAM T.\n".to_string(),
            &["T1 DAT001", "TAIL1 DAT003", "T2 DAT001", "TAIL2 DAT003"],
        ),
        // Variants, each at the edge of one condition of a row.
        // A write of an item which the count has moved does not end what was written before it (the row DFL-1090).
        ("1090, a moved item written again", "IBM", program(g, "MOVE 2 TO N. MOVE 'aa' TO TAIL. MOVE 4 TO N. MOVE 'bb' TO TAIL. DISPLAY TAIL2."), none),
        // Only a MOVE ends it, and only one of the whole item.
        ("1090, ACCEPT of the group", "IBM", program("01 G.\n 05 N PIC 9.\n 05 T PIC X OCCURS 2 TO 5 DEPENDING ON N.\n 05 TAIL PIC XX.", "MOVE 4 TO N. MOVE '3' TO T(3). ACCEPT G. DISPLAY TAIL."), none),
        ("1090, a part of the group", "IBM", program("01 G.\n 05 N PIC 9.\n 05 T PIC X OCCURS 2 TO 5 DEPENDING ON N.\n 05 TAIL PIC XX.", "MOVE 4 TO N. MOVE '3' TO T(3). MOVE '2' TO G(1:1). DISPLAY TAIL."), none),
        // A write beside the bytes of the count changes no count (the row DFL-1089).
        ("1089, a write beside the count", "IBM", program("01 G.\n 05 N PIC 9.\n 05 T PIC X OCCURS 2 TO 5 DEPENDING ON N.\n 05 TAIL PIC XX.", "MOVE 4 TO N. MOVE '3' TO T(3). MOVE 'q' TO G(2:1). DISPLAY TAIL."), &["T DAT001"]),
        // Items which share storage by name make no pair: what is said of them is as without the count.
        (
            "1122, a group read by name",
            "IBM",
            program("01 N PIC 9.\n01 R.\n 05 T PIC X OCCURS 2 TO 5 DEPENDING ON N.\n 05 H.\n  10 TAIL PIC 9.", "MOVE 4 TO N. ADD 1 TO TAIL. MOVE 2 TO N. DISPLAY H."),
            &["H DAT003", "TAIL DAT003"],
        ),
        // A MOVE of all of an item writes it anew, also where it is the write whose value is followed.
        (
            "1096, a MOVE of all of the item in a loop",
            "IBM",
            program("01 M PIC 9 VALUE 3.\n01 N PIC 9.\n01 G.\n 05 T1 PIC X OCCURS 1 TO 5 DEPENDING ON M.\n 05 W PIC XX.\n 05 T2 PIC X OCCURS 1 TO 2 DEPENDING ON N.\n 05 R PIC XX.", "PERFORM 2 TIMES MOVE 1 TO N MOVE 'aa' TO W DISPLAY R END-PERFORM."),
            &["W DAT001", "R DAT003"],
        ),
        // A count of another program is none here, also where items of this one stand at its place.
        (
            "1099, a count of the outer program",
            "IBM",
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 F1 PIC 9.\n01 N PIC 9 GLOBAL.\nPROCEDURE DIVISION.\nCALL 'INNER'. STOP RUN.\nIDENTIFICATION DIVISION.\nPROGRAM-ID. INNER.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 Z1 PIC 9.\n01 Z2 PIC 9.\n01 Z3 PIC 9.\n01 G2.\n 05 T2 PIC X OCCURS 2 TO 5 DEPENDING ON N.\n 05 TAIL2 PIC XX.\nPROCEDURE DIVISION.\nMOVE '3' TO T2(3). MOVE 2 TO Z1. MOVE 2 TO Z2. MOVE 2 TO Z3. DISPLAY Z1 Z2 Z3. DISPLAY TAIL2. STOP RUN.\nEND PROGRAM INNER.\nEND PROGRAM T.\n".to_string(),
            &["T2 DAT001", "TAIL2 DAT003"],
        ),
        // The room of an element which literals tell is that of its subscripts, not of every element: A of the first one stays.
        (
            "1087, the first element",
            "IBM",
            program("01 M PIC 9.\n01 G.\n 05 E OCCURS 2.\n  10 A PIC X.\n  10 C PIC X OCCURS 1 TO 3 DEPENDING ON M.", "MOVE 3 TO M. MOVE 'x' TO C(2 1). MOVE 1 TO M. DISPLAY A(1)."),
            &["C DAT001", "A DAT003"],
        ),
        // A part by a reference modifier has only its own bytes.
        (
            "1088, a part of a group with a table",
            "IBM",
            program("01 M PIC 9.\n01 G.\n 05 G1.\n  10 C PIC X OCCURS 1 TO 3 DEPENDING ON M.\n 05 B PIC X.", "MOVE 3 TO M. MOVE 'x' TO G1(1:1). MOVE 1 TO M. DISPLAY B."),
            &["G1 DAT001", "B DAT003"],
        ),
        ("1100 and 1008", "IBM", program(numbers, "MOVE 4 TO N. MOVE 3 TO T(3). SUBTRACT 2 FROM N TAIL."), &["TAIL DAT001"]),
        // A covering write is only a MOVE without CORRESPONDING: the matching item of a MOVE CORRESPONDING does not
        // surely end the write before the count changes. The count N2, changed before the CORRESPONDING MOVE, moves
        // TAIL and not W, so the write of W which the CORRESPONDING MOVE gives itself has no count change after it.
        (
            "1131, a covering write by MOVE CORRESPONDING",
            "IBM",
            program(
                "01 N1 PIC 9.\n01 N2 PIC 9.\n01 SRC.\n 05 W PIC XX.\n01 G.\n 05 T1 PIC X OCCURS 2 TO 5 DEPENDING ON N1.\n 05 W PIC XX.\n 05 T2 PIC X OCCURS 2 TO 5 DEPENDING ON N2.\n 05 TAIL PIC XX.",
                "MOVE 'y' TO W OF SRC. MOVE 'x' TO W OF G. MOVE 4 TO N2. MOVE CORRESPONDING SRC TO G. DISPLAY TAIL.",
            ),
            none,
        ),
        // A record with more than 64 changed counts is left as today: the relation is not applied to it.
        (
            "1132, more than 64 changed counts",
            "IBM",
            {
                let mut source = String::from("IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n");
                for i in 1..=65 {
                    source.push_str(&format!("01 N{i} PIC 9.\n"));
                }
                source.push_str("01 G.\n");
                for i in 1..=65 {
                    source.push_str(&format!(" 05 T{i} PIC X OCCURS 1 TO 2 DEPENDING ON N{i}.\n"));
                }
                source.push_str(" 05 TAIL PIC X.\nPROCEDURE DIVISION.\n");
                for i in 1..=65 {
                    source.push_str(&format!("MOVE 2 TO N{i}.\n"));
                }
                source.push_str("MOVE 'x' TO T1(1). MOVE 1 TO N1. DISPLAY TAIL.\nSTOP RUN.\n");
                source
            },
            &["T1 DAT001", "TAIL DAT003"],
        ),
        // A literal subscript beyond the occurrences gives no bytes of a part: the room is that of the whole table.
        (
            "1133, a subscript beyond the occurrences",
            "IBM",
            program(
                "01 N PIC 9.\n01 G.\n 05 A PIC X.\n 05 T PIC X OCCURS 2 TO 5 DEPENDING ON N.\n 05 TAIL PIC X.",
                "MOVE 4 TO N. MOVE 'x' TO T(+7). MOVE 2 TO N. DISPLAY TAIL.",
            ),
            none,
        ),
        // A part by a reference modifier is only on a group without PICTURE or a DISPLAY item of category alphabetic or
        // alphanumeric: a numeric item has the bytes of the whole item.
        (
            "1134, a part of a numeric item by reference modification",
            "IBM",
            program(
                "01 M PIC 9.\n01 G.\n 05 C PIC 9(2) OCCURS 1 TO 3 DEPENDING ON M.\n 05 TAIL PIC X.",
                "MOVE 3 TO M. MOVE '9' TO C (1) (1:1). MOVE 1 TO M. DISPLAY TAIL.",
            ),
            none,
        ),
    ];
    let mut wrong = Vec::new();
    for (id, dialect, source, expected) in &rows {
        std::fs::write(&file, source).unwrap();
        for command in ["check", "lint"] {
            let out = std::process::Command::new(env!("CARGO_BIN_EXE_cobaltite")).arg(command).args(["--dialect", dialect, "--format", "free"]).arg(&file).output().unwrap();
            let text = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
            // A crash, a parse error or another exit status is no pass: `check` exits 0 and `lint` exits 0, or 1 where
            // the row has remarks (its rules are warnings); the relation changes remarks alone.
            let expected_exit = command == "lint" && !expected.is_empty();
            let exit = out.status.code();
            if (exit != Some(i32::from(expected_exit))) || text.contains("error:") || text.contains("panicked") || text.contains("Could not parse") {
                wrong.push(format!("DFL-{id} {command}: exit {exit:?}, not Some({expected_exit}): {text}"));
                continue;
            }
            // The item of each remark and the code.
            let mut found: Vec<String> = text
                .lines()
                .filter_map(|l| {
                    let code = ["DAT001", "DAT002", "DAT003"].into_iter().find(|c| l.contains(&format!("[{c}]")))?;
                    let word = l.split_once(": remark: ").or_else(|| l.split_once(": warning: "))?.1.split_whitespace().next()?;
                    Some(format!("{word} {code}"))
                })
                .collect();
            found.sort();
            let mut expected: Vec<&str> = expected.to_vec();
            expected.sort_unstable();
            if found != expected {
                wrong.push(format!("DFL-{id} {command}: {found:?}, not {expected:?}\n{text}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    std::fs::remove_dir_all(&work).unwrap();
}

/// DFL-921 to 923. The remarks of `check` and `lint` about an item of ACCEPT: from the screen it shows the old contents (HRLHLHPDF801; uiadcf of
/// Server Express 4.0 SP2), in format 1 and with MS and no UPDATE it does not (HRLHLHDMSO01U909).
#[test]
fn old_contents_of_accept_in_check_and_lint_hrlhlhpdf801_hrlhlhpdf50q_hrlhlhdmso01u909() {
    const UNUSED: (&str, &str) = ("[DAT001]", "A is given a value, but it is never used");
    let of: [(&str, &str, &[(&str, &str)]); 18] = [
        ("", "MOVE 1 TO A. ACCEPT A AT 0101.", &[]),
        ("", "MOVE 1 TO A. ACCEPT A WITH HIGHLIGHT.", &[]),
        ("", "MOVE 1 TO A. ACCEPT A FROM CRT.", &[]),
        ("", "MOVE 1 TO A. ACCEPT A MODE IS BLOCK.", &[]),
        ("", "MOVE 1 TO A. ACCEPT A ON EXCEPTION CONTINUE END-ACCEPT.", &[]),
        ("", "ACCEPT A AT 0101.", &[]),
        ("", "ACCEPT A AT 0101 WITH UPDATE.", &[("[DAT003]", "A is used, but never given a value")]),
        ("", "ADD 1 TO A. ACCEPT A AT 0101.", &[("[DAT002]", "A is used before it is given a value")]),
        ("", "MOVE 1 TO A B. ACCEPT A AT 0101.", &[("[DAT001]", "B is given a value, but it is never used")]),
        ("", "MOVE 1 TO A. ACCEPT A.", &[UNUSED]),
        ("CONSOLE", "MOVE 1 TO A. ACCEPT A.", &[]),
        // Only spaces are shown (HRLHLHPDF50Q).
        ("", "MOVE 1 TO A. ACCEPT A AT 0101 WITH SECURE.", &[UNUSED]),
        ("", "MOVE 1 TO A. ACCEPT A AT 0101 WITH NO-ECHO.", &[UNUSED]),
        ("", "MOVE 1 TO A. ACCEPT A AT 0101 WITH SECURE UPDATE.", &[]),
        ("", "MOVE 1 TO A. ACCEPT A AT 0101 ON EXCEPTION ACCEPT B AT 0201 WITH SECURE UPDATE END-ACCEPT END-ACCEPT.", &[("[DAT003]", "B is used, but never given a value")]),
        ("$SET MS\n", "MOVE 1 TO A. ACCEPT A AT 0101.", &[UNUSED]),
        ("$SET MS\n", "MOVE 1 TO A. ACCEPT A AT 0101 WITH UPDATE.", &[]),
        ("$SET MS\n$SET NOMS\n", "MOVE 1 TO A. ACCEPT A AT 0101.", &[]),
    ];
    let work = std::env::temp_dir().join(format!("cobaltite-old-contents-{}", std::process::id()));
    std::fs::create_dir_all(&work).unwrap();
    let file = work.join("t.cbl");
    for (directives, statements, expected) in of {
        let (directives, names) = if directives == "CONSOLE" { ("", "ENVIRONMENT DIVISION.\nCONFIGURATION SECTION.\nSPECIAL-NAMES. CONSOLE IS CRT.\n") } else { (directives, "") };
        let head = "DATA DIVISION.\nWORKING-STORAGE SECTION.\n01 A PIC 9.\n01 B PIC 9.\nPROCEDURE DIVISION.\n";
        std::fs::write(&file, format!("{directives}IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\n{names}{head}{statements} STOP RUN.\n")).unwrap();
        for command in ["check", "lint"] {
            let out = std::process::Command::new(env!("CARGO_BIN_EXE_cobaltite")).arg(command).args(["--dialect", "MF", "--format", "free"]).arg(&file).output().unwrap();
            let text = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
            assert!(!text.contains("error"), "{command} {statements}: {text}");
            let found: Vec<&str> = text.lines().filter(|l| ["[DAT001]", "[DAT002]", "[DAT003]"].iter().any(|c| l.contains(c))).collect();
            assert!(found.len() == expected.len() && expected.iter().zip(&found).all(|((code, words), l)| l.contains(code) && l.contains(words)), "{command} {directives}{statements}: {text}");
        }
    }
    std::fs::remove_dir_all(&work).unwrap();
}

/// `docs/using/unused-values.md`: an ACCEPT from the screen shows what is in the item, here and in a called program, so the value is used, and
/// no item needs one (HRLHLHPDF801; uiadcf of Server Express 4.0 SP2). With MS or without the screen each language tells the old remarks
/// (HRLHLHDMSO01U909). DFL-924.
#[test]
fn accept_from_the_screen_as_the_guide_tells_hrlhlhpdf801_hrlhlhdmso01u909() {
    let docs = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs");
    let sections = ["", "zh/", "ja/"].map(|l| {
        let page = std::fs::read_to_string(docs.join(l).join("using/unused-values.md")).unwrap().replace("\r\n", "\n");
        page.split("\n## ").find(|s| s.contains("program-id. enters.")).unwrap().to_string()
    });
    let programs = sections.each_ref().map(|s| s.split_once("```cobol\n").unwrap().1.split_once("```").unwrap().0);
    assert!(programs.iter().all(|p| *p == programs[0]));
    let (city, street) = ("CITY is given a value, but it is never used", "STREET is given a value, but it is never used");
    assert!(sections.iter().all(|s| s.contains("`cobaltite check --dialect MF`") && [city, street].iter().all(|r| s.contains(&format!("| `{r}` |")))));
    let changed = |from: &[&str], to: &[&str]| {
        assert!(from.iter().all(|f| programs[0].matches(f).count() == 1), "{from:?}");
        from.iter().zip(to).fold(programs[0].to_string(), |p, (f, t)| p.replace(f, t))
    };
    let accepts = ["accept city at 0101", "accept field at 0201"];
    let secure = "accept city at 0101 with secure";
    assert!(sections.iter().all(|s| s.contains(&format!("`{secure}`"))));
    let of: [(String, &[&str]); 6] = [
        (programs[0].to_string(), &[]),
        (changed(&accepts[..1], &[secure]), &[city]),
        // Neither has a value: no remark, also not for the CALL.
        (changed(&["           move \"Tokyo\" to city\n", "           move \"Ginza\" to street\n"], &["", ""]), &[]),
        (changed(&accepts, &["accept city", "accept field"]), &[city, street]),
        (format!("      $SET MS\n{}", programs[0]), &[city, street]),
        (format!("      $SET MS\n{}", changed(&accepts, &["accept city at 0101 with update", "accept field at 0201 with update"])), &[]),
    ];
    let work = std::env::temp_dir().join(format!("cobaltite-accept-shows-{}", std::process::id()));
    std::fs::create_dir_all(&work).unwrap();
    let file = work.join("enters.cbl");
    for (i, (program, expected)) in of.iter().enumerate() {
        std::fs::write(&file, program).unwrap();
        for command in ["check", "lint"] {
            let out = std::process::Command::new(env!("CARGO_BIN_EXE_cobaltite")).arg(command).args(["--dialect", "MF"]).arg(&file).output().unwrap();
            let text = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
            assert!(!text.contains("error"), "{command} {i}: {text}\n{program}");
            let found: Vec<&str> = text.lines().filter(|l| ["[DAT001]", "[DAT002]", "[DAT003]"].iter().any(|c| l.contains(c))).collect();
            assert!(found.len() == expected.len() && expected.iter().all(|e| found.iter().any(|l| l.contains("[DAT001]") && l.contains(e))), "{command} {i}: {text}\n{program}");
        }
    }
    std::fs::remove_dir_all(&work).unwrap();
}

/// `docs/using/unused-values.md`: the item of `CURSOR IS` has the remark which each language tells with an ACCEPT which is not from the
/// screen, and none with each form which the page names as one from the screen (HRLHLHPDF801).
#[test]
fn item_of_cursor_as_the_guide_tells_hrlhlhpdf801() {
    let docs = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs");
    let sections = ["", "zh/", "ja/"].map(|l| {
        let page = std::fs::read_to_string(docs.join(l).join("using/unused-values.md")).unwrap().replace("\r\n", "\n");
        page.split("\n## ").find(|s| s.contains("program-id. asks.")).unwrap().to_string()
    });
    let programs = sections.each_ref().map(|s| s.split_once("```cobol\n").unwrap().1.split_once("```").unwrap().0);
    assert!(programs.iter().all(|p| *p == programs[0]));
    let remark = "CUR is given a value, but it is never used";
    assert!(sections.iter().all(|s| s.contains("`cobaltite check --dialect MF`") && s.contains(&format!("| `cur` | `{remark}` |")) && s.contains("`accept answer at 0101`")));
    let changed = |from: &str, to: &str| {
        assert_eq!(programs[0].matches(from).count(), 1, "{from}");
        programs[0].replace(from, to)
    };
    let accept = |to: &str| changed("accept answer\n", &format!("{to}\n"));
    let screen = "       01 answer  pic x(10).\n       screen section.\n       01 form.\n          05 line 1 column 1 pic x(10) using answer.\n";
    let on_screen = [
        accept("accept answer at 0101"),
        accept("accept answer from crt"),
        accept("accept answer with highlight"),
        accept("accept answer mode is block"),
        accept("accept answer on exception continue end-accept"),
        changed("cursor is cur.", "console is crt cursor is cur."),
        changed("       01 answer  pic x(10).\n", screen).replace("accept answer\n", "accept form\n"),
    ];
    let work = std::env::temp_dir().join(format!("cobaltite-item-of-cursor-{}", std::process::id()));
    std::fs::create_dir_all(&work).unwrap();
    let file = work.join("asks.cbl");
    for (program, expected) in std::iter::once((programs[0], 1)).chain(on_screen.iter().map(|p| (p.as_str(), 0))) {
        std::fs::write(&file, program).unwrap();
        for command in ["check", "lint"] {
            let out = std::process::Command::new(env!("CARGO_BIN_EXE_cobaltite")).arg(command).args(["--dialect", "MF"]).arg(&file).output().unwrap();
            let text = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
            assert!(!text.contains("error"), "{command}: {text}\n{program}");
            let found: Vec<&str> = text.lines().filter(|l| ["[DAT001]", "[DAT002]", "[DAT003]"].iter().any(|c| l.contains(c))).collect();
            assert!(found.len() == expected && found.iter().all(|l| l.contains("[DAT001]") && l.contains(remark)), "{command}: {text}\n{program}");
        }
    }
    std::fs::remove_dir_all(&work).unwrap();
}

/// `JSON GENERATE`, `JSON PARSE` and `XML GENERATE` of a group with items after a table with `OCCURS DEPENDING ON`: nothing is
/// refused with `NOODOSLIDE`, the default (HRLHLHPDF40F of Enterprise Developer 2.1), nor is a `MOVE` of the group, which always
/// has "the maximum number of occurrences" then. With `ODOSLIDE` only Java refuses it.
#[test]
fn json_after_a_variable_table_hrlhlhpdf40f() {
    let source = include_str!("compile/json-after-odo-mf.cbl").replace("\r\n", "\n");
    let slides = format!("      $SET ODOSLIDE\n{source}");
    let moved = source.replace("           DISPLAY 'GOES ON'\n", "           MOVE G TO D\n");
    assert_ne!(moved, source);
    let dir = folder("json-after-odo", &[("P.cbl", &source), ("S.cbl", &slides), ("M.cbl", &moved)]);
    let (all, code) = check(&dir, "run,compile,java", &["P.cbl"]);
    assert_eq!((code, refusals(&all).len()), (Some(0), 0), "{all}");
    let (all, _) = check(&dir, "run,compile,java", &["S.cbl"]);
    assert!(!refusals(&all).is_empty() && refusals(&all).iter().all(|d| d["refused_by"] == json!(["java"])), "{all}");
    let (all, code) = check(&dir, "run,compile,java", &["M.cbl"]);
    assert_eq!((code, refusals(&all).len()), (Some(0), 0), "{all}");
}

/// ACCEPT with TIME-OUT (HRLHLHPDF801): `run` and compiled programs have it, and Java, which has no screen, refuses it.
#[test]
fn accept_time_out_hrlhlhpdf801() {
    let source = program("", "P", TEXTS, "           ACCEPT X AT 0101 WITH TIME-OUT AFTER N.\n           STOP RUN.\n");
    let dir = folder("time-out", &[("P.cbl", &source)]);
    let (all, _) = check(&dir, "run,compile,java", &["P.cbl"]);
    let told = refusals(&all);
    assert!(told.len() == 1 && told[0]["refused_by"] == json!(["java"]), "{all}");
    assert!(told[0]["text"].as_str().unwrap().contains("ACCEPT on the screen"), "{all}");
}

/// A count item behind a variable table (HRLHLHPDF40F, general rule 3): check and check --strict warn at DEPENDING ON and end with 0,
/// and what run writes does not change.
#[test]
fn count_item_behind_a_variable_table_hrlhlhpdf40f() {
    let data = "       01 N PIC 9 VALUE 2.\n       01 G.\n           05 T1 PIC X OCCURS 1 TO 3 DEPENDING ON N.\n           05 C PIC 9 VALUE 1.\n           05 T2 PIC X OCCURS 1 TO 4 DEPENDING ON C.\n";
    let dir = folder("count-item", &[("A.cbl", program("", "A", data, "           MOVE 'X' TO T2(1).\n           DISPLAY C T2(1).\n           STOP RUN.\n"))]);
    for strict in [&[][..], &["--strict"]] {
        let (all, code) = document(&dir, &[&["check", "--json", "--dialect", "mf"][..], strict, &["A.cbl"]].concat());
        let told: Vec<&Value> = all["diagnostics"].as_array().unwrap().iter().filter(|d| d["id"] == "check.layout.count-item").collect();
        let [one] = told[..] else { panic!("{strict:?}: {all}") };
        assert_eq!((code, &one["severity"], &one["kind"], &one["position"]["line"]), (Some(0), &json!("warning"), &json!("uncertain"), &json!(9)), "{strict:?}: {all}");
        assert_eq!(one["text"], "C, a number of occurrences, must not follow T1, which has an OCCURS DEPENDING ON itself (HRLHLHPDF40F, general rule 3)");
    }
    let out = cobaltite(&dir, &["run", "--dialect", "mf", "A.cbl"]);
    assert_eq!((out.status.code(), String::from_utf8_lossy(&out.stdout).trim()), (Some(0), "1X"), "{out:?}");
    assert!(!String::from_utf8_lossy(&out.stderr).contains("HRLHLHPDF40F"), "{out:?}");
}

/// A statement which ends the run where it is executed, as several programs (HRLHLHCLANU008) or entry points (HRLHLHPDF902) have
/// its name, refuses nothing: check warns of it, once for run and compile. Contained programs have another rule (HRLHLHPDFX02)
/// than separate ones. What AS makes so (HRLHLHPDFX02) is refused, but not two copies of a program with the same AS.
#[test]
fn names_of_several_programs_hrlhlhclanu008_hrlhlhpdf902_hrlhlhpdfx02() {
    let statements = "           CALL 'D'.\n           CANCEL 'D'.\n           SET PP TO ENTRY 'D'.\n           CALL 'E'.\n           SET PP TO ENTRY 'E'.\n           CANCEL 'E'.\n           STOP RUN.\n";
    let main = program("", "M", "       01 PP PROCEDURE-POINTER.\n", statements);
    let other = |name: &str| program("", name, "       01 X PIC X.\n", &format!("           GOBACK.\n       ENTRY 'E'.\n           GOBACK.\n       END PROGRAM {name}.\n"));
    let copy = |name: &str| program("", name, "       01 X PIC X.\n", &format!("           GOBACK.\n       END PROGRAM {}.\n", name.split(' ').next().unwrap()));
    let dir = folder("shared-names", &[("M.cbl", &main), ("A.cbl", &(other("A") + &copy("D"))), ("B.cbl", &(other("B") + &copy("D")))]);
    let files = ["M.cbl", "A.cbl", "B.cbl"];
    let (all, code) = check(&dir, "run,compile", &files);
    let count = json!({ "refused": 0, "withheld": 0, "complete": true });
    assert_eq!((code, &all["for"], refusals(&all).len()), (Some(0), &json!({ "run": count, "compile": count }), 0), "{all}");
    let told: Vec<&Value> = all["diagnostics"].as_array().unwrap().iter().filter(|d| d["id"] == ids::RUN_SHARED_NAME).collect();
    let lines: Vec<i64> = told.iter().map(|d| d["position"]["line"].as_i64().unwrap()).collect();
    // CANCEL does not look for entry points.
    let mut sorted = lines.clone();
    sorted.sort_unstable();
    assert_eq!(sorted, [7, 8, 9, 10, 11], "{all}");
    for (d, line) in told.iter().zip(lines) {
        let (start, page) = if line < 10 { ("there are several programs D", "(HRLHLHCLANU008)") } else { ("there are several entry points E", "(HRLHLHPDF902)") };
        let text = d["text"].as_str().unwrap();
        assert!(text.starts_with(start) && text.ends_with(page), "{d}");
        assert_eq!((&d["severity"], &d["kind"], &d["position"]["file"]), (&json!("warning"), &json!("not-executable"), &json!("M.cbl")), "{d}");
    }
    // The text for other dialects does not have the page of Micro Focus.
    std::fs::write(dir.join("G.cbl"), program("", "G", "       01 X PIC X.\n", "           CALL 'D'.\n           STOP RUN.\n       END PROGRAM G.\n") + &copy("D") + &copy("D")).unwrap();
    let (gnucobol, _) = document(&dir, &["check", "--json", "--dialect", "gc", "--for", "run", "G.cbl"]);
    let of_programs = gnucobol["diagnostics"].as_array().unwrap().iter().find(|d| d["id"] == ids::RUN_SHARED_NAME).unwrap_or_else(|| panic!("{gnucobol}"));
    assert!(of_programs["text"].as_str().unwrap().ends_with("cannot have the same name"), "{gnucobol}");
    // Contained programs.
    for (dialect, reason) in [("mf", " cannot have the same name in one compilation unit (HRLHLHPDFX02)"), ("gc", " cannot have the same name in one compilation unit")] {
        std::fs::write(dir.join("N.cbl"), program("", "N", "       01 X PIC X.\n", "           CALL 'D'.\n           STOP RUN.\n") + &copy("D") + &copy("D") + "       END PROGRAM N.\n").unwrap();
        let (contained, _) = document(&dir, &["check", "--json", "--dialect", dialect, "--for", "run,compile", "N.cbl"]);
        let told: Vec<&Value> = contained["diagnostics"].as_array().unwrap().iter().filter(|d| d["id"] == ids::RUN_SHARED_NAME).collect();
        assert_eq!(told.len(), 1, "{contained}");
        let text = told[0]["text"].as_str().unwrap();
        assert!(text.starts_with("there are several programs D, ") && text.ends_with(&format!("two programs which are contained in others{reason}")), "{text}");
    }
    // Two copies with the same AS.
    let calls = "           CALL 'D'.\n           STOP RUN.\n       END PROGRAM C.\n";
    std::fs::write(dir.join("C.cbl"), program("", "C", "       01 X PIC X.\n", calls) + &copy("F AS 'D'") + &copy("F AS 'D'")).unwrap();
    let (copies, code) = check(&dir, "run,compile", &["C.cbl"]);
    let told: Vec<&str> = copies["diagnostics"].as_array().unwrap().iter().filter(|d| d["id"] == ids::RUN_SHARED_NAME).map(|d| d["text"].as_str().unwrap()).collect();
    assert_eq!((code, told.len(), refusals(&copies).len()), (Some(0), 1, 0), "{copies}");
    assert!(told[0].starts_with("there are several programs D, "), "{copies}");
    // By AS.
    std::fs::write(dir.join("B.cbl"), other("B") + &copy("F AS 'D'")).unwrap();
    let (by_as, code) = check(&dir, "run,compile", &files);
    let told: Vec<i64> = refusals(&by_as).iter().filter(|d| d["text"] == "there are several programs D").map(|d| d["position"]["line"].as_i64().unwrap()).collect();
    assert_eq!((code, told.len()), (Some(1), 3), "{by_as}");
    let _ = std::fs::remove_dir_all(&dir);
}

/// Groups and FOR of Pro*COBOL: each form which run refuses (Programmer's Guide 10.2, 4-16, 4-17, 7-3, 7-13; USQ137) check
/// tells for run, compile and java, at its line; the graph has a group in VALUES, its group of indicators, the table and the host
/// variable of FOR as read, and what an item of the group got before reaches the statement (docs/ai/graph-export/README.md). PHV-401 of design/cases/procobol-host-variables.tsv.
#[test]
fn groups_and_for_of_pro_cobol_4_17_7_13_usq137() {
    let data = "       01 GRP.\n          05 GK PIC S9(4) COMP.\n          05 GV PIC X(3).\n       01 GRI.\n          05 GKI PIC S9(4) COMP.\n          05 GVI PIC S9(4) COMP.\n\
        \x20      01 TBS.\n          05 TK PIC S9(4) COMP OCCURS 3.\n       01 N PIC S9(4) COMP.\n       01 ED PIC Z9.\n\
        \x20      01 SQLCA.\n          05 SQLCODE PIC S9(9) COMP.\n          05 SQLERRM.\n             49 SQLERRML PIC S9(4) COMP.\n             49 SQLERRMC PIC X(70).\n\
        \x20         05 SQLERRD PIC S9(9) COMP OCCURS 6.\n          05 SQLWARN PIC X(8).\n          05 SQLEXT.\n             10 SQLSTATE PIC X(5).\n";
    let options = ["--dialect", "mf", "--sql", "oracle"];
    let forms = [
        ("UPDATE T SET K = :GRP", "a group is a host variable only in INTO of SELECT and FETCH and in VALUES of INSERT"),
        ("INSERT INTO T VALUES (:TK(1))", "7-3)"),
        ("INSERT INTO T VALUES (:ED)", "as an edited item cannot be a host variable of Pro*COBOL"),
        ("FOR :N SELECT K INTO :TK FROM T", "FOR cannot be used in a SELECT statement"),
        ("DELETE FROM T RETURNING K, V INTO :GRP", "USQ137"),
    ];
    let statements: String = forms.iter().map(|(form, _)| format!("           EXEC SQL {form} END-EXEC.\n")).collect();
    let good = "           MOVE 1 TO GK.\n           EXEC SQL INSERT INTO T VALUES (:GRP:GRI) END-EXEC.\n           EXEC SQL FOR :N INSERT INTO T (K) VALUES (:TK) END-EXEC.\n           MOVE GRP TO GRI.\n           STOP RUN.\n";
    let first = program("", "R", data, "").lines().count() as u64 + 1;
    let dir = folder("groups", &[("R.cbl", program("", "R", data, &(statements + "           STOP RUN.\n"))), ("G.cbl", program("", "G", data, good))]);
    for asked in ["run", "compile", "java"] {
        let (all, code) = document(&dir, &[&["check", "--json", "--for", asked], &options[..], &["R.cbl"]].concat());
        assert_eq!(code, Some(1), "{all}");
        let told = refusals(&all);
        assert_eq!(told.len(), forms.len(), "{asked}: {all}");
        for (i, (form, why)) in forms.iter().enumerate() {
            let line = first + i as u64;
            assert!(told.iter().any(|d| d["position"]["line"] == line && (d["text"].as_str().unwrap().contains(why) || d["id"] == *why)), "{asked}: {form}: {all}");
        }
        let (all, code) = document(&dir, &[&["check", "--json", "--for", asked], &options[..], &["G.cbl"]].concat());
        assert!(code == Some(0) && refusals(&all).is_empty(), "{asked}: {all}");
    }
    // analyze reads a project, which has the dialect and the SQL.
    std::fs::remove_file(dir.join("R.cbl")).unwrap();
    std::fs::write(dir.join("cobaltite.toml"), "[project]\nname = \"t\"\nsources = [\".\"]\n\n[source]\nformat = \"fixed\"\ndialect = \"mf\"\nsql = \"oracle\"\n").unwrap();
    let done = cobaltite(&dir, &["analyze", "--compress", "none", "-o", "out"]);
    assert!(done.status.success(), "{}", String::from_utf8_lossy(&done.stderr));
    let graph = std::fs::read_to_string(dir.join("out/graph.ndjson")).unwrap();
    let edges: Vec<Value> = graph.lines().map(|l| serde_json::from_str(l).unwrap()).collect();
    for item in ["GRP", "GRI", "TBS.TK", "N"] {
        let read = edges.iter().any(|e| e["label"] == "USES" && e["end"]["id"].as_str().is_some_and(|id| id == format!("data:G/{item}")) && e["properties"]["access"] == "read");
        assert!(read, "{item}: {graph}");
    }
    // A group in VALUES or a MOVE has one edge, to the group itself; its items are found by HAS_PART.
    let used = |statement: &str| -> Vec<&str> { edges.iter().filter(|e| e["label"] == "USES" && e["start"]["id"] == statement).filter_map(|e| e["end"]["id"].as_str()).collect() };
    for statement in ["statement:G//#2", "statement:G//#4"] {
        let used = used(statement);
        assert_eq!(used.iter().filter(|id| **id == "data:G/GRP").count(), 1, "{statement}: {used:?}");
        assert!(!used.iter().any(|id| id.starts_with("data:G/GRP.") || id.starts_with("data:G/GRI.")), "{statement}: {used:?}");
    }
    assert!(edges.iter().any(|e| e["label"] == "HAS_PART" && e["start"]["id"] == "data:G/GRP" && e["end"]["id"] == "data:G/GRP.GK"), "{graph}");
    // MOVE -DEFINES_INTO-> Definitions -REACHES-> INSERT.
    let into = edges.iter().filter(|e| e["label"] == "DEFINES_INTO" && e["start"]["id"] == "statement:G//#1");
    let reaches = |d: &Value| edges.iter().any(|e| e["label"] == "REACHES" && e["start"]["id"] == d["end"]["id"] && e["end"]["id"] == "statement:G//#2");
    assert!(into.into_iter().any(reaches), "{graph}");
    let _ = std::fs::remove_dir_all(&dir);
}

/// `docs/using/unused-values.md`: the item of INVOKE ... AS, which the method can read and set, has the remarks which each language tells
/// (DFL-866, 868, 873; clintr0k of Server Express 4.0 SP2; 18.2.2 of opfwin, Server Express 2.0).
#[test]
fn data_of_invoke_as_as_the_guide_tells_clintr0k() {
    let docs = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs");
    let sections = ["", "zh/", "ja/"].map(|l| {
        let page = std::fs::read_to_string(docs.join(l).join("using/unused-values.md")).unwrap().replace("\r\n", "\n");
        page.split("\n## ").find(|s| s.contains("program-id. sends.")).unwrap().to_string()
    });
    let programs = sections.each_ref().map(|s| s.split_once("```cobol\n").unwrap().1.split_once("```").unwrap().0);
    assert!(programs.iter().all(|p| *p == programs[0]));
    let early = "EARLY is used before it is given a value";
    let called = "the programs which prog names are not all known: PROG is set by INVOKE; it can name OLDP";
    for s in &sections {
        assert!(s.contains("`cobaltite check --dialect MF`") && s.contains(&format!("| `early` | `{early}` |")) && s.contains(&format!("| `prog` | `{called}` |")), "{s}");
    }
    let dir = folder("sends", &[("sends.cbl", programs[0])]);
    for command in ["check", "lint"] {
        let out = cobaltite(&dir, &[command, "--dialect", "MF", "sends.cbl"]);
        let text = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
        let mut found: Vec<&str> = text.lines().filter(|l| l.contains("[DAT") || l.contains("[CAL")).collect();
        found.sort_by_key(|l| l.contains("[CAL"));
        assert!(found.len() == 2 && found[0].contains(early) && found[0].contains("[DAT002]") && found[1].contains(called) && found[1].contains("[CAL001]"), "{command}: {text}");
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// DFL-872 and 877. A program which gives its parameter to INVOKE ... AS can set it (clintr0k); an SQLDA without a colon which is not
/// described is told as one with it, as uncertain where a copybook was not read (SC27-8859-02, p. 1985).
#[test]
fn a_parameter_of_invoke_as_and_an_sqlda_which_is_not_described() {
    let called = program("", "K2", "       01 C OBJECT REFERENCE.\n       01 Q PIC X(4) VALUE \"NEW\".\n       LINKAGE SECTION.\n       01 LK PIC X(4).\n", "           INVOKE LK AS C \"setValue\" USING Q.\n           GOBACK.\n");
    let called = called.replace("PROCEDURE DIVISION.", "PROCEDURE DIVISION USING LK.");
    let calls = program("", "K1", "       01 X PIC X(4).\n", "           CALL \"K2\" USING X.\n           DISPLAY X.\n           STOP RUN.\n");
    let sqlda = |name: &str, copy: &str| program("", "D1", &format!("{copy}       01 N PIC 9.\n"), &format!("           EXEC SQL DESCRIBE S2 INTO {name} END-EXEC.\n           STOP RUN.\n"));
    let dir = folder("invoke-as", &[("K1.cbl", calls), ("K2.cbl", called), ("P.cbl", sqlda("DA", "")), ("PC.cbl", sqlda(":DA", "")), ("Q.cbl", sqlda("DA", "       COPY NOBOOK.\n")), ("QC.cbl", sqlda(":DA", "       COPY NOBOOK.\n"))]);
    let texts = |args: &[&str]| -> Vec<String> {
        let out = cobaltite(&dir, &[&["check", "--json"], args].concat());
        let all: Value = serde_json::from_slice(&out.stdout).unwrap();
        all["diagnostics"].as_array().unwrap().iter().map(|d| format!("{} {}", d["severity"].as_str().unwrap(), d["text"].as_str().unwrap())).filter(|t| t.contains("X is") || t.contains("DA is")).collect()
    };
    assert!(texts(&["--dialect", "mf", "K1.cbl", "K2.cbl"]).is_empty());
    for options in [&["--dialect", "ibm"][..], &["--dialect", "mf", "--sql", "openesql"]] {
        let of = |file: &str| texts(&[options, &[file]].concat());
        let (plain, copied) = (of("P.cbl"), of("Q.cbl"));
        assert!(plain.len() == 1 && plain[0].ends_with(" DA is not defined"), "{plain:?}");
        assert!(copied.len() == 1 && copied[0].contains("DA is not defined (it may be in a copybook or other text which was not understood)"), "{copied:?}");
        assert_eq!((of("PC.cbl"), of("QC.cbl")), (plain, copied), "{options:?}");
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// [MF] A program with CHAIN is executed by run and compiled, so check tells no `run.program.not-executable` for them;
/// Java refuses it with one error. A program with CHAINING alone, which is USING, is accepted by all three ways.
#[test]
fn chain_runs_and_compiles_but_not_java() {
    let source = "IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 X PIC X(3) VALUE 'ABC'.\nPROCEDURE DIVISION.\nCHAIN 'S' USING X.\nEND PROGRAM P.\n\
                  IDENTIFICATION DIVISION.\nPROGRAM-ID. S.\nDATA DIVISION.\nLINKAGE SECTION.\n01 A PIC X(3).\nPROCEDURE DIVISION USING A.\nDISPLAY A.\nGOBACK.\nEND PROGRAM S.\n";
    let dir = folder("chain", &[("P.cbl", source)]);
    let (all, _) = check(&dir, "run,compile,java", &["--format", "free", "P.cbl"]);
    let refused = refusals(&all);
    let of = |way: &str| refused.iter().filter(|d| d["refused_by"].as_array().unwrap().contains(&json!(way))).collect::<Vec<_>>();
    assert!(of("run").is_empty(), "{all}");
    assert!(of("compile").is_empty(), "{all}");
    let java = of("java");
    assert_eq!(java.len(), 1, "{all}");
    assert_eq!(java[0]["text"], json!("not supported in Java: CHAIN is not executed yet"), "{all}");
    assert_eq!(java[0]["id"], json!(ids::RUN_NOT_EXECUTABLE), "{all}");
    let _ = std::fs::remove_dir_all(&dir);
    let chaining = "IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nLINKAGE SECTION.\n01 A PIC X.\nPROCEDURE DIVISION CHAINING A.\nDISPLAY A.\nGOBACK.\nEND PROGRAM P.\n";
    let dir = folder("chaining", &[("P.cbl", chaining)]);
    let (all, _) = check(&dir, "run,compile,java", &["--format", "free", "P.cbl"]);
    assert!(refusals(&all).is_empty(), "{all}");
    let _ = std::fs::remove_dir_all(&dir);
}

/// A point accepted in a program is told also where the run is refused because of its CHAIN of itself (UAR012 with
/// HRLHLHPDF806), which only the programs of the source together tell.
#[test]
fn accepted_point_beside_a_chain_of_itself_uar012_hrlhlhpdf806() {
    let chain = "           CHAIN \"M\".\n";
    let sqrt = "           COMPUTE N ROUNDED = FUNCTION SQRT(2).\n";
    for (name, statements) in [("point-first", [sqrt, chain]), ("chain-first", [chain, sqrt])] {
        let source = program("", "M", "       01 N PIC 9(4).\n", &statements.concat());
        let dir = folder(&format!("chain-self-{name}"), &[("M.cbl", &source)]);
        let (all, code) = check(&dir, "run,compile", &["--unspecified", "UAR012=unguaranteed", "M.cbl"]);
        assert_eq!(code, Some(1), "{name}: {all}");
        let told = refusals(&all);
        assert!(told.len() == 1 && told[0]["text"].as_str().unwrap().starts_with("CHAIN of M: "), "{name}: {all}");
        let warning: Vec<&Value> = all["diagnostics"].as_array().unwrap().iter().filter(|d| d["id"] == "UAR012").collect();
        assert!(warning.len() == 1 && warning[0]["severity"] == "warning" && warning[0]["level"] == "unguaranteed", "{name}: {all}");
        let run = cobaltite(&dir, &["run", "--dialect", "mf", "--unspecified", "UAR012=unguaranteed", "M.cbl"]);
        let text = String::from_utf8_lossy(&run.stderr);
        assert!(!run.status.success() && run.stdout.is_empty(), "{name}: {text}");
        assert!(text.contains("CHAIN of M: ") && text.matches("39-digits is used").count() == 1, "{name}: {text}");
    }
}

/// A program M with the directives `set`, items and statements, in free format.
fn chaining(set: &str, items: &str, statements: &str) -> String {
    format!("{set}identification division.\nprogram-id. M.\ndata division.\nworking-storage section.\n{items}\nprocedure division.\n{statements}\nstop run.\nend program M.\n")
}

/// A program with these items in LINKAGE and this behind PROCEDURE DIVISION.
fn chained(name: &str, linkage: &str, header: &str) -> String {
    format!("identification division.\nprogram-id. {name}.\ndata division.\nworking-storage section.\n01 n pic 9 value 1.\nlinkage section.\n{linkage}\nprocedure division{header}.\ndisplay \"in {name}\"\nstop run.\nend program {name}.\n")
}

/// What check tells of `check.calls.chain`: the texts, without the end which they all have. Each is an error of the kind `problem`, which no command refuses.
fn told_of_chains(all: &Value) -> Vec<String> {
    let of = all["diagnostics"].as_array().unwrap().iter().filter(|d| d["id"] == ids::CALLS_CHAIN);
    let text = |d: &Value| {
        assert_eq!((&d["severity"], &d["kind"], &d["refused_by"]), (&json!("error"), &json!("problem"), &Value::Null), "{d}");
        d["text"].as_str().unwrap().strip_suffix("; a run which gets to this CHAIN ends there").unwrap_or_else(|| panic!("{d}")).to_string()
    };
    of.map(text).collect()
}

/// [MF] CALLS-2080: a CHAIN whose number of operands, RETURNING, BY VALUE or parameter without a fixed size ends the run is one error, in the words of
/// the run (HRLHLHPDF806, HRLHLHPDF804).
#[test]
fn a_chain_which_is_certain_to_end_the_run_hrlhlhpdf806() {
    let x = "01 a pic x value \"x\".";
    let p = "01 p pic x.";
    for (name, statement, linkage, header) in [
        ("two", "chain \"S\" using a a", p, " using p"),
        ("none", "chain \"S\"", p, " using p"),
        ("phrase", "chain \"S\" using a a on exception display \"no\" end-chain", p, " using p"),
        ("returning", "chain \"S\"", p, " returning p"),
        ("by-value", "chain \"S\" using a", "01 p pic s9(4) comp-5.", " using by value p"),
        ("any-length", "chain \"S\" using a", "01 p pic x any length.", " using p"),
        ("unbounded", "chain \"S\" using a", "01 p.\n 05 t pic x occurs 1 to unbounded depending on n.", " using p"),
    ] {
        let source = chaining("", x, &format!("display \"M\"\n{statement}")) + &chained("S", linkage, header);
        let dir = folder(&format!("chain-certain-{name}"), &[("m.cbl", source)]);
        let (all, code) = check(&dir, "run,compile", &["--format", "free", "m.cbl"]);
        let told = told_of_chains(&all);
        assert_eq!((code, told.len()), (Some(1), 1), "{name}: {all}");
        for command in ["run", "compile"] {
            assert_eq!(all["for"][command], json!({ "refused": 0, "withheld": 0, "complete": true }), "{name}: {all}");
        }
        let run = cobaltite(&dir, &["run", "--dialect", "mf", "--format", "free", "m.cbl"]);
        let errors = String::from_utf8_lossy(&run.stderr);
        assert_eq!((run.status.code(), String::from_utf8_lossy(&run.stdout).trim()), (Some(3), "M"), "{name}: {errors}");
        assert!(errors.contains(&told[0]), "{name}: {}\n{errors}", told[0]);
        let _ = std::fs::remove_dir_all(&dir);
    }
}

/// [MF] CALLS-2081, and of CALLS-2084 what depends on the value: of the programs of `chain_values_cases.txt` check tells those which stop whatever
/// the value is, in the words with which they stop, and nothing of the others (HRLHLHPDFA02).
#[test]
fn check_tells_each_chain_which_move_cannot_do_hrlhlhpdfa02() {
    let by_value = ["2034-space", "2035-x", "2035-group", "2035-number", "2035-os390", "2036", "2037-no-number"];
    let text = include_str!("chain_values_cases.txt").replace('\r', "");
    let (mut certain, mut silent) = (0, 0);
    for case in text.split("=== calls-").skip(1) {
        let (title, rest) = case.split_once('\n').unwrap();
        let id = title.split(' ').next().unwrap();
        let (facts, rest) = rest.split_once('\n').unwrap();
        let facts: Vec<&str> = facts.split(' ').collect();
        let fact = |name: &str| facts.iter().position(|f| *f == name).map(|at| facts[at + 1]);
        // A case which goes on only where a point is accepted is another test's.
        if fact("unspecified").is_some() {
            continue;
        }
        let not_yet = rest.lines().take_while(|l| l.starts_with("--- not yet")).map(|l| l.len() + 1).sum::<usize>();
        let (source, rest) = rest[not_yet..].split_once("--- out\n").unwrap();
        let told = rest.split_once("--- told\n").map(|(_, told)| told.trim_end());
        let mut files = source.split("*>file ");
        let mut given = vec![("m.cbl", files.next().unwrap())];
        given.extend(files.map(|f| f.split_once('\n').unwrap()));
        let mut all_files = given.clone();
        all_files.push(("r.toml", "format = 1\nname = 'unix-mf'\nextends = ['MF']\nplatform = 'unix'\n[storage]\naddress = 4\n"));
        let dir = folder(&format!("chain-kinds-{id}"), &all_files);
        let mut args = vec!["check", "--json", "--for", "run,compile", "--rules", "r.toml", "--format", "free", "--dialect", fact("dialect").unwrap()];
        args.extend(fact("encoding").iter().flat_map(|e| ["--encoding", e]));
        args.extend(given.iter().map(|(name, _)| *name));
        let (all, code) = document(&dir, &args);
        let found = told_of_chains(&all);
        // A use of storage which is not there is told only when the run comes to it, as after a CALL.
        let is_later = told.is_some_and(|t| t.contains(" goes up to byte "));
        let is_certain = told.is_some() && !is_later && !by_value.contains(&id) || id == "2039";
        if is_certain {
            certain += 1;
            // The CHAIN of 2039 is not reached.
            let words = told.unwrap_or("P cannot receive a number with decimals");
            assert!(code == Some(1) && found.len() == 1 && found[0].contains(words), "{id}: {all}");
        } else {
            silent += 1;
            assert!(found.is_empty(), "{id}: {all}");
        }
        let _ = std::fs::remove_dir_all(&dir);
    }
    assert!(certain >= 37 && silent >= 95, "{certain} and {silent}");
}

/// [MF] CALLS-2082 and CALLS-2091: with several files, a CHAIN to an entry point is an error (HRLHLHPDF806, HRLHLHPDF902), and one of a name which several
/// programs or entry points have the warning of CALL, as a run can be given one of the files (HRLHLHCLANU008).
#[test]
fn chain_across_files_hrlhlhpdf806_hrlhlhclanu008() {
    let entry = |name: &str| format!("identification division.\nprogram-id. {name}.\nprocedure division.\ndisplay \"in {name}\"\nstop run.\nentry \"EE\".\ngoback.\nend program {name}.\n");
    let m = |name: &str| chaining("", "01 a pic x.", &format!("chain \"{name}\""));
    let dir = folder("chain-files", &[("ee.cbl", m("EE")), ("s.cbl", m("S")), ("s1.cbl", entry("S")), ("s2.cbl", entry("S")), ("t.cbl", entry("T"))]);
    let of = |files: &[&str]| {
        let (all, code) = check(&dir, "run,compile", &[&["--format", "free"][..], files].concat());
        let warned: Vec<String> = all["diagnostics"].as_array().unwrap().iter().filter(|d| d["id"] == ids::RUN_SHARED_NAME).map(|d| format!("{} {}", d["severity"].as_str().unwrap(), d["text"].as_str().unwrap())).collect();
        let run = cobaltite(&dir, &[&["run", "--dialect", "mf", "--format", "free"][..], files].concat());
        (code, told_of_chains(&all), warned, run.status.code(), String::from_utf8_lossy(&run.stderr).into_owned())
    };
    let (code, told, warned, ran, errors) = of(&["ee.cbl", "s1.cbl"]);
    assert!(code == Some(1) && warned.is_empty() && told.len() == 1 && told[0].starts_with("CHAIN of EE: EE is an entry point of S, "), "{told:?} {warned:?}");
    assert!(ran == Some(3) && errors.contains(&told[0]), "{errors}");
    for (files, words) in [(["ee.cbl", "s1.cbl", "t.cbl"], "there are several entry points EE"), (["s.cbl", "s1.cbl", "s2.cbl"], "there are several programs S")] {
        let (code, told, warned, ran, errors) = of(&files);
        assert!(code == Some(0) && told.is_empty() && warned.len() == 1, "{told:?} {warned:?}");
        assert!(warned[0].starts_with(&format!("warning {words}, so a run which gets to this statement ends there: ")), "{warned:?}");
        assert!(ran == Some(3) && errors.contains(words), "{errors}");
    }
    let (code, told, warned, ran, errors) = of(&["s.cbl", "s1.cbl"]);
    assert_eq!((code, told.len(), warned.len(), ran), (Some(0), 0, 0, Some(0)), "{errors}");
    let _ = std::fs::remove_dir_all(&dir);
}

/// [MF] CALLS-2083, CALLS-2089: a CHAIN which is not reached is told, and stops neither run nor the compiled program; each one is told, and the right one
/// not (HRLHLHPDF806).
#[test]
fn a_wrong_chain_which_is_not_reached_hrlhlhpdf806() {
    let source = chaining("", "01 a pic 9 value 0.", "if a = 1 chain \"S\" using a a end-if\nif a = 2 chain \"S\" using a a end-if\nif a = 3 chain \"S\" using a end-if\ndisplay \"end\"") + &chained("S", "01 p pic 9.", " using p");
    let dir = folder("chain-unreached", &[("m.cbl", source)]);
    let (all, code) = check(&dir, "run,compile", &["--format", "free", "m.cbl"]);
    assert_eq!((code, told_of_chains(&all).len(), all["diagnostics"].as_array().unwrap().iter().filter(|d| d["severity"] == "error").count()), (Some(1), 2, 2), "{all}");
    let lines: Vec<&Value> = all["diagnostics"].as_array().unwrap().iter().filter(|d| d["id"] == ids::CALLS_CHAIN).map(|d| &d["position"]["line"]).collect();
    assert_eq!(lines, [&json!(7), &json!(8)], "{all}");
    let is_right = |o: &Output| o.status.success() && String::from_utf8_lossy(&o.stdout).trim() == "end";
    let run = cobaltite(&dir, &["run", "--dialect", "mf", "--format", "free", "m.cbl"]);
    assert!(is_right(&run), "{}", String::from_utf8_lossy(&run.stderr));
    match native::options() {
        Ok(options) => {
            let mut args = vec!["compile", "--dialect", "mf", "--format", "free", "m.cbl", "-o", "program"];
            args.extend(options.iter().map(String::as_str));
            let made = cobaltite(&dir, &args);
            assert!(made.status.success(), "{}", String::from_utf8_lossy(&made.stderr));
            assert!(is_right(&Command::new(dir.join("program")).current_dir(&dir).output().unwrap()));
        }
        Err(why) => eprintln!("Skipped: compiled programs: {why}."),
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// [MF] CALLS-2084 to CALLS-2086: nothing of `check.calls.chain` where it is not certain (a program which is not given, a name in an item, digits of an
/// external float), where a name has two readings (CASE, HRCDRHCDIR1R), and where the commands refuse the CHAIN before the run.
#[test]
fn a_chain_which_is_not_certain_or_refused_before_hrlhlhpdf806() {
    let x = "01 a pic x value \"x\".";
    let s = chained("S", "01 p pic x.", " using p");
    let plain = chained("S", "01 p pic x.", "");
    for (name, source, status, refused) in [
        ("right", chaining("", x, "chain \"S\" using a") + &s, 0, 0),
        ("no-using", chaining("", x, "chain \"S\"") + &plain, 0, 0),
        ("missing", chaining("", x, "chain \"NOPE\" using a"), 255, 0),
        ("phrase", chaining("", x, "chain \"NOPE\" using a on exception display \"no\" end-chain"), 0, 0),
        ("item", chaining("", "01 a pic x(4) value \"S\".", "chain a") + &s, 3, 0),
        ("float", chaining("", "01 a pic +9.99E+99.", "move 1.25 to a\nchain \"S\" using a") + &chained("S", "01 p pic +9.9E+99.", " using p"), 3, 0),
        ("case", chaining("$set CASE\n", x, "chain \"SUB\" using a a") + &chained("sub", "01 p pic x.", " using p"), 255, 0),
        ("external", chaining("", "01 a pic x value \"x\".\n01 e pic x external.", "chain \"S\" using a a") + &s, 1, 1),
        ("itself", chaining("", x, "chain \"M\" using a a"), 1, 1),
        ("entry", chaining("", x, "chain \"EE\" using a a") + &s.replace("stop run.", "stop run.\nentry \"EE\" using p.\ngoback."), 1, 1),
    ] {
        let dir = folder(&format!("chain-silent-{name}"), &[("m.cbl", source)]);
        let (all, code) = check(&dir, "run,compile", &["--format", "free", "m.cbl"]);
        assert!(told_of_chains(&all).is_empty(), "{name}: {all}");
        let told: Vec<&Value> = refusals(&all).into_iter().filter(|d| d["text"].as_str().unwrap().contains("CHAIN")).collect();
        assert_eq!((told.len(), told.iter().filter(|d| d["id"] == ids::RUN_NOT_EXECUTABLE).count()), (refused, refused), "{name}: {all}");
        assert_eq!(code, Some(i32::from(refused > 0)), "{name}: {all}");
        let run = cobaltite(&dir, &["run", "--dialect", "mf", "--format", "free", "m.cbl"]);
        assert_eq!(run.status.code(), Some(status), "{name}: {}", String::from_utf8_lossy(&run.stderr));
        let _ = std::fs::remove_dir_all(&dir);
    }
}

/// [MF] CALLS-2087, CALLS-2088: the place is that of the CHAIN in its file, whichever file comes first and for each command; without `--for` nothing is
/// told, and with java its own refusal, which is not withheld (HRLHLHPDF806).
#[test]
fn the_place_of_a_wrong_chain_and_the_commands_hrlhlhpdf806() {
    let m = chaining("", "01 a pic x.", "display \"M\"\n  chain \"S\" using a a");
    let dir = folder("chain-place", &[("m.cbl", m), ("s.cbl", chained("S", "01 p pic x.", " using p"))]);
    for files in [["m.cbl", "s.cbl"], ["s.cbl", "m.cbl"]] {
        for asked in ["run", "compile", "run,compile", "run,java"] {
            let (all, code) = check(&dir, asked, &["--format", "free", files[0], files[1]]);
            assert_eq!((code, told_of_chains(&all).len()), (Some(1), 1), "{asked}: {all}");
            let d = all["diagnostics"].as_array().unwrap().iter().find(|d| d["id"] == ids::CALLS_CHAIN).unwrap();
            let at = &d["position"];
            assert!(at["file"].as_str().unwrap().ends_with("m.cbl") && at["line"] == 8 && at["column"] == 3, "{asked}: {d}");
            let java: Vec<&Value> = refusals(&all).into_iter().filter(|d| d["text"] == "not supported in Java: CHAIN is not executed yet").collect();
            assert_eq!(java.len(), usize::from(asked == "run,java"), "{asked}: {all}");
        }
        let (all, code) = check(&dir, "java", &["--format", "free", files[0], files[1]]);
        assert_eq!((code, told_of_chains(&all).len(), refusals(&all).len()), (Some(1), 0, 1), "{all}");
        let (all, code) = document(&dir, &["check", "--json", "--dialect", "mf", "--format", "free", files[0], files[1]]);
        assert_eq!((code, told_of_chains(&all).len()), (Some(0), 0), "{all}");
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// [MF] CALLS-2090: PIC X(8) COMP-X to characters is told where UAR021 is refused; where it is accepted, its warning alone (HRLHLHPDF40Q).
#[test]
fn a_chain_with_the_point_uar021_hrlhlhpdf40q() {
    for (parameter, refused) in [("01 p pic x(5) justified.", 1), ("01 p pic 9(5).", 0)] {
        let source = chaining("", "01 a pic x(8) comp-x value 123.", "chain \"S\" using a") + &chained("S", parameter, " using p");
        let dir = folder(&format!("chain-point-{refused}"), &[("m.cbl", source)]);
        let point = |all: &Value| all["diagnostics"].as_array().unwrap().iter().filter(|d| d["id"] == "UAR021").map(|d| d["severity"].clone()).collect::<Vec<_>>();
        let (all, code) = check(&dir, "run,compile", &["--format", "free", "m.cbl"]);
        assert_eq!((code, told_of_chains(&all).len(), point(&all).len()), (Some(refused), refused as usize, 0), "{all}");
        let (all, code) = check(&dir, "run,compile", &["--format", "free", "--unspecified", "UAR021=unguaranteed", "m.cbl"]);
        assert_eq!((code, told_of_chains(&all).len(), point(&all)), (Some(0), 0, vec![json!("warning")]), "{all}");
        let run = cobaltite(&dir, &["run", "--dialect", "mf", "--format", "free", "--unspecified", "UAR021=unguaranteed", "m.cbl"]);
        assert!(run.status.success() && String::from_utf8_lossy(&run.stderr).matches("UAR021").count() == 1, "{}", String::from_utf8_lossy(&run.stderr));
        let _ = std::fs::remove_dir_all(&dir);
    }
}

/// IBM refuses ALTER in a program with RECURSIVE and in a method (Enterprise COBOL 6.4 Language Reference, p. 317):
/// run, compile and java refuse it at the ALTER, before anything runs, and check --json --for names all three.
/// Rows CTL-411 and CTL-413 of design/cases/control-flow.tsv.
#[test]
fn alter_of_ibm_in_a_recursive_program_and_a_method() {
    let recursive = "IDENTIFICATION DIVISION.\nPROGRAM-ID. R IS RECURSIVE.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 D PIC 9 VALUE 0.\nPROCEDURE DIVISION.\nPERFORM J THRU PX\nALTER J TO PROCEED TO P2\nGOBACK.\nJ.\nGO TO P1.\nP1.\nDISPLAY \"P1\" GO TO PX.\nP2.\nDISPLAY \"P2\".\nPX.\nEXIT.\nEND PROGRAM R.\n";
    let method = "IDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nPROCEDURE DIVISION.\nSTOP RUN.\nEND PROGRAM M.\nIDENTIFICATION DIVISION.\nCLASS-ID. K INHERITS Base.\nENVIRONMENT DIVISION.\nCONFIGURATION SECTION.\nREPOSITORY.\nCLASS Base IS \"java.lang.Object\".\nIDENTIFICATION DIVISION.\nOBJECT.\nIDENTIFICATION DIVISION.\nMETHOD-ID. \"m1\".\nDATA DIVISION.\nLOCAL-STORAGE SECTION.\n01 N PIC 9 VALUE 0.\nPROCEDURE DIVISION.\nJ.\nGO TO P1.\nP1.\nALTER J TO PROCEED TO P2\nDISPLAY \"P1\".\nGOBACK.\nP2.\nDISPLAY \"P2\".\nEND METHOD \"m1\".\nEND OBJECT.\nEND CLASS K.\n";
    for (name, text, line, words) in [
        (
            "recursive",
            recursive,
            8,
            "not supported: ALTER in R, which is RECURSIVE, as Enterprise COBOL does not allow it (Enterprise COBOL 6.4 Language Reference, p. 317). Use GO TO ... DEPENDING ON with an item of LOCAL-STORAGE, or an IF",
        ),
        (
            "method",
            method,
            23,
            "not supported: ALTER in a method, as Enterprise COBOL does not allow it (Enterprise COBOL 6.4 Language Reference, p. 317). Use GO TO ... DEPENDING ON with an item of LOCAL-STORAGE, or an IF",
        ),
    ] {
        let file = format!("{name}.cbl");
        let dir = folder(&format!("alter-ibm-{name}"), &[(file.as_str(), text)]);
        let options = ["--format", "free", "--dialect", "ibm", file.as_str()];
        for command in [&["run"][..], &["compile", "-o", "made"], &["java", "-o", "made"]] {
            let out = cobaltite(&dir, &[command, &options].concat());
            let errors = String::from_utf8_lossy(&out.stderr);
            assert_eq!((out.status.code(), out.stdout.len()), (Some(1), 0), "{name} {command:?}: {errors}");
            assert!(errors.contains(&format!("{file}:{line}:")) && errors.contains(words), "{name} {command:?}: {errors}");
            assert!(!dir.join("made").exists(), "{name} {command:?}");
        }
        let (all, code) = document(&dir, &[&["check", "--json", "--for", "run,compile,java"][..], &options].concat());
        assert_eq!(code, Some(1), "{name}: {all}");
        let told: Vec<&Value> = refusals(&all).into_iter().filter(|d| d["text"].as_str().is_some_and(|m| m.contains(words))).collect();
        assert_eq!(told.len(), 1, "{name}: {all}");
        for command in ["run", "compile", "java"] {
            assert!(told[0]["refused_by"].as_array().unwrap().contains(&json!(command)), "{name} {command}: {all}");
        }
        let _ = std::fs::remove_dir_all(&dir);
    }
}

/// `ASSIGN TO MYFILE` at Micro Focus 9.0, MYFILE declared nowhere and used in no statement: one diagnostic of class
/// unknown, id UFI027, kind unspecified, level refuse, refused by run, compile and java, with the 9.0 text of
/// eci1743705375553 and HRLHLHPDF209; plain check and lint do not report it (RAD-123, RAD-124).
#[test]
fn ufi027_at_micro_focus_9_0_says_pic_x_255_eci1743705375553_hrlhlhpdf209() {
    let program = "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. AS1.\n       ENVIRONMENT DIVISION.\n       INPUT-OUTPUT SECTION.\n       FILE-CONTROL.\n\
        \x20          SELECT F1 ASSIGN TO MYFILE\n               ORGANIZATION IS LINE SEQUENTIAL\n               FILE STATUS FS.\n\
        \x20      DATA DIVISION.\n       FILE SECTION.\n       FD F1.\n       01 R PIC X(10).\n       WORKING-STORAGE SECTION.\n       01 FS PIC XX.\n\
        \x20      PROCEDURE DIVISION.\n           OPEN OUTPUT F1\n           DISPLAY \"STATUS \" FS\n           CLOSE F1\n           STOP RUN.\n";
    let dir = folder("ufi027-9-0", &[("P.cbl", program)]);
    let (all, code) = document(&dir, &["check", "--json", "--dialect", "MF:VC-9.0", "--for", "run,java,compile", "P.cbl"]);
    assert_eq!(code, Some(1), "{all}");
    let found = refusals(&all);
    assert_eq!(found.len(), 1, "{all}");
    let d = found[0];
    assert_eq!(
        (&d["class"], &d["id"], &d["kind"], &d["level"], &d["severity"], &d["refused_by"]),
        (&json!("unknown"), &json!("UFI027"), &json!("unspecified"), &json!("refuse"), &json!("error"), &json!(["run", "compile", "java"])),
        "{all}"
    );
    let expected = "not supported: a file assigned to MYFILE, which the program neither declares nor has anywhere else: at 9.0 the compiler makes an item of PIC X(255) for it, and the program must set it before OPEN (eci1743705375553, HRLHLHPDF209). Write the literal \"MYFILE\" in place of the word, declare MYFILE and move the name to it before OPEN, or write EXTERNAL before MYFILE (HRLHLHPDF209)";
    let text = d["text"].as_str().unwrap();
    assert!(text.starts_with(expected) && text.contains("(UFI027 unspecified.files.assigned-word-only, unknown: "), "{d}");
    for command in ["run", "compile", "java"] {
        assert_eq!(all["for"][command]["complete"], json!(false), "{command}: {all}");
    }
    for command in ["check", "lint"] {
        let (all, _) = document(&dir, &[command, "--json", "--dialect", "MF:VC-9.0", "P.cbl"]);
        assert!(all["diagnostics"].as_array().unwrap().iter().all(|d| d["id"] != "UFI027"), "{command}: {all}");
    }
    let _ = std::fs::remove_dir_all(&dir);
}
