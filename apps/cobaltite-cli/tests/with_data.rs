//! `check` and what reads like it, with classes which get data of another class by WITH DATA: "the WITH DATA clause causes the
//! Checker to look for two files", which compiling the other class made (11.3.2.1 and 15.2.1 of "OO Programming with Object
//! COBOL", Server Express 2.0; HRLHLHOOXT02). The other class is looked for in the sources given and in the project.

use std::path::{Path, PathBuf};
use std::process::Command;

use serde_json::{json, Value};

mod native;

fn folder(name: &str, files: &[(&str, String)]) -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("with-data-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    for (file, text) in files {
        std::fs::write(dir.join(file), text).unwrap();
    }
    dir
}

/// The exit code, standard output and standard error.
fn cobaltite(dir: &Path, args: &[&str]) -> (Option<i32>, String, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_cobaltite")).args(args).current_dir(dir).output().unwrap();
    (out.status.code(), String::from_utf8_lossy(&out.stdout).into_owned(), String::from_utf8_lossy(&out.stderr).into_owned())
}

/// The errors and warnings of `check --json`, which are the same on threads and one after the other, and the exit code.
fn check(dir: &Path, args: &[&str]) -> (Vec<Value>, Option<i32>) {
    let [one, threads] = ["1", "4"].map(|jobs| cobaltite(dir, &[&["check", "--json", "--jobs", jobs], args].concat()));
    assert_eq!(one, threads, "{args:?}");
    let document: Value = serde_json::from_str(&one.1).unwrap_or_else(|e| panic!("{args:?}: {e}: {one:?}"));
    let told = document["diagnostics"].as_array().unwrap().iter().filter(|d| d["severity"] != "info").cloned().collect();
    (told, one.0)
}

/// A class in fixed format: the text after its name in CLASS-ID, the entry in its Object-Storage Section, and the item which
/// its method shows. Line 1 has the CLASS-ID.
fn class(name: &str, head: &str, entry: &str, shown: &str) -> String {
    let lines = [
        &format!("CLASS-ID. {name} {head}."), "OBJECT SECTION.", "CLASS-CONTROL.", "    Root IS CLASS \"root\"", "    Account IS CLASS \"account\"",
        "    Savings IS CLASS \"savings\"", "    Base IS CLASS \"base\".", "OBJECT.", "OBJECT-STORAGE SECTION.", &format!("01 {entry}."),
        "METHOD-ID. \"show\".", "PROCEDURE DIVISION.", &format!("    DISPLAY {shown}"), "    EXIT METHOD.", "END METHOD \"show\".", "END OBJECT.", &format!("END CLASS {name}."),
    ];
    lines.iter().map(|l| format!("       {l}\n")).collect()
}

fn account() -> String {
    class("Account", "DATA IS PROTECTED INHERITS FROM Base", "Item PIC X(5) VALUE \"start\"", "Item")
}

fn savings(shown: &str) -> String {
    class("Savings", "INHERITS FROM Account WITH DATA", "Own PIC X(5) VALUE \"mine\"", shown)
}

const MF: [&str; 2] = ["--dialect", "mf"];

/// The class is in another source of the call, whichever comes first; what is not in its data either is not defined.
#[test]
fn the_class_is_in_another_source_hrlhlhooxt02() {
    let dir = folder("given", &[("Account.cbl", account()), ("Savings.cbl", savings("Item")), ("Wrong.cbl", savings("Itme"))]);
    for files in [["Account.cbl", "Savings.cbl"], ["Savings.cbl", "Account.cbl"]] {
        assert_eq!(check(&dir, &[&MF[..], &files].concat()), (vec![], Some(0)), "{files:?}");
        let (code, out, errors) = cobaltite(&dir, &[&["check"], &MF[..], &files].concat());
        assert!(code == Some(0) && !out.contains("not defined") && errors.is_empty(), "{out}{errors}");
    }
    let (told, code) = check(&dir, &[&MF[..], &["Account.cbl", "Wrong.cbl"]].concat());
    let told: Vec<_> = told.iter().map(|d| (&d["id"], &d["position"]["file"], &d["position"]["line"], &d["text"])).collect();
    assert_eq!((told, code), (vec![(&json!("check.names.undefined"), &json!("Wrong.cbl"), &json!(13), &json!("ITME is not defined"))], Some(1)));
    // The layout has the data too.
    let (code, out, errors) = cobaltite(&dir, &[&["layout"], &MF[..], &["Savings.cbl", "Account.cbl"]].concat());
    let own = out.split("OWN").next().unwrap();
    assert!(code == Some(0) && own.contains("ITEM") && errors.is_empty(), "{out}{errors}");
    let _ = std::fs::remove_dir_all(&dir);
}

/// A class which is in no source is said not to be found, once, at CLASS-ID, as a warning: compiling it may have made its
/// files. Names which may be in its data are not said to be undefined. Base needs no source.
#[test]
fn the_class_is_not_found_15_2_1() {
    let dir = folder("missing", &[("Savings.cbl", savings("Item Own Other")), ("Account.cbl", class("Account", "INHERITS FROM Base WITH DATA", "Item PIC X", "Item"))]);
    let text = "SAVINGS inherits from ACCOUNT WITH DATA, but the class \"account\" was not found in the sources given or in the project: names of its data are not checked (15.2.1, HRLHLHOOXT02)";
    let (told, code) = check(&dir, &[&MF[..], &["Savings.cbl"]].concat());
    assert_eq!((told.len(), code), (1, Some(0)), "{told:?}");
    let d = &told[0];
    assert_eq!((&d["id"], &d["severity"], &d["kind"], &d["text"]), (&json!("check.objects.inherited-data"), &json!("warning"), &json!("uncertain"), &json!(text)));
    assert_eq!((&d["position"]["file"], &d["position"]["line"]), (&json!("Savings.cbl"), &json!(1)));
    for command in ["check", "lint", "layout", "uses", "flow"] {
        let (code, out, errors) = cobaltite(&dir, &[&[command], &MF[..], &["Savings.cbl"]].concat());
        let all = format!("{out}{errors}");
        assert!(code == Some(0) || command == "lint", "{command}: {all}");
        assert!(all.matches(&format!(": uncertain: {text}")).count() == 1 && !all.contains("not defined"), "{command}: {all}");
    }
    assert_eq!(check(&dir, &[&MF[..], &["Account.cbl"]].concat()), (vec![], Some(0)));
    let _ = std::fs::remove_dir_all(&dir);
}

/// With --project the class is looked for in the whole project, and through a class which gets its data so itself; where that
/// one is not known in full, it is said.
#[test]
fn the_class_is_in_the_project_11_3_2_1() {
    let root = class("Root", "DATA IS PROTECTED INHERITS FROM Base", "Deep PIC X(5)", "Deep");
    let middle = class("Account", "DATA IS PROTECTED INHERITS FROM Root WITH DATA", "Item PIC X(5)", "Item Deep");
    let toml = "[source]\nformat = \"fixed\"\ndialect = \"mf\"\n".to_string();
    let dir = folder("project", &[("Top.cbl", root), ("Middle.cbl", middle), ("Savings.cbl", savings("Item Deep Own")), ("cobaltite.toml", toml)]);
    assert_eq!(check(&dir, &["--project", ".", "Savings.cbl"]), (vec![], Some(0)));
    std::fs::remove_file(dir.join("Top.cbl")).unwrap();
    let (told, code) = check(&dir, &["--project", ".", "Savings.cbl", "Middle.cbl"]);
    let texts: Vec<&str> = told.iter().map(|d| d["text"].as_str().unwrap()).collect();
    assert!(code == Some(0) && texts.len() == 2 && texts[0].starts_with("SAVINGS inherits from ACCOUNT WITH DATA, which itself has WITH DATA of a class whose data is not known") && texts[1].contains("the class \"root\" was not found"), "{texts:?}");
    let _ = std::fs::remove_dir_all(&dir);
}

