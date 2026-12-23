//! `cobaltite analyze` on the kinds of programs which the tests of the interpreter and of the Java
//! run time build with `format!` from fragments. `tools/analyze-test-sources.sh` collects all of those
//! programs and analyzes them (docs/ai-loop.md, "The programs of the tests"); what it found is pinned
//! here, one test for each defect.

use std::collections::BTreeSet;
use std::path::PathBuf;
use std::process::Command;

/// A project of one source file in free format with the rules of `dialect`, analyzed; the lines of
/// `graph.ndjson`.
fn analyzed(test: &str, dialect: &str, source: &str) -> Vec<serde_json::Value> {
    let root = std::env::temp_dir().join(format!("cobaltite-analyze-sources-{test}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).unwrap();
    std::fs::write(root.join("cobaltite.toml"), format!("[project]\nname = \"t\"\nsources = [\".\"]\n\n[source]\nformat = \"free\"\ndialect = \"{dialect}\"\n")).unwrap();
    std::fs::write(root.join("prog.cbl"), source).unwrap();
    let out: PathBuf = root.join("out");
    let run = Command::new(env!("CARGO_BIN_EXE_cobaltite")).arg("analyze").arg("--project").arg(&root).arg("-o").arg(&out).args(["--compress", "none"]).output().unwrap();
    assert_eq!(run.status.code(), Some(0), "{}", String::from_utf8_lossy(&run.stderr));
    assert!(run.stderr.is_empty(), "{}", String::from_utf8_lossy(&run.stderr));
    let manifest: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(out.join("manifest.json")).unwrap()).unwrap();
    assert_eq!(manifest["units"]["prog.cbl"]["errors"], serde_json::json!([]), "{manifest}");
    let graph = std::fs::read_to_string(out.join("graph.ndjson")).unwrap();
    let lines = graph.lines().map(|l| serde_json::from_str(l).unwrap()).collect();
    let _ = std::fs::remove_dir_all(&root);
    lines
}

/// The ids of the vertices with this label, each once, and whether any id was there twice.
fn ids(graph: &[serde_json::Value], label: &str) -> (BTreeSet<String>, Vec<String>) {
    let mut seen = BTreeSet::new();
    let mut twice = Vec::new();
    for v in graph.iter().filter(|v| v["type"] == "node" && v["labels"][0] == label) {
        let id = v["id"].as_str().unwrap().to_string();
        if !seen.insert(id.clone()) {
            twice.push(id);
        }
    }
    (seen, twice)
}

fn set(ids: &[&str]) -> BTreeSet<String> {
    ids.iter().map(|s| s.to_string()).collect()
}

/// A class of Micro Focus with a CLASS-OBJECT and an OBJECT, whose methods are named by literals, as
/// the tests of objects build them (`mf_class`, `mf_method` of crates/cobaltite-interp/tests/objects.rs).
/// The CLASS-OBJECT and the OBJECT have no name, and the method names are no words: every one of
/// them had the id `program:ACCOUNT/` or `program:ACCOUNT//`, so that the vertices, statements and
/// data of different methods were one.
#[test]
fn parts_of_a_micro_focus_class_and_methods_named_by_literals_have_ids_of_their_own() {
    let method = |name: &str, statement: &str| format!("METHOD-ID. \"{name}\".\nPROCEDURE DIVISION.\n    {statement}\n    EXIT METHOD.\nEND METHOD \"{name}\".\n");
    let source = format!(
        "CLASS-ID. Account INHERITS FROM Base.\nOBJECT SECTION.\nCLASS-CONTROL.\n    Account IS CLASS \"account\"\n    Base IS CLASS \"base\".\n\
         WORKING-STORAGE SECTION.\n01 Shared PIC 9 VALUE 0.\nCLASS-OBJECT.\n{}END CLASS-OBJECT.\nOBJECT.\n{}{}END OBJECT.\nEND CLASS Account.\n",
        method("started", "ADD 1 TO Shared"),
        method("deposit", "DISPLAY \"deposit\""),
        method("Withdraw", "DISPLAY \"withdraw\""),
    );
    let graph = analyzed("mf-class", "mf", &source);
    let (programs, twice) = ids(&graph, "Program");
    assert!(twice.is_empty(), "{twice:?}");
    assert_eq!(
        programs,
        set(&[
            "program:ACCOUNT",
            "program:ACCOUNT/CLASS-OBJECT",
            "program:ACCOUNT/CLASS-OBJECT/STARTED",
            "program:ACCOUNT/OBJECT",
            "program:ACCOUNT/OBJECT/DEPOSIT",
            "program:ACCOUNT/OBJECT/WITHDRAW",
        ])
    );
    // Each method has its own statement.
    let (statements, twice) = ids(&graph, "Statement");
    assert!(twice.is_empty(), "{twice:?}");
    for method in ["CLASS-OBJECT/STARTED", "OBJECT/DEPOSIT", "OBJECT/WITHDRAW"] {
        assert!(statements.contains(&format!("statement:ACCOUNT/{method}//#1")), "{method}: {statements:?}");
    }
}

/// A class with FACTORY and OBJECT paragraphs, as `class` and `method` of the tests of objects build
/// it: the factory and the object are `FACTORY` and `OBJECT`, not both the empty name.
#[test]
fn factory_and_object_of_a_class_have_ids_of_their_own() {
    let method = |name: &str| format!("IDENTIFICATION DIVISION.\nMETHOD-ID. \"{name}\".\nPROCEDURE DIVISION.\n    DISPLAY \"{name}\"\n    .\nEND METHOD \"{name}\".\n");
    let source = format!(
        "IDENTIFICATION DIVISION.\nCLASS-ID. Counter INHERITS Base.\nENVIRONMENT DIVISION.\nCONFIGURATION SECTION.\nREPOSITORY.\n    CLASS Base.\n\
         IDENTIFICATION DIVISION.\nFACTORY.\nPROCEDURE DIVISION.\n{}END FACTORY.\n\
         IDENTIFICATION DIVISION.\nOBJECT.\nPROCEDURE DIVISION.\n{}END OBJECT.\nEND CLASS Counter.\n",
        method("make"),
        method("make"),
    );
    let graph = analyzed("factory-object", "mf", &source);
    let (programs, twice) = ids(&graph, "Program");
    assert!(twice.is_empty(), "{twice:?}");
    assert_eq!(
        programs,
        set(&["program:COUNTER", "program:COUNTER/FACTORY", "program:COUNTER/FACTORY/MAKE", "program:COUNTER/OBJECT", "program:COUNTER/OBJECT/MAKE"])
    );
}


/// Methods overloaded by their parameters, as `overloading` of crates/cobaltite-interp/tests/objects.rs
/// builds them: the second and later methods of one name are `SHOW~2`, `SHOW~3`, ..., with their own
/// statements and data; they were one vertex `program:SHOWS/OBJECT/SHOW`.
#[test]
fn overloaded_methods_have_ids_of_their_own() {
    let method = |linkage: &str, using: &str, text: &str| {
        format!(
            "IDENTIFICATION DIVISION.\nMETHOD-ID. \"show\".\nDATA DIVISION.\nLINKAGE SECTION.\n{linkage}\nPROCEDURE DIVISION USING BY VALUE {using}.\n\
             DISPLAY '{text}'.\nEND METHOD \"show\".\n"
        )
    };
    let source = format!(
        "IDENTIFICATION DIVISION.\nCLASS-ID. Shows INHERITS Base.\nENVIRONMENT DIVISION.\nCONFIGURATION SECTION.\nREPOSITORY.\n\
         CLASS Base IS \"java.lang.Object\".\nIDENTIFICATION DIVISION.\nOBJECT.\nPROCEDURE DIVISION.\n{}{}{}END OBJECT.\nEND CLASS Shows.\n",
        method("01 S PIC S9(4) COMP-5.", "S", "short"),
        method("01 I PIC S9(9) BINARY.", "I", "int"),
        method("01 I PIC S9(9) BINARY.\n01 C PIC X.", "I C", "int and byte"),
    );
    for dialect in ["ibm", "mf"] {
        let graph = analyzed(&format!("overloads-{dialect}"), dialect, &source);
        let (programs, twice) = ids(&graph, "Program");
        assert!(twice.is_empty(), "{dialect}: {twice:?}");
        assert_eq!(
            programs,
            set(&["program:SHOWS", "program:SHOWS/OBJECT", "program:SHOWS/OBJECT/SHOW", "program:SHOWS/OBJECT/SHOW~2", "program:SHOWS/OBJECT/SHOW~3"]),
            "{dialect}"
        );
        let (data, twice) = ids(&graph, "DataItem");
        assert!(twice.is_empty(), "{dialect}: {twice:?}");
        for item in ["SHOW/S", "SHOW~2/I", "SHOW~3/I", "SHOW~3/C"] {
            assert!(data.contains(&format!("data:SHOWS/OBJECT/{item}")), "{dialect}: {item}: {data:?}");
        }
    }
}
