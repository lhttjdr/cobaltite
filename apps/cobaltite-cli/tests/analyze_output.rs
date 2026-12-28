//! Where `analyze -o` writes, and what it removes there: only what analyze wrote (design/analyze-output.md, with the
//! cases in design/cases/analyze-output.tsv). Also: `-o` of other commands is none of the files which they read.
//! Every test works in a temporary folder of its own.

mod native;

use std::collections::BTreeMap;
use std::fs::{self, OpenOptions};
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::atomic::{AtomicUsize, Ordering};

const JOURNAL: &str = "analyze.unfinished";
const HEADER: &str = "{\"cobaltite\":\"analyze\",\"output\":\"unfinished\"}\n";

fn source(name: &str, statement: &str) -> String {
    format!("       IDENTIFICATION DIVISION.\n       PROGRAM-ID. {name}.\n       PROCEDURE DIVISION.\n           {statement}.\n           GOBACK.\n")
}

/// A temporary folder with the project `p` of two programs, B calling A.
struct Folder(PathBuf);

impl Folder {
    fn new() -> Folder {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let root = std::env::temp_dir().join(format!("cobaltite-analyze-output-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed)));
        fs::create_dir_all(root.join("p/src")).unwrap();
        let f = Folder(root);
        f.write("p/cobaltite.toml", "[project]\nsources = [\"src\"]\n");
        f.write("p/src/a.cbl", &source("A", "DISPLAY 'A'"));
        f.write("p/src/b.cbl", &source("B", "CALL 'A'"));
        f
    }

    fn at(&self, name: &str) -> PathBuf {
        self.0.join(name)
    }

    fn write(&self, name: &str, text: &str) {
        fs::create_dir_all(self.at(name).parent().unwrap()).unwrap();
        fs::write(self.at(name), text).unwrap();
    }

    /// Every file, folder and link below the folder, with its contents.
    fn all(&self) -> BTreeMap<PathBuf, String> {
        fn walk(folder: &Path, out: &mut BTreeMap<PathBuf, String>) {
            for e in fs::read_dir(folder).unwrap().flatten() {
                let kind = e.file_type().unwrap();
                if kind.is_dir() {
                    out.insert(e.path(), "folder".into());
                    walk(&e.path(), out);
                } else if kind.is_symlink() {
                    out.insert(e.path(), format!("link to {}", fs::read_link(e.path()).unwrap().display()));
                } else {
                    out.insert(e.path(), format!("{:?}", fs::read(e.path()).unwrap()));
                }
            }
        }
        let mut out = BTreeMap::new();
        walk(&self.0, &mut out);
        out
    }

    fn run_in(&self, folder: &str, args: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_cobaltite")).args(args).env_remove("ORACLE_HOME").current_dir(self.at(folder)).output().unwrap()
    }

    fn analyze(&self, args: &[&str]) -> Output {
        self.run_in("", &[&["analyze", "--project", "p"], args].concat())
    }

    fn accepted(&self, args: &[&str]) {
        let run = self.analyze(args);
        assert_eq!(run.status.code(), Some(0), "{args:?}: {}", String::from_utf8_lossy(&run.stderr));
    }

    /// The run ends with `code` and a message with each of `says`, and every file is as it was.
    fn refused(&self, folder: &str, args: &[&str], code: i32, says: &[&str]) {
        let before = self.all();
        let run = self.run_in(folder, args);
        let told = String::from_utf8_lossy(&run.stderr).into_owned();
        assert_eq!(run.status.code(), Some(code), "{args:?}: {told}");
        for s in says {
            assert!(told.contains(s), "{args:?}: {told}");
        }
        assert_eq!(self.all(), before, "{args:?}");
    }

    fn analyze_refused(&self, args: &[&str], says: &[&str]) {
        self.refused("", &[&["analyze", "--project", "p"], args].concat(), 3, says);
    }

    /// The whole output `name` as a run leaves it which was stopped once its unit files were written.
    fn stopped(&self, name: &str) {
        for file in BASE.iter().filter(|n| !n.starts_with("units/")) {
            fs::remove_file(self.at(name).join(file)).unwrap();
        }
        self.write(&format!("{name}/{JOURNAL}"), &format!("{HEADER}\"schema.sql\"\n\nnull\n\"units/src/a.cbl.cgu.gz\"\n\"units/src/b.cbl.cgu.gz\"\n"));
    }

    /// The files of an output, by their names.
    fn output(&self, name: &str) -> BTreeMap<String, String> {
        let folder = self.at(name);
        self.all().into_iter().filter(|(_, text)| text != "folder").filter_map(|(p, text)| Some((p.strip_prefix(&folder).ok()?.to_string_lossy().replace('\\', "/"), text))).collect()
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

const BASE: [&str; 7] = ["graph.ndjson.gz", "links.jsonl", "manifest.json", "schema.sql", "shared.jsonl", "units/src/a.cbl.cgu.gz", "units/src/b.cbl.cgu.gz"];

#[test]
fn absent_empty_and_earlier_output_are_written() {
    let f = Folder::new();
    // Absent, with folders above it which are not there either.
    f.accepted(&["-o", "x/y/base"]);
    let base = f.output("x/y/base");
    assert_eq!(base.keys().map(String::as_str).collect::<Vec<_>>(), BASE);
    // Empty.
    fs::create_dir(f.at("empty")).unwrap();
    f.accepted(&["-o", "empty"]);
    assert_eq!(f.output("empty"), base);
    // An earlier output, as the indexer repeats it: another kind of unit files and a unit which is gone leave nothing.
    f.accepted(&["-o", "empty", "--units-plain", "--compress", "none"]);
    assert_eq!(f.output("empty").keys().map(String::as_str).collect::<Vec<_>>(), ["graph.ndjson", "links.jsonl", "manifest.json", "schema.sql", "shared.jsonl", "units/src/a.cbl.jsonl", "units/src/b.cbl.jsonl"]);
    fs::rename(f.at("p/src/b.cbl"), f.at("p/b.cbl")).unwrap();
    f.accepted(&["-o", "empty"]);
    assert_eq!(f.output("empty").keys().map(String::as_str).collect::<Vec<_>>(), BASE[..6]);
}

#[test]
fn layers_follow_each_other_in_one_folder() {
    let f = Folder::new();
    f.accepted(&["-o", "base"]);
    f.write("p/src/a.cbl", &source("A", "DISPLAY 'C'"));
    let upper = ["--base", "base/manifest.json", "-o", "upper"];
    f.accepted(&[&upper[..], &["--apply-sql"]].concat());
    assert!(f.output("upper").contains_key("apply.sql"));
    f.accepted(&upper);
    let names = ["changes.json", "delete.jsonl", "manifest.json", "units/src/a.cbl.cgu.gz", "upsert.jsonl.gz"];
    assert_eq!(f.output("upper").keys().map(String::as_str).collect::<Vec<_>>(), names);
    // A base layer in the folder of an upper one.
    f.accepted(&["-o", "upper"]);
    assert_eq!(f.output("upper").keys().map(String::as_str).collect::<Vec<_>>(), BASE);
}

#[test]
fn files_beside_an_earlier_output_stay() {
    let f = Folder::new();
    f.accepted(&["-o", "out"]);
    f.write("out/notes.txt", "mine");
    f.write("out/mine/a.cbl", "mine");
    let before = f.output("out");
    f.accepted(&["-o", "out"]);
    assert_eq!(f.output("out"), before);
}

#[test]
fn a_foreign_file_where_analyze_writes_is_refused() {
    let f = Folder::new();
    f.accepted(&["-o", "out"]);
    // In units, also with the name of a unit file; under a name which only an upper layer has.
    for name in ["units/src/mine.cbl", "units/src/new.cbl.cgu.gz", "apply.sql", "changes.json"] {
        f.write(&format!("out/{name}"), "mine");
        f.analyze_refused(&["-o", "out"], &["earlier output of analyze", name, "Nothing was removed"]);
        fs::remove_file(f.at("out").join(name)).unwrap();
    }
    f.accepted(&["-o", "out"]);
    // An upper layer: its manifest names the unit of b in the base, whose file is not in this folder.
    f.accepted(&["--base", "out/manifest.json", "-o", "upper"]);
    f.write("upper/units/src/b.cbl.cgu.gz", "mine");
    f.analyze_refused(&["--base", "out/manifest.json", "-o", "upper"], &["units/src/b.cbl.cgu.gz"]);
}

#[test]
fn a_manifest_names_no_other_file_for_removal() {
    let f = Folder::new();
    f.accepted(&["-o", "out"]);
    f.write("out/notes.txt", "mine");
    let mut m: serde_json::Value = serde_json::from_str(&fs::read_to_string(f.at("out/manifest.json")).unwrap()).unwrap();
    for (n, file) in ["../p/src/a.cbl", "notes.txt", "units/../../p/src/b.cbl"].iter().enumerate() {
        m["units"][format!("x{n}")] = serde_json::json!({ "file": file });
    }
    m["units"]["y"] = serde_json::json!({ "file": f.at("p/src/a.cbl") });
    f.write("out/manifest.json", &m.to_string());
    let sources = f.output("p/src");
    f.accepted(&["-o", "out"]);
    assert_eq!(f.output("p/src"), sources);
    assert_eq!(fs::read_to_string(f.at("out/notes.txt")).unwrap(), "mine");
}

#[test]
fn any_other_folder_is_refused() {
    let f = Folder::new();
    f.write("mine/a.txt", "1");
    f.analyze_refused(&["-o", "mine"], &["holds a.txt, and is no earlier output of analyze", "Nothing was removed"]);
    for n in ["b", "c", "d", "e"] {
        f.write(&format!("mine/{n}.txt"), "1");
    }
    f.analyze_refused(&["-o", "mine"], &["a.txt, b.txt, c.txt and 2 more"]);
    // A manifest.json of something else, and a file with the name of the journal.
    f.write("web/manifest.json", "{\"name\": \"app\", \"units\": {}}");
    f.analyze_refused(&["-o", "web"], &["holds manifest.json"]);
    f.write("other/analyze.unfinished", "mine");
    f.analyze_refused(&["-o", "other"], &["holds analyze.unfinished"]);
}

#[test]
fn the_project_and_what_holds_it_are_refused() {
    let f = Folder::new();
    f.analyze_refused(&["-o", "p"], &["is that of the project", "Nothing was removed"]);
    f.analyze_refused(&["-o", "."], &["holds that of the project"]);
    f.analyze_refused(&["-o", "p/src"], &["holds a.cbl, b.cbl"]);
    f.analyze_refused(&["-o", "p/src/../../absent/../p"], &["is that of the project"]);
    assert!(!f.at("absent").exists());
    // Also where the project has the look of an earlier output.
    f.accepted(&["-o", "out"]);
    for (name, _) in f.output("out") {
        let to = f.at("p").join(&name);
        fs::create_dir_all(to.parent().unwrap()).unwrap();
        fs::copy(f.at("out").join(&name), to).unwrap();
    }
    f.analyze_refused(&["-o", "p"], &["is that of the project"]);
}

#[test]
fn a_folder_in_the_project_is_written_and_not_read() {
    let f = Folder::new();
    f.write("p/cobaltite.toml", "[project]\nsources = [\".\"]\n");
    for args in [&["-o", "p/out"][..], &["-o", "p/out", "--units-plain"]] {
        f.accepted(args);
        f.accepted(args);
        let m: serde_json::Value = serde_json::from_str(&fs::read_to_string(f.at("p/out/manifest.json")).unwrap()).unwrap();
        assert_eq!(m["units"].as_object().unwrap().keys().collect::<Vec<_>>(), ["src/a.cbl", "src/b.cbl"]);
    }
}

#[test]
fn the_base_and_what_holds_it_are_refused() {
    let f = Folder::new();
    f.accepted(&["-o", "all/base"]);
    f.analyze_refused(&["--base", "all/base/manifest.json", "-o", "all/base"], &["is that of the base", "Nothing was removed"]);
    f.analyze_refused(&["--base", "all/base/manifest.json", "-o", "all"], &["holds that of the base"]);
    // The base given from its own folder.
    f.refused("all/base", &["analyze", "--project", "../../p", "--base", "manifest.json", "-o", "../base"], 3, &["is that of"]);
    // A copy of the manifest elsewhere, which names files in the base.
    let mut m: serde_json::Value = serde_json::from_str(&fs::read_to_string(f.at("all/base/manifest.json")).unwrap()).unwrap();
    m["links"]["file"] = "../all/base/links.jsonl".into();
    f.write("copy/manifest.json", &m.to_string());
    f.analyze_refused(&["--base", "copy/manifest.json", "-o", "all/base"], &["is that of the base"]);
}

#[test]
fn the_working_folder_and_those_above_it_are_refused() {
    let f = Folder::new();
    let project = f.at("p");
    let project = project.to_str().unwrap();
    fs::create_dir_all(f.at("work/deep")).unwrap();
    f.refused("work/deep", &["analyze", "--project", project, "-o", "."], 3, &["is that of the working folder"]);
    f.refused("work/deep", &["analyze", "--project", project, "-o", ".."], 3, &["holds that of the working folder"]);
}

#[test]
fn a_file_is_refused() {
    let f = Folder::new();
    f.write("file", "mine");
    f.analyze_refused(&["-o", "file"], &["file"]);
    f.analyze_refused(&["-o", "file/out"], &["file"]);
    f.analyze_refused(&["-o", "p/src/a.cbl"], &["a.cbl"]);
}

#[cfg(unix)]
#[test]
fn links_are_followed_before_the_checks() {
    use std::os::unix::fs::symlink;
    let f = Folder::new();
    symlink(f.at("p"), f.at("to-p")).unwrap();
    symlink(f.at("p/src"), f.at("to-src")).unwrap();
    symlink(f.at("nowhere"), f.at("to-nowhere")).unwrap();
    f.analyze_refused(&["-o", "to-p"], &["is that of the project"]);
    // `..` of a link is the folder above the one it leads to.
    f.analyze_refused(&["-o", "to-src/.."], &["is that of the project"]);
    f.analyze_refused(&["-o", "to-nowhere"], &["to-nowhere"]);
    f.refused("", &["analyze", "--project", "to-p", "-o", "p"], 3, &["is that of the project"]);
    // The base by a link to its manifest.
    f.accepted(&["-o", "base"]);
    fs::create_dir(f.at("links")).unwrap();
    symlink(f.at("base/manifest.json"), f.at("links/manifest.json")).unwrap();
    f.analyze_refused(&["--base", "links/manifest.json", "-o", "base"], &["is that of the base"]);
    // A link to an output is written as the output.
    symlink(f.at("base"), f.at("to-base")).unwrap();
    f.accepted(&["-o", "to-base"]);
    assert!(fs::symlink_metadata(f.at("to-base")).unwrap().is_symlink());
    // A link within an output is not from analyze, and what it leads to is not touched.
    fs::remove_dir_all(f.at("base/units")).unwrap();
    f.write("mine/src/a.cbl.cgu.gz", "mine");
    symlink(f.at("mine"), f.at("base/units")).unwrap();
    f.analyze_refused(&["-o", "base"], &["units"]);
    fs::remove_file(f.at("base/units")).unwrap();
    fs::remove_file(f.at("base/schema.sql")).unwrap();
    symlink(f.at("mine/src/a.cbl.cgu.gz"), f.at("base/schema.sql")).unwrap();
    f.analyze_refused(&["-o", "base"], &["schema.sql"]);
}

#[test]
fn an_output_which_was_not_finished_is_written_anew() {
    let f = Folder::new();
    f.accepted(&["-o", "out"]);
    let whole = f.output("out");
    f.write("out/notes.txt", "mine");
    f.stopped("out");
    // No base for an upper layer.
    assert_eq!(f.analyze(&["--base", "out/manifest.json", "-o", "upper"]).status.code(), Some(3));
    // A foreign file in it is still one.
    f.write("out/units/src/mine.cbl", "mine");
    f.analyze_refused(&["-o", "out"], &["units/src/mine.cbl"]);
    fs::remove_file(f.at("out/units/src/mine.cbl")).unwrap();
    f.accepted(&["-o", "out"]);
    fs::remove_file(f.at("out/notes.txt")).unwrap();
    assert_eq!(f.output("out"), whole);

    // Stopped while it wrote the journal: before its first line was whole nothing was removed; a name which was cut
    // is of a file which was not touched.
    for text in ["", &HEADER[..9], HEADER, &format!("{HEADER}\"links.jsonl\"\n\"sch")] {
        f.write(&format!("out/{JOURNAL}"), text);
        f.accepted(&["-o", "out"]);
        assert_eq!(f.output("out"), whole, "{text:?}");
    }
    // The same in a folder with nothing else, and with a file of the user.
    f.write(&format!("cut/{JOURNAL}"), &HEADER[..9]);
    f.accepted(&["-o", "cut"]);
    f.write(&format!("mine/{JOURNAL}"), "");
    f.write("mine/links.jsonl", "mine");
    f.analyze_refused(&["-o", "mine"], &["holds links.jsonl"]);
}

/// After a run which did not finish, only what it wrote is from analyze, not what it would have written or had removed.
#[test]
fn a_file_put_into_an_output_which_was_not_finished_is_refused() {
    let f = Folder::new();
    f.accepted(&["-o", "out"]);
    let out = "out";
    f.stopped(out);
    for name in ["apply.sql", "changes.json", "schema.sql", "links.jsonl", "graph.ndjson.gz", "manifest.json", "units/mine.txt"] {
        f.write(&format!("{out}/{name}"), "mine");
        f.analyze_refused(&["-o", out], &[name, "Nothing was removed"]);
        fs::remove_file(f.at(out).join(name)).unwrap();
    }
    f.accepted(&["-o", out]);
    assert_eq!(f.output(out).keys().map(String::as_str).collect::<Vec<_>>(), BASE);
}

/// The exception which the docs name: a file under a name which the stopped run was about to write or to remove
/// cannot be told from its own, and goes.
#[test]
fn a_file_named_as_one_of_the_stopped_run_is_taken_as_its_own() {
    let f = Folder::new();
    f.accepted(&["-o", "out"]);
    let whole = f.output("out");
    // A unit file, and the file beside `units/` which it was about to write.
    f.stopped("out");
    let journal = fs::read_to_string(f.at("out").join(JOURNAL)).unwrap();
    f.write(&format!("out/{JOURNAL}"), &format!("{journal}\"links.jsonl\"\n"));
    f.write("out/units/src/a.cbl.cgu.gz", "mine");
    f.write("out/links.jsonl", "mine");
    f.accepted(&["-o", "out"]);
    assert_eq!(f.output("out"), whole);
    // Stopped while it removed the earlier output, whose names are told.
    f.stopped("out");
    f.write(&format!("out/{JOURNAL}"), &format!("{HEADER}\"schema.sql\"\n\"units/src/a.cbl.cgu.gz\"\n\"units/src/b.cbl.cgu.gz\"\n"));
    f.write("out/schema.sql", "mine");
    f.accepted(&["-o", "out"]);
    assert_eq!(f.output("out"), whole);
}

/// A manifest which was edited names files of the user as those of the output, whose own files are gone.
#[test]
fn an_edited_manifest_brings_in_no_file_of_the_user() {
    let f = Folder::new();
    f.accepted(&["-o", "out"]);
    let mut m: serde_json::Value = serde_json::from_str(&fs::read_to_string(f.at("out/manifest.json")).unwrap()).unwrap();
    m["links"]["file"] = "graph.ndjson.bak".into();
    m["graph"]["file"] = "changes.json".into();
    m["units"]["src/a.cbl"]["file"] = "units/mine.txt".into();
    m["units"]["src/b.cbl"]["file"] = "units/mine.jsonl".into();
    f.write("out/manifest.json", &m.to_string());
    for name in ["links.jsonl", "graph.ndjson.gz", "units/src/a.cbl.cgu.gz", "units/src/b.cbl.cgu.gz"] {
        fs::remove_file(f.at("out").join(name)).unwrap();
    }
    f.write("out/graph.ndjson.bak", "mine");
    for name in ["units/mine.txt", "units/mine.jsonl", "changes.json"] {
        f.write(&format!("out/{name}"), "mine");
        f.analyze_refused(&["-o", "out"], &[name]);
        fs::remove_file(f.at("out").join(name)).unwrap();
    }
    f.accepted(&["-o", "out"]);
    assert_eq!(fs::read_to_string(f.at("out/graph.ndjson.bak")).unwrap(), "mine");
}

/// The program is looked for before the earlier output goes.
#[test]
fn a_program_which_is_not_there_leaves_the_earlier_output() {
    let f = Folder::new();
    f.accepted(&["-o", "out"]);
    let whole = f.output("out");
    // A name in no source, and one which only a comment has.
    f.write("p/src/a.cbl", &source("A", "DISPLAY 'A'").replace("       PROCEDURE", "      * ONLYHERE\n       PROCEDURE"));
    for name in ["NOSUCH", "ONLYHERE"] {
        let run = f.analyze(&["-o", "out", "--program", name]);
        assert_eq!(run.status.code(), Some(3), "{name}");
        assert_eq!(f.output("out"), whole, "{name}");
    }
    f.analyze_refused(&["-o", "new", "--program", "NOSUCH"], &["is not in the project"]);
    f.accepted(&["-o", "out", "--program", "A"]);
    assert_eq!(f.output("out").keys().map(String::as_str).collect::<Vec<_>>(), BASE[..6]);
}

#[test]
fn two_runs_do_not_write_one_folder_at_once() {
    let f = Folder::new();
    f.accepted(&["-o", "out"]);
    f.write(&format!("out/{JOURNAL}"), HEADER);
    // The lock of the first run. Its folder is not compared: on Windows a locked file cannot be read.
    let first = OpenOptions::new().read(true).write(true).open(f.at("out").join(JOURNAL)).unwrap();
    first.lock().unwrap();
    let run = f.analyze(&["-o", "out"]);
    assert_eq!(run.status.code(), Some(3));
    let told = String::from_utf8_lossy(&run.stderr).into_owned();
    assert!(told.contains("another analyze is writing into this folder"), "{told}");
    for name in BASE {
        assert!(f.at("out").join(name).exists(), "{name}");
    }
    drop(first);
    f.accepted(&["-o", "out"]);

    // Started together, each ends well or is refused, and the output is whole.
    let whole = f.output("out");
    let start = || Command::new(env!("CARGO_BIN_EXE_cobaltite")).args(["analyze", "--project", "p", "-o", "out"]).env_remove("ORACLE_HOME").current_dir(&f.0).stderr(std::process::Stdio::piped()).spawn().unwrap();
    for _ in 0..5 {
        let runs: Vec<_> = (0..6).map(|_| start()).collect();
        for run in runs {
            let run = run.wait_with_output().unwrap();
            let told = String::from_utf8_lossy(&run.stderr).into_owned();
            let code = run.status.code();
            assert!(code == Some(0) || code == Some(3) && told.contains("another analyze"), "{code:?} {told}");
        }
        // The next run writes it, whoever was refused.
        f.accepted(&["-o", "out"]);
        assert_eq!(f.output("out"), whole);
    }
}

#[cfg(unix)]
#[test]
fn without_permission_to_write_nothing_is_removed() {
    use std::os::unix::fs::PermissionsExt;
    let f = Folder::new();
    f.accepted(&["-o", "out"]);
    fs::create_dir(f.at("closed")).unwrap();
    let mode = |name: &str, mode| fs::set_permissions(f.at(name), fs::Permissions::from_mode(mode)).unwrap();
    mode("out", 0o555);
    mode("closed", 0o555);
    // The administrator may write everywhere.
    if fs::write(f.at("closed/x"), "").is_err() {
        f.analyze_refused(&["-o", "out"], &["Nothing was removed"]);
        f.analyze_refused(&["-o", "closed/out"], &["closed/out"]);
    }
    mode("out", 0o755);
    mode("closed", 0o755);
    f.accepted(&["-o", "out"]);
}

#[test]
fn an_upper_layer_is_no_base() {
    let f = Folder::new();
    f.accepted(&["-o", "base"]);
    f.accepted(&["--base", "base/manifest.json", "-o", "upper"]);
    f.analyze_refused(&["--base", "upper/manifest.json", "-o", "upper2"], &["manifest of an upper layer", "give --base the manifest of a base layer"]);
}

#[test]
fn other_commands_do_not_write_over_what_they_read() {
    let f = Folder::new();
    let says = &["which is read", "Nothing was written"][..];
    f.write("a.xml", &source("A", "DISPLAY 'A'"));
    f.refused("", &["parse", "a.xml", "-o", "a.xml"], 2, says);
    f.refused("", &["parse", "a.xml", "-o", "."], 2, says);
    f.write("a.ll", &source("A", "DISPLAY 'A'"));
    f.refused("", &["compile", "--emit-llvm", "--dialect", "MF", "a.ll", "-o", "a"], 2, says);
    f.refused("", &["compile", "--dialect", "MF", "p/src/a.cbl", "-o", "p/src/a.cbl"], 2, says);
    f.write("input.toml", "format = 1\n");
    f.refused("", &["sql", "--dialect", "MF", "--input", "input.toml", "p/src/a.cbl", "-o", "p/src/../src/a.cbl"], 2, says);
    f.refused("", &["sql", "--dialect", "MF", "--input", "input.toml", "p/src/a.cbl", "-o", "input.toml"], 2, says);
    f.write("counts.json", "{\"format\": \"cobaltite-coverage\", \"version\": 1, \"programs\": []}");
    f.refused("", &["coverage", "report", "counts.json", "-o", "counts.json"], 2, says);
}

/// `<program>.ll` is a file of the user; that which compile makes for clang has a name of its own and goes.
#[test]
fn compile_leaves_a_file_named_as_the_program_with_ll() {
    let options = match native::options() {
        Ok(o) => o,
        Err(why) => return eprintln!("Skipped: {why}"),
    };
    let f = Folder::new();
    f.write("made/a.ll", "mine");
    let args: Vec<&str> = ["compile", "--dialect", "MF", "p/src/a.cbl", "-o", "made/a"].into_iter().chain(options.iter().map(String::as_str)).collect();
    let run = f.run_in("", &args);
    assert_eq!(run.status.code(), Some(0), "{}", String::from_utf8_lossy(&run.stderr));
    assert_eq!(fs::read_to_string(f.at("made/a.ll")).unwrap(), "mine");
    assert_eq!(f.output("made").len(), 2);
}
