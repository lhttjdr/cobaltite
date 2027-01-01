//! What `check --json` tells about reading and preprocessing a source is in the manifest of `cobaltite analyze` too
//! (docs/ai/graph-export/units.md, `warnings` of a unit entry).

mod selection;

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::Command;

use serde_json::{json, Value};

/// A project in a folder of its own; an output folder is beside it, as one in it would be read.
struct Project(PathBuf);

impl Project {
    fn new(name: &str, toml: &str) -> Project {
        let root = std::env::temp_dir().join(format!("cobaltite-graph-warnings-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let p = Project(root.join("p"));
        p.write("cobaltite.toml", toml.as_bytes());
        p
    }

    fn write(&self, name: &str, text: &[u8]) {
        let path = self.0.join(name);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }

    fn run(&self, args: &[&str]) -> (Option<i32>, String, String) {
        let mut c = Command::new(env!("CARGO_BIN_EXE_cobaltite"));
        for name in ["COBDIR", "COBOPT", "COBCPY", "MFCROW_DISABLE", "MFCROW_CONFIG", "ORACLE_HOME"] {
            c.env_remove(name);
        }
        let out = c.current_dir(&self.0).args(args).output().unwrap();
        (out.status.code(), String::from_utf8_lossy(&out.stdout).into_owned(), String::from_utf8_lossy(&out.stderr).into_owned())
    }

    /// The units of the manifest of `analyze`, and its standard error.
    fn analyze(&self, out: &str, more: &[&str]) -> (Value, String) {
        let out = self.0.parent().unwrap().join(out);
        let (code, _, err) = self.run(&[&["analyze", "--project", ".", "-o", out.to_str().unwrap()], more].concat());
        assert_eq!(code, Some(0), "{err}");
        let manifest: Value = serde_json::from_str(&std::fs::read_to_string(out.join("manifest.json")).unwrap()).unwrap();
        (manifest["units"].clone(), err)
    }

    fn check(&self, files: &[&str]) -> Vec<Value> {
        let (_, out, err) = self.run(&[&["check", "--json", "--project", "."], files].concat());
        let document: Value = serde_json::from_str(&out).unwrap_or_else(|e| panic!("{e}: {out} {err}"));
        document["diagnostics"].as_array().unwrap().clone()
    }
}

impl Drop for Project {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(self.0.parent().unwrap());
    }
}

fn settings(dialect: &str, more: &str) -> String {
    format!("[project]\nname = \"t\"\nsources = [\".\"]\n\n[source]\nformat = \"fixed\"\ndialect = \"{dialect}\"\n{more}")
}

fn program(name: &str, data: &str) -> String {
    format!("       IDENTIFICATION DIVISION.\n       PROGRAM-ID. {name}.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n{data}       PROCEDURE DIVISION.\n           GOBACK.\n")
}

/// Those of check with the kinds; without "Could not parse", which is in `errors` of the unit.
fn of_kinds<'a>(told: &'a [Value], kinds: &[&str]) -> Vec<&'a Value> {
    told.iter().filter(|d| kinds.iter().any(|k| d["kind"] == *k) && d["id"] != "check.syntax.unparsable").collect()
}

/// A NUL which is not supported (GUID-4B78F3D5) is told with the text of check, with preprocessing and without, also alone on its line, once.
#[test]
fn line_which_is_not_supported_is_told_guid_4b78f3d5() {
    for (more, line) in [("", "       \0 "), ("\n[copybooks]\nexpand = false\n", "       \0 "), ("", "\0")] {
        let p = Project::new("null", &settings("mf", more));
        p.write("N.cbl", program("N", &format!("      *> A\n       01 X PIC X.\n{line}\n")).as_bytes());
        let told = p.check(&["N.cbl"]);
        let told = of_kinds(&told, &["syntax"]);
        assert!(told.iter().any(|d| d["text"].as_str().unwrap().contains("a NUL character")), "{told:?}");
        let (units, err) = p.analyze("out", &[]);
        assert_eq!(units["N.cbl"]["warnings"].as_array().unwrap().iter().collect::<Vec<_>>(), told, "{more}");
        assert!(err.contains("N.cbl: warning: ") && err.contains("a NUL character"), "{err}");
    }
}

