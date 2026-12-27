//! `cobaltite analyze` on the kinds of programs which the tests of the interpreter and of the Java
//! run time build with `format!` from fragments. `tools/analyze-test-sources.sh` collects all of those
//! programs and analyzes them (docs/ai/ai-loop.md, "The programs of the tests"); what it found is pinned
//! here: the names of programs in ids (docs/ai/graph-export/README.md, "Ids"), which coverage uses as well.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::process::Command;

/// A folder of its own for a test.
fn folder(test: &str) -> PathBuf {
    let root = std::env::temp_dir().join(format!("cobaltite-analyze-sources-{test}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).unwrap();
    root
}

/// A project of these files in free format with the rules of `dialect`, analyzed; the lines of
/// `graph.ndjson`. No unit has an error, nothing is written to standard error, and no program id has
/// an empty name (ending with `/` or with `//` in it).
fn analyzed_files(root: &Path, dialect: &str, files: &[(&str, &str)]) -> Vec<serde_json::Value> {
    std::fs::write(root.join("cobaltite.toml"), format!("[project]\nname = \"t\"\nsources = [\".\"]\n\n[source]\nformat = \"free\"\ndialect = \"{dialect}\"\n")).unwrap();
    for (name, text) in files {
        std::fs::write(root.join(name), text).unwrap();
    }
    let out = root.join("out");
    let run = Command::new(env!("CARGO_BIN_EXE_cobaltite")).arg("analyze").arg("--project").arg(root).arg("-o").arg(&out).args(["--compress", "none"]).output().unwrap();
    assert_eq!(run.status.code(), Some(0), "{}", String::from_utf8_lossy(&run.stderr));
    assert!(run.stderr.is_empty(), "{}", String::from_utf8_lossy(&run.stderr));
    let manifest: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(out.join("manifest.json")).unwrap()).unwrap();
    for (name, _) in files {
        assert_eq!(manifest["units"][name]["errors"], serde_json::json!([]), "{manifest}");
    }
    let graph = std::fs::read_to_string(out.join("graph.ndjson")).unwrap();
    let lines: Vec<serde_json::Value> = graph.lines().map(|l| serde_json::from_str(l).unwrap()).collect();
    for v in lines.iter().filter(|v| v["type"] == "node" && v["labels"][0] == "Program") {
        let id = v["id"].as_str().unwrap();
        assert!(!id.ends_with('/') && !id.contains("//"), "a program id with an empty name: {id}");
    }
    lines
}

fn analyzed(test: &str, dialect: &str, source: &str) -> Vec<serde_json::Value> {
    let root = folder(test);
    let lines = analyzed_files(&root, dialect, &[("prog.cbl", source)]);
    let _ = std::fs::remove_dir_all(&root);
    lines
}

/// The ids of the vertices with this label, each once, and those which were there twice.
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

/// The program ids, which must all differ.
fn programs(graph: &[serde_json::Value]) -> BTreeSet<String> {
    let (programs, twice) = ids(graph, "Program");
    assert!(twice.is_empty(), "{twice:?}");
    programs
}

fn set(ids: &[&str]) -> BTreeSet<String> {
    ids.iter().map(|s| s.to_string()).collect()
}

/// A class of Micro Focus with a CLASS-OBJECT and an OBJECT (17.4 "Class-body" of lrooxt in Object
/// COBOL 4.1), whose methods are named by literals (METHOD-ID, HRLHLHOOXT07), as the tests of objects
/// build them (`mf_class`, `mf_method` of crates/cobaltite-interp/tests/objects.rs). The CLASS-OBJECT
/// and the OBJECT had no name, and the methods none either: all were `program:ACCOUNT/` or
/// `program:ACCOUNT//`, so that the vertices, statements and data of different methods were one.
/// The literal keeps its case: Micro Focus folds invoked names to lower case only with OOCTRL(+F), as
/// "Java method names are case-sensitive" (HRLHLHOOXT01).
#[test]
fn class_object_and_literal_method_names_lrooxt_17_4_hrlhlhooxt07_hrlhlhooxt01() {
    let method = |name: &str, statement: &str| format!("METHOD-ID. \"{name}\".\nPROCEDURE DIVISION.\n    {statement}\n    EXIT METHOD.\nEND METHOD \"{name}\".\n");
    let source = format!(
        "CLASS-ID. Account INHERITS FROM Base.\nOBJECT SECTION.\nCLASS-CONTROL.\n    Account IS CLASS \"account\"\n    Base IS CLASS \"base\".\n\
         WORKING-STORAGE SECTION.\n01 Shared PIC 9 VALUE 0.\nCLASS-OBJECT.\n{}END CLASS-OBJECT.\nOBJECT.\n{}{}END OBJECT.\nEND CLASS Account.\n",
        method("started", "ADD 1 TO Shared"),
        method("deposit", "DISPLAY \"deposit\""),
        method("Deposit", "DISPLAY \"Deposit\""),
    );
    let graph = analyzed("mf-class", "mf", &source);
    assert_eq!(
        programs(&graph),
        set(&[
            "program:ACCOUNT",
            "program:ACCOUNT/CLASS-OBJECT",
            "program:ACCOUNT/CLASS-OBJECT/started()",
            "program:ACCOUNT/OBJECT",
            "program:ACCOUNT/OBJECT/deposit()",
            "program:ACCOUNT/OBJECT/Deposit()",
        ])
    );
    let (statements, twice) = ids(&graph, "Statement");
    assert!(twice.is_empty(), "{twice:?}");
    for method in ["CLASS-OBJECT/started()", "OBJECT/deposit()", "OBJECT/Deposit()"] {
        assert!(statements.contains(&format!("statement:ACCOUNT/{method}//#1")), "{method}: {statements:?}");
    }
}

/// A class with FACTORY and OBJECT paragraphs, as `class` and `method` of the tests of objects build
/// it: the factory and the object are `FACTORY` and `OBJECT`, not both the empty name; the method
/// name keeps its case, which Enterprise COBOL processes "in a case-sensitive manner" (Enterprise
/// COBOL 6.4 Language Reference, chapter 19 METHOD-ID paragraph, p. 111).
#[test]
fn factory_and_object_of_a_class_enterprise_cobol_6_4_p111() {
    let method = |name: &str| format!("IDENTIFICATION DIVISION.\nMETHOD-ID. \"{name}\".\nPROCEDURE DIVISION.\n    DISPLAY \"{name}\"\n    .\nEND METHOD \"{name}\".\n");
    let source = format!(
        "IDENTIFICATION DIVISION.\nCLASS-ID. Counter INHERITS Base.\nENVIRONMENT DIVISION.\nCONFIGURATION SECTION.\nREPOSITORY.\n    CLASS Base.\n\
         IDENTIFICATION DIVISION.\nFACTORY.\nPROCEDURE DIVISION.\n{}END FACTORY.\n\
         IDENTIFICATION DIVISION.\nOBJECT.\nPROCEDURE DIVISION.\n{}END OBJECT.\nEND CLASS Counter.\n",
        method("make"),
        method("make"),
    );
    for dialect in ["mf", "ibm"] {
        let graph = analyzed(&format!("factory-object-{dialect}"), dialect, &source);
        assert_eq!(
            programs(&graph),
            set(&["program:COUNTER", "program:COUNTER/FACTORY", "program:COUNTER/FACTORY/make()", "program:COUNTER/OBJECT", "program:COUNTER/OBJECT/make()"]),
            "{dialect}"
        );
    }
}

/// The class of `overloading` of crates/cobaltite-interp/tests/objects.rs, with these methods.
fn shows(methods: &[&str]) -> String {
    format!(
        "IDENTIFICATION DIVISION.\nCLASS-ID. Shows INHERITS Base.\nENVIRONMENT DIVISION.\nCONFIGURATION SECTION.\nREPOSITORY.\n\
         CLASS Base IS \"java.lang.Object\".\nIDENTIFICATION DIVISION.\nOBJECT.\nPROCEDURE DIVISION.\n{}END OBJECT.\nEND CLASS Shows.\n",
        methods.concat()
    )
}

fn show(linkage: &str, using: &str, text: &str) -> String {
    format!(
        "IDENTIFICATION DIVISION.\nMETHOD-ID. \"show\".\nDATA DIVISION.\nLINKAGE SECTION.\n{linkage}\nPROCEDURE DIVISION USING BY VALUE {using}.\n\
         DISPLAY '{text}'.\nEND METHOD \"show\".\n"
    )
}

/// The four overloads of `overloading`, and the names they have.
fn overloads() -> [(String, &'static str); 4] {
    [
        (show("01 S PIC S9(4) COMP-5.", "S", "short"), "show(V:S9(4):COMP-5)"),
        (show("01 I PIC S9(9) BINARY.", "I", "int"), "show(V:S9(9):BINARY)"),
        (show("01 I PIC S9(9) BINARY.\n01 C PIC X.", "I C", "int and byte"), "show(V:S9(9):BINARY,V:X)"),
        (show("01 D COMP-2.", "D", "double"), "show(V:COMP-2)"),
    ]
}

fn all_of(methods: &[(String, &str)]) -> String {
    shows(&methods.iter().map(|(m, _)| m.as_str()).collect::<Vec<_>>())
}

/// Methods overloaded by their parameters (Enterprise COBOL 6.4 Language Reference, "Method signature",
/// p. 111, and "Method overloading", p. 112): each has its signature, the types of its USING
/// parameters, in its name, so that their vertices, statements and data are their own; they were one
/// vertex `program:SHOWS/OBJECT/SHOW`.
#[test]
fn overloaded_methods_have_their_signature_enterprise_cobol_6_4_p111_p112() {
    let all = overloads();
    for dialect in ["ibm", "mf"] {
        let graph = analyzed(&format!("overloads-{dialect}"), dialect, &all_of(&all));
        let mut expected = vec!["program:SHOWS".to_string(), "program:SHOWS/OBJECT".to_string()];
        expected.extend(all.iter().map(|(_, id)| format!("program:SHOWS/OBJECT/{id}")));
        assert_eq!(programs(&graph), expected.into_iter().collect::<BTreeSet<_>>(), "{dialect}");
        let (data, twice) = ids(&graph, "DataItem");
        assert!(twice.is_empty(), "{dialect}: {twice:?}");
        for item in ["show(V:S9(4):COMP-5)/S", "show(V:S9(9):BINARY)/I", "show(V:S9(9):BINARY,V:X)/C", "show(V:COMP-2)/D"] {
            assert!(data.contains(&format!("data:SHOWS/OBJECT/{item}")), "{dialect}: {item}: {data:?}");
        }
    }
}

/// BY OUTPUT without AS, for an item of the linkage section (HRLHLHDPF602 of Visual COBOL 11.0, the syntax
/// rules for format 3), is `O:` in the signature, for each parameter after it, and so not the overload
/// BY REFERENCE of the same type.
#[test]
fn overloads_by_output_without_as_have_their_mode_hrlhlhdpf602() {
    let show = |using: &str| {
        format!(
            "IDENTIFICATION DIVISION.\nMETHOD-ID. \"show\".\nDATA DIVISION.\nLINKAGE SECTION.\n01 A PIC X.\n01 B PIC 9(4).\nPROCEDURE DIVISION USING {using}.\n\
             DISPLAY 'A'.\nEND METHOD \"show\".\n"
        )
    };
    let methods = [
        (show("BY OUTPUT A"), "show(O:X)"),
        (show("BY OUTPUT A B"), "show(O:X,O:9(4))"),
        (show("BY REFERENCE A BY OUTPUT B"), "show(X,O:9(4))"),
        (show("BY REFERENCE A"), "show(X)"),
        (show("BY VALUE A"), "show(V:X)"),
    ];
    let graph = analyzed("overloads-output", "mf", &all_of(&methods));
    let mut expected = vec!["program:SHOWS".to_string(), "program:SHOWS/OBJECT".to_string()];
    expected.extend(methods.iter().map(|(_, id)| format!("program:SHOWS/OBJECT/{id}")));
    assert_eq!(programs(&graph), expected.into_iter().collect::<BTreeSet<_>>());
}

/// Inserting, removing or moving an overload does not change the ids of the others: the name of each
/// is its signature, not its place among them.
#[test]
fn overload_ids_do_not_depend_on_the_others_enterprise_cobol_6_4_p112() {
    let all = overloads();
    let variants: [(&str, Vec<usize>); 4] =
        [("all", vec![0, 1, 2, 3]), ("reversed", vec![3, 2, 1, 0]), ("without-the-second", vec![0, 2, 3]), ("one-inserted-first", vec![3, 0, 1])];
    for (name, order) in variants {
        let source = shows(&order.iter().map(|&k| all[k].0.as_str()).collect::<Vec<_>>());
        let graph = analyzed(&format!("overload-{name}"), "ibm", &source);
        let mut expected = vec!["program:SHOWS".to_string(), "program:SHOWS/OBJECT".to_string()];
        expected.extend(order.iter().map(|&k| format!("program:SHOWS/OBJECT/{}", all[k].1)));
        assert_eq!(programs(&graph), expected.into_iter().collect::<BTreeSet<_>>(), "{name}");
    }
}

/// Two methods with one signature, which the compilers do not take ("Method names defined for a class
/// must have unique signatures", Enterprise COBOL 6.4 Language Reference, p. 112), and two programs
/// with one PROGRAM-ID in one source file: the second is `~2`. (Two such programs in two files are
/// told apart by their path, docs/ai/graph-export/README.md.)
#[test]
fn same_names_in_one_file_get_a_number_enterprise_cobol_6_4_p112() {
    let one = show("01 I PIC S9(9) BINARY.", "I", "int");
    let graph = analyzed("same-signature", "ibm", &shows(&[&one, &one]));
    assert_eq!(
        programs(&graph),
        set(&["program:SHOWS", "program:SHOWS/OBJECT", "program:SHOWS/OBJECT/show(V:S9(9):BINARY)", "program:SHOWS/OBJECT/show(V:S9(9):BINARY)~2"])
    );
    let program = |text: &str| format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nPROCEDURE DIVISION.\n    DISPLAY '{text}'\n    GOBACK.\nEND PROGRAM T.\n");
    let graph = analyzed("same-program-id", "mf", &(program("one") + &program("two")));
    assert_eq!(programs(&graph), set(&["program:T", "program:T~2"]));
    let (statements, _) = ids(&graph, "Statement");
    assert!(statements.contains("statement:T~2//#1"), "{statements:?}");
}

/// The members of a class of managed Micro Focus which a PROGRAM-ID does not name: an indexer
/// (INDEXER-ID, whose word is its type, GUID-DE841EF9), a property and an iterator, as tests/dialects.rs
/// of the parser has them. Each has a name, and no id ends with `/`.
#[test]
fn indexer_property_and_iterator_have_names_guid_de841ef9() {
    let source = "CLASS-ID C1.\n01 F1 STRING.\n01 ARR STRING OCCURS 100.\nINDEXER-ID STRING.\nPROCEDURE DIVISION USING BY VALUE I AS BINARY-LONG.\n\
                  GETTER.\nSET PROPERTY-VALUE TO ARR[I]\nSETTER.\nSET ARR[I] TO PROPERTY-VALUE\nEND INDEXER.\n\
                  PROPERTY-ID P1 BINARY-LONG.\nPROCEDURE DIVISION\nGETTER.\nSET PROPERTY-VALUE TO 1\nEND PROPERTY.\n\
                  ITERATOR-ID EVENS YIELDING RES AS BINARY-LONG STATIC.\nPROCEDURE DIVISION.\nGOBACK.\nEND ITERATOR.\nEND CLASS C1.\n";
    let programs = programs(&analyzed("managed-members", "mf", source));
    for id in ["program:C1/INDEXER", "program:C1/P1", "program:C1/EVENS"] {
        assert!(programs.contains(id), "{id}: {programs:?}");
    }
}

/// The ids of the coverage file of `run` are those of the graph (docs/execution/coverage.md, "The file"): a
/// client and the class of overloads, run with coverage and analyzed, have the same program, procedure
/// and statement ids. Coverage took the names of the IR before: all overloads `SHOW`, and the
/// CLASS-OBJECT of Micro Focus `FACTORY`.
#[test]
fn coverage_ids_are_graph_ids() {
    let root = folder("coverage-join");
    let mut all = overloads();
    // A paragraph in a method: its procedure id has the signature, with `:` in it.
    all[0].0 = all[0].0.replace("PROCEDURE DIVISION USING BY VALUE S.\n", "PROCEDURE DIVISION USING BY VALUE S.\nSHOW-IT.\n");
    let client = "IDENTIFICATION DIVISION.\nPROGRAM-ID. \"Client\" RECURSIVE.\nENVIRONMENT DIVISION.\nCONFIGURATION SECTION.\nREPOSITORY.\nCLASS Shows.\n\
                  DATA DIVISION.\nWORKING-STORAGE SECTION.\n01 O USAGE OBJECT REFERENCE Shows.\n01 S PIC S9(2) BINARY VALUE 3.\nPROCEDURE DIVISION.\n\
                  MAIN.\n    INVOKE Shows NEW RETURNING O\n    INVOKE O \"show\" USING BY VALUE S\n    INVOKE O \"show\" USING BY VALUE 1.5E0\n    STOP RUN.\n\
                  END PROGRAM \"Client\".\n";
    let graph = analyzed_files(&root, "ibm", &[("client.cbl", client), ("shows.cbl", &all_of(&all))]);
    let run = Command::new(env!("CARGO_BIN_EXE_cobaltite"))
        .current_dir(&root)
        .args(["run", "--free-format", "--dialect", "ibm", "--coverage=cov.json", "client.cbl", "shows.cbl"])
        .output()
        .unwrap();
    assert_eq!(String::from_utf8_lossy(&run.stdout), "short\ndouble\n", "{}", String::from_utf8_lossy(&run.stderr));
    let coverage: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(root.join("cov.json")).unwrap()).unwrap();
    // The functions of the LCOV report are the procedure ids without their kind, the signature whole.
    let report = Command::new(env!("CARGO_BIN_EXE_cobaltite")).current_dir(&root).args(["coverage", "report", "--format", "lcov", "-o", "cov.info", "cov.json"]).output().unwrap();
    assert_eq!(report.status.code(), Some(0), "{}", String::from_utf8_lossy(&report.stderr));
    let lcov = std::fs::read_to_string(root.join("cov.info")).unwrap();
    assert!(lcov.lines().any(|l| l.starts_with("FN:") && l.ends_with(",SHOWS/OBJECT/show(V:S9(4):COMP-5)//SHOW-IT")), "{lcov}");
    let _ = std::fs::remove_dir_all(&root);
    let (graph_programs, graph_statements) = (programs(&graph), ids(&graph, "Statement").0);
    let (graph_paragraphs, graph_sections) = (ids(&graph, "Paragraph").0, ids(&graph, "Section").0);
    let mut covered = BTreeSet::new();
    for p in coverage["programs"].as_array().unwrap() {
        let id = p["id"].as_str().unwrap();
        assert!(graph_programs.contains(id), "coverage {id} is no program of the graph: {graph_programs:?}");
        covered.insert(id.to_string());
        for s in p["statements"].as_array().unwrap() {
            let id = s["id"].as_str().unwrap();
            assert!(graph_statements.contains(id), "coverage {id} is no statement of the graph: {graph_statements:?}");
        }
        for s in p["procedures"].as_array().unwrap() {
            let id = s["id"].as_str().unwrap();
            assert!(graph_paragraphs.contains(id) || graph_sections.contains(id), "coverage {id} is no procedure of the graph");
        }
    }
    for (_, id) in &all {
        assert!(covered.contains(&format!("program:SHOWS/OBJECT/{id}")), "{id}: {covered:?}");
    }
    assert!(covered.contains("program:CLIENT"), "{covered:?}");
}
