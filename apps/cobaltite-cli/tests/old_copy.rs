//! OLDCOPY of Micro Focus (HRCDRHCDIR90): the rows of `design/cases/mf-oldcopy.tsv` which are about more than one program, dialect or
//! command. The others are programs of `source_cases.json`.

use std::fs;
use std::path::PathBuf;
use std::process::{Command, Stdio};

use serde_json::Value;

struct Folder(PathBuf);

impl Folder {
    fn new(name: &str) -> Folder {
        let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("old-copy-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(&folder).unwrap();
        let f = Folder(folder);
        f.write("ELEM.cpy", "       01 OLD PIC X(5) VALUE \"hello\".\n");
        f.write("RED.cpy", "       01 OLD REDEFINES Y.\n           05 R PIC X(4).\n");
        f.write("VAL.cpy", "           VALUE \"abcd\".\n");
        f.write("COPYPROD.cpy", PRODUCT);
        f
    }

    fn write(&self, name: &str, text: &str) {
        fs::write(self.0.join(name), text).unwrap();
    }

    /// `cobaltite` in this folder: its exit status, what it shows, and its messages.
    fn runs(&self, arguments: &[&str]) -> (Option<i32>, String, String) {
        let o = Command::new(env!("CARGO_BIN_EXE_cobaltite")).env_remove("COBCPY").args(arguments).current_dir(&self.0).stdin(Stdio::null()).output().unwrap();
        let text = |b: Vec<u8>| String::from_utf8(b).unwrap().replace("\r\n", "\n");
        (o.status.code(), text(o.stdout), text(o.stderr))
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        if !std::thread::panicking() {
            let _ = fs::remove_dir_all(&self.0);
        }
    }
}

const PRODUCT: &str = "       01 PROD-CD.\n           05 ITEM-NAME PIC X(5) VALUE \"AAAAA\".\n           05 ITEM-NUMBER PIC 9(5) VALUE 35.\n";

fn program(set: &str, data: &str, shown: &str) -> String {
    format!("{set}       IDENTIFICATION DIVISION.\n       PROGRAM-ID. A.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n{data}       PROCEDURE DIVISION.\n           DISPLAY {shown}.\n           GOBACK.\n")
}

const SET: &str = "      $SET OLDCOPY\n";
const P: &str = "       01 P COPY ELEM.\n";
const REFUSED: &str = "       01 Y PIC X(4).\n       01 X REDEFINES Y COPY RED.\n       01 Z PIC X(4) COPY VAL.\n       01 P COPY ELEM.\n";
const MF: [&str; 3] = ["--dialect", "MF", "--preprocess"];

/// OLC-033: also in the directives of a project.
#[test]
fn in_the_directives_of_a_project_hrcdrhcdir90() {
    let f = Folder::new("project");
    f.write("A.cbl", &program("", P, "P"));
    f.write("cobaltite.toml", "[project]\nsources = [\".\"]\n\n[source]\nformat = \"fixed\"\ndialect = \"mf\"\ndirectives = ['OLDCOPY']\n");
    let (code, out, errors) = f.runs(&["run", "--project", ".", "A.cbl"]);
    assert!(code == Some(0) && out.trim() == "hello", "{code:?} {out}{errors}");
}

/// OLC-036: taken for each release; the form with a value is none (HRCDRHCDIR90).
#[test]
fn for_each_release_hrcdrhcdir90() {
    let f = Folder::new("releases");
    f.write("A.cbl", &program(SET, P, "P"));
    for release in ["MF:OC-4.1", "MF:SX-2.2", "MF:SX-4.0-SP2", "MF:VC-2.1", "MF:VC-2.3-U2", "MF:VC-5.0", "MF:VC-11.0", "MF:VC-12.0"] {
        let (code, out, errors) = f.runs(&["check", "--dialect", release, "--rules", "MF", "--preprocess", "A.cbl"]);
        assert!(code == Some(0) && !format!("{out}{errors}").contains("OLDCOPY"), "{release}: {code:?} {out}{errors}");
        let (_, layout, errors) = f.runs(&["layout", "--dialect", release, "--rules", "MF", "--preprocess", "A.cbl"]);
        assert!(layout.lines().any(|l| l.split_whitespace().any(|w| w == "P")) && !layout.contains("OLD") && !layout.contains('?'), "{release}: {layout}{errors}");
    }
    f.write("A.cbl", &program("      $SET OLDCOPY\"1\"\n", P, "P"));
    let (code, out, errors) = f.runs(&[&["run"], &MF[..], &["A.cbl"]].concat());
    assert!(code == Some(1) && out.is_empty() && errors.contains("OLDCOPY\"1\""), "{code:?} {out}{errors}");
}

/// OLC-041: the directive is of Micro Focus alone.
#[test]
fn not_for_other_dialects() {
    let f = Folder::new("dialects");
    f.write("A.cbl", &program("", P, "P"));
    for dialect in ["IBM", "GC"] {
        let (code, out, errors) = f.runs(&["run", "--dialect", dialect, "--preprocess", "A.cbl"]);
        assert!(code == Some(1) && out.is_empty() && !errors.contains("UDI031") && !errors.contains("OLDCOPY"), "{dialect}: {code:?} {out}{errors}");
    }
}

/// OLC-058 and OLC-059: `run`, `compile` and `java` end with 1, show and write nothing, and tell of each of the two statements which are
/// refused, once and at its place, and not of the third; `check` and `lint` tell it as a warning.
#[test]
fn two_refused_statements_and_one_which_is_taken() {
    let f = Folder::new("refused");
    f.write("A.cbl", &program(SET, REFUSED, "\"RAN\""));
    let messages = ["not supported: COPY RED with OLDCOPY, at ", "A.cbl:7:25: the entry before it has REDEFINES", "not supported: COPY VAL with OLDCOPY, at ", "A.cbl:8:22: the entry before it has more than"];
    let tells = |text: &str| messages.iter().all(|m| text.matches(m).count() == 1) && text.matches("(UDI031 ").count() == 2 && !text.contains("COPY ELEM");
    for (command, more) in [("run", &[][..]), ("compile", &["-o", "made"]), ("java", &["-o", "made"])] {
        let (code, out, errors) = f.runs(&[&[command], &MF[..], &["A.cbl"], more].concat());
        assert!(code == Some(1) && out.is_empty() && tells(&errors) && !f.0.join("made").exists(), "{command}: {code:?} {out}{errors}");
    }
    for command in ["check", "lint"] {
        let (code, out, errors) = f.runs(&[&[command], &MF[..], &["A.cbl"]].concat());
        assert!(code == Some(0) && tells(&errors) && errors.contains(": warning: not supported: COPY RED"), "{command}: {code:?} {out}{errors}");
    }
    let (code, out, errors) = f.runs(&[&["check", "--json"], &MF[..], &["A.cbl"]].concat());
    let document: Value = serde_json::from_str(&out).unwrap_or_else(|e| panic!("{e}: {out}{errors}"));
    let told: Vec<&Value> = document["diagnostics"].as_array().unwrap().iter().filter(|d| d["text"].as_str().unwrap().contains("with OLDCOPY")).collect();
    assert!(code == Some(0) && told.len() == 2 && told.iter().all(|d| d["severity"] == "warning"), "{document:#}");
}

/// OLC-060: what the other commands make of the example of the vendor (zzo1742953059363).
#[test]
fn the_other_commands_zzo1742953059363() {
    let f = Folder::new("commands");
    fs::create_dir_all(f.0.join("src")).unwrap();
    let source = program(SET, "       01 PRODUCT-CODE COPY COPYPROD.\n", "PRODUCT-CODE ITEM-NAME ITEM-NUMBER");
    f.write("src/A.cbl", &source);
    f.write("cobaltite.toml", "[project]\nname = \"p\"\nsources = [\"src\"]\n\n[source]\nformat = \"fixed\"\ndialect = \"mf\"\n\n[copybooks]\npaths = [\".\"]\n");
    let project = |arguments: &[&str]| {
        let (code, out, errors) = f.runs(arguments);
        assert_eq!(code, Some(0), "{arguments:?}: {out}{errors}");
        (out, errors)
    };
    let (layout, _) = project(&["layout", "--dialect", "MF", "--preprocess", "-I", ".", "src/A.cbl"]);
    let row = |name: &str| layout.lines().find(|l| l.split_whitespace().any(|w| w == name)).unwrap_or_else(|| panic!("{name}: {layout}")).split_whitespace().map(String::from).collect::<Vec<_>>();
    assert!(row("PRODUCT-CODE").contains(&"10".to_string()) && row("ITEM-NUMBER").contains(&"5".to_string()) && !layout.contains("PROD-CD"), "{layout}");
    let (uses, _) = project(&["uses", "--dialect", "MF", "--preprocess", "-I", ".", "src/A.cbl"]);
    assert!(uses.contains("PRODUCT-CODE") && !uses.contains("PROD-CD"), "{uses}");

    // No finding which the program written out does not have.
    let findings = |source: &str| {
        f.write("src/A.cbl", source);
        let (_, out, errors) = f.runs(&["lint", "--project", ".", "src/A.cbl"]);
        (out + &errors).lines().filter_map(|l| Some(l.split_once(": ")?.1.to_string())).collect::<Vec<_>>()
    };
    let written_out = source.replace(SET, "").replace("       01 PRODUCT-CODE COPY COPYPROD.\n", &PRODUCT.replace("PROD-CD", "PRODUCT-CODE"));
    assert_eq!(findings(&source), findings(&written_out));
    f.write("src/A.cbl", &source);

    let (copies, _) = project(&["find", "--project", ".", "copies", "COPYPROD"]);
    assert!(copies.contains("A.cbl") && copies.contains('6'), "{copies}");
    let out = f.0.join("graph");
    project(&["analyze", "--project", ".", "--compress", "none", "-o", out.to_str().unwrap()]);
    let graph: Vec<Value> = fs::read_to_string(out.join("graph.ndjson")).unwrap().lines().map(|l| serde_json::from_str(l).unwrap()).collect();
    let copy = graph.iter().find(|v| v["label"] == "COPIES").unwrap_or_else(|| panic!("no COPIES edge"));
    assert_eq!(copy["properties"]["line"], 6, "{copy}");
    assert!(graph.iter().any(|v| v["properties"]["name"] == "PRODUCT-CODE") && !graph.iter().any(|v| v["properties"]["name"] == "PROD-CD"));
    project(&["format", "--project", ".", "src/A.cbl"]);
    assert!(fs::read_to_string(f.0.join("src/A.cbl")).unwrap().contains("PRODUCT-CODE COPY COPYPROD."));
}

/// OLC-094: each refusal R1 to R11 is told by lint and in the graph, and the words which OLDCOPY takes away are in no other finding.
#[test]
fn each_refusal_in_lint_and_the_graph() {
    let cases: Vec<Value> = serde_json::from_str(include_str!("source_cases.json")).unwrap();
    let mut whole = String::new();
    for id in ["065b", "045", "046a", "043a", "042a", "044", "048a", "049", "051a", "064a", "052a"] {
        let case = cases.iter().find(|c| c["id"] == format!("OLC-{id}")).unwrap();
        let f = Folder::new(&format!("each-{id}"));
        for (name, lines) in case["files"].as_object().unwrap() {
            f.write(name, &lines.as_array().unwrap().iter().map(|l| l.as_str().unwrap()).collect::<Vec<_>>().join("\n"));
        }
        let told = case["told"].as_str().unwrap();
        let (_, out, errors) = f.runs(&[&["lint"], &MF[..], &["a.cbl"]].concat());
        assert!(errors.contains(told) && errors.contains(": warning: not supported: COPY "), "{id}: {out}{errors}");
        assert!(!out.contains("OLD "), "{id}: {out}");
        f.write("cobaltite.toml", "[project]\nname = \"p\"\nsources = [\".\"]\n\n[source]\nformat = \"fixed\"\ndialect = \"mf\"\n");
        let graph = f.0.with_extension("graph");
        let (_, _, errors) = f.runs(&["analyze", "--project", ".", "--compress", "none", "-o", graph.to_str().unwrap()]);
        let manifest: Value = serde_json::from_str(&fs::read_to_string(graph.join("manifest.json")).unwrap()).unwrap();
        let warnings = manifest["units"]["a.cbl"]["warnings"].as_array().unwrap_or_else(|| panic!("{id}: {errors}"));
        assert_eq!(warnings.iter().filter(|w| w["severity"] == "warning" && w["text"].as_str().unwrap().contains(told)).count(), 1, "{id}: {warnings:?}");
        fs::remove_dir_all(&graph).unwrap();
        whole.push_str(told);
    }
    assert_eq!(whole.matches("(UDI031 ").count(), 10);
}

/// OLC-095: without preprocessing the general refusal of a COPY left in the text stops the program (design/copy-replace.md).
#[test]
fn without_preprocessing() {
    let f = Folder::new("not-read");
    f.write("A.cbl", &program(SET, "       01 X PIC X(4) COPY VAL.\n", "\"RAN\""));
    for (command, more) in [("run", &[][..]), ("compile", &["-o", "made"]), ("java", &["-o", "made"])] {
        let (code, out, errors) = f.runs(&[&[command, "--dialect", "MF", "A.cbl"], more].concat());
        assert!(code == Some(1) && out.is_empty() && errors.contains("something is missing here: COPY VAL. (its text is not in the program") && !errors.contains("UDI031"), "{command}: {code:?} {out}{errors}");
    }
}