/// A source which cannot be parsed: its unit says so in `errors`, has the error of the parser with its place in `warnings`, is
/// `incomplete` and has the program before the place, not the one after it; the other units are there. A run on a base (`--base`)
/// which parses it tells it too, and one which reuses it keeps it.
#[test]
fn source_which_cannot_be_parsed_is_an_error_of_its_unit() {
    let p = Project::new("unparsable", &settings("mf", ""));
    p.write("BAD.cbl", format!("{}       END PROGRAM A.\n       THIS IS NOT COBOL.\n{}", program("A", ""), program("C", "")).as_bytes());
    p.write("OK.cbl", program("B", "").as_bytes());
    let told = p.check(&["BAD.cbl"]);
    let told = of_kinds(&told, &["syntax"]);
    assert!(told.iter().any(|d| d["severity"] == "error" && d["id"] == "check.syntax.error" && d["position"]["line"].is_u64()), "{told:?}");
    let expect = |unit: &Value| {
        assert!(unit["errors"].as_array().unwrap().len() == 1 && unit["errors"][0].as_str().unwrap().ends_with("BAD.cbl: could not be parsed"), "{unit}");
        assert_eq!((&unit["programs"], &unit["incomplete"], &unit["kept"], &unit["cut"]), (&json!(["program:A"]), &json!(true), &Value::Null, &Value::Null), "{unit}");
        assert_eq!(unit["warnings"].as_array().unwrap().iter().collect::<Vec<_>>(), told);
    };
    let (units, err) = p.analyze("base", &[]);
    expect(&units["BAD.cbl"]);
    let ok = &units["OK.cbl"];
    assert_eq!((&ok["programs"], &ok["errors"], &ok["incomplete"]), (&json!(["program:B"]), &json!([]), &Value::Null), "{ok}");
    let is_told = |err: &str| err.contains("BAD.cbl: could not be parsed") && err.contains(": error: Incomplete parse.");
    assert!(is_told(&err), "{err}");
    let base = p.0.parent().unwrap().join("base").join("manifest.json");
    let (units, err) = p.analyze("reused", &["--base", base.to_str().unwrap()]);
    expect(&units["BAD.cbl"]);
    assert!(!is_told(&err), "{err}");
    p.write("BAD.cbl", format!("{}       END PROGRAM A.\n       THIS IS NOT COBOL.\n{}\n", program("A", ""), program("C", "")).as_bytes());
    let (units, err) = p.analyze("upper", &["--base", base.to_str().unwrap()]);
    expect(&units["BAD.cbl"]);
    assert!(is_told(&err), "{err}");
}

/// Reads a file of the output as JSON lines.
fn lines(dir: &Path, name: &str) -> Vec<Value> {
    let text = std::fs::read_to_string(dir.join(name)).unwrap();
    text.lines().map(|l| serde_json::from_str(l).unwrap()).collect()
}

