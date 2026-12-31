//! `cobaltite run --coverage[=<file>]`: the file of counts, with the ids and positions of the JSON
//! output and the CFG/DFD export (docs/ai/graph-export/README.md, "Ids" and "Positions"), and the counts of
//! several runs added up, as the agent of JaCoCo does with `append=true`.

use std::process::{Command, Stdio};

use serde_json::Value;

/// Two runs of a program with a copybook: each statement, procedure and branch has its id and
/// position, the DISPLAY of the copybook with the COPY which brought it in, and counts twice what
/// one run gives.
#[test]
fn counts_of_runs_are_added() {
    let folder = std::env::temp_dir().join(format!("cobaltite-coverage-cli-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let program = "IDENTIFICATION DIVISION.\nPROGRAM-ID. shop.\nPROCEDURE DIVISION.\nMAIN SECTION.\nFIRST-PARA.\n    COPY SHOW.\n    IF 1 = 2 CONTINUE END-IF\n    STOP RUN.\n";
    std::fs::write(folder.join("shop.cbl"), program).unwrap();
    std::fs::write(folder.join("SHOW.cpy"), "DISPLAY 'x'\n").unwrap();
    for _ in 0..2 {
        let out = Command::new(env!("CARGO_BIN_EXE_cobaltite"))
            .current_dir(&folder)
            .args(["run", "--free-format", "--preprocess", "-I", ".", "--coverage=cov.json", "shop.cbl"])
            .output()
            .unwrap();
        assert_eq!(String::from_utf8_lossy(&out.stdout), "x\n", "{}", String::from_utf8_lossy(&out.stderr));
    }
    let all: Value = serde_json::from_str(&std::fs::read_to_string(folder.join("cov.json")).unwrap()).unwrap();
    std::fs::remove_dir_all(&folder).unwrap();
    assert_eq!(all["format"], "cobaltite-coverage");
    let programs = all["programs"].as_array().unwrap();
    assert_eq!(programs.len(), 1, "the same source is counted once: {all}");
    let p = &programs[0];
    assert_eq!(p["id"], "program:SHOP");
    assert_eq!(p["file"], "shop.cbl");
    let shown = |part: &str| -> Vec<String> {
        p[part]
            .as_array()
            .unwrap()
            .iter()
            .map(|e| {
                let at = &e["position"];
                let copy: Vec<String> = at["copy"].as_array().unwrap().iter().map(|c| format!("{}:{}:{}", c["file"].as_str().unwrap(), c["line"], c["column"])).collect();
                let name = e.get("id").or(e.get("statement")).unwrap().as_str().unwrap().to_string();
                let case = e.get("case").and_then(Value::as_str).map_or(String::new(), |c| format!(" {c}"));
                format!("{name}{case} {}:{}:{} [{}] {}", at["file"].as_str().unwrap(), at["line"], at["column"], copy.join(" "), e["count"])
            })
            .collect()
    };
    assert_eq!(shown("procedures"), ["section:SHOP/MAIN shop.cbl:4:1 [] 2", "paragraph:SHOP/MAIN/FIRST-PARA shop.cbl:5:1 [] 2"]);
    assert_eq!(
        shown("statements"),
        [
            "statement:SHOP/MAIN/FIRST-PARA#1 SHOW.cpy:1:1 [shop.cbl:6:5] 2",
            "statement:SHOP/MAIN/FIRST-PARA#2 shop.cbl:7:5 [] 2",
            "statement:SHOP/MAIN/FIRST-PARA#3 shop.cbl:7:14 [] 0",
            "statement:SHOP/MAIN/FIRST-PARA#4 shop.cbl:8:5 [] 2",
        ]
    );
    assert_eq!(shown("branches"), ["statement:SHOP/MAIN/FIRST-PARA#2 true shop.cbl:7:5 [] 0", "statement:SHOP/MAIN/FIRST-PARA#2 false shop.cbl:7:5 [] 2"]);
}

/// C2 and MC/DC: each simple condition of a decision counted as true, false and not evaluated, from
/// the vectors of what they gave, and whether two vectors show that it alone changes the outcome. A
/// condition-name with several values is one condition, and each value is counted too (`within`); an
/// abbreviated `A = 1 OR 3` is two. `A = 1 AND B = 1` is decided three times: TT, F- (B is not
/// evaluated) and TF, which show both conditions.
#[test]
fn conditions_and_mcdc() {
    let folder = std::env::temp_dir().join(format!("cobaltite-coverage-c2-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let program = "IDENTIFICATION DIVISION.\nPROGRAM-ID. C.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 A PIC 9.\n01 B PIC 9.\n01 S PIC X.\n   88 GOOD VALUE 'X' 'Y'.\n\
                   PROCEDURE DIVISION.\nMAIN.\n    MOVE 1 TO A MOVE 1 TO B\n    PERFORM CHECK\n    MOVE 2 TO A\n    PERFORM CHECK\n    MOVE 1 TO A MOVE 2 TO B\n    PERFORM CHECK\n\
                   \x20   MOVE 'Y' TO S\n    IF GOOD DISPLAY 'good' END-IF\n    IF A = 1 OR 3 DISPLAY 'one' END-IF\n    STOP RUN.\nCHECK.\n    IF A = 1 AND B = 1 DISPLAY 'both' END-IF.\n";
    std::fs::write(folder.join("c.cbl"), program).unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_cobaltite")).current_dir(&folder).args(["run", "--free-format", "--coverage=cov.json", "c.cbl"]).output().unwrap();
    assert_eq!(String::from_utf8_lossy(&out.stdout), "both\ngood\none\n", "{}", String::from_utf8_lossy(&out.stderr));
    let all: Value = serde_json::from_str(&std::fs::read_to_string(folder.join("cov.json")).unwrap()).unwrap();
    std::fs::remove_dir_all(&folder).unwrap();
    let decisions: Vec<String> = all["programs"][0]["decisions"]
        .as_array()
        .unwrap()
        .iter()
        .map(|d| {
            let mut vectors: Vec<String> = d["vectors"].as_array().unwrap().iter().map(|v| format!("{}:{}:{}", v["values"].as_str().unwrap(), v["outcome"], v["count"])).collect();
            vectors.sort();
            let conditions: Vec<String> = d["conditions"]
                .as_array()
                .unwrap()
                .iter()
                .map(|c| format!("{}:{} t{} f{} n{} mcdc:{}", c["position"]["line"], c["position"]["column"], c["true"], c["false"], c["not_evaluated"], c["mcdc"]))
                .collect();
            format!("{} {} [{}]", d["statement"].as_str().unwrap(), vectors.join(","), conditions.join(", "))
        })
        .collect();
    assert_eq!(
        decisions,
        [
            "statement:C//MAIN#10 TFT:true:1 [18:8 t1 f0 n0 mcdc:false, 8:18 t0 f1 n0 mcdc:null, 8:22 t1 f0 n0 mcdc:null]",
            "statement:C//MAIN#12 T-:true:1 [19:12 t1 f0 n0 mcdc:false, 19:17 t0 f0 n1 mcdc:false]",
            "statement:C//CHECK#1 F-:false:1,TF:false:1,TT:true:1 [22:12 t2 f1 n0 mcdc:true, 22:22 t1 f1 n1 mcdc:true]",
        ]
    );
}

/// C2 of EVALUATE with ALSO: each subject and object is a simple condition of the decision of its WHEN,
/// the second not evaluated when the first is false.
#[test]
fn evaluate_also() {
    let folder = std::env::temp_dir().join(format!("cobaltite-coverage-also-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let program = "IDENTIFICATION DIVISION.\nPROGRAM-ID. E.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 A PIC 9 VALUE 1.\n01 B PIC 9 VALUE 2.\n\
                   PROCEDURE DIVISION.\nMAIN.\n    EVALUATE A ALSO B WHEN 1 ALSO 1 DISPLAY 'x' WHEN 2 ALSO 2 DISPLAY 'y' WHEN OTHER DISPLAY 'z' END-EVALUATE\n    STOP RUN.\n";
    std::fs::write(folder.join("e.cbl"), program).unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_cobaltite")).current_dir(&folder).args(["run", "--free-format", "--coverage=cov.json", "e.cbl"]).output().unwrap();
    assert_eq!(String::from_utf8_lossy(&out.stdout), "z\n", "{}", String::from_utf8_lossy(&out.stderr));
    let all: Value = serde_json::from_str(&std::fs::read_to_string(folder.join("cov.json")).unwrap()).unwrap();
    std::fs::remove_dir_all(&folder).unwrap();
    let decisions: Vec<String> = all["programs"][0]["decisions"]
        .as_array()
        .unwrap()
        .iter()
        .map(|d| {
            let vectors: Vec<String> = d["vectors"].as_array().unwrap().iter().map(|v| format!("{}:{}", v["values"].as_str().unwrap(), v["outcome"])).collect();
            let columns: Vec<String> = d["conditions"].as_array().unwrap().iter().map(|c| c["position"]["column"].to_string()).collect();
            format!("{} [{}]", vectors.join(","), columns.join(" "))
        })
        .collect();
    assert_eq!(decisions, ["TF:false [28 35]", "F-:false [54 61]"]);
}

/// The file with the name of the process and the time in it, and what `COBALTITE_COVERAGE` gives:
/// the agent counts without `--coverage`, sessions keep their counts apart, `append=false` makes
/// a new file; `coverage merge` adds files up; `coverage report` writes text, LCOV, JaCoCo XML,
/// Cobertura and HTML.
#[test]
fn agent_sessions_merge_and_reports() {
    let folder = std::env::temp_dir().join(format!("cobaltite-coverage-agent-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let program = "IDENTIFICATION DIVISION.\nPROGRAM-ID. shop.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 A PIC 9 VALUE 1.\nPROCEDURE DIVISION.\nMAIN.\n    IF A = 1 DISPLAY 'one' ELSE DISPLAY 'other' END-IF\n    STOP RUN.\n";
    std::fs::write(folder.join("shop.cbl"), program).unwrap();
    let bin = env!("CARGO_BIN_EXE_cobaltite");
    let run = |env: &str| {
        let out = Command::new(bin).current_dir(&folder).env("COBALTITE_COVERAGE", env).args(["run", "--free-format", "shop.cbl"]).output().unwrap();
        assert_eq!(String::from_utf8_lossy(&out.stdout), "one\n", "{}", String::from_utf8_lossy(&out.stderr));
    };
    // Without --coverage: COBALTITE_COVERAGE turns it on. Twice into the same file of s1.
    run("destfile=out.json,append=true,sessionid=s1");
    run("destfile=out.json,append=true,sessionid=s1");
    run("destfile=other.json,sessionid=s2");
    // A file for each process: %p is the process id.
    run("destfile=pid-%p.json");
    let pids: Vec<_> = std::fs::read_dir(&folder).unwrap().flatten().map(|e| e.file_name().to_string_lossy().into_owned()).filter(|n| n.starts_with("pid-")).collect();
    assert_eq!(pids.len(), 1, "{pids:?}");
    let read = |name: &str| -> Value { serde_json::from_str(&std::fs::read_to_string(folder.join(name)).unwrap()).unwrap() };
    let out = read("out.json");
    assert_eq!(out["programs"].as_array().unwrap().len(), 1);
    assert_eq!(out["programs"][0]["session"], "s1");
    // Two runs: the IF twice, the true branch twice, the false never.
    let count = |p: &Value, part: &str, i: usize| p["programs"][0][part][i]["count"].as_u64().unwrap();
    assert_eq!((count(&out, "statements", 0), count(&out, "statements", 1), count(&out, "statements", 2)), (2, 2, 0));
    assert_eq!((count(&out, "branches", 0), count(&out, "branches", 1)), (2, 0));
    // append=false makes the file again, without the counts of before.
    run("destfile=out.json,append=false,sessionid=s3");
    let replaced = read("out.json");
    assert_eq!(replaced["programs"].as_array().unwrap().len(), 1);
    assert_eq!(replaced["programs"][0]["session"], "s3");
    assert_eq!(count(&replaced, "statements", 0), 1);
    // Two sessions in two files, merged: kept apart, each with its counts.
    let merge = Command::new(bin).current_dir(&folder).args(["coverage", "merge", "-o", "merged.json", "out.json", "other.json"]).output().unwrap();
    assert!(merge.status.success(), "{}", String::from_utf8_lossy(&merge.stderr));
    let merged = read("merged.json");
    let sessions: Vec<&str> = merged["programs"].as_array().unwrap().iter().map(|p| p["session"].as_str().unwrap()).collect();
    assert_eq!(sessions, ["s3", "s2"]);
    // Reports. Text: one line of the file, one branch of two taken.
    let report = |args: &[&str]| -> (String, String) {
        let out = Command::new(bin).current_dir(&folder).arg("coverage").arg("report").args(args).output().unwrap();
        (String::from_utf8_lossy(&out.stdout).into_owned(), String::from_utf8_lossy(&out.stderr).into_owned())
    };
    let (text, err) = report(&["--format", "text", "merged.json"]);
    assert!(err.is_empty(), "{err}");
    assert!(text.contains("shop.cbl") && text.contains("1/2") && text.contains("Total: lines 100.0% (2/2), branches 50.0% (1/2)"), "{text}");
    let (lcov, _) = report(&["--format", "lcov", "merged.json"]);
    for line in ["SF:shop.cbl", "FNDA:2,SHOP//MAIN", "BRDA:8,0,0,2", "BRDA:8,1,0,0", "DA:8,1", "DA:9,1", "LF:2", "LH:2", "end_of_record"] {
        assert!(lcov.lines().any(|l| l == line), "{line} in\n{lcov}");
    }
    // Each session alone: s3 ran into out.json after one run; s2 into other.json.
    let (only, _) = report(&["--format", "lcov", "--session", "s2", "merged.json"]);
    assert!(only.contains("TN:s2") && only.contains("FNDA:1,SHOP//MAIN"), "{only}");
    let (jacoco, _) = report(&["--format", "jacoco", "merged.json"]);
    assert!(jacoco.starts_with("<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n<!DOCTYPE report"), "{jacoco}");
    assert!(jacoco.contains("<sourcefile name=\"shop.cbl\">") && jacoco.contains("<line nr=\"8\" mi=\"1\" ci=\"2\" mb=\"1\" cb=\"1\"/>"), "{jacoco}");
    let (cobertura, _) = report(&["--format", "cobertura", "merged.json"]);
    assert!(cobertura.contains("<class name=\"shop.cbl\" filename=\"shop.cbl\"") && cobertura.contains("condition-coverage=\"50% (1/2)\""), "{cobertura}");
    let (_, err) = report(&["--format", "html", "-o", "html", "merged.json"]);
    assert!(err.is_empty(), "{err}");
    let index = std::fs::read_to_string(folder.join("html/index.html")).unwrap();
    assert!(index.contains("shop.cbl") && index.contains("f0.html"), "{index}");
    let page = std::fs::read_to_string(folder.join("html/f0.html")).unwrap();
    assert!(page.contains("class=\"hit\"") && page.contains("class=\"na\"") && page.contains("class=\"branch\">branches 1/2 [2 0]"), "{page}");
    std::fs::remove_dir_all(&folder).unwrap();
}

mod native;

/// A program compiled with `cobaltite compile --coverage` counts as `cobaltite run --coverage` does,
/// and with `COBALTITE_COVERAGE` writes the same file: the same records of procedures, statements and
/// branches.
#[test]
fn compiled_program_counts_into_the_same_file() {
    let options = match native::options() {
        Ok(o) => o,
        Err(why) => return eprintln!("Skipped: {why}."),
    };
    let folder = std::env::temp_dir().join(format!("cobaltite-coverage-compiled-{}", std::process::id()));
    let program = "IDENTIFICATION DIVISION.\nPROGRAM-ID. shop.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 A PIC 9 VALUE 1.\n01 B PIC 9 VALUE 2.\nPROCEDURE DIVISION.\nMAIN.\n    IF A = 1 AND B = 1 DISPLAY 'both' ELSE DISPLAY 'no' END-IF\n    STOP RUN.\n";
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join("shop.cbl"), program).unwrap();
    let bin = env!("CARGO_BIN_EXE_cobaltite");
    let out = Command::new(bin).current_dir(&folder).args(["run", "--free-format", "--coverage=run.json", "shop.cbl"]).output().unwrap();
    assert_eq!(String::from_utf8_lossy(&out.stdout), "no\n", "{}", String::from_utf8_lossy(&out.stderr));
    let prog = folder.join("prog");
    let out = Command::new(bin).current_dir(&folder).args(["compile", "--free-format", "--coverage"]).args(options).args(["-o"]).arg(&prog).arg("shop.cbl").output().unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    let out = Command::new(&prog).current_dir(&folder).env("COBALTITE_COVERAGE", "destfile=compiled.json").output().unwrap();
    assert_eq!(String::from_utf8_lossy(&out.stdout), "no\n", "{}", String::from_utf8_lossy(&out.stderr));
    let run: Value = serde_json::from_str(&std::fs::read_to_string(folder.join("run.json")).unwrap()).unwrap();
    let compiled: Value = serde_json::from_str(&std::fs::read_to_string(folder.join("compiled.json")).unwrap()).unwrap();
    let _ = std::fs::remove_dir_all(&folder);
    assert_eq!(compiled["format"], "cobaltite-coverage");
    assert_eq!(compiled["programs"].as_array().unwrap().len(), 1);
    for part in ["id", "file", "hash", "procedures", "statements", "branches", "decisions"] {
        assert_eq!(compiled["programs"][0][part], run["programs"][0][part], "{part}:\n{}\n{}", compiled["programs"][0], run["programs"][0]);
    }
}

/// Data for SEARCH ALL: a table with one key, one with an ascending and a descending key, and one with OCCURS DEPENDING ON.
const SEARCHED: &str = "IDENTIFICATION DIVISION.\nPROGRAM-ID. halves.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n\
    01 T VALUE '1234'.\n 02 TE OCCURS 4 ASCENDING KEY IS E INDEXED BY IX.\n  03 E PIC 9.\n   88 IS-TWO VALUE 2.\n   88 IS-ODD VALUE 1 3.\n   88 IS-LOW VALUE 1 THRU 2.\n\
    01 U VALUE 'A2A1B2B1'.\n 02 UE OCCURS 4 ASCENDING KEY IS L DESCENDING KEY IS D INDEXED BY IU.\n  03 L PIC X.\n   88 IS-B VALUE 'B'.\n  03 D PIC 9.\n\
    01 VN PIC 9 VALUE 4.\n01 V.\n 02 VE OCCURS 1 TO 4 DEPENDING ON VN ASCENDING KEY IS F INDEXED BY IV.\n  03 F PIC 9.\n\
    PROCEDURE DIVISION.\nMAIN.\n";

/// COV-001 to COV-003 and COV-011 (design/cases/coverage.tsv): each form of the WHEN of SEARCH ALL gives with `--coverage` what it gives without, in the
/// interpreter and compiled, and its statements are counted. SEARCH counts no branch and has no decision.
#[test]
fn search_all_is_counted() {
    // The WHEN, and what is shown; "never" where nothing is found. Of VE only three occurrences are there.
    let forms = [
        ("TE", "E(IX) = 3", "number"),
        ("TE", "4 = E(IX)", "reversed"),
        ("TE", "(E(IX) = 1)", "parentheses"),
        ("TE", "IS-TWO(IX)", "condition-name"),
        ("UE", "L(IU) = 'B'", "text"),
        ("UE", "L(IU) = 'B' AND D(IU) = 1", "two keys"),
        ("UE", "IS-B(IU) AND 2 = D(IU)", "condition-name and key"),
        ("TE", "E(IX) = 9", "never"),
        ("VE", "F(IV) = 3", "depending on"),
        ("VE", "F(IV) = 4", "never"),
    ];
    let mut body = "    MOVE '1234' TO V\n    MOVE 3 TO VN\n".to_string();
    for (table, when, shown) in forms {
        body += &format!("    SEARCH ALL {table} AT END DISPLAY 'none'\n        WHEN {when} DISPLAY '{shown}' END-SEARCH\n");
    }
    body += "    SET IX TO 1\n    SEARCH TE AT END DISPLAY 'none'\n        WHEN E(IX) = 2 DISPLAY 'in turn' END-SEARCH\n    STOP RUN.\n";
    let expected = "number\nreversed\nparentheses\ncondition-name\ntext\ntwo keys\ncondition-name and key\nnone\ndepending on\nnone\nin turn\n";
    let folder = std::env::temp_dir().join(format!("cobaltite-coverage-search-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).unwrap();
    let bin = env!("CARGO_BIN_EXE_cobaltite");
    let read = |name: &str| -> Value { serde_json::from_str(&std::fs::read_to_string(folder.join(name)).unwrap()).unwrap() };
    // [MF] DBSPACE"MIXED" has a comparison of its own (HRCDRHCDIR2J).
    for (n, (first, dialect)) in [("", "IBM"), ("", "GC"), ("", "MF"), ("$SET DBSPACE\"MIXED\"\n", "MF")].into_iter().enumerate() {
        std::fs::write(folder.join("halves.cbl"), format!("{first}{SEARCHED}{body}")).unwrap();
        let (counts, compiled) = (format!("run{n}.json"), format!("compiled{n}.json"));
        let options = ["--free-format", "--dialect", dialect];
        let run = |more: &[&str]| {
            let out = Command::new(bin).current_dir(&folder).arg("run").args(options).args(more).arg("halves.cbl").output().unwrap();
            assert!(out.status.success(), "{dialect}: {}", String::from_utf8_lossy(&out.stderr));
            String::from_utf8_lossy(&out.stdout).into_owned()
        };
        assert_eq!(run(&[]), expected, "{dialect}");
        assert_eq!(run(&[&format!("--coverage={counts}")]), expected, "{dialect}");
        let counted = read(&counts);
        let program = &counted["programs"][0];
        let of = |kind: &str| -> Vec<u64> {
            let all = program["statements"].as_array().unwrap().iter().filter(|s| s["kind"] == kind);
            // By their lines: AT END is on the line before WHEN.
            let mut all: Vec<(u64, u64)> = all.map(|s| (s["position"]["line"].as_u64().unwrap(), s["count"].as_u64().unwrap())).collect();
            all.sort();
            all.into_iter().map(|s| s.1).collect()
        };
        assert_eq!(of("searchStatement"), [1; 11], "{dialect}: {program}");
        // AT END and WHEN of each, the SEARCH behind them too.
        let shown: Vec<u64> = forms.iter().map(|f| f.2).chain(["in turn"]).flat_map(|shown| if shown == "never" { [1, 0] } else { [0, 1] }).collect();
        assert_eq!(of("displayStatement"), shown, "{dialect}: {program}");
        assert_eq!((program["branches"].as_array().unwrap().len(), program["decisions"].as_array().unwrap().len()), (0, 0), "{program}");
        let native = match native::options() {
            Ok(o) => o,
            Err(why) => {
                eprintln!("Skipped: {why}.");
                continue;
            }
        };
        let out = Command::new(bin).current_dir(&folder).args(["compile", "--coverage"]).args(options).args(native).args(["-o", "prog", "halves.cbl"]).output().unwrap();
        assert!(out.status.success(), "{dialect}: {}", String::from_utf8_lossy(&out.stderr));
        let out = Command::new(folder.join("prog")).current_dir(&folder).env("COBALTITE_COVERAGE", format!("destfile={compiled}")).output().unwrap();
        assert_eq!(String::from_utf8_lossy(&out.stdout), expected, "{dialect}: {}", String::from_utf8_lossy(&out.stderr));
        assert_eq!(read(&compiled)["programs"], counted["programs"], "{dialect}");
    }
    std::fs::remove_dir_all(&folder).unwrap();
}

/// COV-010, COV-017 to COV-020: the ids of the statements are those of the graph, in the order of the text (docs/ai/graph-export/README.md,
/// "Ids"), whatever the order is in which a statement is lowered: run and compiled. Each DISPLAY shows the number which its id has to have.
#[test]
fn ids_are_those_of_the_graph() {
    let folder = std::env::temp_dir().join(format!("cobaltite-coverage-ids-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(folder.join("src")).unwrap();
    let program = "IDENTIFICATION DIVISION.\nPROGRAM-ID. shop.\nENVIRONMENT DIVISION.\nCONFIGURATION SECTION.\nSOURCE-COMPUTER. X.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n    SELECT F ASSIGN TO 'none.txt' ORGANIZATION LINE SEQUENTIAL FILE STATUS IS FS.\n\
        DATA DIVISION.\nFILE SECTION.\nFD F.\n01 FR PIC X(3).\nWORKING-STORAGE SECTION.\n01 FS PIC XX.\n01 N PIC 9 VALUE 2.\n01 S PIC X.\n01 T VALUE '1234'.\n 02 TE OCCURS 4 ASCENDING KEY IS E INDEXED BY IX.\n  03 E PIC 9.\n\
        PROCEDURE DIVISION.\nDECLARATIVES.\nDBG SECTION.\n    USE FOR DEBUGGING ON ALL PROCEDURES.\nDBG-P.\n    DISPLAY 'DBG 1'.\nERR SECTION.\n    USE AFTER ERROR PROCEDURE ON F.\n    DISPLAY 'ERR 2'.\nERR-P.\n    DISPLAY 'ERR-P 1'.\nEND DECLARATIVES.\n\
        MAIN SECTION.\n    DISPLAY 'MAIN 1'.\n    PERFORM SEARCHES.\n    PERFORM PHRASES.\n    PERFORM TWICE.\n    PERFORM NOT-FIRST.\n    STOP RUN.\n\
        SEARCHES.\n    SET IX TO 1.\n    SEARCH TE AT END DISPLAY 'SEARCHES 3' WHEN E(IX) = N DISPLAY 'SEARCHES 4' WHEN E(IX) = 9 DISPLAY 'SEARCHES 5' END-SEARCH.\n\
        \x20   SEARCH ALL TE AT END DISPLAY 'SEARCHES 7' WHEN E(IX) = 3 DISPLAY 'SEARCHES 8' END-SEARCH.\n    DISPLAY 'SEARCHES 9'.\n\
        PHRASES.\n    IF N = 1 DISPLAY 'PHRASES 2' ELSE DISPLAY 'PHRASES 3' END-IF.\n\
        \x20   EVALUATE N WHEN 1 DISPLAY 'PHRASES 5' WHEN 2 DISPLAY 'PHRASES 6' WHEN OTHER DISPLAY 'PHRASES 7' END-EVALUATE.\n\
        \x20   ADD 9 TO N ON SIZE ERROR DISPLAY 'PHRASES 9' NOT ON SIZE ERROR DISPLAY 'PHRASES 10' END-ADD.\n\
        \x20   CALL 'NONE' ON EXCEPTION DISPLAY 'PHRASES 12' END-DISPLAY NOT ON EXCEPTION DISPLAY 'PHRASES 13' END-CALL.\n\
        \x20   PERFORM VARYING N FROM 1 BY 1 UNTIL N > 1 DISPLAY 'PHRASES 15' END-PERFORM.\n\
        \x20   OPEN INPUT F.\n    READ F AT END DISPLAY 'PHRASES 18' NOT AT END DISPLAY 'PHRASES 19' END-READ.\n    DISPLAY 'PHRASES 20'.\n\
        TWICE.\n    COPY SHOW.\n    COPY SHOW.\n    DISPLAY 'TWICE 3'.\n\
        NOT-FIRST.\n    READ F NOT AT END DISPLAY 'NOT-FIRST 2' AT END DISPLAY 'NOT-FIRST 3' END-READ.\n\
        \x20   STRING 'ab' DELIMITED BY SIZE INTO S NOT ON OVERFLOW DISPLAY 'NOT-FIRST 5' ON OVERFLOW DISPLAY 'NOT-FIRST 6' END-STRING.\n\
        \x20   ADD 9 TO N NOT ON SIZE ERROR DISPLAY 'NOT-FIRST 8' ON SIZE ERROR DISPLAY 'NOT-FIRST 9' END-ADD.\n    DISPLAY 'NOT-FIRST 10'.\n";
    std::fs::write(folder.join("src/shop.cbl"), program).unwrap();
    std::fs::write(folder.join("SHOW.cpy"), "CONTINUE.\n").unwrap();
    std::fs::write(folder.join("cobaltite.toml"), "[project]\nname = \"shop\"\nsources = [\"src\"]\n\n[source]\nformat = \"free\"\ndialect = \"mf\"\n\n[copybooks]\npaths = [\".\"]\n").unwrap();
    let bin = env!("CARGO_BIN_EXE_cobaltite");
    let done = |args: &[&str]| {
        let out = Command::new(bin).current_dir(&folder).args(args).output().unwrap();
        assert!(out.status.success(), "{args:?}: {}", String::from_utf8_lossy(&out.stderr));
    };
    done(&["analyze", "--compress", "none", "-o", "out"]);
    let graph: Vec<Value> = std::fs::read_to_string(folder.join("out/graph.ndjson")).unwrap().lines().map(|l| serde_json::from_str(l).unwrap()).collect();
    let of_graph: std::collections::BTreeMap<String, (u64, u64, String)> = graph
        .iter()
        .filter(|v| v["type"] == "node" && v["labels"][0] == "Statement")
        .map(|v| (v["id"].as_str().unwrap().to_string(), (v["properties"]["line"].as_u64().unwrap(), v["properties"]["column"].as_u64().unwrap(), v["properties"]["text"].as_str().unwrap().to_string())))
        .collect();
    let check = |file: &str| {
        let v: Value = serde_json::from_str(&std::fs::read_to_string(folder.join(file)).unwrap()).unwrap();
        let mut displays = 0;
        for s in v["programs"][0]["statements"].as_array().unwrap() {
            let id = s["id"].as_str().unwrap();
            let (line, column, text) = of_graph.get(id).unwrap_or_else(|| panic!("{file}: {id} is not in the graph"));
            assert_eq!((s["position"]["line"].as_u64(), s["position"]["column"].as_u64()), (Some(*line), Some(*column)), "{file}: {id}, {text}");
            if let Some(shown) = text.strip_prefix("DISPLAY '") {
                let (paragraph, number) = shown.split('\'').next().unwrap().split_once(' ').unwrap();
                let end = if ["MAIN", "ERR"].contains(&paragraph) { format!("{paragraph}/#{number}") } else { format!("/{paragraph}#{number}") };
                assert!(id.ends_with(&end), "{file}: {id}, {text}");
                displays += 1;
            }
        }
        // All but that of the debugging section, which is a comment without WITH DEBUGGING MODE.
        assert_eq!(displays, program.matches("DISPLAY '").count() - 1, "{file}");
        v
    };
    done(&["run", "--project", ".", "--coverage=run.json", "src/shop.cbl"]);
    let of_run = check("run.json");
    match native::options() {
        Err(why) => eprintln!("Skipped: {why}."),
        Ok(options) => {
            let out = Command::new(bin).current_dir(&folder).args(["compile", "--project", ".", "--coverage"]).args(options).args(["-o", "prog", "src/shop.cbl"]).output().unwrap();
            assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
            Command::new(folder.join("prog")).current_dir(&folder).env("COBALTITE_COVERAGE", "destfile=compiled.json").output().unwrap();
            assert_eq!(check("compiled.json")["programs"], of_run["programs"]);
        }
    }
    std::fs::remove_dir_all(&folder).unwrap();
}

/// COV-021, COV-022: counts are added to the statement which they are of, also where a file does not have all of them, as one of `coverage jacoco`;
/// and a file with other ids for the same places, as an older version gave them, is kept beside.
#[test]
fn counts_are_added_by_their_statements() {
    let folder = std::env::temp_dir().join(format!("cobaltite-coverage-added-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join("shop.cbl"), "IDENTIFICATION DIVISION.\nPROGRAM-ID. shop.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 A PIC 9 VALUE 1.\nPROCEDURE DIVISION.\nMAIN.\n    DISPLAY 'a'.\n    IF A = 1 DISPLAY 'b' ELSE DISPLAY 'c' END-IF.\n    STOP RUN.\nNEVER.\n    DISPLAY 'd'.\n").unwrap();
    let bin = env!("CARGO_BIN_EXE_cobaltite");
    let read = |name: &str| -> Value { serde_json::from_str(&std::fs::read_to_string(folder.join(name)).unwrap()).unwrap() };
    let run = |file: &str| {
        let out = Command::new(bin).current_dir(&folder).args(["run", "--free-format", &format!("--coverage={file}"), "shop.cbl"]).output().unwrap();
        assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    };
    let native = native::options().map_err(|why| eprintln!("Skipped: {why}.")).ok();
    if let Some(options) = native {
        let out = Command::new(bin).current_dir(&folder).args(["compile", "--free-format", "--coverage"]).args(options).args(["-o", "prog", "shop.cbl"]).output().unwrap();
        assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    }
    run("whole.json");
    let whole = read("whole.json");
    // Without the first paragraph, statement and branch, and without decisions.
    let mut part = whole.clone();
    for kind in ["procedures", "statements", "branches"] {
        part["programs"][0][kind].as_array_mut().unwrap().remove(0);
    }
    part["programs"][0]["decisions"] = serde_json::json!([]);
    // The first two statements have each other's id.
    let mut old = whole.clone();
    let id = |n: usize| whole["programs"][0]["statements"][n]["id"].clone();
    (old["programs"][0]["statements"][0]["id"], old["programs"][0]["statements"][1]["id"]) = (id(1), id(0));
    let counts = |p: &Value, kind: &str| -> std::collections::BTreeMap<String, u64> {
        p[kind].as_array().unwrap().iter().map(|e| (format!("{}{}{}", e["id"], e["statement"], e["case"]), e["count"].as_u64().unwrap())).collect()
    };
    let write = |v: &Value| ["added.json", "compiled.json"].iter().for_each(|f| std::fs::write(folder.join(f), v.to_string()).unwrap());
    for (before, is_beside) in [(&part, false), (&old, true)] {
        write(before);
        run("added.json");
        std::fs::write(folder.join("before.json"), before.to_string()).unwrap();
        let merged = Command::new(bin).current_dir(&folder).args(["coverage", "merge", "-o", "merged.json", "before.json", "whole.json"]).status().unwrap();
        assert!(merged.success());
        let mut files = vec!["added.json", "merged.json"];
        if native.is_some() {
            assert!(Command::new(folder.join("prog")).current_dir(&folder).env("COBALTITE_COVERAGE", "destfile=compiled.json").output().unwrap().status.success());
            files.push("compiled.json");
        }
        for file in files {
            let programs = read(file)["programs"].as_array().unwrap().clone();
            if is_beside {
                assert_eq!(programs.len(), 2, "{file}");
                assert_eq!((counts(&programs[0], "statements"), counts(&programs[1], "statements")), (counts(&old["programs"][0], "statements"), counts(&whole["programs"][0], "statements")), "{file}");
                continue;
            }
            assert_eq!(programs.len(), 1, "{file}");
            for kind in ["procedures", "statements", "branches"] {
                let (one, other) = (counts(&whole["programs"][0], kind), counts(&part["programs"][0], kind));
                let sums = one.iter().map(|(k, n)| (k.clone(), n + other.get(k).unwrap_or(&0))).collect();
                assert_eq!(counts(&programs[0], kind), sums, "{file}: {kind}");
            }
            assert_eq!(programs[0]["decisions"], whole["programs"][0]["decisions"], "{file}");
        }
    }
    std::fs::remove_dir_all(&folder).unwrap();
}

/// The programs of [`counts_of_an_older_file`]: a name, the statements, the members, and whether text came in by EXEC SQL INCLUDE, for which an older version left `copy` empty or gave that of a COPY before it.
type Included = (&'static str, &'static str, &'static [(&'static str, &'static str)], bool);

const INCLUDED: &[Included] = &[
    ("statement", "MAIN.\n    EXEC SQL INCLUDE M1 END-EXEC.\n    EXEC SQL INCLUDE M1 END-EXEC.\n    STOP RUN.\n", &[("M1", "    DISPLAY 'P'.\n")], true),
    ("header", "MAIN.\n    PERFORM LATER.\n    STOP RUN.\n    EXEC SQL INCLUDE M1 END-EXEC.\n    DISPLAY 'P'.\n", &[("M1", "LATER.\n")], true),
    (
        "when",
        "MAIN.\n    EVALUATE W\n    EXEC SQL INCLUDE M1 END-EXEC\n        DISPLAY 'P'\n    EXEC SQL INCLUDE M2 END-EXEC\n        DISPLAY 'O'\n    END-EVALUATE.\n    STOP RUN.\n",
        &[("M1", "        WHEN 'A'\n"), ("M2", "        WHEN OTHER\n")],
        true,
    ),
    ("other", "MAIN.\n    EVALUATE W\n        WHEN 'B' DISPLAY 'O'\n    EXEC SQL INCLUDE M1 END-EXEC\n        DISPLAY 'P'\n    END-EVALUATE.\n    STOP RUN.\n", &[("M1", "        WHEN OTHER\n")], true),
    ("condition", "MAIN.\n    IF\n    EXEC SQL INCLUDE M1 END-EXEC\n        DISPLAY 'P'\n    END-IF.\n    STOP RUN.\n", &[("M1", "        W = 'A'\n")], true),
    ("second", "MAIN.\n    IF W = 'A' AND\n    EXEC SQL INCLUDE M1 END-EXEC\n        DISPLAY 'P'\n    END-IF.\n    STOP RUN.\n", &[("M1", "        V = 'B'\n")], true),
    // The WHEN twice in one EVALUATE: an older version gave the second the `copy` of the first.
    ("again", "MAIN.\n    EVALUATE W\n    COPY M1.\n        DISPLAY 'P'\n    EXEC SQL INCLUDE M1 END-EXEC\n        DISPLAY 'O'\n    END-EVALUATE.\n    STOP RUN.\n", &[("M1", "        WHEN 'A'\n")], true),
    ("copies", "MAIN.\n    COPY M1.\n    COPY M1.\n    STOP RUN.\n", &[("M1", "    DISPLAY 'P'.\n")], false),
];

/// CPT-030 and CPT-036 to CPT-040 (docs/execution/coverage.md, "The file"): an older version wrote no `copy` for text of EXEC SQL INCLUDE. Its record of a program keeps its counts, that
/// of now stands beside it and takes the counts of the next runs, and no place stands twice in one record; so for `run`, a compiled program and `coverage merge`, wherever the
/// INCLUDE is: a statement, the header of a paragraph, a WHEN, WHEN OTHER, a condition. A program with COPY alone has one record, also where one of the files lacks entries.
#[test]
fn counts_of_an_older_file() {
    const LISTS: [&str; 4] = ["procedures", "statements", "branches", "decisions"];
    let bin = env!("CARGO_BIN_EXE_cobaltite");
    for (name, statements, members, is_included) in INCLUDED {
        let program = format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. shop.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 W PIC X VALUE 'A'.\n01 V PIC X VALUE 'B'.\nPROCEDURE DIVISION.\n{statements}");
        let files: Vec<(String, &str)> = members.iter().map(|(n, t)| (format!("{n}.cpy"), *t)).chain([("shop.cbl".to_string(), program.as_str())]).collect();
        let folder = folder_with(&format!("older-{name}"), &files.iter().map(|(n, t)| (n.as_str(), *t)).collect::<Vec<_>>());
        std::fs::write(folder.join("cobaltite.toml"), "[project]\nname = \"t\"\nsources = [\".\"]\n[source]\nformat = \"free\"\ndialect = \"mf\"\n[copybooks]\npaths = [\".\"]\n").unwrap();
        let read = |file: &str| -> Vec<Value> { serde_json::from_str::<Value>(&std::fs::read_to_string(folder.join(file)).unwrap()).unwrap()["programs"].as_array().unwrap().clone() };
        let write = |file: &str, program: &Value| std::fs::write(folder.join(file), serde_json::json!({ "format": "cobaltite-coverage", "version": 1, "programs": [program] }).to_string()).unwrap();
        let done = |c: &mut Command| {
            let out = c.current_dir(&folder).output().unwrap();
            assert!(out.status.success(), "{name}: {}", String::from_utf8_lossy(&out.stderr));
        };
        let run = |file: &str| done(Command::new(bin).args(["run", "--project", ".", &format!("--coverage={file}"), "shop.cbl"]));
        run("now.json");
        let now = read("now.json")[0].clone();
        // As an older version wrote it, and as `coverage jacoco` writes one: without the first statement and without decisions.
        let mut old = now.clone();
        let copied = LISTS.iter().flat_map(|l| now[*l].as_array().unwrap()).map(|e| &e["position"]["copy"]).find(|c| c.as_array().is_some_and(|c| !c.is_empty()));
        let before = copied.filter(|_| statements.contains("COPY")).cloned().unwrap_or_else(|| serde_json::json!([]));
        let mut changed = 0;
        let mut change = |position: &mut Value| {
            if *is_included && position["copy"].as_array().is_some_and(|c| !c.is_empty()) && position["copy"] != before {
                position["copy"] = before.clone();
                changed += 1;
            }
        };
        for list in LISTS {
            for e in old[list].as_array_mut().unwrap() {
                change(&mut e["position"]);
                e["conditions"].as_array_mut().into_iter().flatten().for_each(|c| change(&mut c["position"]));
            }
        }
        assert_eq!(changed > 0, *is_included, "{name}: {now}");
        if !is_included {
            old["statements"].as_array_mut().unwrap().remove(0);
            old["decisions"] = serde_json::json!([]);
        }
        // Each count of a record, by all that tells which it is and its number among equal ones, with those of the vectors.
        let counts = |p: &Value| -> std::collections::BTreeMap<String, u64> {
            let mut out = std::collections::BTreeMap::new();
            for list in LISTS {
                for e in p[list].as_array().unwrap() {
                    let place = format!("{list} {} {} {} {}", e["id"], e["statement"], e["case"], e["position"]);
                    let vectors = e["vectors"].as_array().into_iter().flatten().map(|v| v["count"].as_u64().unwrap()).sum();
                    let n = (1..).find(|n| !out.contains_key(&format!("{place} {n}"))).unwrap();
                    out.insert(format!("{place} {n}"), e["count"].as_u64().unwrap_or(vectors));
                }
            }
            out
        };
        // No place is in a record more often than in one of a single run.
        let entries = |p: &Value| LISTS.map(|list| p[list].as_array().unwrap().len());
        let conditions = |p: &Value| -> Vec<Value> { p["decisions"].as_array().unwrap().iter().flat_map(|d| d["conditions"].as_array().unwrap()).map(|c| c["position"].clone()).collect() };
        let check = |file: &str, runs: u64| {
            let programs = read(file);
            let of_now = |p: &Value, with: &Value| {
                let (one, other) = (counts(&now), counts(with));
                let sums = one.iter().map(|(k, n)| (k.clone(), n * runs + other.get(k).copied().unwrap_or(0))).collect();
                assert_eq!((counts(p), entries(p), conditions(p)), (sums, entries(&now), conditions(&now)), "{name}: {file}");
            };
            if !is_included {
                assert_eq!(programs.len(), 1, "{name}: {file}");
                return of_now(&programs[0], &old);
            }
            assert_eq!(programs.len(), 2, "{name}: {file}");
            let (olds, nows): (Vec<&Value>, Vec<&Value>) = programs.iter().partition(|p| conditions(p) == conditions(&old) && counts(p).keys().eq(counts(&old).keys()));
            assert_eq!((olds.len(), nows.len()), (1, 1), "{name}: {file}");
            assert_eq!((counts(olds[0]), entries(olds[0])), (counts(&old), entries(&old)), "{name}: {file}");
            of_now(nows[0], &serde_json::json!({ "procedures": [], "statements": [], "branches": [], "decisions": [] }));
        };
        write("old.json", &old);
        write("run.json", &old);
        (1..=2).for_each(|runs| { run("run.json"); check("run.json", runs); });
        for (order, files) in [("now-old-now", ["now.json", "old.json", "now.json"]), ("old-now-now", ["old.json", "now.json", "now.json"])] {
            let merged = format!("{order}.json");
            done(Command::new(bin).args(["coverage", "merge", "-o", &merged]).args(files));
            check(&merged, 2);
        }
        match native::options() {
            Err(why) => eprintln!("Skipped: {why}."),
            Ok(options) => {
                done(Command::new(bin).args(["compile", "--project", ".", "--coverage"]).args(options).args(["-o", "prog", "shop.cbl"]));
                write("compiled.json", &old);
                (1..=2).for_each(|runs| { done(Command::new(folder.join("prog")).env("COBALTITE_COVERAGE", "destfile=compiled.json")); check("compiled.json", runs); });
            }
        }
        std::fs::remove_dir_all(&folder).unwrap();
    }
}

/// CPT-031 (docs/execution/coverage.md, "The file"): a statement of a member which is copied in twice is there once, with the id and `copy` of the first text and the counts of both, by
/// whichever statement, in a run and compiled. CPT-035: `coverage jacoco` tells of a statement which came in by EXEC SQL INCLUDE what it tells of one of COPY.
#[test]
fn coverage_of_included_text() {
    let program = |first: &str, second: &str| format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. shop.\nPROCEDURE DIVISION.\nMAIN.\n    {first}.\n    {second}.\n    STOP RUN.\n");
    let (include, copy) = ("EXEC SQL INCLUDE M1 END-EXEC", "COPY M1");
    for (name, first, second) in [("incl-incl", include, include), ("copy-incl", copy, include), ("copy-copy", copy, copy)] {
        let folder = folder_with(name, &[("shop.cbl", &program(first, second)), ("M1.cpy", "    DISPLAY 'P'.\n")]);
        let counted = counted_with_graph(&folder, &format!("{FREE_MF}\n[copybooks]\npaths = [\".\"]"), &["shop.cbl"]);
        std::fs::remove_dir_all(&folder).unwrap();
        assert_eq!((counted.status, counted.out.as_str()), (Some(0), "P\nP\n"), "{name}: {}", counted.told);
        let of_member: Vec<&Value> = counted.programs[0]["statements"].as_array().unwrap().iter().filter(|s| s["position"]["file"] == "M1.cpy").collect();
        let [s] = of_member[..] else { panic!("{name}: {of_member:?}") };
        assert_eq!((&s["id"], &s["count"], &s["position"]["copy"]), (&serde_json::json!("statement:SHOP//MAIN#1"), &serde_json::json!(2), &serde_json::json!([{ "file": "shop.cbl", "line": 5, "column": 5 }])), "{name}");
    }
    let once = |statement: &str| {
        let source = program(statement, "DISPLAY 'Q'").replace("STOP RUN.\n", "STOP RUN.\nNEVER.\n    EXEC SQL INCLUDE M2 END-EXEC.\n".replace("EXEC SQL INCLUDE M2 END-EXEC", &statement.replace("M1", "M2")).as_str());
        counted_by_both("shop", &source, &[("M1.cpy", "    DISPLAY 'P'.\n"), ("M2.cpy", "    DISPLAY 'N'.\n")], &["--dialect", "mf"])
    };
    let (Some((run, included, _)), Some((_, copied, _))) = (once(include), once(copy)) else { return };
    let known = |v: &Value| -> Vec<(Value, Value, Value)> { v["programs"][0]["statements"].as_array().unwrap().iter().map(|s| (s["id"].clone(), s["position"].clone(), s["count"].clone())).collect() };
    assert_eq!(known(&included), known(&copied));
    known_is_right(&run, &included, &["statement:SHOP//MAIN#1", "statement:SHOP//NEVER#1"]);
}

/// COV-004: what SEARCH ALL cannot have as its WHEN is refused with `--coverage` in the same words as without, and nothing is executed.
#[test]
fn search_all_is_refused_as_without_coverage() {
    let folder = std::env::temp_dir().join(format!("cobaltite-coverage-search-refused-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).unwrap();
    let only_keys = "WHEN of SEARCH ALL can only tell which values the keys of TE have, with IX as the subscript";
    let refused = [
        ("E(IX) = 1 OR 3", only_keys),
        ("E(IX) > 1", only_keys),
        ("NOT E(IX) = 1", only_keys),
        ("IS-ODD(IX)", only_keys),
        ("IS-LOW(IX)", only_keys),
        ("E(IX) = 1 AND E(IX) = 2", "there are two values for the key E"),
    ];
    for (when, why) in refused {
        std::fs::write(folder.join("halves.cbl"), format!("{SEARCHED}    DISPLAY 'begins'\n    SEARCH ALL TE WHEN {when} DISPLAY 'found' END-SEARCH\n    STOP RUN.\n")).unwrap();
        let run = |more: &[&str]| {
            let out = Command::new(env!("CARGO_BIN_EXE_cobaltite")).current_dir(&folder).args(["run", "--free-format"]).args(more).arg("halves.cbl").output().unwrap();
            (out.status.code(), String::from_utf8_lossy(&out.stdout).into_owned(), String::from_utf8_lossy(&out.stderr).into_owned())
        };
        let (without, with) = (run(&[]), run(&["--coverage=cov.json"]));
        assert_eq!(with, without, "{when}");
        assert_eq!((with.0, with.1.as_str()), (Some(1), ""), "{when}");
        assert!(with.2.contains(why), "{when}: {}", with.2);
        assert!(!folder.join("cov.json").exists(), "{when}");
    }
    std::fs::remove_dir_all(&folder).unwrap();
}

/// A project run with coverage, where tasks meet: what it shows, and its counts.
struct Counted {
    status: Option<i32>,
    out: String,
    told: String,
    programs: Vec<Value>,
}

impl Counted {
    /// The count of the statement with this id.
    fn of(&self, id: &str) -> u64 {
        let all = self.programs.iter().flat_map(|p| p["statements"].as_array().unwrap());
        all.clone().find(|s| s["id"] == id).unwrap_or_else(|| panic!("{id} is not in {:?}", all.map(|s| &s["id"]).collect::<Vec<_>>()))["count"].as_u64().unwrap()
    }

    fn branches(&self) -> Vec<(String, u64)> {
        let all = self.programs.iter().flat_map(|p| p["branches"].as_array().unwrap());
        all.map(|b| (b["case"].as_str().unwrap().to_string(), b["count"].as_u64().unwrap())).collect()
    }
}

/// Runs the project in `folder` with coverage and without, and compiled: each shows the same and ends alike, and the compiled program has the counts of the
/// run. Each statement counted is one of the graph, at the same place (docs/execution/coverage.md, "The file"). `files` are the sources, the first program first.
fn counted_with_graph(folder: &std::path::Path, settings: &str, files: &[&str]) -> Counted {
    std::fs::write(folder.join("cobaltite.toml"), format!("[project]\nname = \"t\"\nsources = [\".\"]\n\n[source]\n{settings}\n")).unwrap();
    for made in ["run.json", "compiled.json"] {
        let _ = std::fs::remove_file(folder.join(made));
    }
    let bin = env!("CARGO_BIN_EXE_cobaltite");
    let text = |o: &std::process::Output| (o.status.code(), String::from_utf8_lossy(&o.stdout).into_owned(), String::from_utf8_lossy(&o.stderr).into_owned());
    let input: &[&str] = if folder.join("in.toml").exists() { &["--input", "in.toml"] } else { &[] };
    let run = |more: &[&str]| text(&Command::new(bin).current_dir(folder).args(["run", "--project", "."]).args(input).args(more).args(files).output().unwrap());
    let (without, with) = (run(&[]), run(&["--coverage=run.json"]));
    assert_eq!(with, without);
    let read = |name: &str| -> Value { serde_json::from_str(&std::fs::read_to_string(folder.join(name)).unwrap_or_else(|e| panic!("{name}: {e}: {}", with.2))).unwrap() };
    let counts = read("run.json");
    match native::options() {
        Err(why) => eprintln!("Skipped: {why}."),
        Ok(options) => {
            let made = Command::new(bin).current_dir(folder).args(["compile", "--project", ".", "--coverage"]).args(options).args(["-o", "prog"]).args(files).output().unwrap();
            assert!(made.status.success(), "{}", String::from_utf8_lossy(&made.stderr));
            let mut prog = Command::new(folder.join("prog"));
            prog.current_dir(folder).env("COBALTITE_COVERAGE", "destfile=compiled.json");
            if !input.is_empty() {
                prog.env("COBALTITE_INPUT", "in.toml");
            }
            let compiled = text(&prog.output().unwrap());
            assert_eq!((compiled.0, &compiled.1), (with.0, &with.1), "{}", compiled.2);
            assert_eq!(read("compiled.json")["programs"], counts["programs"]);
        }
    }
    let out = folder.with_extension("graph");
    let analyzed = Command::new(bin).current_dir(folder).args(["analyze", "--compress", "none", "-o"]).arg(&out).output().unwrap();
    assert!(analyzed.status.success(), "{}", String::from_utf8_lossy(&analyzed.stderr));
    let graph: Vec<Value> = std::fs::read_to_string(out.join("graph.ndjson")).unwrap().lines().map(|l| serde_json::from_str(l).unwrap()).collect();
    std::fs::remove_dir_all(&out).unwrap();
    let programs = counts["programs"].as_array().unwrap().clone();
    for s in programs.iter().flat_map(|p| p["statements"].as_array().unwrap()) {
        let node = graph.iter().find(|v| v["type"] == "node" && v["id"] == s["id"]).unwrap_or_else(|| panic!("{} is not in the graph", s["id"]));
        let (of_graph, place) = (&node["properties"], &s["position"]);
        assert_eq!((&place["file"], &place["line"], &place["column"]), (&of_graph["file"], &of_graph["line"], &of_graph["column"]), "{}", s["id"]);
    }
    Counted { status: with.0, out: with.1, told: with.2, programs }
}

/// A folder of its own with these files.
fn folder_with(name: &str, files: &[(&str, &str)]) -> std::path::PathBuf {
    let folder = std::env::temp_dir().join(format!("cobaltite-coverage-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).unwrap();
    files.iter().for_each(|(name, text)| std::fs::write(folder.join(name), text).unwrap());
    folder
}

const FREE_MF: &str = "format = \"free\"\ndialect = \"mf\"";

/// COV-070 (HRCDRHCDIR1R): with CASE "sub" and "SUB" are two programs, whose ids are in capitals: each has the counts of its own statements, under the id which it
/// has in the graph (docs/ai/graph-export/README.md, "Names of programs"), in one file and in two.
#[test]
fn programs_which_differ_in_letters_have_their_own_counts_hrcdrhcdir1r() {
    let main = "$SET CASE\nIDENTIFICATION DIVISION.\nPROGRAM-ID. MAIN.\nPROCEDURE DIVISION.\n    CALL \"sub\"\n    CALL \"SUB\"\n    CALL \"sub\"\n    STOP RUN.\nEND PROGRAM MAIN.\n";
    let small = "IDENTIFICATION DIVISION.\nPROGRAM-ID. \"sub\".\nPROCEDURE DIVISION.\n    DISPLAY \"small\"\n    GOBACK.\nEND PROGRAM \"sub\".\n";
    let large = "IDENTIFICATION DIVISION.\nPROGRAM-ID. \"SUB\".\nPROCEDURE DIVISION.\n    DISPLAY \"large\"\n    CONTINUE\n    GOBACK.\nEND PROGRAM \"SUB\".\n";
    let case = |text: &str| format!("$SET CASE\n{text}");
    let one = folder_with("letters-one", &[("main.cbl", &format!("{main}{small}{large}"))]);
    let two = folder_with("letters-two", &[("main.cbl", main), ("small.cbl", &case(small)), ("large.cbl", &case(large))]);
    for (folder, files, names) in [(&one, &["main.cbl"][..], ["SUB", "SUB~2"]), (&two, &["main.cbl", "small.cbl", "large.cbl"], ["SUB@small.cbl", "SUB@large.cbl"])] {
        let counted = counted_with_graph(folder, FREE_MF, files);
        assert_eq!((counted.status, counted.out.as_str()), (Some(0), "small\nlarge\nsmall\n"), "{}", counted.told);
        let of = |name: &str, n: usize| (1..=n).map(|i| counted.of(&format!("statement:{name}//#{i}"))).collect::<Vec<_>>();
        assert_eq!((of("MAIN", 4), of(names[0], 2), of(names[1], 3)), (vec![1; 4], vec![2; 2], vec![1; 3]), "{names:?}");
        std::fs::remove_dir_all(folder).unwrap();
    }
}

/// COV-071 (HRLHLHPDFC03, docs/using/program-names.md, "SET TO ENTRY of a routine of the run-time system"): the CALL of the pointer ends the run and takes no
/// phrase. It is counted, what is behind it is not, and the file is written although the run stops.
#[test]
fn a_call_which_ends_the_run_is_counted_hrlhlhpdfc03() {
    let program = "IDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 P PROCEDURE-POINTER.\nPROCEDURE DIVISION.\nMAIN.\n    SET P TO ENTRY \"MQCONN\"\n    DISPLAY \"a\"\n\
        \x20   CALL P ON EXCEPTION DISPLAY \"none\" END-DISPLAY NOT ON EXCEPTION DISPLAY \"called\" END-CALL\n    DISPLAY \"b\"\n    STOP RUN.\n";
    let folder = folder_with("pointer", &[("m.cbl", program)]);
    let counted = counted_with_graph(&folder, FREE_MF, &["m.cbl"]);
    assert_eq!((counted.status, counted.out.as_str()), (Some(3), "a\n"), "{}", counted.told);
    assert_eq!(counted.told.matches("\"MQCONN\", a routine of the run-time system, which no pointer can call in Cobaltite").count(), 2, "the warning and the end: {}", counted.told);
    assert_eq!((1..=7).map(|i| counted.of(&format!("statement:M//MAIN#{i}"))).collect::<Vec<_>>(), [1, 1, 1, 0, 0, 0, 0]);
    assert_eq!(counted.branches(), [("exception".to_string(), 0), ("not-exception".to_string(), 0)]);
    std::fs::remove_dir_all(&folder).unwrap();
}

/// COV-072 (HRLHLHPDF40K, HRLHLHPDF40R): SEARCH ALL in a table which redefines its values, with a condition-name in it, is counted; a VALUE there is refused with
/// coverage as without, and no file is written.
#[test]
fn search_all_in_a_redefinition_hrlhlhpdf40r() {
    let program = |value: &str| format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. CITIES.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 NAMES.\n 05 FILLER PIC X(7) VALUE \"LISBON\".\n 05 FILLER PIC X(7) VALUE \"MADRID\".\n 05 FILLER PIC X(7) VALUE \"ROME\".\n\
        01 CITY-TABLE REDEFINES NAMES.\n 05 CITY PIC X(7) OCCURS 3 ASCENDING KEY IS CITY INDEXED BY I{value}.\n  88 IS-MADRID VALUE \"MADRID\".\nPROCEDURE DIVISION.\nMAIN.\n\
        \x20   SEARCH ALL CITY WHEN IS-MADRID(I) DISPLAY \"found\" END-SEARCH\n    SEARCH ALL CITY AT END DISPLAY \"not found\" WHEN CITY(I) = \"PARIS\" DISPLAY \"paris\" END-SEARCH\n    STOP RUN.\n");
    let folder = folder_with("redefinition", &[("c.cbl", &program(""))]);
    let counted = counted_with_graph(&folder, FREE_MF, &["c.cbl"]);
    assert_eq!((counted.status, counted.out.as_str()), (Some(0), "found\nnot found\n"), "{}", counted.told);
    assert_eq!((1..=6).map(|i| counted.of(&format!("statement:CITIES//MAIN#{i}"))).collect::<Vec<_>>(), [1, 1, 1, 1, 0, 1]);
    std::fs::write(folder.join("c.cbl"), program(" VALUE \"ROME\"")).unwrap();
    std::fs::remove_file(folder.join("run.json")).unwrap();
    let refused = |more: &[&str]| {
        let o = Command::new(env!("CARGO_BIN_EXE_cobaltite")).current_dir(&folder).args(["run", "--project", "."]).args(more).arg("c.cbl").output().unwrap();
        (o.status.code(), String::from_utf8_lossy(&o.stdout).into_owned(), String::from_utf8_lossy(&o.stderr).into_owned())
    };
    let without = refused(&[]);
    assert_eq!(refused(&["--coverage=run.json"]), without);
    // `compile`, with coverage and without, and `check` tell the same, and make nothing.
    for words in [&["compile", "--project", ".", "-o", "refused"][..], &["compile", "--project", ".", "--coverage", "-o", "refused"], &["check", "--project", "."]] {
        let o = Command::new(env!("CARGO_BIN_EXE_cobaltite")).current_dir(&folder).args(words).arg("c.cbl").output().unwrap();
        let said = format!("{}{}", String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr));
        assert!(!o.status.success() && said.contains("CITY cannot have VALUE, as CITY-TABLE, which it is in, redefines NAMES") && !folder.join("refused").exists(), "{words:?}: {said}");
    }
    assert!(without.0 == Some(1) && without.1.is_empty() && without.2.contains("CITY cannot have VALUE, as CITY-TABLE, which it is in, redefines NAMES (HRLHLHPDF40K, HRLHLHPDF40R)"), "{without:?}");
    assert!(!folder.join("run.json").exists());
    std::fs::remove_dir_all(&folder).unwrap();
}

/// COV-073, COV-079 (HRLHLHPDF40F): with ODOSLIDE the table which SEARCH ALL looks through moves with the count before it: its keys are 3, 5, 7 with two occurrences there and
/// 1, 3, 5 with one. Without the directive they are the bytes 5 to 7, 5, 7, 9, each time.
#[test]
fn search_all_in_a_table_which_moves_hrlhlhpdf40f() {
    let program = "IDENTIFICATION DIVISION.\nPROGRAM-ID. S.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 G.\n 05 N PIC 9.\n 05 A PIC X OCCURS 1 TO 3 DEPENDING ON N.\n 05 T OCCURS 3 ASCENDING KEY IS K INDEXED BY I.\n  10 K PIC X.\n\
        PROCEDURE DIVISION.\nMAIN.\n    MOVE \"2113579\" TO G.\n    PERFORM LOOK.\n    MOVE 1 TO N.\n    PERFORM LOOK.\n    STOP RUN.\n\
        LOOK.\n    SEARCH ALL T AT END DISPLAY \"no 7\" WHEN K(I) = \"7\" DISPLAY \"7\" END-SEARCH.\n    SEARCH ALL T AT END DISPLAY \"no 1\" WHEN K(I) = \"1\" DISPLAY \"1\" END-SEARCH.\n";
    // The same with the group named, beside another record with these names.
    let qualified = program
        .replace("DEPENDING ON N.", "DEPENDING ON N OF G.")
        .replace("MOVE 1 TO N.", "MOVE 1 TO N OF G.")
        .replace("SEARCH ALL T ", "SEARCH ALL T OF G ")
        .replace("K(I)", "K OF T OF G(I)")
        .replace("01 G.", "01 H.\n 05 N PIC 9 VALUE 3.\n 05 T OCCURS 3.\n  10 K PIC X VALUE \"1\".\n01 G.");
    for program in [program, &qualified] {
        let slide = format!("$SET ODOSLIDE\n{program}");
        for (source, shown, counts) in [(slide.as_str(), "7\nno 1\nno 7\n1\n", [2, 1, 1, 2, 1, 1]), (program, "7\nno 1\n7\nno 1\n", [2, 0, 2, 2, 2, 0])] {
            let folder = folder_with("slide", &[("s.cbl", source)]);
            let counted = counted_with_graph(&folder, FREE_MF, &["s.cbl"]);
            assert_eq!((counted.status, counted.out.as_str()), (Some(0), shown), "{}", counted.told);
            let o = Command::new(env!("CARGO_BIN_EXE_cobaltite")).current_dir(&folder).args(["check", "--project", ".", "s.cbl"]).output().unwrap();
            assert!(o.status.success() && !String::from_utf8_lossy(&o.stdout).contains("problem:") && !String::from_utf8_lossy(&o.stderr).contains("problem:"), "{o:?}");
            assert_eq!((1..=6).map(|i| counted.of(&format!("statement:S//LOOK#{i}"))).collect::<Vec<_>>(), counts, "{shown}");
            std::fs::remove_dir_all(&folder).unwrap();
        }
    }
}

/// COV-074 (docs/using/input/README.md, "An I/O area which is filled in part"): a CALL of DL/I whose bytes are there is counted as one which ends the run for want of
/// one byte; nothing behind that is counted. The record has 9 bytes with a value: LL 9 needs them, LL 10 one more.
#[test]
fn calls_of_dli_are_counted() {
    let program = "IDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL. SELECT F1 ASSIGN TO F1.\nDATA DIVISION.\nFILE SECTION.\nFD F1 RECORDING MODE V RECORD VARYING FROM 1 TO 40 DEPENDING ON L.\n\
        01 A. 05 LL PIC S9(4) COMP. 05 ZZ PIC XX. 05 TXT PIC X(36).\nWORKING-STORAGE SECTION.\n01 L PIC 9(4) COMP. 01 ISR PIC X(4) VALUE 'ISRT'.\nLINKAGE SECTION.\n01 ALTPCB PIC X(12).\nPROCEDURE DIVISION USING ALTPCB.\n\
        FILL.\n    OPEN OUTPUT F1 MOVE 9 TO L LL MOVE LOW-VALUES TO ZZ MOVE 'HELLO' TO TXT WRITE A CLOSE F1 OPEN INPUT F1.\n    READ F1 NOT AT END DISPLAY 'read' AT END DISPLAY 'empty' END-READ.\n\
        DELIVER.\n    CALL 'CBLTDLI' USING ISR ALTPCB A\n    DISPLAY 'sent'\n    MOVE 10 TO LL\n    CALL 'CBLTDLI' USING ISR ALTPCB A\n    DISPLAY 'never'\n    GOBACK.\n";
    let input = "format = 1\nfiles = { F1 = \"a.dat\" }\n[ims]\n[[ims.pcbs]]\ntype = \"alternate\"\nname = \"ALT\"\ndestination = \"PRINTER1\"\n";
    let folder = folder_with("dli", &[("m.cbl", program), ("in.toml", input)]);
    let counted = counted_with_graph(&folder, "format = \"free\"\ndialect = \"ibm\"", &["m.cbl"]);
    assert_eq!((counted.status, counted.out.as_str()), (Some(3), "read\nsent\n"), "{}", counted.told);
    assert!(counted.told.contains("A is used, but READ left it undefined"), "{}", counted.told);
    assert_eq!((1..=6).map(|i| counted.of(&format!("statement:M//DELIVER#{i}"))).collect::<Vec<_>>(), [1, 1, 1, 1, 0, 0]);
    // NOT AT END stands first.
    assert_eq!((9..=10).map(|i| counted.of(&format!("statement:M//FILL#{i}"))).collect::<Vec<_>>(), [1, 0]);
    std::fs::remove_dir_all(&folder).unwrap();
}

/// COV-075 (docs/using/formatter.md, "What it guarantees"; HRCDRHCDIRCE; cobc 3.2, measured): a source with tabs, in literals too, shows and counts the same after `format`,
/// with the same ids, although its lines and columns are others. The key of SEARCH ALL has the spaces which its tab stands for.
#[test]
fn a_source_with_tabs_counts_the_same_after_format_hrcdrhcdirce() {
    let program = "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. S.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n       01 NAMES.\n\
        \t  05 FILLER PIC X(9) VALUE \"LIS\tA\".\n\t  05 FILLER PIC X(9) VALUE \"MAD\tB\".\n       01 CITIES REDEFINES NAMES.\n          05 CITY PIC X(9) OCCURS 2 ASCENDING KEY IS CITY INDEXED BY I.\n\
        \x20      PROCEDURE DIVISION.\n       MAIN.\n\t   SEARCH ALL CITY\tAT END   DISPLAY \"none\"\n\t   WHEN CITY(I) =          \"MAD\tB\" DISPLAY   \"found\" END-SEARCH.\n\
        \t   IF CITY(1) = \"LIS A\" DISPLAY\t\"one\"\n\t   ELSE   DISPLAY \"other\" END-IF.\n           STOP RUN.\n";
    for dialect in ["gc", "mf"] {
        let folder = folder_with("tabs", &[("s.cbl", program)]);
        let settings = format!("format = \"fixed\"\ndialect = \"{dialect}\"");
        let before = counted_with_graph(&folder, &settings, &["s.cbl"]);
        assert_eq!((before.status, before.out.as_str()), (Some(0), "found\none\n"), "{dialect}: {}", before.told);
        let o = Command::new(env!("CARGO_BIN_EXE_cobaltite")).current_dir(&folder).args(["format", "--dialect", dialect, "s.cbl"]).output().unwrap();
        assert!(o.status.success() && String::from_utf8_lossy(&o.stderr).contains("on line 6, 7, 13;"), "{o:?}");
        assert!(!std::fs::read_to_string(folder.join("s.cbl")).unwrap().contains('\t'));
        let after = counted_with_graph(&folder, &settings, &["s.cbl"]);
        assert_eq!((after.status, &after.out), (before.status, &before.out));
        let ids = |c: &Counted| c.programs[0]["statements"].as_array().unwrap().iter().map(|s| (s["id"].clone(), s["kind"].clone(), s["count"].clone())).collect::<Vec<_>>();
        assert_eq!(ids(&after), ids(&before), "{dialect}");
        assert_eq!((1..=7).map(|i| after.of(&format!("statement:S//MAIN#{i}"))).collect::<Vec<_>>(), [1, 0, 1, 1, 1, 0, 1], "{dialect}");
        std::fs::remove_dir_all(&folder).unwrap();
    }
}

/// COV-078 (GUID-5F718DAC, GUID-7241BE36): a section used as a function is counted each time, under the id of the graph; one which nothing uses has 0, and `lint` tells only of that.
#[test]
fn a_section_used_as_a_function_is_counted_guid_7241be36() {
    let folder = folder_with("function", &[("f.cbl", "IDENTIFICATION DIVISION.\nPROGRAM-ID. F.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 X PIC 9(4).\nPROCEDURE DIVISION.\nM1 SECTION.\n    COMPUTE X = S1(3)\n    COMPUTE X = S1(X) + 1\n    DISPLAY X\n    STOP RUN.\nS1 SECTION (N AS BINARY-LONG) RETURNING R AS BINARY-LONG.\n    COMPUTE R = N.\nNEVER SECTION.\n    DISPLAY \"never\".\n")]);
    let counted = counted_with_graph(&folder, FREE_MF, &["f.cbl"]);
    assert_eq!((counted.status, counted.out.as_str()), (Some(0), "0004\n"), "{}", counted.told);
    let of = |section: &str, n: usize| (1..=n).map(|i| counted.of(&format!("statement:F/{section}/#{i}"))).collect::<Vec<_>>();
    assert_eq!((of("M1", 4), of("S1", 1), of("NEVER", 1)), (vec![1; 4], vec![2], vec![0]));
    let o = Command::new(env!("CARGO_BIN_EXE_cobaltite")).current_dir(&folder).args(["lint", "--format", "free", "--dialect", "MF", "f.cbl"]).output().unwrap();
    let said = format!("{}{}", String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr));
    assert!(said.contains("section NEVER is never executed [FLW001]") && said.matches("[FLW001]").count() == 1, "{said}");
    std::fs::remove_dir_all(&folder).unwrap();
}

/// COV-076 (docs/using/other-results.md, "More than 30 digits on the way"; Language Reference 6.5, p. 347): DIVIDE with REMAINDER whose quotient has 35 digits, in the WHEN of a
/// SEARCH ALL and with the NOT phrase first: NOT ON SIZE ERROR is executed, with the warning, in the run, compiled and in Java, and `coverage jacoco` tells the same.
#[test]
fn a_long_quotient_is_counted_alike_language_reference_p_347() {
    let program = "IDENTIFICATION DIVISION.\nPROGRAM-ID. QUOT.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 A PIC 9(18) VALUE 100000000000000000.\n01 B PIC V9(17) VALUE .00000000000000001.\n01 Q PIC 9(18).\n01 R PIC 9(18).\n\
        01 V VALUE \"123\".\n 02 E PIC 9 OCCURS 3 ASCENDING KEY IS E INDEXED BY I.\nPROCEDURE DIVISION.\nMAIN.\n    SEARCH ALL E AT END DISPLAY \"NONE\"\n        WHEN E(I) = 2\n            DIVIDE A BY B GIVING Q REMAINDER R\n\
        \x20               NOT ON SIZE ERROR DISPLAY Q\n                ON SIZE ERROR DISPLAY \"TOO LARGE\"\n            END-DIVIDE\n    END-SEARCH\n\
        \x20   IF A / 999999999999999999 > B\n        DISPLAY \"ASKED\"\n    END-IF\n    GOBACK.\n";
    let folder = folder_with("quot", &[("quot.cbl", program)]);
    let counted = counted_with_graph(&folder, "format = \"free\"\ndialect = \"ibm\"", &["quot.cbl"]);
    std::fs::remove_dir_all(&folder).unwrap();
    assert_eq!((counted.status, counted.out.as_str()), (Some(0), "000000000000000000\nASKED\n"), "{}", counted.told);
    assert_eq!(counted.told.matches("an intermediate result has more than 30 digits: its first digits are cut off").count(), 1, "{}", counted.told);
    assert_eq!((1..=8).map(|i| counted.of(&format!("statement:QUOT//MAIN#{i}"))).collect::<Vec<_>>(), [1, 0, 1, 1, 0, 1, 1, 1]);
    assert_eq!(counted.branches()[..2], [("size-error".to_string(), 0), ("not-size-error".to_string(), 1)]);
    let Some((interpreted, translated, _)) = counted_by_both("quot", program, &[], &["--dialect", "IBM"]) else { return };
    known_is_right(&interpreted, &translated, &["statement:QUOT//MAIN#3", "statement:QUOT//MAIN#4", "statement:QUOT//MAIN#5"]);
}

/// What `coverage jacoco` tells of a statement is what the run counted, as 1 and 0, and it tells of `needed`.
fn known_is_right(interpreted: &Value, translated: &Value, needed: &[&str]) {
    let of = |v: &Value| -> std::collections::BTreeMap<String, u64> {
        let all = v["programs"].as_array().unwrap().iter().flat_map(|p| p["statements"].as_array().unwrap());
        all.map(|s| (s["id"].as_str().unwrap().to_string(), s["count"].as_u64().unwrap().min(1))).collect()
    };
    let (all, known) = (of(interpreted), of(translated));
    assert!(known.iter().all(|(id, n)| all.get(id) == Some(n)), "{known:?}\n{all:?}");
    assert!(needed.iter().all(|id| known.contains_key(*id)), "{known:?}");
}

/// COV-077 (docs/using/source-units.md, HRLHLHCOMP02): AT END of a SEARCH ALL comes from a copybook which is only that part of the statement: it is numbered as if it stood there, before
/// WHEN, and has its place in the copybook. The second copy, in another paragraph, is executed and counted (COV-023 has two copies of one statement).
#[test]
fn a_phrase_from_a_copybook_is_counted_in_its_place_hrlhlhcomp02() {
    let program = |second: &str| format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. S.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 V VALUE \"123\".\n 02 E PIC 9 OCCURS 3 ASCENDING KEY IS E INDEXED BY I.\nPROCEDURE DIVISION.\nONE.\n\
        \x20   SEARCH ALL E\n        COPY {second}.\n        WHEN E(I) = 2 DISPLAY \"two\" END-SEARCH.\nTWO.\n    SEARCH ALL E\n        COPY ATEND.\n        WHEN E(I) = 9 DISPLAY \"nine\" END-SEARCH.\n    DISPLAY \"end\".\n    STOP RUN.\n");
    let folder = folder_with("phrase", &[("s.cbl", &program("OTHER")), ("ATEND.cpy", "AT END DISPLAY \"none\"\n"), ("OTHER.cpy", "AT END DISPLAY \"nothing\"\n")]);
    let counted = counted_with_graph(&folder, &format!("{FREE_MF}\n[copybooks]\npaths = [\".\"]"), &["s.cbl"]);
    std::fs::remove_dir_all(&folder).unwrap();
    assert_eq!((counted.status, counted.out.as_str()), (Some(0), "two\nnone\nend\n"), "{}", counted.told);
    let of = |paragraph: &str, n: usize| (1..=n).map(|i| counted.of(&format!("statement:S//{paragraph}#{i}"))).collect::<Vec<_>>();
    assert_eq!((of("ONE", 3), of("TWO", 5)), (vec![1, 0, 1], vec![1, 1, 0, 1, 1]));
}

/// COV-024: the example of the guide, in each language, runs as it is written there.
#[test]
fn the_example_of_search_all_runs() {
    let docs = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs");
    let mut first = None;
    for (language, page) in ["execution/coverage.md", "zh/execution/coverage.md", "ja/execution/coverage.md"].into_iter().enumerate() {
        let text = std::fs::read_to_string(docs.join(page)).unwrap().replace("\r\n", "\n");
        let block = |kind: &str| text.split_once(&format!("```{kind}\n")).unwrap_or_else(|| panic!("{page}: no {kind}")).1.split_once("```").unwrap().0.to_string();
        let (program, shown) = (block("cobol"), block("console"));
        assert_eq!(first.get_or_insert_with(|| (program.clone(), shown.clone())), &(program.clone(), shown.clone()), "{page}");
        let folder = std::env::temp_dir().join(format!("cobaltite-coverage-example-{language}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::write(folder.join("cities.cbl"), &program).unwrap();
        let (command, expected) = shown.split_once('\n').unwrap();
        let words: Vec<&str> = command.strip_prefix("$ cobaltite ").unwrap().split(' ').collect();
        let out = Command::new(env!("CARGO_BIN_EXE_cobaltite")).current_dir(&folder).args(words).output().unwrap();
        assert_eq!((out.status.code(), String::from_utf8_lossy(&out.stdout).into_owned()), (Some(0), expected.to_string()), "{page}: {}", String::from_utf8_lossy(&out.stderr));
        let counts: Value = serde_json::from_str(&std::fs::read_to_string(folder.join("cobaltite-coverage.json")).unwrap()).unwrap();
        let displays = counts["programs"][0]["statements"].as_array().unwrap().iter().filter(|s| s["kind"] == "displayStatement");
        let mut displays: Vec<(u64, u64)> = displays.map(|s| (s["position"]["line"].as_u64().unwrap(), s["count"].as_u64().unwrap())).collect();
        displays.sort();
        assert_eq!(displays.iter().map(|d| d.1).collect::<Vec<_>>(), [0, 1], "{page}: AT END, WHEN");
        std::fs::remove_dir_all(&folder).unwrap();
    }
}

/// Java: `cobaltite java --classes` compiles the translated Java with javac, and each class has an
/// SMAP (JSR-45, as SourceDebugExtension) which maps its lines to COBOL lines, for JaCoCo to report
/// them in COBOL.
#[test]
fn java_classes_carry_the_cobol_lines() {
    if std::process::Command::new("javac").arg("-version").output().is_err() {
        return eprintln!("Skipped: javac is not on the PATH.");
    }
    let folder = std::env::temp_dir().join(format!("cobaltite-coverage-java-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let program = "IDENTIFICATION DIVISION.\nPROGRAM-ID. shop.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 A PIC 9 VALUE 1.\nPROCEDURE DIVISION.\nMAIN.\n    IF A = 1 DISPLAY 'one' ELSE DISPLAY 'other' END-IF\n    STOP RUN.\n";
    std::fs::write(folder.join("shop.cbl"), program).unwrap();
    let bin = env!("CARGO_BIN_EXE_cobaltite");
    let out = Command::new(bin).current_dir(&folder).args(["java", "--free-format", "--classes", "-o", "classes", "shop.cbl"]).output().unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    let mut smap_class = None;
    for e in std::fs::read_dir(folder.join("classes")).unwrap().flatten() {
        let bytes = std::fs::read(e.path()).unwrap();
        if bytes.windows(20).any(|w| w == b"SourceDebugExtension") {
            smap_class = Some((e.file_name().to_string_lossy().into_owned(), bytes));
        }
    }
    let (name, bytes) = smap_class.expect("a class with a SourceDebugExtension");
    let text = String::from_utf8_lossy(&bytes);
    assert!(text.contains("SMAP\n") && text.contains("*S COBOL") && text.contains("+ 1 shop.cbl"), "{name} has no SMAP of COBOL");
    // The line of the IF, 8, is the input of JSR-45 and lines of Java are its output; the vendor
    // section has the places of the statements, with their columns.
    let smap = cobaltite_java::smap::read(&bytes).expect("the SMAP is read back");
    assert!(smap.lines().any(|l| l.starts_with("8#1:")), "{smap}");
    let (java, places) = cobaltite_java::smap::places(&smap).expect("the places of the vendor section");
    assert_eq!(java, name.replace(".class", ".java"));
    assert!(places.iter().any(|(_, p)| p == "shop.cbl:8:5"), "{smap}");
    // The JVM reads the class as it is: running it without a main says that.
    let ran = Command::new("java").arg("-XX:-UsePerfData").current_dir(&folder).args(["-Xss64m", "-cp", "classes", name.trim_end_matches(".class")]).output().unwrap();
    let err = String::from_utf8_lossy(&ran.stderr);
    assert!(err.contains("Main method not found") || ran.status.success(), "{err}");
    let _ = std::fs::remove_dir_all(&folder);
}

/// The folder with `jacocoagent.jar` and `jacococli.jar`: `JACOCO_LIB`, or `~/jacoco/lib`.
fn jacoco() -> Option<std::path::PathBuf> {
    let home = std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE"));
    let lib = std::env::var_os("JACOCO_LIB").map(std::path::PathBuf::from).or_else(|| home.map(|h| std::path::Path::new(&h).join("jacoco/lib")))?;
    (lib.join("jacocoagent.jar").is_file() && lib.join("jacococli.jar").is_file()).then_some(lib)
}

/// `cobaltite coverage jacoco`: the program translated to Java and run with the agent of JaCoCo, whose
/// XML report is mapped back to the COBOL through the SMAP of the classes, gives the same statements,
/// procedures and branches executed and not executed as `run --coverage`, as 1 and 0.
#[test]
fn jacoco_report_maps_to_the_cobol() {
    let (Some(lib), Ok(_)) = (jacoco(), Command::new("javac").arg("-version").output()) else {
        return eprintln!("Skipped: javac, or JaCoCo in JACOCO_LIB or ~/jacoco/lib, is not there.");
    };
    let folder = std::env::temp_dir().join(format!("cobaltite-coverage-jacoco-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).unwrap();
    let program = "IDENTIFICATION DIVISION.\nPROGRAM-ID. shop.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n\
                   01 A PIC 9 VALUE 1.\n01 N PIC 9 VALUE 0.\nPROCEDURE DIVISION.\nMAIN.\n\
                   \x20   IF A = 1 DISPLAY 'one' ELSE DISPLAY 'other' END-IF\n\
                   \x20   EVALUATE A\n        WHEN 1 DISPLAY 'first'\n        WHEN 2 DISPLAY 'second'\n        WHEN OTHER CONTINUE\n    END-EVALUATE\n\
                   \x20   PERFORM COUNTING UNTIL N = 3\n\
                   \x20   IF N > 5\n        DISPLAY 'many'\n    END-IF\n\
                   \x20   PERFORM LOOPING\n\
                   \x20   STOP RUN.\nCOUNTING.\n    ADD 1 TO N.\nNEVER.\n    DISPLAY 'never'.\n\
                   LOOPING.\n    PERFORM VARYING N FROM 1 BY 1 UNTIL N > 2\n        DISPLAY 'tick'\n    END-PERFORM.\n";
    std::fs::write(folder.join("shop.cbl"), program).unwrap();
    let bin = env!("CARGO_BIN_EXE_cobaltite");
    let run = |args: &[&str]| {
        let out = Command::new(bin).current_dir(&folder).args(args).output().unwrap();
        assert!(out.status.success(), "{args:?}: {}", String::from_utf8_lossy(&out.stderr));
        String::from_utf8_lossy(&out.stdout).into_owned()
    };
    let shown = run(&["run", "--free-format", "--coverage=run.json", "shop.cbl"]);
    run(&["java", "--free-format", "--classes", "-o", "classes", "shop.cbl"]);
    let agent = format!("-javaagent:{}=destfile=jacoco.exec", lib.join("jacocoagent.jar").display());
    let java = Command::new("java").arg("-XX:-UsePerfData").current_dir(&folder).args([agent.as_str(), "-Dcobaltite.record=left.txt", "-Xss64m", "-cp", "classes", "Shop"]).output().unwrap();
    assert_eq!(String::from_utf8_lossy(&java.stdout), shown, "{}", String::from_utf8_lossy(&java.stderr));
    let cli = lib.join("jacococli.jar");
    let report = Command::new("java").arg("-XX:-UsePerfData").current_dir(&folder).arg("-jar").arg(&cli).args(["report", "jacoco.exec", "--classfiles", "classes", "--xml", "jacoco.xml"]).output().unwrap();
    assert!(report.status.success(), "{}", String::from_utf8_lossy(&report.stderr));
    run(&["coverage", "jacoco", "jacoco.xml", "classes", "--record", "left.txt", "-o", "java.json", "--free-format", "shop.cbl"]);
    let read = |name: &str| -> Value { serde_json::from_str(&std::fs::read_to_string(folder.join(name)).unwrap()).unwrap() };
    let (interpreted, translated) = (read("run.json"), read("java.json"));
    let java_source = std::fs::read_to_string(folder.join("classes/Shop.java")).unwrap();
    let branches_xml = std::fs::read_to_string(folder.join("jacoco.xml")).unwrap();
    let _ = std::fs::remove_dir_all(&folder);
    let (i, t) = (&interpreted["programs"][0], &translated["programs"][0]);
    assert_eq!(i["id"], t["id"]);
    assert_eq!(i["hash"], t["hash"]);
    // Each entry as 1 or 0, by its id, or its statement and case.
    let entries = |p: &Value, list: &str| -> Vec<(String, u64)> {
        p[list].as_array().unwrap().iter().map(|e| {
            let id = e.get("id").map_or_else(|| format!("{} {}", e["statement"].as_str().unwrap(), e["case"].as_str().unwrap()), |v| v.as_str().unwrap().to_string());
            (id, e["count"].as_u64().unwrap().min(1))
        }).collect()
    };
    assert_eq!(entries(t, "procedures"), entries(i, "procedures"));
    // Each statement with Java code of its own is there, as in the interpreter. Those without, here
    // the CONTINUE of WHEN OTHER, the STOP RUN at the end of the method and the EVALUATE, whose WHEN tells of it, are not known,
    // or by their phrases.
    let has_code = |id: &str| {
        let s = i["statements"].as_array().unwrap().iter().find(|s| s["id"] == id).unwrap();
        java_source.contains(&format!("{}:{}:{}\\n", s["position"]["file"].as_str().unwrap(), s["position"]["line"], s["position"]["column"]))
    };
    let (known, all) = (entries(t, "statements"), entries(i, "statements"));
    assert!(known.iter().all(|k| all.contains(k)), "{known:?}\n{all:?}");
    let missing: Vec<_> = all.iter().filter(|a| !known.iter().any(|k| k.0 == a.0)).collect();
    assert!(missing.iter().all(|(id, _)| !has_code(id)), "{missing:?}\n{java_source}");
    assert_eq!(missing.len(), 2, "{missing:?}");
    // The branches which an edge of its own has to tell, as the false of an IF without ELSE, may not
    // be known; those which are known are as those of the interpreter.
    let (known, all) = (entries(t, "branches"), entries(i, "branches"));
    assert!(known.iter().all(|k| all.contains(k)), "{known:?}\n{all:?}\n{branches_xml}");
    assert!(known.iter().any(|(id, n)| id.ends_with(" true") && *n == 1), "{known:?}");
    assert!(known.iter().any(|(_, n)| *n == 0), "{known:?}");
    assert!(t["decisions"].as_array().unwrap().is_empty());
}

/// What the interpreter counts of a program, what `coverage jacoco` tells of its Java translation, and that; none without JaCoCo.
fn counted_by_both(name: &str, program: &str, files: &[(&str, &str)], options: &[&str]) -> Option<(Value, Value, String)> {
    let (Some(lib), Ok(_)) = (jacoco(), Command::new("javac").arg("-version").output()) else {
        eprintln!("Skipped: javac, or JaCoCo in JACOCO_LIB or ~/jacoco/lib, is not there.");
        return None;
    };
    let folder = std::env::temp_dir().join(format!("cobaltite-coverage-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).unwrap();
    let source = &format!("{name}.cbl");
    std::fs::write(folder.join(source), program).unwrap();
    files.iter().for_each(|(name, text)| std::fs::write(folder.join(name), text).unwrap());
    let run = |args: &[&str]| {
        let out = Command::new(env!("CARGO_BIN_EXE_cobaltite")).current_dir(&folder).args(args).output().unwrap();
        assert!(out.status.success(), "{args:?}: {}", String::from_utf8_lossy(&out.stderr));
        String::from_utf8_lossy(&out.stdout).into_owned()
    };
    let shown = run(&[&["run"], options, &["--free-format", "--preprocess", "-I", ".", "--coverage=run.json", source]].concat());
    run(&[&["java"], options, &["--free-format", "--preprocess", "-I", ".", "--classes", "-o", "classes", source]].concat());
    let class = format!("{}{}", name[..1].to_uppercase(), &name[1..]);
    let agent = format!("-javaagent:{}=destfile=jacoco.exec", lib.join("jacocoagent.jar").display());
    let java = Command::new("java").arg("-XX:-UsePerfData").current_dir(&folder).args([agent.as_str(), "-Dcobaltite.record=left.txt", "-Xss64m", "-cp", "classes", &class]).output().unwrap();
    assert_eq!(String::from_utf8_lossy(&java.stdout), shown, "{}", String::from_utf8_lossy(&java.stderr));
    // The translation tells what the run tells of the calculation, as often.
    let ran = Command::new(env!("CARGO_BIN_EXE_cobaltite")).current_dir(&folder).arg("run").args(options).args(["--free-format", "--preprocess", "-I", ".", source]).output().unwrap();
    let cut = |o: &std::process::Output| String::from_utf8_lossy(&o.stderr).matches("an intermediate result has more than").count();
    assert_eq!(cut(&java), cut(&ran), "{}", String::from_utf8_lossy(&java.stderr));
    let report = ["report", "jacoco.exec", "--classfiles", "classes", "--xml", "jacoco.xml"];
    let report = Command::new("java").arg("-XX:-UsePerfData").current_dir(&folder).arg("-jar").arg(lib.join("jacococli.jar")).args(report).output().unwrap();
    assert!(report.status.success(), "{}", String::from_utf8_lossy(&report.stderr));
    run(&[&["coverage", "jacoco", "jacoco.xml", "classes", "--record", "left.txt", "-o", "java.json"], options, &["--free-format", "--preprocess", "-I", ".", source]].concat());
    let read = |name: &str| -> Value { serde_json::from_str(&std::fs::read_to_string(folder.join(name)).unwrap()).unwrap() };
    let out = (read("run.json"), read("java.json"), std::fs::read_to_string(folder.join(format!("classes/{class}.java"))).unwrap());
    let _ = std::fs::remove_dir_all(&folder);
    Some(out)
}

/// A place names a line of a copybook and not which copy of it: what a phrase tells of its statement is never what is true of another copy.
#[test]
fn jacoco_report_tells_nothing_false_of_loops_in_copybooks() {
    let after = |paragraph: &str, book: &str| format!("{paragraph}.\n    PERFORM WITH TEST AFTER\n        UNTIL N > 9\n        COPY {book}.\n    END-PERFORM.\n");
    let program = "IDENTIFICATION DIVISION.\nPROGRAM-ID. copies.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 N PIC 99 VALUE 1.\nPROCEDURE DIVISION.\nMAIN.\n\
                   \x20   PERFORM LEAVES-LOOP\n    PERFORM SHARES\n    PERFORM COPIED\n    PERFORM SECOND-RUNS\n    CALL 'COPIESB'\n    PERFORM ENDS\n    STOP RUN.\n"
        .to_string()
        + &after("LEAVES-LOOP", "LEAVES")
        + &after("SHARES", "SHARED")
        + &after("NEVER-SHARES", "SHARED")
        + &after("NEVER-LEAVES", "LEAVES2")
        + "COPIED.\n    MOVE 0 TO N.\n    COPY LOOP.\n    COPY LOOP2.\nNEVER-COPIED.\n    COPY LOOP.\n"
        + &after("NEVER-FIRST", "SHARED2")
        + &after("SECOND-RUNS", "SHARED2")
        + &after("ENDS", "ENDS")
        + "END PROGRAM copies.\nIDENTIFICATION DIVISION.\nPROGRAM-ID. copiesb.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 N PIC 99 VALUE 1.\nPROCEDURE DIVISION.\nMAIN.\n    GOBACK.\n"
        + &after("NEVER-IN-B", "SHARED")
        + "NEVER-COPIED-IN-B.\n    COPY LOOP2.\nEND PROGRAM copiesb.\n";
    let books = [
        ("LEAVES.cpy", "IF N > 0 EXIT PERFORM END-IF\n"),
        ("LEAVES2.cpy", "IF N > 0 EXIT PERFORM END-IF\n"),
        ("SHARED.cpy", "IF N > 0 EXIT PERFORM END-IF\n"),
        ("SHARED2.cpy", "IF N > 0 EXIT PERFORM END-IF\n"),
        ("LOOP2.cpy", "PERFORM\n    UNTIL N > 3\n    ADD 1 TO N\nEND-PERFORM.\n"),
        ("LOOP.cpy", "PERFORM\n    UNTIL N > 1\n    ADD 1 TO N\nEND-PERFORM.\n"),
        ("ENDS.cpy", "IF N > 0 GOBACK END-IF\n"),
    ];
    let Some((interpreted, translated, java)) = counted_by_both("copies", &program, &books, &[]) else { return };
    // The loops by their paragraph.
    let loops = |v: &Value| -> Vec<(String, bool)> {
        let all = v["programs"].as_array().unwrap().iter().flat_map(|p| p["statements"].as_array().unwrap());
        let of_loop = all.filter(|s| s["kind"] == "performStatement" && !s["id"].as_str().unwrap().contains("/MAIN#"));
        of_loop.map(|s| (s["id"].as_str().unwrap().rsplit('/').next().unwrap().split('#').next().unwrap().to_string(), s["count"] != 0)).collect()
    };
    let (ours, theirs) = (loops(&interpreted), loops(&translated));
    // The copies of LOOP in one program are one statement.
    let all = [
        ("LEAVES-LOOP", true), ("SHARES", true), ("NEVER-SHARES", false), ("NEVER-LEAVES", false), ("COPIED", true), ("COPIED", true),
        ("NEVER-FIRST", false), ("SECOND-RUNS", true), ("ENDS", true), ("NEVER-IN-B", false), ("NEVER-COPIED-IN-B", false),
    ];
    assert_eq!(ours, all.map(|(p, is)| (p.to_string(), is)));
    // Not known are those with a copybook in them which another loop has too, those of which nothing tells that they were not executed, and
    // LOOP2, which both programs have.
    assert_eq!(theirs, [("LEAVES-LOOP", true), ("COPIED", true), ("ENDS", true)].map(|(p, is)| (p.to_string(), is)), "{java}");
}

/// The phrases which have a place of their own in Java, as in the messages of errors: UNTIL, VARYING and AFTER, WHEN, and a file of SORT. Each
/// statement is known, also one whose only Java code is that of a phrase: as the interpreter counts it, executed or not.
#[test]
fn jacoco_report_maps_phrases_to_their_statements() {
    // The statement begins with this, in a paragraph of its own. SEARCH ALL is not among them.
    let kinds = [
        ("performStatement", "PERFORM\n        UNTIL N > 1\n        ADD 1 TO N\n    END-PERFORM"),
        ("performStatement", "PERFORM ADDS\n        UNTIL N > 3"),
        ("performStatement", "PERFORM WITH TEST AFTER\n        UNTIL N > 4\n        ADD 1 TO N\n    END-PERFORM"),
        // Its test is left out.
        ("performStatement", "PERFORM WITH TEST AFTER\n        UNTIL N > 9\n        IF N > 0 EXIT PERFORM END-IF\n    END-PERFORM"),
        ("performStatement", "PERFORM\n        VARYING I FROM 1 BY 1 UNTIL I > 2\n        AFTER J FROM 1 BY 1 UNTIL J > 2\n        ADD 1 TO N\n    END-PERFORM"),
        ("performStatement", "PERFORM WITH TEST AFTER\n        VARYING I FROM 1 BY 1 UNTIL I = 2\n        ADD 1 TO N\n    END-PERFORM"),
        ("searchStatement", "SET IX TO 1\n    SEARCH TE\n        AT END DISPLAY 'none'\n        WHEN E (IX) = 7 DISPLAY 'seven'\n        WHEN E(IX) = 2 DISPLAY 'two'\n    END-SEARCH"),
        ("evaluateStatement", "EVALUATE TRUE\n        WHEN N = 0 DISPLAY 'zero'\n        WHEN I = 9 OR N > 2 DISPLAY 'more'\n        WHEN OTHER DISPLAY 'other'\n    END-EVALUATE"),
        ("sortStatement", "SORT W ON ASCENDING KEY WR\n        USING F\n        GIVING G"),
    ];
    let mut program = "IDENTIFICATION DIVISION.\nPROGRAM-ID. phrases.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n\
                       \x20   SELECT F ASSIGN TO 'f.txt' ORGANIZATION LINE SEQUENTIAL.\n\x20   SELECT G ASSIGN TO 'g.txt' ORGANIZATION LINE SEQUENTIAL.\n\x20   SELECT W ASSIGN TO 'w.txt'.\n\
                       DATA DIVISION.\nFILE SECTION.\nFD F.\n01 FR PIC X(3).\nFD G.\n01 GR PIC X(3).\nSD W.\n01 WR PIC X(3).\nWORKING-STORAGE SECTION.\n\
                       01 N PIC 99 VALUE 0.\n01 I PIC 9 VALUE 0.\n01 J PIC 9 VALUE 0.\n01 T VALUE '1234'.\n 02 TE OCCURS 4 ASCENDING KEY IS E INDEXED BY IX.\n  03 E PIC 9.\nPROCEDURE DIVISION.\nMAIN.\n"
        .to_string();
    (0..kinds.len()).for_each(|n| program += &format!("    PERFORM DONE-{n}\n"));
    program += "    STOP RUN.\nADDS.\n    ADD 1 TO N.\n";
    for of in ["DONE", "NEVER"] {
        kinds.iter().enumerate().for_each(|(n, (_, statement))| program += &format!("{of}-{n}.\n    {statement}.\n"));
    }
    let Some((interpreted, translated, java_source)) = counted_by_both("phrases", &program, &[("f.txt", "bbb\naaa\n")], &[]) else { return };
    // The messages of errors and the SMAP for debuggers name the phrase, as `run` does.
    let line_of = |text: &str| 1 + program.lines().position(|l| l.trim() == text).unwrap();
    for phrase in ["UNTIL N > 1", "WHEN E (IX) = 7 DISPLAY 'seven'", "WHEN N = 0 DISPLAY 'zero'", "USING F"] {
        assert!(java_source.contains(&format!("phrases.cbl:{}:", line_of(phrase))), "{phrase}: {java_source}");
    }
    // The line, the kind, and whether it was executed.
    let statements = |v: &Value| -> Vec<(u64, String, bool)> {
        let all = v["programs"][0]["statements"].as_array().unwrap();
        all.iter().map(|s| (s["position"]["line"].as_u64().unwrap(), s["kind"].as_str().unwrap().to_string(), s["count"] != 0)).collect()
    };
    let (mut ours, theirs) = (statements(&interpreted), statements(&translated));
    assert!(theirs.iter().all(|s| ours.contains(s)), "{theirs:?}\n{ours:?}\n{java_source}");
    let of_kinds = |all: &[(u64, String, bool)]| -> Vec<(u64, String, bool)> { all.iter().filter(|s| s.1 != "stopStatement" && kinds.iter().any(|k| k.0 == s.1)).cloned().collect() };
    // Of a loop with TEST AFTER whose Java code is only that of its test nothing tells that it was not executed.
    let is_not_told = |s: &(u64, String, bool)| !s.2 && program.lines().nth(s.0 as usize - 1).unwrap().trim() == "PERFORM WITH TEST AFTER" && program.lines().nth(s.0 as usize).unwrap().trim().starts_with("UNTIL");
    let count_of_all = ours.len();
    ours.retain(|s| !is_not_told(s));
    assert_eq!(count_of_all - ours.len(), 2, "{ours:?}");
    assert_eq!(of_kinds(&theirs), of_kinds(&ours), "{java_source}");
    for (executed, count) in [(true, 2 * kinds.len()), (false, kinds.len() - 2)] {
        assert_eq!(of_kinds(&ours).iter().filter(|s| s.2 == executed).count(), count, "{ours:?}");
    }
}

/// `output=tcpserver` with `cobaltite coverage dump --reset`: a program which runs long gives its
/// counts over a local socket while it runs, and with `--reset` counts again from 0, so that each step
#[test]
fn dump_and_reset_while_running() {
    use std::io::Write;
    let folder = std::env::temp_dir().join(format!("cobaltite-coverage-dump-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let program = "IDENTIFICATION DIVISION.\nPROGRAM-ID. loop.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 A PIC X VALUE SPACE.\nPROCEDURE DIVISION.\nMAIN.\n    PERFORM UNTIL A = 'q'\n        ACCEPT A\n        IF A = 'x' DISPLAY 'one' ELSE DISPLAY 'other' END-IF\n    END-PERFORM\n    STOP RUN.\n";
    std::fs::write(folder.join("loop.cbl"), program).unwrap();
    let bin = env!("CARGO_BIN_EXE_cobaltite");
    // A free port, found by binding port 0 and letting it go, can be taken by another program before
    // this one listens on it: the program then ends, telling that it cannot listen, and the test
    // tries another port. The server is up when it answers a dump: a connection alone may be taken
    // by whoever has the port. Under a heavy load this may take a while.
    let mut attempts = 0;
    let (mut child, address) = 'attempt: loop {
        attempts += 1;
        let port = std::net::TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
        let address = format!("127.0.0.1:{port}");
        let env = format!("destfile=final.json,append=true,output=tcpserver,address={address}");
        let mut child = Command::new(bin)
            .current_dir(&folder)
            .env("COBALTITE_COVERAGE", &env)
            .args(["run", "--free-format", "loop.cbl"])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        let started = std::time::Instant::now();
        let mut up = false;
        while started.elapsed() < std::time::Duration::from_secs(60) {
            if let Some(status) = child.try_wait().unwrap() {
                let out = child.wait_with_output().unwrap();
                let err = String::from_utf8_lossy(&out.stderr).into_owned();
                assert!(err.contains(&format!("cannot listen on {address}")) && attempts < 5, "the program ended before it listened ({status}): {err}");
                continue 'attempt;
            }
            if std::net::TcpStream::connect(&address).is_ok() {
                let ready = Command::new(bin).current_dir(&folder).args(["coverage", "dump", "--address", &address, "-o", "ready.json"]).output().unwrap();
                if ready.status.success() {
                    up = true;
                    break;
                }
            }
            std::thread::sleep(std::time::Duration::from_millis(100));
        }
        assert!(up, "the program did not answer on {address} within 60 s");
        break (child, address);
    };
    let mut stdin = child.stdin.take().unwrap();
    let dump = |out: &str, reset: bool| {
        let mut args = vec!["coverage", "dump", "--address", &address, "-o", out];
        if reset {
            args.push("--reset");
        }
        let out = Command::new(bin).current_dir(&folder).args(&args).output().unwrap();
        assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    };
    let read = |name: &str| -> Value { serde_json::from_str(&std::fs::read_to_string(folder.join(name)).unwrap()).unwrap() };
    let counts = |v: &Value, part: &str| -> Vec<u64> { v["programs"][0][part].as_array().unwrap().iter().map(|e| e["count"].as_u64().unwrap()).collect() };
    // Each count is made on its own, so a dump --reset may fall between the counts of one step and
    // lose some of them, which would never come again. So first wait with plain dumps until the step
    // is done and the program waits again at ACCEPT, which is counted before it reads: the counts
    // then stand still, and a reset loses nothing. The dump which resets keeps the counts of the step.
    let wait_for = |name: &str, statements: [u64; 6], branches: [u64; 4]| {
        let started = std::time::Instant::now();
        loop {
            dump(name, false);
            let v = read(name);
            if counts(&v, "statements") == statements && counts(&v, "branches") == branches {
                break;
            }
            assert!(started.elapsed() < std::time::Duration::from_secs(60), "{name}: the step was not counted within 60 s");
            std::thread::sleep(std::time::Duration::from_millis(50));
        }
    };
    // Step 1: 'x' takes the true branch; the program then waits for the next line at ACCEPT.
    stdin.write_all(b"x\n").unwrap();
    stdin.flush().unwrap();
    wait_for("step1.json", [1, 2, 1, 1, 0, 0], [0, 2, 1, 0]);
    // It waits at ACCEPT, so the counts stand still until the next line: this reset loses nothing,
    // and step1.json has the same counts.
    dump("step1.json", true);
    assert_eq!(counts(&read("step1.json"), "branches"), [0, 2, 1, 0]);
    // Step 2: 'y' takes the false branch; the counts are those since the reset.
    stdin.write_all(b"y\n").unwrap();
    stdin.flush().unwrap();
    wait_for("step2.json", [0, 1, 1, 0, 1, 0], [0, 1, 0, 1]);
    // Quit: the final file has what was counted since the reset.
    stdin.write_all(b"q\n").unwrap();
    stdin.flush().unwrap();
    drop(stdin);
    let out = child.wait_with_output().unwrap();
    assert_eq!(String::from_utf8_lossy(&out.stdout), "one\nother\nother\n", "{}", String::from_utf8_lossy(&out.stderr));
    let step1 = read("step1.json");
    let step2 = read("step2.json");
    let final_ = read("final.json");
    let _ = std::fs::remove_dir_all(&folder);
    // Statements: PERFORM, ACCEPT (blocked again after the step), IF, DISPLAY one, DISPLAY other, STOP RUN.
    assert_eq!(counts(&step1, "statements"), [1, 2, 1, 1, 0, 0]);
    assert_eq!(counts(&step2, "statements"), [0, 1, 1, 0, 1, 0]);
    assert_eq!(counts(&final_, "statements"), [0, 1, 2, 0, 2, 1]);
    // Branches: PERFORM loop-exit and loop, then IF true and false.
    assert_eq!(counts(&step1, "branches"), [0, 2, 1, 0]);
    assert_eq!(counts(&step2, "branches"), [0, 1, 0, 1]);
    assert_eq!(counts(&final_, "branches"), [1, 1, 0, 2]);
}

/// `output=tcpserver` on an address which is taken: the run ends before the program starts, with a
/// message naming the address, instead of running without the server which was asked for.
#[test]
fn tcpserver_which_cannot_listen() {
    let folder = std::env::temp_dir().join(format!("cobaltite-coverage-taken-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join("p.cbl"), "IDENTIFICATION DIVISION.\nPROGRAM-ID. p.\nPROCEDURE DIVISION.\n    DISPLAY 'ran'\n    STOP RUN.\n").unwrap();
    let taken = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let address = taken.local_addr().unwrap().to_string();
    let out = Command::new(env!("CARGO_BIN_EXE_cobaltite"))
        .current_dir(&folder)
        .env("COBALTITE_COVERAGE", format!("destfile=c.json,output=tcpserver,address={address}"))
        .args(["run", "--free-format", "p.cbl"])
        .output()
        .unwrap();
    let has_file = folder.join("c.json").exists();
    std::fs::remove_dir_all(&folder).unwrap();
    drop(taken);
    let err = String::from_utf8_lossy(&out.stderr);
    assert_eq!((out.status.code(), String::from_utf8_lossy(&out.stdout).as_ref(), has_file), (Some(2), "", false), "{err}");
    assert!(err.contains(&format!("output=tcpserver cannot listen on {address}")), "{err}");
}
