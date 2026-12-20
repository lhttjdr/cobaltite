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