/// A file of two programs which cannot be parsed any more after the first, or is refused for its line endings, in an upper layer:
/// what is missing now is not told as removed. It stays as the base has it, with its vertices and the calls from other files, is
/// named in `kept`, and `changes.json` says that the unit is incomplete. A program which another file has now was moved there.
/// Without the error the unit is whole again.
#[test]
fn programs_missing_in_an_incomplete_unit_stay_in_an_upper_layer() {
    let p = Project::new("kept", &settings("mf", ""));
    let two = |between: &str| format!("{}       END PROGRAM A.\n{between}{}       END PROGRAM B.\n", program("A", ""), program("B", "       01 ITEM PIC X.\n"));
    p.write("TWO.cbl", two("").as_bytes());
    p.write("CALLER.cbl", program("C", "").replace("GOBACK", "CALL \"B\"").as_bytes());
    p.analyze("base", &["--compress", "none"]);
    let top = p.0.parent().unwrap().to_path_buf();
    let base = top.join("base").join("manifest.json");
    let upper = |out: &str| {
        let (units, err) = p.analyze(out, &["--compress", "none", "--base", base.to_str().unwrap()]);
        let changes: Value = serde_json::from_str(&std::fs::read_to_string(top.join(out).join("changes.json")).unwrap()).unwrap();
        (units, err, changes, lines(&top.join(out), "upsert.jsonl"), lines(&top.join(out), "delete.jsonl"))
    };
    let has = |upsert: &[Value], id: &str| upsert.iter().filter(|v| v["id"] == id).count();
    let mixed = two("").replacen('\n', "\r\n", 3);
    for (name, source, programs, kept) in [
        ("broken", two("       THIS IS NOT COBOL.\n"), json!(["program:A", "program:B"]), json!(["program:B"])),
        ("refused", mixed, json!(["program:A", "program:B"]), json!(["program:A", "program:B"])),
    ] {
        p.write("TWO.cbl", source.as_bytes());
        let (units, err, changes, upsert, delete) = upper(name);
        let unit = &units["TWO.cbl"];
        assert_eq!((&unit["programs"], &unit["kept"], &unit["incomplete"]), (&programs, &kept, &json!(true)), "{name}: {unit}");
        assert!(!unit["errors"].as_array().unwrap().is_empty(), "{name}: {unit}");
        assert!(err.contains("TWO.cbl: kept as the base has them") && err.contains("program:B"), "{name}: {err}");
        assert_eq!(changes, json!({"added": [], "changed": [{"unit": "TWO.cbl", "programs": programs, "incomplete": true}], "removed": []}), "{name}");
        assert_eq!(delete, [json!({"type": "delete", "unit": "TWO.cbl"})], "{name}");
        // The unit is deleted and written again as a whole, each vertex once.
        for id in ["program:A", "program:B", "data:B/ITEM"] {
            assert_eq!(has(&upsert, id), 1, "{name}: {id}");
        }
        assert!(upsert.iter().any(|v| v["label"] == "DEFINES" && v["end"]["id"] == "data:B/ITEM"), "{name}");
        // The CALL of the other file still goes to it.
        assert!(upsert.iter().any(|v| v["label"] == "CALLS" && v["end"]["id"] == "program:B"), "{name}");
        assert_eq!(units["CALLER.cbl"]["not_found"], json!([]), "{name}");
    }
    p.write("TWO.cbl", two("       THIS IS NOT COBOL.\n").as_bytes());
    p.write("MOVED.cbl", program("B", "").as_bytes());
    let (units, _, _, upsert, _) = upper("moved");
    assert_eq!((&units["TWO.cbl"]["programs"], &units["TWO.cbl"]["kept"]), (&json!(["program:A"]), &Value::Null), "{units}");
    assert_eq!((&units["MOVED.cbl"]["programs"], has(&upsert, "program:B"), has(&upsert, "data:B/ITEM")), (&json!(["program:B"]), 1, 0));
    std::fs::remove_file(p.0.join("MOVED.cbl")).unwrap();
    p.write("TWO.cbl", (two("") + "\n").as_bytes());
    let (units, _, changes, _, _) = upper("whole");
    let unit = &units["TWO.cbl"];
    assert_eq!((&unit["programs"], &unit["incomplete"], &unit["kept"], &unit["errors"]), (&json!(["program:A", "program:B"]), &Value::Null, &Value::Null, &json!([])));
    assert_eq!(changes["changed"], json!([{"unit": "TWO.cbl", "programs": ["program:A", "program:B"]}]));
}

/// A, then B with the programs H and I in it; `at` is a line in the middle of I, which calls A after it.
fn nested(at: &str) -> String {
    let of = |name: &str, data: &str, statements: &str| program(name, data).replace("           GOBACK.\n", statements);
    [
        of("A", "", "           GOBACK.\n       END PROGRAM A.\n"),
        of("B", "       01 ITEM PIC X.\n", "           DISPLAY ITEM.\n           CALL \"I\".\n           GOBACK.\n"),
        of("H", "", "           GOBACK.\n       END PROGRAM H.\n"),
        of("I", "       01 LATE PIC X.\n", &format!("           DISPLAY \"I\".\n{at}           MOVE \"X\" TO LATE.\n           CALL \"A\".\n           GOBACK.\n       END PROGRAM I.\n       END PROGRAM B.\n")),
    ]
    .concat()
}

const BROKEN: &str = "           THIS IS NOT COBOL.\n";

/// The ids of the programs of the lines which have `cut`.
fn cut_in(lines: &[Value]) -> Vec<&str> {
    let mut ids: Vec<&str> = lines.iter().filter(|v| v["type"] == "node" && v["properties"]["cut"] == true).map(|v| v["id"].as_str().unwrap()).collect();
    ids.sort();
    ids
}

