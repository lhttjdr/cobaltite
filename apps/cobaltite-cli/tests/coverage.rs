//! `cobaltite run --coverage[=<file>]`: the file of counts, with the ids and positions of the JSON
//! output and the CFG/DFD export (docs/graph-export.md, "Ids" and "Positions"), and the counts of
//! several runs added up, as the agent of JaCoCo does with `append=true`.

use std::process::Command;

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