/// The diagnostics of WITH DATA: severity, file, line and text. No name is said to be undefined beside them.
fn of_with_data(told: &[Value]) -> Vec<(&str, &str, i64, &str)> {
    assert!(!told.iter().any(|d| d["id"] == "check.names.undefined"), "{told:?}");
    told.iter()
        .filter(|d| d["id"] == "check.objects.inherited-data")
        .map(|d| (d["severity"].as_str().unwrap(), d["position"]["file"].as_str().unwrap(), d["position"]["line"].as_i64().unwrap(), d["text"].as_str().unwrap()))
        .collect()
}

/// A source which is given comes before one of the project which is named like the class, as for `run`; where several of the
/// same kind have the class, none is taken, and that is said at CLASS-ID (the Checker takes the files a.cls and a.ins of one
/// class, 11.3.2.1).
#[test]
fn several_sources_have_the_class_11_3_2_1() {
    let with = |item: &str| class("Account", "DATA IS PROTECTED INHERITS FROM Base", &format!("{item} PIC X(5)"), item);
    let toml = "[source]\nformat = \"fixed\"\ndialect = \"mf\"\n".to_string();
    let dir = folder("several", &[("Account.cbl", with("Older")), ("acct2.cbl", with("Newer")), ("Savings.cbl", savings("Newer")), ("cobaltite.toml", toml)]);
    // The given one is taken, whichever comes first, without a word of the other.
    for files in [["acct2.cbl", "Savings.cbl"], ["Savings.cbl", "acct2.cbl"]] {
        assert_eq!(check(&dir, &[&["--project", "."][..], &files].concat()), (vec![], Some(0)), "{files:?}");
    }
    // One of the other's items is not there then.
    std::fs::write(dir.join("Savings.cbl"), savings("Older")).unwrap();
    let (told, code) = check(&dir, &["--project", ".", "acct2.cbl", "Savings.cbl"]);
    assert_eq!((told.iter().map(|d| d["text"].as_str().unwrap()).collect::<Vec<_>>(), code), (vec!["OLDER is not defined"], Some(1)));
    // Two in the project, and two which are given.
    for args in [&["--project", ".", "Savings.cbl"][..], &["--dialect", "mf", "Account.cbl", "Savings.cbl", "acct2.cbl"]] {
        let (told, code) = check(&dir, args);
        let of = of_with_data(&told);
        assert!(code == Some(0) && of.len() == 1 && of[0].0 == "warning" && (of[0].1, of[0].2) == ("Savings.cbl", 1), "{told:?}");
        assert!(of[0].3.contains("but several sources have the class \"account\", ") && of[0].3.contains("Account.cbl") && of[0].3.contains("acct2.cbl"), "{told:?}");
    }
    // The same file given twice is one.
    let (told, _) = check(&dir, &["--dialect", "mf", "Account.cbl", "Account.cbl", "Savings.cbl"]);
    assert!(of_with_data(&told).is_empty(), "{told:?}");
    let _ = std::fs::remove_dir_all(&dir);
}

/// The source of the class is there, but cannot be parsed, which is not the same as not being there; and a class in the same
/// source, or which gets data back, cannot have been compiled first (15.2.1).
#[test]
fn the_class_cannot_be_used_15_2_1() {
    let broken = format!("{}           IF ( ( .\n", account().replace("DISPLAY Item", "IF ( ( ."));
    let circle = class("Account", "DATA IS PROTECTED\n           INHERITS FROM Savings WITH DATA", "Item PIC X", "Item");
    let back = class("Savings", "DATA IS PROTECTED\n           INHERITS FROM Account WITH DATA", "Own PIC X", "Own Item");
    let files = [("Account.cbl", broken), ("Savings.cbl", savings("Item")), ("Both.cbl", account() + &savings("Item")), ("A.cbl", circle), ("S.cbl", back)];
    let dir = folder("unusable", &files);
    let (told, code) = check(&dir, &[&MF[..], &["Account.cbl", "Savings.cbl"]].concat());
    let of = of_with_data(&told);
    assert!(code == Some(1) && of.len() == 1 && of[0].3.contains("but Account.cbl, which seems to have the class \"account\", could not be read or parsed"), "{told:?}");
    let (told, code) = check(&dir, &[&MF[..], &["Both.cbl"]].concat());
    let of = of_with_data(&told);
    assert!(code == Some(0) && of.len() == 1 && of[0].0 == "warning" && of[0].2 == 18 && of[0].3.contains("but the class \"account\" is in the same source"), "{told:?}");
    let (told, code) = check(&dir, &[&MF[..], &["A.cbl", "S.cbl"]].concat());
    let of = of_with_data(&told);
    assert!(code == Some(0) && of.len() == 2 && of.iter().all(|d| d.0 == "warning" && d.3.contains("itself gets data back")), "{told:?}");
    let _ = std::fs::remove_dir_all(&dir);
}

/// What `run` refuses of the classes themselves, at CLASS-ID: an error where a page forbids it, a warning where no page tells
/// what is done. A class which is not in CLASS-CONTROL (HRLHLHOOXT02), data in a class extension (17.3 of lrooxt), the
/// WORKING-STORAGE of an object (15.2.1), and no OBJECT paragraph for the data of the other's.
#[test]
fn what_cannot_be_inherited_hrlhlhooxt02() {
    let extension = class("Savings", "EXTEND Account WITH DATA", "Own PIC X", "Item");
    let without_object = savings("\"x\"").replace("       OBJECT.\n", "       CLASS-OBJECT.\n").replace("END OBJECT.", "END CLASS-OBJECT.");
    let without_control = savings("Item").replace("           Account IS CLASS \"account\"\n", "");
    let working = format!("      $SET OOCTRL(+W)\n{}", account().replace("OBJECT-STORAGE", "WORKING-STORAGE"));
    let cases = [
        (account(), without_control, "error", "ACCOUNT is not a class in the CLASS-CONTROL paragraph of SAVINGS"),
        (account(), extension, "error", "the class extension SAVINGS has data in the Object-Storage Section of its OBJECT paragraph"),
        (account(), without_object, "warning", "not supported: WITH DATA of SAVINGS, which has no OBJECT paragraph, from ACCOUNT"),
        (working, savings("Item"), "warning", "not supported: WITH DATA with the WORKING-STORAGE of an object or class object"),
    ];
    for (i, (account, savings, severity, text)) in cases.into_iter().enumerate() {
        let dir = folder(&format!("refused-{i}"), &[("Account.cbl", account), ("Savings.cbl", savings)]);
        let (told, code) = check(&dir, &[&MF[..], &["Account.cbl", "Savings.cbl"]].concat());
        let of = of_with_data(&told);
        assert!(of.len() == 1 && (of[0].0, of[0].1, of[0].2) == (severity, "Savings.cbl", 1) && of[0].3.starts_with(text), "{text}: {told:?}");
        assert!(severity == "warning" || code == Some(1), "{text}: {code:?}");
        let _ = std::fs::remove_dir_all(&dir);
    }
}

