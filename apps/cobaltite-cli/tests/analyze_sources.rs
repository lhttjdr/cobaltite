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

/// The PROCEDURE DIVISION of a class of Micro Focus with a class object is a unit of that, which writes its data ("You can use it
/// for initializing class object data", 11.4.2 of opclap in Server Express 2.0).
#[test]
fn class_initialization_writes_the_data_of_the_class_object_11_4_2() {
    let source = "CLASS-ID. Account INHERITS FROM Base.\nOBJECT SECTION.\nCLASS-CONTROL.\n    Account IS CLASS \"account\"\n    Base IS CLASS \"base\".\n\
                  PROCEDURE DIVISION.\n    MOVE 5 TO Made\n    EXIT PROGRAM.\nCLASS-OBJECT.\nOBJECT-STORAGE SECTION.\n01 Made PIC 9 VALUE 0.\n\
                  END CLASS-OBJECT.\nOBJECT.\nEND OBJECT.\nEND CLASS Account.\n";
    let graph = analyzed("mf-class-initialization", "mf", source);
    let ids = ["program:ACCOUNT", "program:ACCOUNT/CLASS-OBJECT", "program:ACCOUNT/CLASS-OBJECT/INITIALIZATION", "program:ACCOUNT/OBJECT"];
    assert_eq!(programs(&graph), set(&ids));
    let item = graph.iter().find(|v| v["labels"][0] == "DataItem" && v["properties"]["name"] == "MADE").unwrap_or_else(|| panic!("{graph:#?}"));
    assert!(item["id"].as_str().unwrap().starts_with("data:ACCOUNT/CLASS-OBJECT/"), "{item}");
    let writes = |v: &&serde_json::Value| v["label"] == "USES" && v["end"]["id"] == item["id"] && v["properties"]["access"] == "write";
    let from: Vec<_> = graph.iter().filter(writes).map(|v| v["start"]["id"].as_str().unwrap()).collect();
    assert!(!from.is_empty() && from.iter().all(|id| id.contains("ACCOUNT/CLASS-OBJECT/INITIALIZATION")), "{from:?}");
    // Statements which use nothing of the class object are of the class. Without CLASS-OBJECT they are of the class object if there is a
    // LOCAL-STORAGE SECTION, which no method can use then (format 2 of 17.4, HRLHLHOOXT04).
    let class_object = "CLASS-OBJECT.\nOBJECT-STORAGE SECTION.\n01 Made PIC 9 VALUE 0.\nEND CLASS-OBJECT.\n";
    let initialization = Some("program:ACCOUNT/CLASS-OBJECT/INITIALIZATION");
    for (format, section, unit) in [(1, "WORKING-STORAGE", None), (1, "LOCAL-STORAGE", None), (2, "WORKING-STORAGE", None), (2, "LOCAL-STORAGE", initialization)] {
        let (in_body, paragraph) = if format == 1 { ("", class_object) } else { ("OBJECT-STORAGE SECTION.\n01 Made PIC 9 VALUE 0.\n", "") };
        let data = format!("DATA DIVISION.\n{section} SECTION.\n01 Own PIC 9 VALUE 0.\n{in_body}PROCEDURE DIVISION.\n    MOVE 5 TO Own\n");
        let class = source.replace("PROCEDURE DIVISION.\n    MOVE 5 TO Made\n", &data).replace(class_object, paragraph);
        let graph = analyzed(&format!("mf-class-initialization-{section}-{format}"), "mf", &class);
        let expected: Vec<&str> = ["program:ACCOUNT", "program:ACCOUNT/CLASS-OBJECT", "program:ACCOUNT/OBJECT"].into_iter().chain(unit).collect();
        assert_eq!(programs(&graph), set(&expected), "{section}, format {format}");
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

/// Overloads which differ only in the type after AS (type-specifier, GUID-C37C8AC1), in the header of the procedure
/// division and in the header of the method (GUID-E8D2C1D1, method-signature): each has its type in its id, whatever
/// their order. In the header of the method BY VALUE is the default, in USING BY REFERENCE (Method Signature of Visual
/// COBOL 12.0). RETURNING is no part of the signature.
#[test]
fn overloads_have_the_type_after_as_in_both_headers_guid_c37c8ac1() {
    let using = |header: &str| format!("METHOD-ID Show.\nPROCEDURE DIVISION{header}.\nDISPLAY 'A'.\nEND METHOD.\n");
    let inline = |header: &str| format!("METHOD-ID Show{header}.\nPROCEDURE DIVISION.\nDISPLAY 'A'.\nEND METHOD.\n");
    let in_using = [
        (using(" USING BY VALUE A AS STRING"), "SHOW(V:STRING)"),
        (using(" USING BY VALUE A AS BINARY-LONG"), "SHOW(V:BINARY-LONG)"),
        (using(" USING BY VALUE A AS BINARY-LONG UNSIGNED"), "SHOW(V:BINARY-LONG UNSIGNED)"),
        (using(" USING A AS STRING"), "SHOW(STRING)"),
        (using(" USING BY OUTPUT A AS STRING"), "SHOW(O:STRING)"),
        (using(" USING BY VALUE A AS STRING OCCURS ANY"), "SHOW(V:STRING[ANY])"),
        (using(" USING BY VALUE A AS STRING B AS BINARY-LONG"), "SHOW(V:STRING,V:BINARY-LONG)"),
        (using(" USING BY VALUE A AS STRING PARAMS B AS STRING OCCURS ANY"), "SHOW(V:STRING,PARAMS:STRING[ANY])"),
        (using(" USING BY VALUE A AS BINARY-SHORT RETURNING R AS STRING"), "SHOW(V:BINARY-SHORT)"),
        (using(" RETURNING R AS STRING"), "SHOW()"),
    ];
    let in_the_name = [
        (inline("(A AS STRING)"), "SHOW(V:STRING)"),
        (inline("(BY VALUE A AS BINARY-LONG)"), "SHOW(V:BINARY-LONG)"),
        (inline("(BY REFERENCE A AS STRING)"), "SHOW(STRING)"),
        // A phrase in parentheses is for its own parameter alone.
        (inline("(REFERENCE A AS STRING B AS STRING)"), "SHOW(STRING,V:STRING)"),
        // TYPE is kept as written.
        (inline("(A AS TYPE STRING)"), "SHOW(V:TYPE STRING)"),
        (inline("(A AS BINARY-LONG SIGNED)"), "SHOW(V:BINARY-LONG SIGNED)"),
        (inline("(A AS STRING OUTPUT B AS BINARY-LONG)"), "SHOW(V:STRING,O:BINARY-LONG)"),
        (inline("(PARAMS A AS STRING OCCURS ANY)"), "SHOW(PARAMS:STRING[ANY])"),
        (inline("(A AS STRING OCCURS 3)"), "SHOW(V:STRING[3])"),
        (inline("(A AS BINARY-SHORT) RETURNING R AS STRING"), "SHOW(V:BINARY-SHORT)"),
        (inline("() RETURNING R AS STRING"), "SHOW()"),
    ];
    for (name, methods) in [("using", in_using.as_slice()), ("name", in_the_name.as_slice())] {
        let mut expected = BTreeSet::from(["program:C1".to_string(), "program:C1/CLASS-OBJECT".to_string()]);
        expected.extend(methods.iter().map(|(_, id)| format!("program:C1/CLASS-OBJECT/{id}")));
        let forward: String = methods.iter().map(|(m, _)| m.as_str()).collect();
        let reversed: String = methods.iter().rev().map(|(m, _)| m.as_str()).collect();
        for (order, text) in [("forward", forward), ("reversed", reversed)] {
            let graph = analyzed(&format!("overloads-as-{name}-{order}"), "mf", &format!("CLASS-ID C1.\n{text}END CLASS C1.\n"));
            assert_eq!(programs(&graph), expected, "{name} {order}");
        }
    }
}

/// USING without a phrase is BY VALUE in an extension method, BY REFERENCE in another (Method Signature of Visual
/// COBOL 12.0, 7q~YZ3dnYR3rTZvKOxVlJA: "except in extension methods where they are passed by value"). A phrase
/// which is written counts, until the next one.
#[test]
fn using_without_a_phrase_is_by_value_in_an_extension_method_7q_yz3dnyr3rtzvkoxvlja() {
    let method = |header: &str, using: &str| format!("METHOD-ID {header}.\nPROCEDURE DIVISION USING {using}.\nDISPLAY 'A'.\nEND METHOD.\n");
    let source = [
        method("M1 EXTENSION", "A AS STRING B AS STRING"),
        method("M2 STATIC EXTENSION", "A AS STRING OUTPUT B AS STRING"),
        method("M3 EXTENSION", "REFERENCE A AS STRING B AS STRING"),
        method("M4 STATIC", "A AS STRING B AS STRING"),
        "METHOD-ID M5 EXTENSION.\nDATA DIVISION.\nLINKAGE SECTION.\n01 A PIC X.\nPROCEDURE DIVISION USING A.\nDISPLAY 'A'.\nEND METHOD.\n".into(),
    ]
    .concat();
    let graph = analyzed("extension", "mf", &format!("CLASS-ID C1 STATIC.\n{source}END CLASS C1.\n"));
    assert_eq!(
        programs(&graph),
        set(&[
            "program:C1",
            "program:C1/CLASS-OBJECT",
            "program:C1/CLASS-OBJECT/M1(V:STRING,V:STRING)",
            "program:C1/CLASS-OBJECT/M2(V:STRING,O:STRING)",
            "program:C1/CLASS-OBJECT/M3(STRING,STRING)",
            "program:C1/CLASS-OBJECT/M4(STRING,STRING)",
            "program:C1/CLASS-OBJECT/M5(V:X)",
        ])
    );
}

/// The interface after FOR is in the id, whatever the order: the classes of Visual COBOL 12.0 which implement one
/// name and signature for each of two interfaces, BasicAlarm (Methods, L~sgAzfTLui2B4yRxcgBDA), TwoIndexers
/// (Indexers, hpb6irkJFZ4S1uqBlYGNUQ) and PropertyReadOnly (Properties, dLahgtQ6pP8hqfYP2Yzl2g). A member without
/// FOR has no such part.
#[test]
fn members_for_two_interfaces_have_the_interface_in_their_ids_l_sgazftlui2b4yrxcgbda() {
    let alarm = |header: &str| format!("METHOD-ID CHECKALARM{header}.\nPROCEDURE DIVISION USING ATIME AS BINARY-LONG.\nDISPLAY 'A'.\nEND METHOD.\n");
    let indexer = |header: &str| {
        format!("INDEXER-ID STRING{header}.\nPROCEDURE DIVISION USING BY VALUE I AS BINARY-LONG.\nGETTER.\nSET PROPERTY-VALUE TO 'A'\nEND INDEXER.\n")
    };
    let property = |header: &str| format!("PROPERTY-ID PROPERTYREADONLY STRING{header}.\nPROCEDURE DIVISION\nGETTER.\nSET PROPERTY-VALUE TO 'A'\nEND PROPERTY.\n");
    let mut members = [
        alarm(" FOR TYPE I1"),
        alarm(" FOR TYPE I2"),
        alarm(""),
        indexer(" FOR TYPE I1"),
        indexer(" FOR TYPE I2"),
        indexer(""),
        property(" FOR I1"),
        property(" FOR I2"),
        property(""),
    ];
    for order in ["forward", "reversed"] {
        let source = format!("CLASS-ID C1 IMPLEMENTS TYPE I1 TYPE I2.\n{}END CLASS C1.\n", members.concat());
        assert_eq!(
            programs(&analyzed(&format!("interfaces-{order}"), "mf", &source)),
            set(&[
                "program:C1",
                "program:C1/CLASS-OBJECT",
                "program:C1/CLASS-OBJECT/CHECKALARM(BINARY-LONG) FOR TYPE I1",
                "program:C1/CLASS-OBJECT/CHECKALARM(BINARY-LONG) FOR TYPE I2",
                "program:C1/CLASS-OBJECT/CHECKALARM(BINARY-LONG)",
                "program:C1/INDEXER(V:BINARY-LONG) FOR TYPE I1",
                "program:C1/INDEXER(V:BINARY-LONG) FOR TYPE I2",
                "program:C1/INDEXER(V:BINARY-LONG)",
                "program:C1/PROPERTYREADONLY FOR I1",
                "program:C1/PROPERTYREADONLY FOR I2",
                "program:C1/PROPERTYREADONLY",
            ]),
            "{order}"
        );
        members.reverse();
    }
}

/// The parameters of an indexer (Indexers of Visual COBOL 12.0, hpb6irkJFZ4S1uqBlYGNUQ) and of an iterator (Method
/// Signature, 7q~YZ3dnYR3rTZvKOxVlJA) are in its id, whatever the order, in both headers. They are BY VALUE without a
/// phrase too, as neither can have reference parameters (COBCH1666). An iterator without parameters has its name alone.
#[test]
fn indexers_and_iterators_have_their_parameters_in_their_ids_hpb6irkjfz4s1uqblygnuq() {
    let indexer = |inline: &str, using: &str| format!("INDEXER-ID STRING{inline}.\n{using}GETTER.\nSET PROPERTY-VALUE TO 'A'\nEND INDEXER.\n");
    let using = |parameters: &str| indexer("", &format!("PROCEDURE DIVISION USING {parameters}.\n"));
    let iterator = |inline: &str, header: &str| format!("ITERATOR-ID EVENS{inline}.\nPROCEDURE DIVISION{header}.\nGOBACK.\nEND ITERATOR.\n");
    let mut members = [
        (using("BY VALUE I AS BINARY-LONG"), "INDEXER(V:BINARY-LONG)"),
        (using("I AS STRING"), "INDEXER(V:STRING)"),
        (using("I AS BINARY-LONG J AS BINARY-LONG"), "INDEXER(V:BINARY-LONG,V:BINARY-LONG)"),
        (indexer(" (I AS BINARY-SHORT)", ""), "INDEXER(V:BINARY-SHORT)"),
        (iterator(" YIELDING RES AS BINARY-LONG", ""), "EVENS"),
        (iterator(" (A AS BINARY-LONG) YIELDING RES AS BINARY-LONG", ""), "EVENS(V:BINARY-LONG)"),
        (iterator("", " USING A AS STRING RETURNING RES AS BINARY-LONG"), "EVENS(V:STRING)"),
    ];
    for order in ["forward", "reversed"] {
        let text: String = members.iter().map(|(m, _)| m.as_str()).collect();
        let mut expected = BTreeSet::from(["program:C1".to_string()]);
        expected.extend(members.iter().map(|(_, id)| format!("program:C1/{id}")));
        assert_eq!(programs(&analyzed(&format!("indexers-{order}"), "mf", &format!("CLASS-ID C1.\n{text}END CLASS C1.\n"))), expected, "{order}");
        members.reverse();
    }
}

/// An operator of a class is a program of its own, with its symbol and signature in its id, whatever the order (HRLHLHPDFX11).
/// Two conversions can differ in what they return alone, as "either the formal parameter or the return value must be of the
/// class", so that is in theirs. The statements belong to the operator, not to the class.
#[test]
fn operators_have_their_symbol_and_signature_in_their_ids_hrlhlhpdfx11() {
    let inline = |head: &str, returned: &str| format!("OPERATOR-ID {head} RETURNING R AS {returned}.\nDISPLAY 'A'\nEND OPERATOR.\n");
    let using = |symbol: &str, using: &str| format!("OPERATOR-ID {symbol}.\nPROCEDURE DIVISION USING {using} RETURNING R AS TYPE C1.\nDISPLAY 'A'.\nEND OPERATOR.\n");
    let mut members = [
        (inline("+ (A AS TYPE C1, B AS TYPE C1)", "TYPE C1"), "OPERATOR +(V:TYPE C1,V:TYPE C1)"),
        (inline("+ (A AS TYPE C1, B AS BINARY-LONG)", "TYPE C1"), "OPERATOR +(V:TYPE C1,V:BINARY-LONG)"),
        (inline("/ (A AS TYPE C1, B AS TYPE C1)", "TYPE C1"), "OPERATOR %2F(V:TYPE C1,V:TYPE C1)"),
        (inline("<> (A AS TYPE C1, B AS TYPE C1)", "CONDITION-VALUE"), "OPERATOR <>(V:TYPE C1,V:TYPE C1)"),
        (inline("= EXTENSION (A AS STRING, B AS TYPE C1)", "CONDITION-VALUE"), "OPERATOR =(V:STRING,V:TYPE C1)"),
        (using("-", "BY VALUE A AS TYPE C1"), "OPERATOR -(V:TYPE C1)"),
        (using("B-NOT", "A AS TYPE C1"), "OPERATOR B-NOT(TYPE C1)"),
        (inline("IMPLICIT (A AS TYPE C1)", "STRING"), "OPERATOR IMPLICIT(V:TYPE C1) RETURNING STRING"),
        (inline("IMPLICIT (A AS TYPE C1)", "BINARY-LONG"), "OPERATOR IMPLICIT(V:TYPE C1) RETURNING BINARY-LONG"),
        (using("EXPLICIT", "BY VALUE A AS STRING"), "OPERATOR EXPLICIT(V:STRING) RETURNING TYPE C1"),
    ];
    for order in ["forward", "reversed"] {
        let text: String = members.iter().map(|(m, _)| m.as_str()).collect();
        let mut expected = BTreeSet::from(["program:C1".to_string()]);
        expected.extend(members.iter().map(|(_, id)| format!("program:C1/{id}")));
        let graph = analyzed(&format!("operators-{order}"), "mf", &format!("CLASS-ID C1.\n{text}END CLASS C1.\n"));
        assert_eq!(programs(&graph), expected, "{order}");
        let (statements, twice) = ids(&graph, "Statement");
        assert!(twice.is_empty() && statements.len() == members.len() && statements.iter().all(|s| s.starts_with("statement:C1/OPERATOR ")), "{order}: {statements:?}");
        members.reverse();
    }
}

/// The type parameters of a generic method (Generic Using Phrase of Visual COBOL 12.0, oYk5~qKmqOPv4yHTvyxJdw)
/// are not in its id, as no page tells of two methods which differ only in them: the second is `~2`.
#[test]
fn type_parameters_are_not_in_the_id_oyk5_qkmqopv4yhtvyxjdw() {
    let min = |header: &str| format!("METHOD-ID MIN{header}.\nPROCEDURE DIVISION USING BY VALUE A AS STRING.\nDISPLAY 'A'.\nEND METHOD.\n");
    let graph = analyzed("generic", "mf", &format!("CLASS-ID C1.\n{}{}END CLASS C1.\n", min(""), min(" USING T STATIC")));
    assert_eq!(programs(&graph), set(&["program:C1", "program:C1/CLASS-OBJECT", "program:C1/CLASS-OBJECT/MIN(V:STRING)", "program:C1/CLASS-OBJECT/MIN(V:STRING)~2"]));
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
    for id in ["program:C1/INDEXER(V:BINARY-LONG)", "program:C1/P1", "program:C1/EVENS"] {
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

/// A parameter in the WORKING-STORAGE SECTION gets the contents of the argument (HRLHLHDPF602): `using` of the program and of its
/// entry names it as one of the LINKAGE SECTION.
#[test]
fn a_parameter_in_working_storage_hrlhlhdpf602() {
    let source = "IDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 X PIC X(3).\n01 Y PIC X(3).\n\
                  PROCEDURE DIVISION.\n    CALL \"S\" USING X Y\n    GOBACK.\nEND PROGRAM M.\n\
                  IDENTIFICATION DIVISION.\nPROGRAM-ID. S.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 A PIC X(3).\nLINKAGE SECTION.\n01 B PIC X(3).\n\
                  PROCEDURE DIVISION USING A B.\n    DISPLAY A B\n    GOBACK.\nEND PROGRAM S.\n";
    let graph = analyzed("mf-ws-parameter", "mf", source);
    let program = graph.iter().find(|v| v["type"] == "node" && v["id"] == "program:S").unwrap();
    assert_eq!(program["properties"]["using"], serde_json::json!(["data:S/A", "data:S/B"]), "{program}");
    // Nothing goes back from the copy.
    let passes = graph.iter().filter(|v| v["label"] == "PASSES").map(|v| v["properties"]["id"].as_str().unwrap().to_string());
    assert_eq!(passes.collect::<BTreeSet<_>>(), set(&["data:M/X PASSES data:S/A", "data:M/Y PASSES data:S/B", "data:S/B PASSES data:M/Y"]));
}

/// A CALL by the name after AS in the PROGRAM-ID paragraph is of that program (HRLHLHPDFX02): its only name for others.
#[test]
fn a_call_by_the_external_name_hrlhlhpdfx02() {
    let source = "IDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nPROCEDURE DIVISION.\n    CALL \"EXTY\"\n    GOBACK.\nEND PROGRAM M.\n\
                  IDENTIFICATION DIVISION.\nPROGRAM-ID. S2 AS \"EXTY\".\nPROCEDURE DIVISION.\n    GOBACK.\nEND PROGRAM S2.\n";
    let graph = analyzed("mf-external-name", "mf", source);
    let program = graph.iter().find(|v| v["type"] == "node" && v["id"] == "program:S2").unwrap();
    assert_eq!(program["properties"]["entries"], serde_json::json!(["EXTY"]), "{program}");
    let called: Vec<&serde_json::Value> = graph.iter().filter(|v| v["label"] == "CALLS").collect();
    assert!(called.len() == 1 && called[0]["end"]["id"] == "program:S2", "{called:?}");
}

/// Two paragraphs of one name in a section, and two outside sections, are valid if no statement names them (HRLHLHCLANU045F001): the later one has
/// `~2` in its ids, so that each
/// has its own statements, in the graph and in the coverage file of `run`.
#[test]
fn paragraphs_of_one_name_have_their_own_ids_hrlhlhclanu045f001() {
    let root = folder("paragraphs-of-one-name");
    let source = "IDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nPROCEDURE DIVISION.\nQ. DISPLAY \"0\".\nQ. DISPLAY \"1\".\n\
                  MAIN SECTION.\nP. DISPLAY \"2\".\nP. DISPLAY \"3\" DISPLAY \"4\".\nR. DISPLAY \"5\".\nEND1 SECTION.\nP. DISPLAY \"6\".\nSTOP RUN.\nEND PROGRAM M.\n";
    let graph = analyzed_files(&root, "mf", &[("m.cbl", source)]);
    let run = Command::new(env!("CARGO_BIN_EXE_cobaltite")).current_dir(&root).args(["run", "--free-format", "--dialect", "mf", "--coverage=cov.json", "m.cbl"]).output().unwrap();
    assert_eq!(String::from_utf8_lossy(&run.stdout).lines().collect::<String>(), "0123456", "{}", String::from_utf8_lossy(&run.stderr));
    let coverage: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(root.join("cov.json")).unwrap()).unwrap();
    let _ = std::fs::remove_dir_all(&root);
    let paragraphs = ["M//Q", "M//Q~2", "M/MAIN/P", "M/MAIN/P~2", "M/MAIN/R", "M/END1/P"].map(|p| format!("paragraph:{p}"));
    let statements = ["M//Q#1", "M//Q~2#1", "M/MAIN/P#1", "M/MAIN/P~2#1", "M/MAIN/P~2#2", "M/MAIN/R#1", "M/END1/P#1", "M/END1/P#2"].map(|s| format!("statement:{s}"));
    for (label, expected) in [("Paragraph", &paragraphs[..]), ("Statement", &statements[..])] {
        assert_eq!(ids(&graph, label), (expected.iter().cloned().collect(), Vec::new()));
    }
    let covered = |key: &str, kind: &str| -> Vec<String> {
        let all = coverage["programs"][0][key].as_array().unwrap().iter().map(|v| v["id"].as_str().unwrap().to_string());
        all.filter(|id| id.starts_with(kind)).collect()
    };
    assert_eq!((covered("procedures", "paragraph:"), covered("statements", "statement:")), (paragraphs.to_vec(), statements.to_vec()));
    // The name is as written.
    let second = graph.iter().find(|v| v["type"] == "node" && v["id"] == "paragraph:M/MAIN/P~2").unwrap();
    assert_eq!(second["properties"]["name"], "P");
}