/// An error in the middle of a program which is in another one: both are cut, as neither has its end, in the graph and in `cut`
/// of the unit. The programs before them are whole, the one in the same program too.
#[test]
fn error_in_a_program_marks_it_as_cut() {
    let p = Project::new("cut", &settings("mf", ""));
    p.write("N.cbl", nested(BROKEN).as_bytes());
    let (units, _) = p.analyze("base", &["--compress", "none"]);
    let unit = &units["N.cbl"];
    assert_eq!((&unit["programs"], &unit["incomplete"]), (&json!(["program:A", "program:B", "program:B/H", "program:B/I"]), &json!(true)), "{unit}");
    assert_eq!((&unit["cut"], &unit["kept"]), (&json!(["program:B", "program:B/I"]), &Value::Null), "{unit}");
    let graph = lines(&p.0.parent().unwrap().join("base"), "graph.ndjson");
    assert_eq!(cut_in(&graph), ["program:B", "program:B/I"]);
    // What is missing: the CALL after the error.
    assert!(!graph.iter().any(|v| v["label"] == "CALLS" && v["end"]["id"] == "program:A"));
    p.write("N.cbl", nested("").as_bytes());
    let (units, _) = p.analyze("whole", &["--compress", "none"]);
    assert_eq!((&units["N.cbl"]["cut"], &units["N.cbl"]["incomplete"]), (&Value::Null, &Value::Null));
    let graph = lines(&p.0.parent().unwrap().join("whole"), "graph.ndjson");
    assert!(cut_in(&graph).is_empty() && graph.iter().any(|v| v["label"] == "CALLS" && v["end"]["id"] == "program:A"));
}

/// The same error in an upper layer: B and the programs in it stay as the base has them, with the statements and calls after
/// the place, each line once. Where the base has the program cut too, or has it not, it is that of the source, cut.
#[test]
fn program_cut_in_an_upper_layer_stays_whole() {
    let p = Project::new("cut-upper", &settings("mf", ""));
    p.write("N.cbl", nested("").as_bytes());
    p.analyze("base", &["--compress", "none"]);
    let top = p.0.parent().unwrap().to_path_buf();
    let upper = |base: &str, out: &str| {
        let base = top.join(base).join("manifest.json");
        let (units, err) = p.analyze(out, &["--compress", "none", "--base", base.to_str().unwrap()]);
        (units, err, lines(&top.join(out), "upsert.jsonl"))
    };
    p.write("N.cbl", nested(BROKEN).as_bytes());
    let (units, err, upsert) = upper("base", "upper");
    let unit = &units["N.cbl"];
    let kept = json!(["program:B", "program:B/H", "program:B/I"]);
    assert_eq!((&unit["programs"], &unit["kept"]), (&json!(["program:A", "program:B", "program:B/H", "program:B/I"]), &kept), "{unit}");
    assert_eq!((&unit["cut"], &unit["incomplete"]), (&Value::Null, &json!(true)), "{unit}");
    assert!(err.contains("N.cbl: kept as the base has them") && err.contains("program:B/I"), "{err}");
    assert!(cut_in(&upsert).is_empty());
    // The lines of the unit are those of the base, except for A, which was read anew and is the same.
    let of_unit = |all: &[Value]| {
        let mut own: Vec<String> = all.iter().filter(|v| v["properties"]["unit"] == "N.cbl").map(|v| json!([v["type"], v["label"], v["labels"], v["start"]["id"], v["end"]["id"], v["properties"]]).to_string()).collect();
        own.sort();
        own
    };
    assert_eq!(of_unit(&upsert), of_unit(&lines(&top.join("base"), "graph.ndjson")));
    assert!(upsert.iter().any(|v| v["label"] == "CALLS" && v["start"]["id"].as_str().unwrap().starts_with("statement:B/I/") && v["end"]["id"] == "program:A"));
    // Cut in the base too: another error, at another place.
    p.analyze("cut", &["--compress", "none"]);
    p.write("N.cbl", nested(&format!("           DISPLAY \"J\".\n{BROKEN}")).as_bytes());
    p.write("NEW.cbl", program("NEW", "").replace("           GOBACK.\n", BROKEN).as_bytes());
    let (units, _, upsert) = upper("cut", "again");
    assert_eq!((&units["N.cbl"]["cut"], &units["N.cbl"]["kept"]), (&json!(["program:B", "program:B/I"]), &Value::Null), "{units}");
    assert_eq!((&units["NEW.cbl"]["cut"], &units["NEW.cbl"]["kept"]), (&json!(["program:NEW"]), &Value::Null), "{units}");
    assert_eq!(cut_in(&upsert), ["program:B", "program:B/I", "program:NEW"]);
}

