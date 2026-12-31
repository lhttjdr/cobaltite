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
    for (file, text) in files {
        std::fs::create_dir_all(dir.join(file).parent().unwrap()).unwrap();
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
    shown_three_ways(&dir, &files, "Bank", "2");
    let _ = std::fs::remove_dir_all(&dir);
}

/// The example of docs/using/class-initialization.md (11.4.2 of "OO Programming with Object COBOL"), the same in each language:
/// `check` tells nothing, and the program displays what the PROCEDURE DIVISION of the class puts into the data of its class object.
#[test]
fn example_of_the_user_guide_on_class_initialization_11_4_2() {
    let docs = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs");
    let pages = ["", "zh/", "ja/"].map(|l| std::fs::read_to_string(docs.join(l).join("using/class-initialization.md")).unwrap().replace("\r\n", "\n"));
    let examples = pages.each_ref().map(|p| p.split("```cobol\n").skip(1).map(|b| b.split("```").next().unwrap().to_string()).collect::<Vec<_>>());
    assert!(examples[0].len() == 2 && examples.iter().all(|e| *e == examples[0]));
    let dir = folder("guide-initialization", &[("shop.cbl", examples[0][0].clone()), ("account.cbl", examples[0][1].clone())]);
    let files = ["--format", "FREE", "shop.cbl", "account.cbl"];
    assert_eq!(check(&dir, &[&MF[..], &files].concat()), (vec![], Some(0)));
    shown_three_ways(&dir, &files, "Shop", "5");
    let _ = std::fs::remove_dir_all(&dir);
}

/// `check` finds the data which the PROCEDURE DIVISION of a class inherits WITH DATA (18.3.1 of opfwin), and says what is in none.
#[test]
fn check_of_class_initialization_18_3_1() {
    let of = |name: &str| std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/compile/with-data").join(name)).unwrap();
    let dir = folder("initialization", &[("sized.cbl", of("sized.cbl")), ("picked.cbl", of("picked.cbl"))]);
    let files = [&MF[..], &["sized.cbl", "picked.cbl"]].concat();
    assert_eq!(check(&dir, &files), (vec![], Some(0)));
    std::fs::write(dir.join("picked.cbl"), of("picked.cbl").replace("TO storageRequirements", "TO storageRequirement")).unwrap();
    let (told, code) = check(&dir, &files);
    let told: Vec<_> = told.iter().map(|d| (&d["position"]["file"], &d["position"]["line"], &d["text"])).collect();
    assert_eq!((told, code), (vec![(&json!("picked.cbl"), &json!(7), &json!("STORAGEREQUIREMENT is not defined"))], Some(1)));
    let _ = std::fs::remove_dir_all(&dir);
}