/// "DATA IS PRIVATE cannot be specified explicitly or implicitly in the source code of class-name-2" (HRLHLHOOXT02): an error at
/// CLASS-ID, which is the one of run as well.
#[test]
fn private_data_is_an_error_hrlhlhooxt02() {
    let private = class("Account", "INHERITS FROM Base", "Item PIC X(5)", "Item");
    let dir = folder("private", &[("Account.cbl", private), ("Savings.cbl", savings("Item"))]);
    for (asked, by) in [(&[][..], Value::Null), (&["--for", "run"], json!(["run"]))] {
        let (told, code) = check(&dir, &[&MF[..], asked, &["Account.cbl", "Savings.cbl"]].concat());
        assert_eq!((told.len(), code), (1, Some(1)), "{told:?}");
        let d = &told[0];
        assert!(d["text"].as_str().unwrap().starts_with("SAVINGS inherits WITH DATA from ACCOUNT, whose data is private"), "{d}");
        assert_eq!((&d["id"], &d["severity"], &d["position"]["line"], &d["refused_by"]), (&json!("check.objects.inherited-data"), &json!("error"), &json!(1), &by));
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// What is wrong in the data of the other class is told of its source, and only once (the copyfiles have "the data
/// definitions" of that class, 11.3.2.1).
#[test]
fn what_is_wrong_in_the_data_is_told_of_its_class_11_3_2_1() {
    let wrong = class("Account", "DATA IS PROTECTED INHERITS FROM Base", "Item PIC 9S", "\"x\"");
    let dir = folder("wrong", &[("Account.cbl", wrong), ("Savings.cbl", savings("Own"))]);
    for command in ["check", "lint"] {
        let all = |files: &[&str]| {
            let (_, out, _) = cobaltite(&dir, &[&[command, "--json"], &MF[..], files].concat());
            let document: Value = serde_json::from_str(&out).unwrap_or_else(|e| panic!("{e}: {out}"));
            document["diagnostics"].as_array().unwrap().iter().filter(|d| d["position"]["file"] == "Account.cbl").cloned().collect::<Vec<_>>()
        };
        let alone = all(&["Account.cbl"]);
        assert!(alone.iter().any(|d| d["position"]["line"] == 10), "{alone:?}");
        assert_eq!(all(&["Account.cbl", "Savings.cbl"]), alone, "{command}");
        assert_eq!(all(&["Savings.cbl"]), Vec::<Value>::new(), "{command}");
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// The lines of the graph of a unit in an output of `analyze`.
fn unit_lines(out: &Path, unit: &str) -> Vec<Value> {
    let text = std::fs::read_to_string(out.join("units").join(format!("{unit}.jsonl"))).unwrap();
    text.lines().map(|l| serde_json::from_str(l).unwrap()).collect()
}

fn document(file: &Path) -> Value {
    serde_json::from_str(&std::fs::read_to_string(file).unwrap()).unwrap()
}

/// `analyze` gives the items of the other class as those of the class, in its file, and what the methods do with them. A
/// change of a source with a class, and a new one, make the units whose classes have WITH DATA be analysed again, and no
/// other one; a class whose data is not known is a warning in the manifest.
#[test]
fn the_graph_has_the_data_of_the_class_11_3_2_1() {
    let toml = "[source]\nformat = \"fixed\"\ndialect = \"mf\"\n".to_string();
    let plain = "       PROGRAM-ID. PLAIN.\n       PROCEDURE DIVISION.\n           GOBACK.\n".to_string();
    let dir = folder("graph", &[("Account.cbl", account()), ("Savings.cbl", savings("Item")), ("Plain.cbl", plain), ("cobaltite.toml", toml)]);
    let outside = |name: &str| dir.with_file_name(format!("{}-{name}", dir.file_name().unwrap().to_str().unwrap()));
    let analyze = |out: &Path, base: Option<&Path>| -> (Value, String) {
        let _ = std::fs::remove_dir_all(out);
        let mut args = vec!["analyze", "--project", ".", "--compress", "none", "--units-plain", "-o", out.to_str().unwrap()];
        let manifest = base.map(|b| b.join("manifest.json").to_str().unwrap().to_string());
        args.extend(manifest.iter().flat_map(|m| ["--base", m.as_str()]));
        let (code, _, errors) = cobaltite(&dir, &args);
        assert_eq!(code, Some(0), "{errors}");
        (document(&out.join("manifest.json")), errors)
    };
    let (base, upper) = (outside("base"), outside("upper"));
    let (manifest, errors) = analyze(&base, None);
    assert!(errors.is_empty() && manifest["format"] == cobaltite_graph::FORMAT, "{errors}{manifest}");
    let lines = unit_lines(&base, "Savings.cbl");
    let item = lines.iter().find(|v| v["labels"][0] == "DataItem" && v["properties"]["name"] == "ITEM").unwrap_or_else(|| panic!("{lines:#?}"));
    assert_eq!((&item["properties"]["file"], &item["properties"]["line"], &item["properties"]["unit"]), (&json!("Account.cbl"), &json!(10), &json!("Savings.cbl")));
    assert!(item["id"].as_str().unwrap().starts_with("data:SAVINGS/"), "{item}");
    assert!(lines.iter().any(|v| v["label"] == "USES" && v["end"]["id"] == item["id"] && v["properties"]["access"] == "read"), "{lines:#?}");
    let inputs = manifest["units"]["Savings.cbl"]["inputs"].to_string();
    assert!(inputs.contains("Account.cbl") && !inputs.contains("Plain.cbl"), "{inputs}");
    // Nothing changed.
    assert_eq!(analyze(&upper, Some(&base)).0["analyzed"], json!([]));
    // The class changes, then another source which has no class.
    std::fs::write(dir.join("Account.cbl"), account().replace("X(5)", "X(7)")).unwrap();
    assert_eq!(analyze(&upper, Some(&base)).0["analyzed"], json!(["Account.cbl", "Savings.cbl"]));
    std::fs::write(dir.join("Account.cbl"), account()).unwrap();
    std::fs::write(dir.join("Other.cbl"), "       PROGRAM-ID. OTHER.\n       PROCEDURE DIVISION.\n           GOBACK.\n").unwrap();
    assert_eq!(analyze(&upper, Some(&base)).0["analyzed"], json!(["Other.cbl"]));
    // A second source has the class, so that neither is taken.
    std::fs::write(dir.join("Other.cbl"), account()).unwrap();
    let (manifest, errors) = analyze(&upper, Some(&base));
    assert!(manifest["analyzed"].as_array().unwrap().contains(&json!("Savings.cbl")) && !manifest["analyzed"].as_array().unwrap().contains(&json!("Plain.cbl")), "{manifest}");
    let warnings = &manifest["units"]["Savings.cbl"]["warnings"];
    assert_eq!((&warnings[0]["id"], &warnings[0]["kind"], &warnings[0]["position"]["line"]), (&json!("check.objects.inherited-data"), &json!("uncertain"), &json!(1)), "{manifest}");
    assert!(errors.contains("several sources have the class \"account\""), "{errors}");
    for d in [dir.clone(), base, upper] {
        let _ = std::fs::remove_dir_all(d);
    }
}

/// `export` indexes a class again whose data of another class changed, from the index which it keeps.
#[test]
fn the_kept_index_follows_the_class_15_2_1() {
    let toml = "[source]\nformat = \"fixed\"\ndialect = \"mf\"\n".to_string();
    let dir = folder("kept", &[("Account.cbl", account()), ("Savings.cbl", savings("Item")), ("cobaltite.toml", toml)]);
    let names = || {
        let (code, out, errors) = cobaltite(&dir, &["export", "--project", ".", "-o", "csv"]);
        assert_eq!(code, Some(0), "{out}{errors}");
        let index = document(&dir.join(".cobaltite").join("index.json"));
        let files = index["files"].as_object().unwrap();
        let (_, kept) = files.iter().find(|(f, _)| f.ends_with("Savings.cbl")).unwrap();
        kept["entry"]["names"].as_array().unwrap().iter().map(|m| m["text"].as_str().unwrap().to_string()).filter(|t| t.contains("not defined")).collect::<Vec<_>>()
    };
    assert_eq!(names(), Vec::<String>::new());
    std::fs::write(dir.join("Account.cbl"), account().replace("Item", "Entry-1")).unwrap();
    assert_eq!(names(), ["ITEM is not defined"]);
    let _ = std::fs::remove_dir_all(&dir);
}

/// What an incremental run writes of a class whose data of another class changed is what a full run writes: after a change of
/// the source of the other class, and of a copybook of it. An item of the class with the name of one it inherits is told
/// apart from it, which comes first, as the Checker inserts the data at the start of the section (11.3.2.1).
#[test]
fn an_incremental_graph_is_the_full_one_11_3_2_1() {
    let toml = "[source]\nformat = \"fixed\"\ndialect = \"mf\"\n".to_string();
    let base_class = |size: u32| class("Account", "DATA IS PROTECTED INHERITS FROM Base", &format!("Item PIC X({size}). COPY MORE"), "Item More");
    let more = |size: u32| format!("       01 More PIC X({size}).\n");
    let own = class("Savings", "INHERITS FROM Account WITH DATA", "Own PIC X. 01 Item PIC 9", "Own More");
    let dir = folder("full", &[("Account.cbl", base_class(5)), ("MORE.cpy", more(3)), ("Savings.cbl", own), ("cobaltite.toml", toml)]);
    let analyze = |name: &str, base: Option<&Path>| -> PathBuf {
        let out = dir.with_file_name(format!("{}-{name}", dir.file_name().unwrap().to_str().unwrap()));
        let _ = std::fs::remove_dir_all(&out);
        let mut args = vec!["analyze", "--project", ".", "--compress", "none", "--units-plain", "-o", out.to_str().unwrap()];
        let manifest = base.map(|b| b.join("manifest.json").to_str().unwrap().to_string());
        args.extend(manifest.iter().flat_map(|m| ["--base", m.as_str()]));
        let (code, _, errors) = cobaltite(&dir, &args);
        assert!(code == Some(0) && errors.is_empty(), "{errors}");
        out
    };
    let base = analyze("base", None);
    let lines = unit_lines(&base, "Savings.cbl");
    let items: Vec<(&str, &str)> = lines
        .iter()
        .filter(|v| v["labels"][0] == "DataItem" && v["properties"]["name"] == "ITEM")
        .map(|v| (v["id"].as_str().unwrap(), v["properties"]["file"].as_str().unwrap()))
        .collect();
    assert!(items.len() == 2 && items[0].1 == "Account.cbl" && items[1] == (format!("{}~2", items[0].0).as_str(), "Savings.cbl"), "{items:?}");
    let mut all = vec![dir.clone(), base.clone()];
    for (step, file, text) in [("class", "Account.cbl", base_class(7)), ("copybook", "MORE.cpy", more(9))] {
        std::fs::write(dir.join(file), text).unwrap();
        let (upper, full) = (analyze(&format!("{step}-upper"), Some(&base)), analyze(&format!("{step}-full"), None));
        let [of_upper, of_full] = [&upper, &full].map(|out| document(&out.join("manifest.json")));
        assert_eq!(of_upper["analyzed"], json!(["Account.cbl", "Savings.cbl"]), "{step}");
        for unit in ["Account.cbl", "Savings.cbl"] {
            assert_eq!(unit_lines(&upper, unit), unit_lines(&full, unit), "{step}: {unit}");
            assert_eq!(of_upper["units"][unit]["key"], of_full["units"][unit]["key"], "{step}: {unit}");
        }
        assert_ne!(unit_lines(&full, "Savings.cbl"), lines, "{step}");
        all.extend([upper, full]);
    }
    for d in all {
        let _ = std::fs::remove_dir_all(d);
    }
}

/// Only the sources which can have the class are parsed for it, by what CLASS-CONTROL gives each class (HRLHLHOOXT04), and
/// where that is in a copybook the class is found too. A unit WITH DATA depends on the sources of the class and of the one
/// that gets its data from, and on which classes there are (11.3.2.1).
#[test]
fn only_sources_which_can_have_the_class_hrlhlhooxt04() {
    let toml = "[source]\nformat = \"fixed\"\ndialect = \"mf\"\n".to_string();
    let root = |size: u32| class("Root", "DATA IS PROTECTED INHERITS FROM Base", &format!("Deep PIC X({size})"), "Deep");
    let middle = class("Account", "DATA IS PROTECTED INHERITS FROM Root WITH DATA", "Item PIC X(5)", "Item Deep");
    let other = |name: &str, size: u32| {
        let text = class(name, "DATA IS PROTECTED INHERITS FROM Base", &format!("Far PIC X({size})"), "Far");
        text.replace("           Savings IS CLASS \"savings\"\n", &format!("           {name} IS CLASS \"{}\"\n", name.to_lowercase()))
    };
    let mut files = vec![("Account.cbl", middle.clone()), ("Other.cbl", other("Far-1", 5)), ("Root.cbl", root(5)), ("Savings.cbl", savings("Item Deep Own")), ("cobaltite.toml", toml)];
    files.push(("CONTROL.cpy", "           Account IS CLASS \"account\"\n".to_string()));
    let dir = folder("needed", &files);
    let outside = |name: &str| dir.with_file_name(format!("{}-{name}", dir.file_name().unwrap().to_str().unwrap()));
    let analyze = |name: &str, base: Option<&Path>| -> Value {
        let out = outside(name);
        let _ = std::fs::remove_dir_all(&out);
        let mut args = vec!["analyze", "--project", ".", "--jobs", "1", "--compress", "none", "--units-plain", "-o", out.to_str().unwrap()];
        let manifest = base.map(|b| b.join("manifest.json").to_str().unwrap().to_string());
        args.extend(manifest.iter().flat_map(|m| ["--base", m.as_str()]));
        let (code, _, errors) = cobaltite(&dir, &args);
        assert_eq!(code, Some(0), "{errors}");
        document(&out.join("manifest.json"))
    };
    let base = analyze("base", None);
    let inputs = |manifest: &Value, unit: &str| manifest["units"][unit]["inputs"].as_array().unwrap().iter().map(|i| i["path"].as_str().unwrap().to_string()).filter(|p| p.ends_with(".cbl")).collect::<Vec<_>>();
    assert_eq!(inputs(&base, "Savings.cbl"), ["Savings.cbl", "Account.cbl", "Root.cbl"]);
    assert_eq!(inputs(&base, "Account.cbl"), ["Account.cbl", "Root.cbl"]);
    assert_eq!(inputs(&base, "Other.cbl"), ["Other.cbl"]);
    let analyzed = || analyze("upper", Some(&outside("base")))["analyzed"].clone();
    // A class which none of them needs, then the one at the top.
    std::fs::write(dir.join("Other.cbl"), other("Far-1", 7)).unwrap();
    assert_eq!(analyzed(), json!(["Other.cbl"]));
    std::fs::write(dir.join("Other.cbl"), other("Far-2", 5)).unwrap();
    assert_eq!(analyzed(), json!(["Account.cbl", "Other.cbl", "Savings.cbl"]));
    std::fs::write(dir.join("Other.cbl"), other("Far-1", 5)).unwrap();
    std::fs::write(dir.join("Root.cbl"), root(7)).unwrap();
    assert_eq!(analyzed(), json!(["Account.cbl", "Root.cbl", "Savings.cbl"]));
    // The name of the class is in a copybook.
    let copied = middle.replace("           Account IS CLASS \"account\"\n", "           COPY CONTROL.\n");
    assert!(copied.contains("COPY CONTROL"));
    std::fs::write(dir.join("Account.cbl"), copied).unwrap();
    std::fs::rename(dir.join("Account.cbl"), dir.join("Acct.cbl")).unwrap();
    assert_eq!(check(&dir, &["--project", ".", "Savings.cbl", "Acct.cbl", "Other.cbl", "Root.cbl"]), (vec![], Some(0)));
    for d in [dir.clone(), outside("base"), outside("upper")] {
        let _ = std::fs::remove_dir_all(d);
    }
}

/// Two classes which get data of each other, and a third one which gets data of one of them: when the circle is opened, an
/// incremental run analyses the third one again too, and writes what a full one does, on any number of threads (15.2.1).
#[test]
fn an_opened_circle_15_2_1() {
    let toml = "[source]\nformat = \"fixed\"\ndialect = \"mf\"\n".to_string();
    let of = |name: &str, other: &str, with: &str| {
        let text = class(name, &format!("DATA IS PROTECTED\n           INHERITS FROM {other}{with}"), &format!("Own-{name} PIC X"), &format!("Own-{name}"));
        text.replace("           Savings IS CLASS \"savings\"\n", "           Alpha IS CLASS \"alpha\"\n           Cara IS CLASS \"cara\"\n           Zed IS CLASS \"zed\"\n")
    };
    let files = [("Alpha.cbl", of("Alpha", "Zed", " WITH DATA")), ("Cara.cbl", of("Cara", "Zed", " WITH DATA")), ("Zed.cbl", of("Zed", "Alpha", " WITH DATA")), ("cobaltite.toml", toml)];
    let dir = folder("circle", &files);
    let outside = |name: &str| dir.with_file_name(format!("{}-{name}", dir.file_name().unwrap().to_str().unwrap()));
    let analyze = |name: &str, jobs: &str, base: Option<&str>| -> (Value, String) {
        let out = outside(name);
        let _ = std::fs::remove_dir_all(&out);
        let mut args = vec!["analyze", "--project", ".", "--jobs", jobs, "--compress", "none", "--units-plain", "-o", out.to_str().unwrap()];
        let manifest = base.map(|b| outside(b).join("manifest.json").to_str().unwrap().to_string());
        args.extend(manifest.iter().flat_map(|m| ["--base", m.as_str()]));
        let (code, _, errors) = cobaltite(&dir, &args);
        assert_eq!(code, Some(0), "{errors}");
        (document(&out.join("manifest.json")), errors)
    };
    let (one, errors) = analyze("one", "1", None);
    assert_eq!(errors.matches("itself gets data back").count(), 3, "{errors}");
    assert_eq!(analyze("threads", "3", None).0["units"], one["units"]);
    std::fs::write(dir.join("Alpha.cbl"), of("Alpha", "Base", "")).unwrap();
    let (upper, _) = analyze("upper", "1", Some("one"));
    assert_eq!(upper["analyzed"], json!(["Alpha.cbl", "Cara.cbl", "Zed.cbl"]));
    let (full, errors) = analyze("full", "3", None);
    assert!(errors.is_empty(), "{errors}");
    for unit in ["Alpha.cbl", "Cara.cbl", "Zed.cbl"] {
        assert_eq!(unit_lines(&outside("upper"), unit), unit_lines(&outside("full"), unit), "{unit}");
        assert_eq!((&upper["units"][unit]["key"], &upper["units"][unit]["inputs"]), (&full["units"][unit]["key"], &full["units"][unit]["inputs"]), "{unit}");
    }
    for d in [dir.clone(), outside("one"), outside("threads"), outside("upper"), outside("full")] {
        let _ = std::fs::remove_dir_all(d);
    }
}

/// A class as [`class`], whose CLASS-CONTROL has the entries given, a class and its file.
fn class_of(head: &str, controls: &[(&str, &str)], entry: &str, shown: &str) -> String {
    let entries: Vec<String> = controls.iter().map(|(name, file)| format!("    {name} IS CLASS \"{file}\"")).collect();
    let root = "           Root IS CLASS \"root\"\n           Account IS CLASS \"account\"\n           Savings IS CLASS \"savings\"\n           Base IS CLASS \"base\".\n";
    let text = class("Name", "", entry, shown);
    assert!(text.contains(root) && text.contains("CLASS-ID. Name .") && text.contains("END CLASS Name."), "{text}");
    let text = text.replace(root, &format!("       {}.\n", entries.join("\n       ")));
    text.replace("CLASS-ID. Name .", &format!("CLASS-ID. {head}.")).replace("END CLASS Name.", &format!("END CLASS {}.", head.split(' ').next().unwrap()))
}

/// The names of the classes are user-defined words, with digits, hyphens, underscores and either case: the data is found by the
/// whole name (HRLHLHOOXT02), also with AS and for a class extension (HRLHLHOOXT03).
#[test]
fn the_names_of_the_classes_are_whole_hrlhlhooxt02() {
    let with = "INHERITS FROM";
    let names = [
        // The parent as its own source writes it, and as the other one does; the class; its phrase.
        ("DFL512", "DFL512", "DFL504", with),
        ("A1B2", "A1B2", "A1C2", with),
        ("Acc-1", "Acc-1", "Acc-2", with),
        ("Acc_1", "Acc_1", "Acc_2", with),
        ("acc-1b", "ACC-1B", "Acc-2b", with),
        ("9Acc", "9Acc", "9Bcc", with),
        ("Data-1", "Data-1", "With-1", with),
        ("Extend-1", "Extend-1", "Inherits-1", with),
        ("DFL512", "DFL512", "DFL504 AS \"x\"", with),
        ("DFL512", "DFL512", "DFL504", "INHERITS"),
        ("DFL512", "DFL512", "DFL504", "EXTEND"),
    ];
    for (parent, written, child, phrase) in names {
        let own = child.split(' ').next().unwrap();
        let of_parent = class_of(&format!("{parent} DATA IS PROTECTED INHERITS FROM Base"), &[(parent, "par"), ("Base", "base")], "Item PIC X(5)", "Item");
        // A longer name which begins as the parent's comes first.
        let longer = format!("{parent}0");
        let controls = [(own, "chi"), (longer.as_str(), "other"), (written, "par")];
        let of_child = class_of(&format!("{child} {phrase} {written} WITH DATA"), &controls, "Own PIC X(5)", "Item");
        // A class extension has no data of its own (17.3).
        let of_child = if phrase == "EXTEND" { of_child.replace("       01 Own PIC X(5).\n", "") } else { of_child };
        let dir = folder("names", &[("par.cbl", of_parent), ("chi.cbl", of_child)]);
        assert_eq!(check(&dir, &[&MF[..], &["par.cbl", "chi.cbl"]].concat()), (vec![], Some(0)), "{parent} {child} {phrase}");
        let _ = std::fs::remove_dir_all(&dir);
    }
}

/// What is told of a class whose data is not found has the whole names (HRLHLHOOXT02): one which is in no source, one which only
/// the REPOSITORY names, and one with DATA IS PRIVATE whose name is a word which would share its data.
#[test]
fn messages_have_the_whole_names_hrlhlhooxt02() {
    let child = |parent: &str, controls: &[(&str, &str)]| class_of(&format!("DFL504 INHERITS FROM {parent} WITH DATA"), controls, "Own PIC X(5)", "Item");
    let own = ("DFL504", "dfl504");
    let dir = folder("whole", &[("chi.cbl", child("DFL512", &[own, ("DFL512", "dfl512")]))]);
    let (told, code) = check(&dir, &[&MF[..], &["chi.cbl"]].concat());
    let text = "DFL504 inherits from DFL512 WITH DATA, but the class \"dfl512\" was not found in the sources given or in the project: names of its data are not checked (15.2.1, HRLHLHOOXT02)";
    assert_eq!((of_with_data(&told), code), (vec![("warning", "chi.cbl", 1, text)], Some(0)));

    let only_there = child("DFL512", &[own]).replace("       OBJECT SECTION.\n", "       ENVIRONMENT DIVISION.\n       CONFIGURATION SECTION.\n       REPOSITORY.\n           CLASS DFL512 AS \"y\".\n       OBJECT SECTION.\n");
    std::fs::write(dir.join("chi.cbl"), only_there).unwrap();
    let (told, code) = check(&dir, &[&MF[..], &["chi.cbl"]].concat());
    assert_eq!((of_with_data(&told), code), (vec![("error", "chi.cbl", 1, "DFL512 is not a class in the CLASS-CONTROL paragraph of DFL504")], Some(1)));

    let parent = class_of("Restricted DATA IS PRIVATE INHERITS FROM Base", &[("Restricted", "par"), ("Base", "base")], "Item PIC X(5)", "Item");
    std::fs::write(dir.join("par.cbl"), parent).unwrap();
    std::fs::write(dir.join("chi.cbl"), child("Restricted", &[own, ("Restricted", "par")])).unwrap();
    let (told, code) = check(&dir, &[&MF[..], &["par.cbl", "chi.cbl"]].concat());
    let text = "DFL504 inherits WITH DATA from RESTRICTED, whose data is private, as it has no DATA IS PROTECTED or DATA IS RESTRICTED (HRLHLHOOXT02)";
    assert_eq!((of_with_data(&told), code), (vec![("error", "chi.cbl", 1, text)], Some(1)));
    let _ = std::fs::remove_dir_all(&dir);
}

/// The example of docs/using/with-data.md (HRLHLHOOXT02), as the guide says in each language: `run` and the compiled program
/// and the Java program display the value of ACC2.
#[test]
fn example_of_the_user_guide_compiled_and_in_java_hrlhlhooxt02() {
    let docs = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs");
    let pages = ["", "zh/", "ja/"].map(|l| std::fs::read_to_string(docs.join(l).join("using/with-data.md")).unwrap().replace("\r\n", "\n"));
    let examples = pages.each_ref().map(|p| p.split("```cobol\n").skip(1).map(|b| b.split("```").next().unwrap().to_string()).collect::<Vec<_>>());
    assert!(examples[0].len() == 3 && examples.iter().all(|e| *e == examples[0]));
    let client = "PROGRAM-ID. Bank.\nENVIRONMENT DIVISION.\nOBJECT SECTION.\nCLASS-CONTROL.\n    SAV3 IS CLASS \"sav\".\n\
                  DATA DIVISION.\nWORKING-STORAGE SECTION.\n01 A OBJECT REFERENCE.\nPROCEDURE DIVISION.\n\
                  INVOKE SAV3 \"new\" RETURNING A\nINVOKE A \"show\"\n    STOP RUN.\n";
    let [one, two, sav] = [0, 1, 2].map(|i| examples[0][i].clone());
    let dir = folder("guide", &[("bank.cbl", client.to_string()), ("one.cbl", one), ("two.cbl", two), ("sav.cbl", sav)]);
    let files = ["--format", "FREE", "bank.cbl", "one.cbl", "two.cbl", "sav.cbl"];
    let (code, out, errors) = cobaltite(&dir, &[&["run"], &MF[..], &files].concat());
    assert_eq!((code, out.trim_end()), (Some(0), "2"), "{errors}");
    match native::options() {
        Err(why) => eprintln!("Skipped: compiled programs: {why}."),
        Ok(options) => {
            let options: Vec<&str> = options.iter().map(String::as_str).collect();
            let (code, out, errors) = cobaltite(&dir, &[&["compile"], &MF[..], &files, &options[..], &["-o", "program"]].concat());
            assert_eq!(code, Some(0), "{out}{errors}");
            let ran = Command::new(dir.join("program")).current_dir(&dir).output().unwrap();
            assert_eq!((ran.status.code(), String::from_utf8_lossy(&ran.stdout).trim_end()), (Some(0), "2"), "{}", String::from_utf8_lossy(&ran.stderr));
        }
    }
    assert_eq!(in_java(&dir, &files, "Bank"), (Some(0), "2".to_string()));
    let _ = std::fs::remove_dir_all(&dir);
}

/// The exit code and the output of the Java program made from the files, whose first class is `class`.
fn in_java(dir: &Path, files: &[&str], class: &str) -> (Option<i32>, String) {
    let (code, out, errors) = cobaltite(dir, &[&["java"], &MF[..], files, &["-o", "java"]].concat());
    assert_eq!(code, Some(0), "{out}{errors}");
    let made: Vec<PathBuf> = std::fs::read_dir(dir.join("java")).unwrap().map(|e| e.unwrap().path()).filter(|p| p.extension().is_some_and(|e| e == "java")).collect();
    let made = Command::new("javac").args(["-J-XX:-UsePerfData", "-encoding", "UTF-8", "-nowarn", "-d", "java"]).args(made).current_dir(dir).output().expect("javac has to be on the PATH");
    assert!(made.status.success(), "{}", String::from_utf8_lossy(&made.stderr));
    let ran = Command::new("java").args(["-XX:-UsePerfData", "-cp", "java", class]).current_dir(dir).output().unwrap();
    assert!(ran.stderr.is_empty(), "{}", String::from_utf8_lossy(&ran.stderr));
    (ran.status.code(), String::from_utf8_lossy(&ran.stdout).trim_end().to_string())
}

/// The commands which need the class before the one that gets its data say the same where they do not have it, or cannot use it
/// (HRLHLHOOXT02), also as `check --for` tells it. `java` with a name that is in no class says so, as `run` does.
#[test]
fn run_and_java_say_the_same_of_with_data_hrlhlhooxt02() {
    let private = class("Account", "INHERITS FROM Base", "Item PIC X(5)", "Item");
    let cases = [
        ("later", savings("Item"), account(), ["Savings.cbl", "Account.cbl"], "Savings.cbl: not supported: WITH DATA of SAVINGS with ACCOUNT, whose source does not come before it"),
        ("closed", savings("Item"), private, ["Account.cbl", "Savings.cbl"], "Savings.cbl: SAVINGS inherits WITH DATA from ACCOUNT, whose data is private"),
        ("name", savings("Itme"), account(), ["Account.cbl", "Savings.cbl"], "Savings.cbl:13:20: ITME is not defined"),
    ];
    for (name, savings, account, files, text) in cases {
        let dir = folder(&format!("same-{name}"), &[("Account.cbl", account), ("Savings.cbl", savings)]);
        for command in ["run", "java"] {
            let (code, out, errors) = cobaltite(&dir, &[&[command], &MF[..], &files].concat());
            assert!(code == Some(1) && out.is_empty() && errors.contains(text), "{command} {name}: {code:?} {out}{errors}");
        }
        let _ = std::fs::remove_dir_all(&dir);
    }
    // `check --for java` alone, which reads the files on threads, and with `run`, one after the other.
    let dir = folder("for", &[("Account.cbl", account()), ("Savings.cbl", savings("Item"))]);
    for asked in ["java", "run,java"] {
        let (told, code) = check(&dir, &[&MF[..], &["--for", asked, "Account.cbl", "Savings.cbl"]].concat());
        assert_eq!((told, code), (vec![], Some(0)), "{asked}");
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// The data of the other class of which Java makes no field that both classes see: refused, and `run` shows its value
/// (HRLHLHOOXT02).
#[test]
fn java_refuses_a_group_with_data_hrlhlhooxt02() {
    let entries = ["Item. 05 Part PIC X(5) VALUE \"start\"", "Two PIC X(5) VALUE \"start\". 01 Item REDEFINES Two PIC X(5)"];
    for (n, entry) in entries.into_iter().enumerate() {
        let account = class("Account", "DATA IS PROTECTED INHERITS FROM Base", entry, "Item");
        let main = ["IDENTIFICATION DIVISION.", "PROGRAM-ID. Bank.", "OBJECT SECTION.", "CLASS-CONTROL.", "    Savings IS CLASS \"savings\".", "DATA DIVISION.", "WORKING-STORAGE SECTION.", "01 A OBJECT REFERENCE.",
            "PROCEDURE DIVISION.", "    INVOKE Savings \"new\" RETURNING A", "    INVOKE A \"show\"", "    STOP RUN."];
        let main = main.iter().map(|l| format!("       {l}\n")).collect();
        let dir = folder(&format!("group-{n}"), &[("bank.cbl", main), ("Account.cbl", account), ("Savings.cbl", savings("Item"))]);
        let files = ["bank.cbl", "Account.cbl", "Savings.cbl"];
        let (code, out, errors) = cobaltite(&dir, &[&["run"], &MF[..], &files].concat());
        assert_eq!((code, out.trim_end()), (Some(0), "start"), "{errors}");
        let (code, out, errors) = cobaltite(&dir, &[&["java"], &MF[..], &files].concat());
        assert!(code == Some(1) && out.is_empty() && errors.contains("not supported in Java: ITEM, a group, table or redefinition which a class inherits WITH DATA"), "{code:?} {out}{errors}");
        let _ = std::fs::remove_dir_all(&dir);
    }
}

/// PROPERTY-VALUE is the value which GETTER gives and SETTER gets, of a property (GUID-DC9A6B61, whose example this is) and of an
/// indexer (GUID-3148BD21): `check` and `lint` do not say that it is not defined. Elsewhere it is no name, unless an item has it:
/// only managed COBOL reserves the word (HRLHLHARES01U005).
#[test]
fn property_value_in_an_accessor_guid_dc9a6b61() {
    let class = "class-id MyClass.\nworking-storage section.\n01 volume binary-long private.\n01 arr binary-long occurs 3.\n\
                 property-id Volume2 binary-long.\n  getter.\n    set property-value to volume\n  setter.\n    if property-value < 0\n\
                 set volume to 0\n    else\n      set volume to property-value\n    end-if\nend property.\n\
                 indexer-id binary-long.\nprocedure division using by value i as binary-long.\ngetter.\n    set property-value to arr(i)\n\
                 setter.\n    set arr(i) to property-value\nend indexer.\n\
                 method-id Other.\nprocedure division.\n    display volume\nend method.\nend class.\n";
    let own = "PROGRAM-ID. OWNPV.\nWORKING-STORAGE SECTION.\n01 PROPERTY-VALUE PIC 9.\nPROCEDURE DIVISION.\n    MOVE 1 TO PROPERTY-VALUE\n    DISPLAY PROPERTY-VALUE\n    STOP RUN.\n";
    let dir = folder("property", &[("class.cbl", class.to_string()), ("method.cbl", class.replace("display volume", "display property-value")), ("own.cbl", own.to_string())]);
    let undefined = |command: &str, file: &str| -> Vec<(Value, i64)> {
        let (_, out, errors) = cobaltite(&dir, &[&[command, "--json"], &MF[..], &["--format", "FREE", file]].concat());
        let document: Value = serde_json::from_str(&out).unwrap_or_else(|e| panic!("{e}: {out}{errors}"));
        let told = document["diagnostics"].as_array().unwrap().iter().filter(|d| d["id"] == "check.names.undefined");
        told.map(|d| (d["text"].clone(), d["position"]["line"].as_i64().unwrap())).collect()
    };
    for command in ["check", "lint"] {
        assert_eq!(undefined(command, "class.cbl"), [], "{command}");
    }
    assert_eq!(undefined("check", "method.cbl"), [(json!("PROPERTY-VALUE is not defined"), 24)]);
    let own = ["--format", "FREE", "own.cbl"];
    let (code, out, errors) = cobaltite(&dir, &[&["run"], &MF[..], &own].concat());
    assert_eq!((code, out.trim_end()), (Some(0), "1"), "{errors}");
    assert_eq!(in_java(&dir, &own, "Ownpv"), (Some(0), "1".to_string()));
    // Managed COBOL itself does not run yet: refused, and nothing is executed.
    for command in ["run", "java"] {
        let (code, out, errors) = cobaltite(&dir, &[&[command], &MF[..], &["--format", "FREE", "class.cbl"]].concat());
        assert!(code == Some(1) && out.is_empty() && errors.contains("not supported: VOLUME2 is not a program"), "{command}: {code:?} {out}{errors}");
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// Parameters and returned items which a header describes with AS, "either ... defined as 01 level records in the Linkage Section or
/// ... followed by the AS phrase" (HRLHLHDPF602), or in parentheses after the name (HRLHLHPDFX06, HRLHLHPDFX14), arrays too (GUID-40C97453): `check` and `lint` know them in their unit and nowhere else, `uses` tells where
/// they are used, and `run` and `java` refuse them, as managed COBOL is not executed.
#[test]
fn items_described_in_a_header_hrlhlhdpf602() {
    let class = "class-id MyClass.\nworking-storage section.\n01 arr binary-long occurs 3.\n\
                 indexer-id binary-long.\nprocedure division using by value i as binary-long.\ngetter.\n    set property-value to arr(i)\n\
                 setter.\n    set arr(i) to property-value\nend indexer.\n\
                 method-id First.\nprocedure division using by value n as binary-long returning r as binary-long.\n    move n to r\nend method.\n\
                 method-id Second (a as binary-long, by reference b as binary-long) returning c as binary-long.\n    move a to b\n    move b to c\nend method.\n\
                 method-id Third.\nprocedure division using by value args as binary-long occurs any.\nmain section.\n    set size of args to 1.\nend method.\n\
                 iterator-id Fourth (d as binary-long) yielding e as binary-long.\n    move d to e\nend iterator.\n\
                 method-id Fifth.\nprocedure division.\n    display n\nend method.\nend class.\n";
    let program = "program-id. PP.\nprocedure division using by value i as binary-long.\n    display \"ran\".\n    display i.\nend program PP.\n";
    let dir = folder("header", &[("class.cbl", class.to_string()), ("pp.cbl", program.to_string())]);
    let free = ["--format", "FREE"];
    for command in ["check", "lint"] {
        let (_, out, errors) = cobaltite(&dir, &[&[command, "--json"], &MF[..], &free, &["class.cbl"]].concat());
        let document: Value = serde_json::from_str(&out).unwrap_or_else(|e| panic!("{e}: {out}{errors}"));
        let told = document["diagnostics"].as_array().unwrap().iter().filter(|d| d["severity"] == "error" || d["text"].as_str().unwrap().contains("never referenced"));
        let told: Vec<_> = told.map(|d| (d["text"].clone(), d["position"]["line"].as_i64().unwrap())).collect();
        // The method First alone has N.
        assert_eq!(told, [(json!("N is not defined"), 29)], "{command}");
    }
    let (_, out, errors) = cobaltite(&dir, &[&["uses"], &MF[..], &free, &["class.cbl"]].concat());
    for name in ["I", "N", "R", "A", "B", "C", "D", "E"] {
        assert!(out.lines().any(|l| l.split_whitespace().take(2).eq(["01", name]) && l.contains(": ")), "{name}: {out}{errors}");
    }
    let (told, _) = check(&dir, &[&MF[..], &free, &["pp.cbl"]].concat());
    assert!(told.is_empty(), "{told:?}");
    let text = "pp.cbl:2:35: not supported: I AS BINARY-LONG in the header, as only managed COBOL describes an item there and Cobaltite does not \
                execute managed COBOL: describe it in the LINKAGE SECTION (HRLHLHDPF602)";
    refused_in_three_ways(&dir, &["pp.cbl"], &[text]);
    // "Either ... defined as 01 level records in the Linkage Section or ... followed by the AS phrase": with both it is one item.
    let both = "program-id. BO.\nlinkage section.\n01 i binary-long.\nprocedure division using by value i as binary-long.\n    display i.\nend program BO.\n";
    std::fs::write(dir.join("bo.cbl"), both).unwrap();
    let (told, _) = check(&dir, &[&MF[..], &free, &["bo.cbl"]].concat());
    assert!(told.is_empty(), "{told:?}");
    refused_in_three_ways(&dir, &["bo.cbl"], &["bo.cbl:4:35: not supported: I AS BINARY-LONG in the header"]);
    let _ = std::fs::remove_dir_all(&dir);
}

/// Whether check tells it of a name, not of the length of an object of managed COBOL, which no rule gives.
fn is_of_a_name(d: &Value) -> bool {
    d["id"].as_str().unwrap().starts_with("check.names.")
}

/// `run`, `compile` and `java` refuse the sources with each of the texts, and nothing is shown or made.
fn refused_in_three_ways(dir: &Path, files: &[&str], texts: &[&str]) {
    for command in [&["run"][..], &["compile", "-o", "program"], &["java", "-o", "made"]] {
        let (code, out, errors) = cobaltite(dir, &[command, &MF[..], &["--format", "FREE"], files].concat());
        assert!(code == Some(1) && out.is_empty() && !errors.contains("not defined") && !errors.contains("ambiguous"), "{command:?}: {code:?} {out}{errors}");
        texts.iter().for_each(|t| assert!(errors.contains(t), "{command:?}: {t}: {errors}"));
        assert!(!dir.join("program").exists() && !dir.join("made").exists(), "{command:?}");
    }
}

/// An operator of managed COBOL is a unit as a method is (HRLHLHPDFX11): its operands, what it returns and its own data are known
/// in it alone, in both header forms, and an operand can have the name of a field of the class.
#[test]
fn operators_are_units_hrlhlhpdfx11() {
    let class = "class-id Money public.\nworking-storage section.\n01 amount binary-long.\n\
                 operator-id + (a as type Money, amount as binary-long) returning r as type Money.\n    set r to a\n    add 1 to amount\nend operator.\n\
                 operator-id implicit.\nlocal-storage section.\n01 kept binary-long.\n\
                 procedure division using by value p as binary-long amount as binary-long returning q as type Money.\n    move p to kept\n    move amount to kept\n    set q to null\nend operator.\n\
                 method-id Show.\nprocedure division.\n    display amount\nend method.\n\
                 method-id Other.\nprocedure division.\n    display r\n    display kept\nend method.\nend class.\n";
    let dir = folder("operators", &[("money.cbl", class.to_string())]);
    for command in ["check", "lint"] {
        let (_, out, errors) = cobaltite(&dir, &[&[command, "--json"], &MF[..], &["--format", "FREE", "money.cbl"]].concat());
        let document: Value = serde_json::from_str(&out).unwrap_or_else(|e| panic!("{e}: {out}{errors}"));
        let told = document["diagnostics"].as_array().unwrap().iter().filter(|d| d["severity"] == "error" || d["text"].as_str().unwrap().contains("never referenced"));
        let told: Vec<_> = told.map(|d| (d["text"].clone(), d["position"]["line"].as_i64().unwrap())).collect();
        // The method has neither what an operator returns nor its data.
        assert_eq!(told, [(json!("R is not defined"), 22), (json!("KEPT is not defined"), 23)], "{command}");
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// The same for an operator in a VALUETYPE-ID, in a class within a class, and alone in a file, which the grammar takes as it
/// takes a method alone. The three ways refuse each.
#[test]
fn operators_in_other_places_hrlhlhpdfx11() {
    let operator = "operator-id + (a as type Money, amount as binary-long) returning r as type Money.\n    set r to a\n    add 1 to amount\nend operator.\n";
    let method = "method-id Show.\nprocedure division.\n    display amount\n    display r\nend method.\n";
    let main = "program-id. MAINP.\nprocedure division.\n    display \"ran\".\n    stop run.\nend program MAINP.\n";
    let files = [
        ("valuetype.cbl", format!("valuetype-id Money.\n01 amount binary-long.\n{operator}{method}end valuetype.\n"), 3, Some(10)),
        ("nested.cbl", format!("class-id Outer.\n01 amount binary-long.\nclass-id Money.\n{operator}end class.\n{method}end class.\n"), 4, Some(12)),
        ("alone.cbl", operator.to_string(), 1, None),
    ];
    let dir = folder("places", &[("main.cbl", main.to_string())]);
    for (file, text, line, undefined) in files {
        std::fs::write(dir.join(file), text).unwrap();
        let (told, _) = check(&dir, &[&MF[..], &["--format", "FREE", file]].concat());
        let told: Vec<_> = told.iter().filter(|d| is_of_a_name(d)).map(|d| (d["text"].clone(), d["position"]["line"].as_i64().unwrap())).collect();
        // The method alone names what the operator returns.
        assert_eq!(told, undefined.map(|line| (json!("R is not defined"), line)).into_iter().collect::<Vec<_>>(), "{file}");
        for command in [&["run"][..], &["compile", "-o", "program"], &["java", "-o", "made"]] {
            let (code, out, errors) = cobaltite(&dir, &[command, &MF[..], &["--format", "FREE", "main.cbl", file]].concat());
            assert!(code == Some(1) && out.is_empty() && errors.contains(&format!("{file}:{line}:1: not supported: OPERATOR-ID +, as only managed COBOL")), "{command:?}: {code:?} {out}{errors}");
        }
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// Every symbol of OPERATOR-ID (HRLHLHPDFX11, whose picture has the icons NET and JVM): `check` knows the operands, and `run`,
/// `compile` and `java` refuse each operator, also in a class with nothing else of managed COBOL.
#[test]
fn operators_refused_hrlhlhpdfx11() {
    let symbols = ["=", "<>", ">=", ">", "<=", "<", "+", "-", "*", "/", "B-AND", "B-OR", "B-XOR", "B-NOT", "B-LEFT", "B-RIGHT", "IMPLICIT", "EXPLICIT"];
    let operator = |symbol: &str| format!("OPERATOR-ID {symbol} (A AS TYPE Money) RETURNING R AS TYPE Money.\n    SET R TO A\nEND OPERATOR.\n");
    let operators: String = symbols.iter().map(|s| operator(s)).chain([operator("= EXTENSION")]).collect();
    let native = "OPERATOR-ID + .\nLINKAGE SECTION.\n01 A OBJECT REFERENCE.\n01 B OBJECT REFERENCE.\nPROCEDURE DIVISION USING A RETURNING B.\n    SET B TO A.\nEND OPERATOR.\n";
    let class = |operators: &str| format!("CLASS-ID. Money INHERITS FROM Base.\nOBJECT SECTION.\nCLASS-CONTROL.\n    Money IS CLASS \"money\"\n    Base IS CLASS \"base\".\n{operators}END CLASS Money.\n");
    let main = "PROGRAM-ID. MAINP.\nPROCEDURE DIVISION.\n    DISPLAY \"ran\".\n    STOP RUN.\nEND PROGRAM MAINP.\n";
    let dir = folder("symbols", &[("main.cbl", main.to_string()), ("all.cbl", class(&operators)), ("native.cbl", class(native))]);
    for file in ["all.cbl", "native.cbl"] {
        let (told, _) = check(&dir, &[&MF[..], &["--format", "FREE", file]].concat());
        assert!(!told.iter().any(is_of_a_name), "{file}: {told:?}");
    }
    let text = |symbol: &str| format!("not supported: OPERATOR-ID {symbol}, as only managed COBOL has operators and Cobaltite does not execute managed COBOL (HRLHLHPDFX11)");
    let texts: Vec<String> = symbols.iter().enumerate().map(|(i, s)| format!("all.cbl:{}:1: {}", 6 + 3 * i, text(s))).chain([format!("all.cbl:{}:1: {}", 6 + 3 * symbols.len(), text("="))]).collect();
    refused_in_three_ways(&dir, &["main.cbl", "all.cbl"], &texts.iter().map(String::as_str).collect::<Vec<_>>());
    refused_in_three_ways(&dir, &["main.cbl", "native.cbl"], &[&format!("native.cbl:6:1: {}", text("+"))]);
    let _ = std::fs::remove_dir_all(&dir);
}