/// Two sources which cannot be parsed: each unit has its own error and programs, in a base and in an upper layer.
#[test]
fn two_incomplete_units_in_one_run() {
    let p = Project::new("two", &settings("mf", ""));
    let source = |first: &str, second: &str, between: &str| format!("{}       END PROGRAM {first}.\n{between}{}       END PROGRAM {second}.\n", program(first, ""), program(second, ""));
    let write = |between: &str| {
        p.write("ONE.cbl", source("A", "B", between).as_bytes());
        p.write("TWO.cbl", source("C", "D", between).as_bytes());
    };
    write("");
    p.analyze("whole", &[]);
    write("       THIS IS NOT COBOL.\n");
    let base = p.0.parent().unwrap().join("whole").join("manifest.json");
    for (out, more, is_upper) in [("base", vec![], false), ("upper", vec!["--base", base.to_str().unwrap()], true)] {
        let (units, err) = p.analyze(out, &more);
        for (unit, first, second) in [("ONE.cbl", "program:A", "program:B"), ("TWO.cbl", "program:C", "program:D")] {
            let entry = &units[unit];
            let (programs, kept) = if is_upper { (json!([first, second]), json!([second])) } else { (json!([first]), Value::Null) };
            assert_eq!((&entry["programs"], &entry["kept"], &entry["incomplete"]), (&programs, &kept, &json!(true)), "{out}: {entry}");
            assert!(entry["errors"].as_array().unwrap().len() == 1 && entry["errors"][0].as_str().unwrap().ends_with(&format!("{unit}: could not be parsed")), "{out}: {entry}");
            assert!(entry["warnings"].as_array().unwrap().iter().all(|w| w["position"]["file"] == unit), "{out}: {entry}");
            assert!(err.contains(&format!("{unit}: could not be parsed")), "{out}: {err}");
        }
    }
}

/// A comment line becomes a line which is not supported, and back: only the warnings change, and the unit is in `changed`.
#[test]
fn changed_warning_changes_its_unit() {
    let p = Project::new("only-warning", &settings("mf", ""));
    let write = |line: &str| p.write("N.cbl", program("N", &format!("{line}\n       01 X PIC X.\n")).as_bytes());
    let top = p.0.parent().unwrap().to_path_buf();
    for (from, to, base, out, count) in [("      *> A", "       \0 ", "clean", "told", 1), ("       \0 ", "      *> A", "told-base", "clean-again", 0)] {
        write(from);
        let (before, _) = p.analyze(base, &[]);
        write(to);
        let (after, err) = p.analyze(out, &["--base", top.join(base).join("manifest.json").to_str().unwrap()]);
        let (before, after) = (&before["N.cbl"], &after["N.cbl"]);
        assert_eq!((&before["programs"], &before["errors"]), (&after["programs"], &after["errors"]));
        assert_ne!(before["key"], after["key"]);
        let of = |unit: &Value| unit["warnings"].as_array().unwrap().iter().filter(|w| w["text"].as_str().unwrap().contains("a NUL character")).count();
        assert_eq!((of(before), of(after), err.contains("a NUL character")), (1 - count, count, count == 1), "{err}");
        let changes: Value = serde_json::from_str(&std::fs::read_to_string(top.join(out).join("changes.json")).unwrap()).unwrap();
        assert_eq!(changes, json!({"added": [], "changed": [{"unit": "N.cbl", "programs": ["program:N"]}], "removed": []}));
    }
}

/// Words which the dialect does not have, with `strict`: errors, as for check, each at its word with its end, and for one of a
/// copybook with the COPY statement it came through; the graph is there.
#[test]
fn strict_mode_is_told_at_its_word_in_a_copybook_too() {
    let p = Project::new("strict", &settings("ibm", "strict = true\n\n[copybooks]\npaths = [\"copy\"]\n").replace("[\".\"]", "[\"src\"]"));
    p.write("copy/BOOK.cpy", b"       01 X PIC 9(4) COMP-X.\n");
    p.write("src/S.cbl", program("S", "       COPY BOOK.\n       01 Y PIC 9(4) COMP-X.\n").as_bytes());
    let told = p.check(&["src/S.cbl"]);
    let told = of_kinds(&told, &["dialect", "syntax"]);
    let (units, _) = p.analyze("out", &[]);
    let unit = &units["src/S.cbl"];
    assert_eq!(unit["warnings"].as_array().unwrap().iter().collect::<Vec<_>>(), told);
    let at = |file: &str, line: u32, copy: Value| json!({"file": file, "line": line, "column": 22, "end_line": line, "end_column": 27, "copy": copy});
    let places: Vec<&Value> = told.iter().map(|d| &d["position"]).collect();
    assert_eq!(places, [&at("copy/BOOK.cpy", 1, json!([{"file": "src/S.cbl", "line": 5, "column": 8}])), &at("src/S.cbl", 6, json!([]))]);
    assert!(told.iter().all(|d| d["severity"] == "error" && d["id"] == "check.dialect.strict"), "{told:?}");
    assert_eq!((&unit["programs"], &unit["errors"]), (&json!(["program:S"]), &json!([])));
}