/// A program which gets the number which the method "get" of the class Account gives, and the class: more entries of its
/// FILE-CONTROL and its Data Division, the statements of its PROCEDURE DIVISION, those of "get", which moves to L, and what is
/// before all.
fn shop_and_class(before: &str, selects: &str, data: &str, statements: &str, method: &str) -> [(&'static str, String); 2] {
    let shop = "PROGRAM-ID. Shop.\nENVIRONMENT DIVISION.\nOBJECT SECTION.\nCLASS-CONTROL.\n    Account IS CLASS \"account\".\nDATA DIVISION.\n\
                WORKING-STORAGE SECTION.\n01 W PIC X(3) VALUE \"shp\".\n01 Y PIC 9 EXTERNAL.\n01 N PIC 9.\nPROCEDURE DIVISION.\n    MOVE 1 TO Y\n\
                \x20   INVOKE Account \"get\" RETURNING N\n    DISPLAY N Y\n    STOP RUN.\nEND PROGRAM Shop.\n";
    let class = format!(
        "{before}CLASS-ID. Account INHERITS FROM Base.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n    SELECT F ASSIGN TO \"f.dat\".\n{selects}\
         OBJECT SECTION.\nCLASS-CONTROL.\n    Account IS CLASS \"account\"\n    Base IS CLASS \"base\".\nDATA DIVISION.\nFILE SECTION.\n{data}\
         PROCEDURE DIVISION.\n    {statements}\n    EXIT PROGRAM.\nCLASS-OBJECT.\nOBJECT-STORAGE SECTION.\n01 Made PIC 9 VALUE 0.\n01 Other PIC X(4) VALUE \"four\".\n\
         METHOD-ID. \"get\".\nLINKAGE SECTION.\n01 L PIC 9.\nPROCEDURE DIVISION RETURNING L.\n    {method}\n    EXIT METHOD.\nEND METHOD \"get\".\nEND CLASS-OBJECT.\n\
         OBJECT.\nEND OBJECT.\nEND CLASS Account.\n"
    );
    [("shop.cbl", shop.into()), ("account.cbl", class)]
}

const SHOP: [&str; 4] = ["--format", "FREE", "shop.cbl", "account.cbl"];

/// The PROCEDURE DIVISION of a class uses the File Section of the class ("can be referenced from ... the Procedure Division of
/// this class", 17.4 of lrooxt), also a file with an SD and LINAGE-COUNTER, with and without data of the class object.
#[test]
fn class_initialization_uses_the_files_of_the_class_17_4() {
    let selects = "    SELECT G ASSIGN TO \"g.dat\".\n    SELECT H ASSIGN TO \"h.dat\".\n    SELECT SF ASSIGN TO \"s.tmp\".\n";
    let sorted = "SD SF.\n01 SR PIC X(5).\nFD F.\n01 R PIC X(5).\nFD G.\n01 Q PIC X(5).\nFD H.\n01 HR PIC X(5).\nWORKING-STORAGE SECTION.\n01 V PIC 9 VALUE 0.\n";
    let sort = "OPEN OUTPUT F MOVE \"bbb\" TO R WRITE R MOVE \"aaa\" TO R WRITE R CLOSE F\n    SORT SF ASCENDING KEY SR USING F GIVING G\n    \
                OPEN INPUT G READ G DISPLAY Q(1:3) CLOSE G";
    let merge = "OPEN OUTPUT F WRITE R FROM \"bbb\" CLOSE F OPEN OUTPUT G WRITE Q FROM \"aaa\" CLOSE G\n    \
                 MERGE SF ASCENDING KEY SR USING F G GIVING H\n    OPEN INPUT H READ H DISPLAY HR(1:3) READ H DISPLAY HR(1:3) CLOSE H";
    let lines = "FD F LINAGE IS 5 LINES.\n01 R PIC X(5).\nWORKING-STORAGE SECTION.\n01 V PIC 9 VALUE 0.\n";
    let linage = "OPEN OUTPUT F WRITE R FROM \"x\" MOVE LINAGE-COUNTER TO V DISPLAY V CLOSE F";
    let named = linage.replace("LINAGE-COUNTER", "LINAGE-COUNTER OF F");
    let cases = [("sort", selects, sorted, sort, "aaa"), ("merge", selects, sorted, merge, "aaa\nbbb"), ("linage", "", lines, linage, "2"), ("named", "", lines, &named, "2")];
    for (name, selects, data, statements, shown) in cases {
        for (kind, target) in [("class", "V"), ("object", "Made")] {
            let sources = shop_and_class("", selects, data, &format!("{statements}\n    MOVE 3 TO {target}"), &format!("MOVE {target} TO L"));
            let dir = folder(&format!("files-{name}-{kind}"), &sources);
            assert_eq!(check(&dir, &[&MF[..], &SHOP].concat()), (vec![], Some(0)), "{name} {kind}");
            shown_three_ways(&dir, &SHOP, "Shop", &format!("{shown}\n31"));
            let _ = std::fs::remove_dir_all(&dir);
        }
    }
}

/// With HOSTFD (HRCDRHCDIR8S) Cobaltite does not follow a file of another program unit: a class whose PROCEDURE DIVISION uses nothing of the
/// class object is one unit with its files.
#[test]
fn class_initialization_with_hostfd_hrcdrhcdir8s() {
    let data = "FD F.\n01 R PIC X(5).\nWORKING-STORAGE SECTION.\n01 V PIC 9 VALUE 0.\n";
    let statements = "OPEN OUTPUT F MOVE \"abc\" TO R WRITE R CLOSE F MOVE 3 TO V";
    let dir = folder("hostfd", &shop_and_class("$SET HOSTFD\n", "", data, statements, "MOVE V TO L"));
    shown_three_ways(&dir, &SHOP, "Shop", "31");
    let _ = std::fs::remove_dir_all(&dir);
}

/// An EXTERNAL item of the class (HRLHLHPDF409), with items before it and in the units which use it: a class method, and the
/// PROCEDURE DIVISION of the class, with and without data of the class object.
#[test]
fn external_item_of_a_class_hrlhlhpdf409() {
    let data = "FD F.\n01 R PIC X(5).\nWORKING-STORAGE SECTION.\n01 A PIC X(5) VALUE \"first\".\n01 V PIC 9 VALUE 0.\n01 Y PIC 9 EXTERNAL.\n";
    let cases = [
        ("method", "MOVE 2 TO V", "ADD 5 TO Y DISPLAY Other Y MOVE V TO L", "four6\n26"),
        ("class", "ADD 3 TO Y MOVE Y TO V", "MOVE V TO L", "44"),
        ("object", "ADD 3 TO Y MOVE Y TO Made DISPLAY A Other", "MOVE Made TO L", "firstfour\n44"),
    ];
    for (name, statements, method, shown) in cases {
        let dir = folder(&format!("external-{name}"), &shop_and_class("", "", data, statements, method));
        shown_three_ways(&dir, &SHOP, "Shop", shown);
        let _ = std::fs::remove_dir_all(&dir);
    }
}

/// The names of a Report, Screen or Communication Section can be used only by the unit which has it, not yet by methods, so the PROCEDURE
/// DIVISION of the class stays with it, and cannot use SELF or the data of the class object: each command says why, and nothing runs. In a
/// class body without CLASS-OBJECT the pages have it so for the first two (17.4, format 2, HRLHLHOOXT04), and the message names them.
#[test]
fn class_object_in_a_class_with_a_section_of_its_own_17_4() {
    let storage = "WORKING-STORAGE SECTION.\n01 V PIC 9 VALUE 0.\n";
    let plain = format!("FD F.\n01 R PIC X(5).\n{storage}");
    let cases = [
        ("report", "REPORT SECTION", &MF[..], format!("FD F REPORT IS RR.\n{storage}REPORT SECTION.\nRD RR PAGE 20.\n01 DD TYPE DETAIL LINE PLUS 1.\n 02 COLUMN 1 PIC X(3) VALUE \"abc\".\n")),
        ("screen", "SCREEN SECTION", &MF, format!("{plain}SCREEN SECTION.\n01 SC1.\n 02 LINE 1 COLUMN 1 VALUE \"hi\".\n")),
        ("communication", "COMMUNICATION SECTION", &["--dialect", "mf:level-11", "--rules", "MF"], format!("{plain}COMMUNICATION SECTION.\nCD C1 FOR INPUT.\n01 CR PIC X(87).\n")),
    ];
    for (name, section, dialect, data) in cases {
        for (used, statement) in [("MADE", "MOVE 5 TO Made"), ("SELF", "INVOKE SELF \"get\" RETURNING V")] {
            let text = format!(
                "not supported: {used} of the class object in the PROCEDURE DIVISION of a class with a {section}, not yet, as only the class itself can use that section here: use it in a class method"
            );
            let dir = folder(&format!("own-{name}-{used}"), &shop_and_class("", "", &data, &format!("DISPLAY \"in\" {statement}"), "MOVE Made TO L"));
            let options: Vec<&str> = native::options().unwrap_or_default().iter().map(String::as_str).chain(["-o", "program"]).collect();
            for (command, more) in [("run", &[][..]), ("java", &["-o", "java"]), ("compile", &options)] {
                let (code, out, errors) = cobaltite(&dir, &[&[command], dialect, &SHOP[..], more].concat());
                assert!(code == Some(1) && out.is_empty() && errors.contains(&text), "{command} {name} {used}: {code:?} {out}{errors}");
            }
            if used == "MADE" {
                let (told, code) = check(&dir, &[dialect, &SHOP].concat());
                assert!(code == Some(1) && told.iter().any(|d| d["text"] == json!(text)), "{name}: {told:?}");
            }
            let _ = std::fs::remove_dir_all(&dir);
        }
        // Without them it runs; a CD needs a message control system then.
        let dir = folder(&format!("own-{name}"), &shop_and_class("", "", &data, "MOVE 5 TO V", "MOVE V TO L"));
        let (code, out, errors) = cobaltite(&dir, &[&["run"], dialect, &SHOP[..]].concat());
        match name {
            "communication" => assert!(code == Some(3) && errors.contains("C1 needs a message control system"), "{code:?} {out}{errors}"),
            _ => assert_eq!((code, out.trim_end()), (Some(0), "51"), "{name}: {errors}"),
        }
        let _ = std::fs::remove_dir_all(&dir);
    }
}

/// The same in a class body without CLASS-OBJECT.
#[test]
fn class_object_in_a_class_body_with_a_section_of_its_own_17_4() {
    let class = "CLASS-ID. Account INHERITS FROM Base.\nOBJECT SECTION.\nCLASS-CONTROL.\n    Account IS CLASS \"account\"\n    Base IS CLASS \"base\".\nDATA DIVISION.\n\
                 OBJECT-STORAGE SECTION.\n01 Made PIC 9 VALUE 0.\nSCREEN SECTION.\n01 SC1.\n 02 LINE 1 COLUMN 1 VALUE \"hi\".\nPROCEDURE DIVISION.\n    MOVE 5 TO Made\n    EXIT PROGRAM.\n\
                 METHOD-ID. \"get\".\nLINKAGE SECTION.\n01 L PIC 9.\nPROCEDURE DIVISION RETURNING L.\n    MOVE Made TO L\n    EXIT METHOD.\nEND METHOD \"get\".\nOBJECT.\nEND OBJECT.\nEND CLASS Account.\n";
    let [shop, _] = shop_and_class("", "", "", "", "");
    let dir = folder("own-body", &[shop, ("account.cbl", class.to_string())]);
    let (code, out, errors) = cobaltite(&dir, &[&["run"], &MF[..], &SHOP].concat());
    let text = "with a SCREEN SECTION, not yet, as only the class itself can use that section here (17.4 \"Class-body\", format 2): use it in a class method";
    assert!(code == Some(1) && out.is_empty() && errors.contains(text), "{code:?} {out}{errors}");
    let _ = std::fs::remove_dir_all(&dir);
}

/// The Local-Storage Section of a class with CLASS-OBJECT is for its methods too, and keeps its values (17.4, format 1, HRLHLHOOXT04), also
/// where the PROCEDURE DIVISION of the class uses the class object.
#[test]
fn local_storage_of_a_class_with_class_object_17_4_hrlhlhooxt04() {
    let data = "FD F.\n01 R PIC X(5).\nWORKING-STORAGE SECTION.\n01 V PIC 9 VALUE 0.\nLOCAL-STORAGE SECTION.\n01 Own PIC 9 VALUE 4.\n";
    for (name, statements) in [("class", "ADD 1 TO Own"), ("object", "ADD 1 TO Own MOVE 9 TO Made")] {
        let [(_, shop), (_, class)] = shop_and_class("", "", data, statements, "ADD 1 TO Own MOVE Own TO L");
        let shop = shop.replace("01 N PIC 9.", "01 N PIC 9.\n01 A OBJECT REFERENCE.").replace(
            "    STOP RUN.",
            "    INVOKE Account \"new\" RETURNING A\n    INVOKE A \"own\" RETURNING N\n    DISPLAY N\n    INVOKE Account \"get\" RETURNING N\n    DISPLAY N\n    STOP RUN.",
        );
        let method = "METHOD-ID. \"own\".\nLINKAGE SECTION.\n01 L PIC 9.\nPROCEDURE DIVISION RETURNING L.\n    ADD 1 TO Own MOVE Own TO L\n    EXIT METHOD.\nEND METHOD \"own\".\n";
        let dir = folder(&format!("local-{name}"), &[("shop.cbl", shop), ("account.cbl", class.replace("\nOBJECT.\n", &format!("\nOBJECT.\n{method}")))]);
        shown_three_ways(&dir, &SHOP, "Shop", "61\n7\n8");
        let _ = std::fs::remove_dir_all(&dir);
    }
}

/// An object reference has 4 bytes, also on 64-bit UNIX, where an address has 8 (HRLHLHPDF40Q, HRCDRHCDIR92): SELF, SELFCLASS, NIL and a
/// class get to a method as a parameter, and to the exception handler of "raiseException" (clexpt06), on each platform.
#[test]
fn references_without_an_item_as_parameters_by_platform_hrlhlhpdf40q() {
    let shop = "PROGRAM-ID. Shop.\nOBJECT SECTION.\nCLASS-CONTROL.\n    Guard IS CLASS \"guard\"\n    Callback IS CLASS \"callback\"\n    ExceptionManager IS CLASS \"exptnmgr\".\n\
                WORKING-STORAGE SECTION.\n01 G OBJECT REFERENCE.\n01 C OBJECT REFERENCE.\n01 R OBJECT REFERENCE.\nPROCEDURE DIVISION.\n\
                \x20   INVOKE Guard \"new\" RETURNING G\n    INVOKE Callback \"new\" USING G \"onError\" RETURNING C\n    INVOKE ExceptionManager \"register\" USING G C\n\
                \x20   INVOKE G \"fail\" RETURNING R\n    IF R = G DISPLAY \"returned\" ELSE DISPLAY \"lost\" END-IF\n    INVOKE G \"pass\"\n    INVOKE Guard \"ofClass\"\n    STOP RUN.\n";
    let same = "METHOD-ID. \"same\".\nLINKAGE SECTION.\n01 O OBJECT REFERENCE.\n01 R OBJECT REFERENCE.\nPROCEDURE DIVISION USING O RETURNING R.\n    SET R TO O\n    EXIT METHOD.\nEND METHOD \"same\".\n";
    let shown = |sent: &str, to: &str| format!("    INVOKE SELF \"same\" USING {sent} RETURNING R\n    IF R = {to} DISPLAY \"{sent}\" ELSE DISPLAY \"lost {sent}\" END-IF\n");
    let method = |name: &str, body: &str| format!("METHOD-ID. \"{name}\".\nLOCAL-STORAGE SECTION.\n01 R OBJECT REFERENCE.\nPROCEDURE DIVISION.\n{body}    EXIT METHOD.\nEND METHOD \"{name}\".\n");
    let guard = format!(
        "CLASS-ID. Guard INHERITS FROM Base.\nOBJECT SECTION.\nCLASS-CONTROL.\n    Guard IS CLASS \"guard\"\n    Base IS CLASS \"base\".\nPROCEDURE DIVISION.\n\
         \x20   INVOKE SELF \"same\" USING SELF RETURNING Mine\n    EXIT PROGRAM.\nCLASS-OBJECT.\nOBJECT-STORAGE SECTION.\n01 Mine OBJECT REFERENCE.\n{same}{}END CLASS-OBJECT.\nOBJECT.\n{same}{}\
         METHOD-ID. \"fail\".\nLOCAL-STORAGE SECTION.\n01 Num PIC X(4) COMP-5.\nLINKAGE SECTION.\n01 R OBJECT REFERENCE.\nPROCEDURE DIVISION RETURNING R.\n    MOVE 18 TO Num\n\
         \x20   INVOKE SELF \"raiseException\" USING Num RETURNING R\n    EXIT METHOD.\nEND METHOD \"fail\".\n\
         METHOD-ID. \"onError\".\nLINKAGE SECTION.\n01 O OBJECT REFERENCE.\n01 N PIC X(4) COMP-5.\n01 R OBJECT REFERENCE.\nPROCEDURE DIVISION USING O N RETURNING R.\n    SET R TO O\n\
         \x20   EXIT METHOD.\nEND METHOD \"onError\".\nEND OBJECT.\nEND CLASS Guard.\n",
        method("ofClass", &format!("{}    IF Mine = SELF DISPLAY \"initialized\" ELSE DISPLAY \"lost\" END-IF\n", shown("SELF", "SELF"))),
        method("pass", &[shown("SELF", "SELF"), shown("SELFCLASS", "SELFCLASS"), shown("Guard", "SELFCLASS"), shown("NIL", "NULL")].concat()),
    );
    for platform in ["unix", "windows"] {
        let rules = format!("format = 1\nname = '{platform}-mf'\nextends = ['MF']\nplatform = '{platform}'\n");
        let dir = folder(&format!("references-{platform}"), &[("shop.cbl", shop.to_string()), ("guard.cbl", guard.clone()), ("rules.toml", rules)]);
        let files = ["--rules", "rules.toml", "--format", "FREE", "shop.cbl", "guard.cbl"];
        shown_three_ways(&dir, &files, "Shop", "returned\nSELF\nSELFCLASS\nGuard\nNIL\nSELF\ninitialized");
        let _ = std::fs::remove_dir_all(&dir);
    }
}

/// What `run`, the compiled program and the Java program display, whose first class is `class`.
fn shown_three_ways(dir: &Path, files: &[&str], class: &str, expected: &str) {
    shown_native(dir, files, expected);
    assert_eq!(in_java(dir, files, class), (Some(0), expected.to_string()));
}

/// What `run` and the compiled program display.
fn shown_native(dir: &Path, files: &[&str], expected: &str) {
    let (code, out, errors) = cobaltite(dir, &[&["run"], &MF[..], files].concat());
    assert_eq!((code, out.trim_end()), (Some(0), expected), "{errors}");
    match native::options() {
        Err(why) => eprintln!("Skipped: compiled programs: {why}."),
        Ok(options) => {
            let options: Vec<&str> = options.iter().map(String::as_str).collect();
            let (code, out, errors) = cobaltite(dir, &[&["compile"], &MF[..], files, &options[..], &["-o", "program"]].concat());
            assert_eq!(code, Some(0), "{out}{errors}");
            let ran = Command::new(dir.join("program")).current_dir(dir).output().unwrap();
            assert_eq!((ran.status.code(), String::from_utf8_lossy(&ran.stdout).trim_end()), (Some(0), expected), "{}", String::from_utf8_lossy(&ran.stderr));
        }
    }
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

/// Where a class describes its file.
#[derive(Clone, Copy, PartialEq)]
enum Filed {
    Nowhere,
    Paragraph,
    /// In the paragraph, with EXTERNAL.
    External,
    /// In the class body, whose WORKING-STORAGE and files all its objects share.
    Body,
}

/// A class with two numbers in the `paragraph` (OBJECT or CLASS-OBJECT), a method which writes the file `file`, if it has one, and
/// more methods.
fn numbered(head: &str, name: &str, file: &str, filed: Filed, paragraph: &str, items: &str, methods: &str) -> String {
    let external = if filed == Filed::External { " EXTERNAL" } else { "" };
    let described = format!(
        "INPUT-OUTPUT SECTION.\nFILE-CONTROL.\n    SELECT {file} ASSIGN TO \"{file}.dat\" ORGANIZATION LINE SEQUENTIAL.\nDATA DIVISION.\n\
         FILE SECTION.\nFD {file}{external}.\n01 {file}R PIC X(4).\n"
    );
    let (body, of_paragraph) = match filed {
        Filed::Nowhere => (String::new(), String::new()),
        Filed::Body => (described, String::new()),
        _ => (String::new(), format!("ENVIRONMENT DIVISION.\n{described}")),
    };
    let writes = format!("METHOD-ID. \"write{file}\".\nPROCEDURE DIVISION.\n    OPEN OUTPUT {file} MOVE \"{file}{file}\" TO {file}R WRITE {file}R CLOSE {file}\n    EXIT METHOD.\nEND METHOD \"write{file}\".\n");
    let writes = if filed == Filed::Nowhere { "" } else { &writes };
    format!(
        "CLASS-ID. {head}.\nENVIRONMENT DIVISION.\nCLASS-CONTROL.\n    Base IS CLASS \"base\"\n    C IS CLASS \"c\"\n    {name} IS CLASS \"{}\".\n\
         {body}{paragraph}.\n{of_paragraph}{items}{writes}{methods}END {paragraph}.\nEND CLASS {name}.\n",
        name.to_lowercase()
    )
}

/// The class C with N1 and N2, and K, which inherits its data and has K1 and K2, with their files; and the program which has both
/// classes change the data of the other one.
fn of_numbers(c: Filed, k: Filed, paragraph: &str) -> [(&'static str, String); 4] {
    let items = |[a, b]: [&str; 2], [x, y]: [u8; 2]| format!("OBJECT-STORAGE SECTION.\n01 {a} PIC 9(4) COMP-5 VALUE {x}.\n01 {b} PIC 9(4) COMP-5 VALUE {y}.\n");
    let method = |name: &str, does: &str| format!("METHOD-ID. \"{name}\".\nPROCEDURE DIVISION.\n    {does}\n    EXIT METHOD.\nEND METHOD \"{name}\".\n");
    let of_c = method("sets", "MOVE 5 TO N1") + &method("shows", "DISPLAY N1 \" \" N2");
    let of_k = method("mixes", "DISPLAY N1 \" \" N2 \" \" K1 K2 MOVE 9 TO N2");
    let sends = |method: &str| format!("    INVOKE O \"{method}\"\n");
    let made = if paragraph == "OBJECT" { "INVOKE K \"new\" RETURNING O" } else { "SET O TO K" };
    let mut program = format!("PROGRAM-ID. Mixed.\nENVIRONMENT DIVISION.\nCLASS-CONTROL.\n    K IS CLASS \"k\".\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 O OBJECT REFERENCE.\nPROCEDURE DIVISION.\n    {made}\n");
    program += &sends("sets");
    if c != Filed::Nowhere {
        program += &sends("writeG");
    }
    if k != Filed::Nowhere {
        program += &sends("writeH");
    }
    program += &(sends("mixes") + &sends("shows") + "    STOP RUN.\n");
    [
        ("mixed.cbl", program),
        ("c.cbl", numbered("C DATA IS PROTECTED INHERITS FROM Base", "C", "G", c, paragraph, &items(["N1", "N2"], [7, 8]), &of_c)),
        ("k.cbl", numbered("K INHERITS FROM C WITH DATA", "K", "H", k, paragraph, &items(["K1", "K2"], [1, 2]), &of_k)),
        ("unix.toml", UNIX.into()),
    ]
}

const MIXED: [&str; 7] = ["--format", "FREE", "--rules", "unix.toml", "mixed.cbl", "c.cbl", "k.cbl"];
/// Line sequential files need the platform.
const UNIX: &str = "format = 1\nname = 'unix-mf'\nextends = ['MF']\nplatform = 'unix'\n";
/// What it shows: C and K have the same N1 and N2 (11.3.2.2), and K1 and K2 are beside them.
const NUMBERS: &str = "00005 00008 0000100002\n00005 00009";

/// `run`, `compile` and `check --for run` say this of `place` before anything is executed, and `java` refuses the files with its own words.
fn not_with_data(dir: &Path, files: &[&str], place: &str, text: &str) {
    let mut commands = vec![vec!["run"], vec!["check", "--json", "--for", "run"]];
    match native::options() {
        Err(why) => eprintln!("Skipped: compiled programs: {why}."),
        Ok(options) => commands.push(["compile", "-o", "program"].into_iter().chain(options.iter().map(String::as_str)).collect()),
    }
    for command in commands {
        let (code, out, errors) = cobaltite(dir, &[&command[..], &MF, files].concat());
        let told = format!("{out}{errors}");
        assert!(code == Some(1) && told.lines().any(|l| (command[0] == "check" || l.contains(place)) && l.contains(text)), "{command:?} {text}: {code:?} {told}");
        assert!(!dir.join("G.dat").exists() && !dir.join("H.dat").exists(), "{command:?}");
    }
    let (code, out, errors) = cobaltite(dir, &[&["java"], &MF[..], files, &["-o", "java"]].concat());
    assert!(code == Some(1) && errors.contains("not supported in Java: ") && errors.contains("which a class inherits WITH DATA") && !errors.contains("record area"), "{out}{errors}");
}

/// MFC-048, MFC-053 and MFC-054: a file in the paragraph of the class whose data are inherited, of the class which inherits, and of both, in
/// OBJECT and in CLASS-OBJECT: "the data item that gets updated is instanceItemA held in instance object B1's storage" (11.3.2.2 of "OO
/// Programming with Object COBOL", HRLHLHOOXT02), which it would not be, as the record area is before the data. Not yet.
#[test]
fn with_data_and_a_file_in_the_paragraph_hrlhlhooxt02() {
    for paragraph in ["OBJECT", "CLASS-OBJECT"] {
        let of_c = format!("not supported: WITH DATA of K with C, whose {paragraph} paragraph describes the file G: the record area of G is before the data which K gets, so the two classes would not find them at the same place; describe G as EXTERNAL, or in the body of the class C");
        let of_k = format!("not supported: WITH DATA of K with C, as the {paragraph} paragraph of K describes the file H: the record area of H is before the data which K gets, so the two classes would not find them at the same place; describe H as EXTERNAL, or in the body of the class K");
        for (n, (c, k, text)) in [(Filed::Paragraph, Filed::Nowhere, &of_c), (Filed::Nowhere, Filed::Paragraph, &of_k), (Filed::Paragraph, Filed::Paragraph, &of_c)].into_iter().enumerate() {
            let dir = folder(&format!("file-{paragraph}-{n}"), &of_numbers(c, k, paragraph));
            not_with_data(&dir, &MIXED, "k.cbl:1:", text);
            let _ = std::fs::remove_dir_all(&dir);
        }
    }
}

/// MFC-049: a class extension which has the data of such a class (HRLHLHOOXT03).
#[test]
fn extension_with_data_and_a_file_in_the_paragraph_hrlhlhooxt03() {
    let [_, (_, class), ..] = of_numbers(Filed::Paragraph, Filed::Nowhere, "OBJECT");
    let extension = numbered("X2 EXTEND C WITH DATA", "X2", "H", Filed::Nowhere, "OBJECT", "", "METHOD-ID. \"more\".\nPROCEDURE DIVISION.\n    DISPLAY N1\n    EXIT METHOD.\nEND METHOD \"more\".\n");
    let program = "PROGRAM-ID. Mixed.\nENVIRONMENT DIVISION.\nCLASS-CONTROL.\n    C IS CLASS \"c\".\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 O OBJECT REFERENCE.\n\
                   PROCEDURE DIVISION.\n    CALL \"x2\"\n    INVOKE C \"new\" RETURNING O\n    INVOKE O \"writeG\"\n    INVOKE O \"more\"\n    STOP RUN.\n";
    let dir = folder("file-extension", &[("mixed.cbl", program.into()), ("c.cbl", class), ("x2.cbl", extension)]);
    let text = "not supported: WITH DATA of X2 with C, whose OBJECT paragraph describes the file G: the record area of G is before the data which X2 gets";
    not_with_data(&dir, &["--format", "FREE", "mixed.cbl", "c.cbl", "x2.cbl"], "x2.cbl:1:", text);
    let _ = std::fs::remove_dir_all(&dir);
}

/// MFC-050, MFC-051 and MFC-056: what the message says to do, for the file of either class: EXTERNAL, which Java refuses for its data as
/// before, and the body of the class, which Java runs too (11.3.2.2 of "OO Programming with Object COBOL").
#[test]
fn with_data_and_a_file_elsewhere_11_3_2_2() {
    for (n, (c, k)) in [(Filed::External, Filed::Nowhere), (Filed::Body, Filed::Nowhere), (Filed::Nowhere, Filed::External), (Filed::Nowhere, Filed::Body)].into_iter().enumerate() {
        let dir = folder(&format!("file-elsewhere-{n}"), &of_numbers(c, k, "OBJECT"));
        let file = if c == Filed::Nowhere { "H" } else { "G" };
        if c == Filed::External || k == Filed::External {
            shown_native(&dir, &MIXED, NUMBERS);
            let (code, _, errors) = cobaltite(&dir, &[&["java"], &MF[..], &MIXED, &["-o", "java"]].concat());
            assert!(code == Some(1) && errors.contains("which a class inherits WITH DATA"), "{errors}");
        } else {
            shown_three_ways(&dir, &MIXED, "Mixed", NUMBERS);
        }
        assert_eq!(std::fs::read_to_string(dir.join(format!("{file}.dat"))).unwrap(), format!("{file}{file}\n"));
        let _ = std::fs::remove_dir_all(&dir);
    }
}

/// MFC-055: the other class has methods alone, so there are no data which the record area could shift (HRLHLHOOXT02).
#[test]
fn with_data_of_a_class_without_data_and_a_file_hrlhlhooxt02() {
    let [(_, program), _, (_, k), rules] = of_numbers(Filed::Nowhere, Filed::Paragraph, "OBJECT");
    let c = numbered("C DATA IS PROTECTED INHERITS FROM Base", "C", "G", Filed::Nowhere, "OBJECT", "", "METHOD-ID. \"sets\".\nPROCEDURE DIVISION.\n    DISPLAY \"C\"\n    EXIT METHOD.\nEND METHOD \"sets\".\n");
    let program = program.replace("    INVOKE O \"shows\"\n", "");
    let k = k.replace("DISPLAY N1 \" \" N2 \" \" K1 K2 MOVE 9 TO N2", "DISPLAY K1 K2");
    let dir = folder("file-no-data", &[("mixed.cbl", program), ("c.cbl", c), ("k.cbl", k), rules]);
    shown_three_ways(&dir, &MIXED, "Mixed", "C\n0000100002");
    assert_eq!(std::fs::read_to_string(dir.join("H.dat")).unwrap(), "HH\n");
    let _ = std::fs::remove_dir_all(&dir);
}

/// MFC-052: subclasses "inherit the file specification" ("Files in OO Programs", opclap of Server Express 4.0 SP2), whose name a method of
/// theirs does not know, not yet.
#[test]
fn file_of_the_superclass_by_name_opclap() {
    let [(_, program), (_, c), (_, k), rules] = of_numbers(Filed::Paragraph, Filed::Nowhere, "OBJECT");
    let k = k.replace(" WITH DATA", "").replace("DISPLAY N1 \" \" N2 \" \" K1 K2 MOVE 9 TO N2", "OPEN INPUT G");
    let dir = folder("file-inherited", &[("mixed.cbl", program), ("c.cbl", c), ("k.cbl", k), rules]);
    let mut commands = vec![vec!["run"], vec!["check"], vec!["java", "-o", "java"]];
    if let Ok(options) = native::options() {
        commands.push(["compile", "-o", "program"].into_iter().chain(options.iter().map(String::as_str)).collect());
    }
    for command in commands {
        let (code, out, errors) = cobaltite(&dir, &[&command[..], &MF, &MIXED].concat());
        let told = format!("{out}{errors}");
        assert!(code == Some(1) && told.lines().any(|l| l.contains("k.cbl:") && l.contains("G is not defined")), "{command:?}: {told}");
    }
    assert!(!dir.join("G.dat").exists());
    let _ = std::fs::remove_dir_all(&dir);
}

/// A class whose item has another description on each platform (HRLHLHCOMP0N), and what a message ends with where it was read as on one.
fn account_by_platform() -> String {
    let branches = ">>IF __unix DEFINED\n       01 Item PIC X.\n       >>ELSE\n       01 Item PIC X(5).\n       >>END-IF";
    account().replace("Item\n", "\"a\"\n").replace("01 Item PIC X(5) VALUE \"start\".", branches)
}

const READ: &str = "; read as on UNIX: the branch for Windows was not checked";
const PROJECT: &str = "[project]\nname = \"p\"\nsources = [\".\"]\n\n[source]\nformat = \"fixed\"\ndialect = \"mf\"\n";

/// MIF-091: `check` and `lint` read the class as they read the source which gets its data, as on one platform (HRLHLHCOMP0N), so no item has two descriptions. The
/// condition is told where it is, if the class is among the sources given, else at the class which gets the data, with what was not read.
#[test]
fn the_class_is_read_as_on_one_platform_hrlhlhcomp0n() {
    let root = class("Root", "DATA IS PROTECTED INHERITS FROM Base", "Deep PIC X", "Deep");
    let dir = folder("platform", &[("Account.cbl", account_by_platform()), ("Savings.cbl", savings("Item")), ("Wrong.cbl", savings("Itme")), ("cobaltite.toml", PROJECT.into())]);
    let in_account = "not supported: >>IF __unix DEFINED, as Micro Focus defines";
    for files in [["Account.cbl", "Savings.cbl"], ["Savings.cbl", "Account.cbl"]] {
        let (told, code) = check(&dir, &[&MF[..], &files].concat());
        assert!(code == Some(0) && told.len() == 1 && told[0]["position"]["file"] == "Account.cbl" && told[0]["id"] == "check.unsupported.feature" && told[0]["text"].as_str().unwrap().ends_with(READ), "{files:?}: {told:?}");
        let (code, out, errors) = cobaltite(&dir, &[&["lint"], &MF[..], &files].concat());
        assert!(code == Some(0) && out.matches(in_account).count() == 1 && !out.contains("ambiguous") && !out.contains("WITH DATA"), "{files:?}: {out}{errors}");
    }
    // Not among them, but in the project.
    let (told, code) = check(&dir, &["--project", ".", "Savings.cbl"]);
    let text = told[0]["text"].as_str().unwrap();
    assert!(code == Some(0) && told.len() == 1 && told[0]["id"] == "check.objects.inherited-data" && told[0]["severity"] == "warning" && told[0]["position"]["line"] == 1, "{told:?}");
    assert!(text.starts_with("SAVINGS inherits from ACCOUNT WITH DATA, for which ") && text.contains("Account.cbl was read, line 10 of ") && text.contains(in_account) && text.ends_with(READ), "{text}");
    let (code, out, errors) = cobaltite(&dir, &["lint", "--project", ".", "Savings.cbl"]);
    assert!(code == Some(0) && out.matches(READ).count() == 1 && out.contains("SAVINGS inherits from ACCOUNT WITH DATA, for which "), "{out}{errors}");
    // The names of its data are checked all the same.
    let (told, code) = check(&dir, &["--project", ".", "Wrong.cbl"]);
    assert!(code == Some(1) && told.iter().any(|d| d["text"] == "ITME is not defined") && told.len() == 2, "{told:?}");
    // With the platform nothing is told.
    assert_eq!(check(&dir, &["--dialect", "mf", "--define", "__windows", "Savings.cbl", "Account.cbl"]), (vec![], Some(0)));
    let _ = std::fs::remove_dir_all(&dir);
    // Through a class between them, whose own source has no such condition.
    let plain = class("Savings", "INHERITS FROM Account WITH DATA", "Own PIC X(5)", "Own");
    let between = class("Account", "DATA IS PROTECTED INHERITS FROM Root WITH DATA", "Item PIC X", "Item");
    let root_by_platform = root.replace("01 Deep PIC X.", ">>IF __unix DEFINED\n       01 Deep PIC X.\n       >>ELSE\n       01 Deep PIC X(5).\n       >>END-IF").replace("DISPLAY Deep", "DISPLAY \"d\"");
    let dir = folder("platform-between", &[("Root.cbl", root_by_platform), ("Account.cbl", between), ("Savings.cbl", plain), ("cobaltite.toml", PROJECT.into())]);
    let (told, code) = check(&dir, &["--project", ".", "Savings.cbl"]);
    assert!(code == Some(0) && told.len() == 1 && told[0]["text"].as_str().unwrap().contains("Root.cbl was read, line 10 of "), "{told:?}");
    let _ = std::fs::remove_dir_all(&dir);
}

/// MIF-092: what tells no refusal has both descriptions of the item, and calls it no error: `layout`, `uses` and the graph, whose statement uses both.
#[test]
fn the_class_has_both_branches_in_layout_uses_and_the_graph_hrlhlhcomp0n() {
    let dir = folder("platform-both", &[("src/Account.cbl", account_by_platform()), ("src/Savings.cbl", savings("Item")), ("src/cobaltite.toml", PROJECT.into())]);
    let src = dir.join("src");
    let (code, out, errors) = cobaltite(&src, &[&["layout"], &MF[..], &["Savings.cbl"], &["Account.cbl"]].concat());
    assert!(code == Some(0) && out.split("OWN").next().unwrap().matches("01 ITEM").count() == 2 && errors.is_empty(), "{out}{errors}");
    let (code, out, errors) = cobaltite(&src, &[&["uses"], &MF[..], &["Savings.cbl"], &["Account.cbl"]].concat());
    assert!(code == Some(0) && out.lines().filter(|l| l.contains("01 ITEM") && l.contains("set or used: 13")).count() == 2 && errors.is_empty(), "{out}{errors}");
    let (code, _, errors) = cobaltite(&src, &["analyze", "--project", ".", "--compress", "none", "-o", "../graph"]);
    assert_eq!(code, Some(0), "{errors}");
    let manifest: Value = serde_json::from_str(&std::fs::read_to_string(dir.join("graph/manifest.json")).unwrap()).unwrap();
    assert_eq!(manifest["units"]["Savings.cbl"]["warnings"], json!([]));
    assert_eq!(manifest["units"]["Account.cbl"]["warnings"].as_array().unwrap().len(), 1);
    let graph: Vec<Value> = std::fs::read_to_string(dir.join("graph/graph.ndjson")).unwrap().lines().map(|l| serde_json::from_str(l).unwrap()).collect();
    let used: Vec<&str> = graph.iter().filter(|e| e["label"] == "USES" && e["properties"]["unit"] == "Savings.cbl").filter_map(|e| e["end"]["id"].as_str()).collect();
    assert_eq!(used, ["data:SAVINGS/OBJECT/ITEM", "data:SAVINGS/OBJECT/ITEM~2"]);
    let _ = std::fs::remove_dir_all(&dir);
    // The branches of the class parse on UNIX alone, so the graph has the text of one platform, and both units tell it: that of the class at the condition, and that
    // which gets its data at the class.
    let shown = "    IF 1 = 1\n       >>IF __unix DEFINED\n           DISPLAY \"u\"\n       >>ELSE\n           DISPLAY \"w\"\n           ELSE\n           DISPLAY \"n\"\n       >>END-IF\n           ELSE\n           DISPLAY \"z\"\n           END-IF";
    let one = account().replace("    DISPLAY Item", shown);
    let dir = folder("platform-one", &[("src/Account.cbl", one), ("src/Savings.cbl", savings("Item")), ("src/cobaltite.toml", PROJECT.into())]);
    let (code, _, errors) = cobaltite(&dir.join("src"), &["analyze", "--project", ".", "--compress", "none", "-o", "../graph"]);
    assert_eq!(code, Some(0), "{errors}");
    let manifest: Value = serde_json::from_str(&std::fs::read_to_string(dir.join("graph/manifest.json")).unwrap()).unwrap();
    for (unit, id, line) in [("Account.cbl", "check.unsupported.feature", 14), ("Savings.cbl", "check.objects.inherited-data", 1)] {
        let warnings = manifest["units"][unit]["warnings"].as_array().unwrap();
        assert!(warnings.len() == 1 && warnings[0]["id"] == id && warnings[0]["position"]["line"] == line && warnings[0]["text"].as_str().unwrap().ends_with(READ), "{unit}: {warnings:?}");
    }
    let _ = std::fs::remove_dir_all(&dir);
}