/// A point accepted while the model is made (UDT054: ALIGNED, which HHPFCHPERF1K only names) is told for its own file, not
/// for another one which the same thread reads after it.
#[test]
fn accepted_point_is_told_for_its_own_file_hhpfchperf1k() {
    let p = Project::new("point", &settings("mf", "\n[unspecified.rules]\nUDT054 = \"unguaranteed\"\n"));
    p.write("A.cbl", program("A", "       01 R.\n          05 A PIC 1(4) BIT.\n          05 B PIC 1(4) BIT ALIGNED.\n          05 C PIC X.\n").as_bytes());
    p.write("B.cbl", program("B", "").as_bytes());
    let told = p.check(&["A.cbl", "B.cbl"]);
    let told = of_kinds(&told, &["unspecified"]);
    assert_eq!(told.iter().map(|d| (&d["id"], &d["position"])).collect::<Vec<_>>(), [(&json!("UDT054"), &json!({"file": "A.cbl", "copy": []}))]);
    let (units, _) = p.analyze("out", &["--jobs", "1"]);
    assert_eq!(units["A.cbl"]["warnings"].as_array().unwrap().iter().collect::<Vec<_>>(), told);
    assert_eq!(units["B.cbl"]["warnings"], json!([]));
}

/// Bytes which are no character of the encoding are in `bad_bytes` of the unit alone, with the text and place of check.
#[test]
fn bad_bytes_are_told_once() {
    let p = Project::new("bytes", &settings("mf", ""));
    p.write("E.cbl", &[&b"      * \xff\n"[..], program("E", "").as_bytes()].concat());
    let told = p.check(&["E.cbl"]);
    let told = of_kinds(&told, &["encoding"]);
    assert_eq!(told.len(), 1, "{told:?}");
    let (units, _) = p.analyze("out", &[]);
    let unit = &units["E.cbl"];
    assert_eq!(unit["warnings"], json!([]));
    assert_eq!(unit["bad_bytes"], json!([{"file": "E.cbl", "line": told[0]["position"]["line"], "column": told[0]["position"]["column"], "text": told[0]["text"], "in": told[0]["in"]}]));
}

/// The value after an option in the arguments of a program of `tests/compile`.
fn option(args: &str, name: &str) -> Option<String> {
    let mut words = args.lines().next().unwrap_or("").split_whitespace();
    words.find(|w| *w == name)?;
    words.next().map(str::to_string)
}

/// The files below a folder.
fn files_below(dir: &Path, out: &mut Vec<PathBuf>) {
    for e in std::fs::read_dir(dir).unwrap().flatten() {
        match e.path() {
            p if p.is_dir() => files_below(&p, out),
            p => out.push(p),
        }
    }
}

/// Every program of tests/compile, in the dialect, the encoding and with the precompiler of its arguments, and every sample of
/// testdata/koopa for Micro Focus and IBM: what check tells about reading and preprocessing is what the manifest has, and the
/// files which check cannot parse are the units with an error. A problem of preprocessing is compared without its place, which
/// check does not give. `COBALTITE_CASES` takes the programs of tests/compile which it names, without the samples.
#[test]
fn manifest_tells_what_check_tells_of_every_program() {
    let here = Path::new(env!("CARGO_MANIFEST_DIR"));
    let programs = here.join("tests/compile");
    let mut groups: BTreeMap<String, Vec<(String, PathBuf)>> = BTreeMap::new();
    let mut books = Vec::new();
    let mut listed: Vec<PathBuf> = std::fs::read_dir(&programs).unwrap().flatten().map(|e| e.path()).collect();
    listed.sort();
    let (sources, others): (Vec<PathBuf>, Vec<PathBuf>) = listed.into_iter().partition(|p| p.extension().is_some_and(|e| e == "cbl"));
    let is_whole = selection::Selection::given().is_whole();
    let sources = selection::selected(sources, |p| p.file_stem().and_then(|s| s.to_str()).unwrap());
    for path in sources.into_iter().chain(others) {
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        match path.extension().and_then(|e| e.to_str()) {
            Some("cbl") => {
                let args = std::fs::read_to_string(path.with_extension("args")).unwrap_or_default();
                let more = [("encoding", "--encoding"), ("sql", "--sql")].iter().filter_map(|(key, o)| Some(format!("{key} = \"{}\"\n", option(&args, o)?))).collect::<String>();
                let toml = settings(&option(&args, "--dialect").unwrap_or("MF".into()).to_lowercase(), &more);
                groups.entry(toml).or_default().push((name, path));
            }
            Some("cpy") => books.push((name, path)),
            _ => {}
        }
    }
    let mut samples = Vec::new();
    files_below(&here.join("../../testdata/koopa/test"), &mut samples);
    samples.retain(|p| p.extension().is_some_and(|e| e == "sample" || e == "ppsample"));
    samples.sort();
    assert!(samples.len() > 30, "{}", samples.len());
    for dialect in ["mf", "ibm"].iter().filter(|_| is_whole) {
        let named = samples.iter().enumerate().map(|(i, p)| (format!("sample-{i}.cbl"), p.clone()));
        groups.entry(settings(dialect, "")).or_default().extend(named);
    }
    let (mut count, mut kinds, mut failures) = (0, BTreeSet::new(), Vec::new());
    for (i, (toml, files)) in groups.iter().enumerate() {
        let p = Project::new(&format!("all-{i}"), toml);
        for (name, path) in files.iter().chain(&books) {
            p.write(name, &std::fs::read(path).unwrap());
        }
        let names: Vec<&str> = files.iter().map(|(n, _)| n.as_str()).collect();
        let told = p.check(&names);
        let (units, _) = p.analyze("out", &[]);
        let units = units.as_object().unwrap();
        assert_eq!(units.keys().map(String::as_str).collect::<BTreeSet<_>>(), names.iter().copied().collect(), "{toml}");
        count += names.len();
        // Of the kind `unspecified`, an error is a refusal of the program, not of its reading.
        let is_read = |d: &&Value| match d["kind"].as_str().unwrap() {
            "syntax" => d["id"] != "check.syntax.unparsable",
            "dialect" => d["id"] == "check.dialect.strict",
            "unspecified" => d["severity"] == "warning",
            "source" | "preprocessing" => true,
            _ => false,
        };
        let shown = |d: &Value| match d["kind"] == "preprocessing" {
            true => json!([d["severity"], d["id"], d["text"]]).to_string(),
            false => d.to_string(),
        };
        let sorted = |mut list: Vec<String>| {
            list.sort();
            list
        };
        kinds.extend(told.iter().filter(is_read).map(|d| d["kind"].as_str().unwrap().to_string()));
        let expected = sorted(told.iter().filter(is_read).map(shown).collect());
        let found = sorted(units.values().flat_map(|u| u["warnings"].as_array().unwrap()).filter(is_read).map(shown).collect());
        for (what, a, b) in [("only check", &expected, &found), ("only the manifest", &found, &expected)] {
            failures.extend(a.iter().filter(|d| a.iter().filter(|x| x == d).count() > b.iter().filter(|x| x == d).count()).map(|d| format!("{what}: {d}")));
        }
        let unparsable: BTreeSet<&str> = told.iter().filter(|d| d["id"] == "check.syntax.unparsable").map(|d| d["position"]["file"].as_str().unwrap()).collect();
        let failed: BTreeSet<&str> = units.iter().filter(|(_, u)| u["errors"].as_array().unwrap().iter().any(|e| e.as_str().unwrap().ends_with("could not be parsed"))).map(|(n, _)| n.as_str()).collect();
        if unparsable != failed {
            failures.push(format!("not parsed: check {unparsable:?}, manifest {failed:?}"));
        }
    }
    assert!(failures.is_empty(), "{} differences\n{}", failures.len(), failures.join("\n"));
    // The programs show each kind which matters, so that the comparison is not one of nothing.
    assert!(!is_whole || count > 400 && ["syntax", "preprocessing"].iter().all(|k| kinds.contains(*k)), "{count} {kinds:?}");
}

/// MIF-075: a condition of which it is not known which branches count: on the platform with Micro Focus (HRLHLHCOMP0N, F_OHIvRdNqw_07PRG8U6Yw), and on a
/// symbol which Pro*COBOL may define itself (GUID-1252DB09). The graph has the statements of both, and its unit the warning of `check` with
/// the whole place of the directive, without the note of `check` on what was read.
#[test]
fn a_condition_of_which_both_branches_are_there_is_told_hrlhlhcomp0n() {
    let body = |open: &str, other: &str, end: &str| format!("       IDENTIFICATION DIVISION.\n       PROGRAM-ID. A.\n       PROCEDURE DIVISION.\n{open}\n           DISPLAY \"1\".\n{other}\n           DISPLAY \"2\".\n{end}\n           GOBACK.\n");
    let iso = |open: &str| body(open, "       >>ELSE", "       >>END-IF");
    let programs = [
        ("dollar", body("      $IF __unix DEFINED", "      $ELSE", "      $END"), "", 4),
        ("iso", iso("       >>IF __unix DEFINED"), "", 4),
        ("when", body("       >>EVALUATE TRUE\n       >>WHEN __unix DEFINED", "       >>WHEN OTHER", "       >>END-EVALUATE"), "", 5),
        ("oracle", body("           EXEC ORACLE IFDEF UNIX END-EXEC.", "           EXEC ORACLE ELSE END-EXEC.", "           EXEC ORACLE ENDIF END-EXEC."), "sql = \"oracle\"\n", 4),
    ];
    for (name, source, more, line) in &programs {
        let p = Project::new(&format!("condition-{name}"), &settings("mf", more));
        p.write("A.cbl", source.as_bytes());
        let told = p.check(&["A.cbl"]);
        let told: Vec<&Value> = told.iter().filter(|d| d["id"] == "check.unsupported.feature").collect();
        let (units, err) = p.analyze("out", &["--compress", "none"]);
        let warnings = units["A.cbl"]["warnings"].as_array().unwrap();
        assert!(told.len() == 1 && warnings.len() == 1, "{name}: {told:?} {warnings:?} {err}");
        let mut expected = told[0].clone();
        let words = expected["text"].as_str().unwrap().split("; read as on ").next().unwrap().to_string();
        assert_eq!(words.len() < expected["text"].as_str().unwrap().len(), *name != "oracle", "{name}: {expected}");
        expected["text"] = json!(words);
        assert_eq!(warnings[0], expected, "{name}");
        assert_eq!(warnings[0]["position"]["line"], *line, "{name}");
        let graph = lines(&p.0.parent().unwrap().join("out"), "graph.ndjson");
        let shown = graph.iter().filter(|v| v["labels"][0] == "Statement" && v["properties"]["text"].as_str().is_some_and(|t| t.starts_with("DISPLAY"))).count();
        assert_eq!(shown, 2, "{name}");
    }
    // With the platform there is one branch, and nothing to tell.
    let p = Project::new("condition-known", &settings("mf", "rules = [\"unix.toml\"]\n"));
    p.write("unix.toml", b"format = 1\nname = \"of-unix\"\nextends = [\"MF\"]\nplatform = \"unix\"\n");
    p.write("A.cbl", programs[1].1.as_bytes());
    let (units, err) = p.analyze("out", &[]);
    assert_eq!(units["A.cbl"]["warnings"], json!([]), "{err}");
}

/// A reserved word of Micro Focus 9.0 used as a name warns without `--strict` in `check --json` and in the warnings of
/// the unit of `analyze`, at the name, severity warning, kind syntax, id `check.syntax.warning` (ppu1743704978514;
/// RAD-120).
#[test]
fn name_reserved_newly_in_9_is_a_warning_of_check_and_analyze_ppu1743704978514() {
    let p = Project::new("mf9name", &settings("MF:VC-9.0", "rules = [\"MF\"]\n"));
    p.write(
        "PROG.cbl",
        b"       IDENTIFICATION DIVISION.\n       PROGRAM-ID. PROG.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n       01 X PIC X(4).\n       01 JSON PIC X(4) VALUE \"ABCD\".\n       PROCEDURE DIVISION.\n           MOVE JSON TO X.\n           DISPLAY X.\n           STOP RUN.\n",
    );
    let told = p.check(&["PROG.cbl"]);
    let warnings: Vec<&Value> = told.iter().filter(|d| d["id"] == "check.syntax.warning").collect();
    assert_eq!(warnings.len(), 1, "{told:?}");
    let d = warnings[0];
    assert_eq!((&d["severity"], &d["kind"], &d["position"]["file"], &d["position"]["line"], &d["position"]["column"]), (&json!("warning"), &json!("syntax"), &json!("PROG.cbl"), &json!(6), &json!(11)), "{d}");
    assert!(d["text"].as_str().unwrap().contains("ppu1743704978514"), "{d}");
    let (units, err) = p.analyze("out", &[]);
    assert_eq!(units["PROG.cbl"]["warnings"].as_array().unwrap().iter().collect::<Vec<_>>(), told.iter().collect::<Vec<_>>(), "{err}");
    assert!(err.contains("PROG.cbl:6:11: warning: ") && err.contains("is used as a name"), "{err}");
}
