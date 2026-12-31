//! [MF] A program called by the name of its file (design/mf-file-names-of-programs.md), where a case of `file_name_cases.txt` cannot show it: another
//! platform, directives and a description given to the command, CICS, IBM MQ, Pro*COBOL, and what `check`, `lint` and the graph know. Each program is
//! `run` and compiled.

use std::path::PathBuf;
use std::process::{Command, Output};

mod native;

struct Folder(PathBuf);

/// Whether it ended well, what it shows and what it tells.
type Done = (bool, String, String);

fn done(o: &Output) -> Done {
    (o.status.success(), String::from_utf8_lossy(&o.stdout).replace('\r', ""), String::from_utf8_lossy(&o.stderr).to_string())
}

impl Folder {
    fn with(name: &str, files: &[(&str, &str)]) -> Folder {
        let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("file-names-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let f = Folder(dir);
        files.iter().for_each(|(name, text)| f.write(name, text));
        f
    }

    fn write(&self, name: &str, text: &str) {
        let file = self.0.join(name);
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(file, text).unwrap();
    }

    fn cobaltite(&self, arguments: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_cobaltite")).args(arguments).current_dir(&self.0).env_remove("COBDIR").env_remove("COBOPT").output().unwrap()
    }

    fn run(&self, options: &[&str], files: &[&str]) -> Done {
        done(&self.cobaltite(&[&["run", "--format", "free", "--dialect", "MF"], options, files].concat()))
    }

    /// The compiled program, which has to do the same as `run`; `described`: the description of the input.
    fn both(&self, options: &[&str], described: Option<&str>, files: &[&str]) -> Done {
        let input: Vec<&str> = described.into_iter().flat_map(|d| ["--input", d]).collect();
        let run = self.run(&[options, &input].concat(), files);
        match native::options() {
            Err(why) => eprintln!("Skipped: compiled programs: {why}."),
            Ok(native) => {
                let made = done(&self.cobaltite(&[&["compile", "--format", "free", "--dialect", "MF"], options, &native.iter().map(String::as_str).collect::<Vec<_>>(), &["-o", "program"], files].concat()));
                assert!(made.0, "{}", made.2);
                let mut program = Command::new(self.0.join("program"));
                program.current_dir(&self.0).envs(described.map(|d| ("COBALTITE_INPUT", d)));
                let compiled = done(&program.output().unwrap());
                assert_eq!((run.0, &run.1), (compiled.0, &compiled.1), "{}\n{}", run.2, compiled.2);
            }
        }
        run
    }

    /// The translated Java program, compiled by javac and run; `class` is the class of its main program.
    fn java(&self, options: &[&str], files: &[&str], class: &str) -> Done {
        let dir = self.0.join("java");
        let _ = std::fs::remove_dir_all(&dir);
        let made = self.cobaltite(&[&["java", "--format", "free", "--dialect", "MF"], options, &["-o", "java"], files].concat());
        if !made.status.success() {
            return done(&made);
        }
        let files: Vec<String> = std::fs::read_dir(&dir).unwrap().flatten().filter_map(|e| e.file_name().into_string().ok()).filter(|n| n.ends_with(".java")).collect();
        let compiled = Command::new("javac").args(["-J-XX:-UsePerfData", "-nowarn", "-encoding", "UTF-8", "-d", "."]).args(&files).current_dir(&dir).output().unwrap();
        if !compiled.status.success() {
            return done(&compiled);
        }
        done(&Command::new("java").args(["-XX:TieredStopAtLevel=1", "-XX:+UseSerialGC", "-XX:-UsePerfData", "-cp", ".", class]).current_dir(&dir).output().unwrap())
    }

    /// The compiled program of these files, run; what `compile` tells where it refuses. `None` without the native options.
    fn compiled(&self, options: &[&str], described: Option<&str>, files: &[&str]) -> Option<Done> {
        let native = match native::options() {
            Err(why) => {
                eprintln!("Skipped: compiled programs: {why}.");
                return None;
            }
            Ok(native) => native,
        };
        let made = done(&self.cobaltite(&[&["compile", "--format", "free", "--dialect", "MF"], options, &native.iter().map(String::as_str).collect::<Vec<_>>(), &["-o", "program"], files].concat()));
        if !made.0 {
            return Some(made);
        }
        let mut program = Command::new(self.0.join("program"));
        Some(done(&program.current_dir(&self.0).envs(described.map(|d| ("COBALTITE_INPUT", d))).output().unwrap()))
    }

    /// Each way with these files: whether it ends well, what it shows, and a part of what it tells.
    #[track_caller]
    fn all_ways(&self, options: &[&str], files: &[&str], class: &str, (ended, shown, told): (bool, &str, &str)) {
        for (way, done) in [("run", Some(self.run(options, files))), ("compiled", self.compiled(options, None, files)), ("java", Some(self.java(options, files, class)))] {
            let Some((e, out, errors)) = done else { continue };
            assert!(e == ended && out == shown && errors.contains(told), "{way} {files:?}: {e} {out:?} {errors}");
        }
    }

    /// The texts with this ID which a command gives as JSON.
    fn told(&self, command: &[&str], id: &str, files: &[&str]) -> Vec<String> {
        let o = self.cobaltite(&[command, &["--json", "--format", "free", "--dialect", "MF"], files].concat());
        let document: serde_json::Value = serde_json::from_slice(&o.stdout).unwrap_or_else(|e| panic!("{e}: {}", String::from_utf8_lossy(&o.stderr)));
        document["diagnostics"].as_array().unwrap().iter().filter(|d| d["id"] == id).map(|d| d["text"].as_str().unwrap().to_string()).collect()
    }

    /// The programs which the graph of a project with these files calls, and whether a CALL finds none.
    fn graph(&self, more: &str, files: &[&str]) -> (Vec<String>, bool, Vec<serde_json::Value>) {
        let _ = files;
        self.write("cobaltite.toml", &format!("[project]\nname = \"p\"\nsources = [\".\"]\n\n[source]\nformat = \"free\"\ndialect = \"mf\"\n{more}"));
        let _ = std::fs::remove_dir_all(self.0.join("graph"));
        let o = self.cobaltite(&["analyze", "--project", ".", "--compress", "none", "-o", "graph"]);
        assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
        let all: Vec<serde_json::Value> = std::fs::read_to_string(self.0.join("graph/graph.ndjson")).unwrap().lines().map(|l| serde_json::from_str(l).unwrap()).collect();
        let mut called: Vec<String> = all.iter().filter(|v| v["label"] == "CALLS").map(|v| v["end"]["id"].as_str().unwrap().to_string()).collect();
        called.sort();
        let missed = all.iter().any(|v| v["properties"]["unknown"].as_array().is_some_and(|u| u.iter().any(|r| r == "not-found")));
        (called, missed, all)
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// M, which does this.
fn main(first: &str, statements: &str) -> String {
    format!("{first}program-id. M.\ndata division.\nworking-storage section.\n01 x pic x(12).\n01 a pic x(2) value \"ab\".\nprocedure division.\n{statements}\nstop run.\n")
}

fn call(name: &str) -> String {
    format!("call \"{name}\" on exception display \"none\" end-call\n")
}

/// It shows how often it was called.
fn bar(first: &str) -> String {
    format!("{first}program-id. bar.\ndata division.\nworking-storage section.\n01 n pic 9 value 0.\nprocedure division.\nadd 1 to n\ndisplay \"bar\" n\ngoback.\n")
}

/// The same with this name and this word; without a name it has no PROGRAM-ID.
fn copy(first: &str, id: &str, word: &str) -> String {
    let name = if id.is_empty() { String::new() } else { format!("program-id. {id}.\n") };
    bar(first).replace("program-id. bar.\n", &name).replace("\"bar\"", &format!("\"{word}\""))
}

/// The words of the stop at a CALL of `name`, the program of the file `file`, while that of the file `other` is there.
fn other_copy(name: &str, file: &str, other: &str) -> String {
    format!("not supported yet: CALL of {name}, the program of the file {file}, while this run has another program {name}, that of the file {other}: which of the two the name finds then is not followed; give each of them a PROGRAM-ID of its own")
}

const WINDOWS: &str = "format = 1\nname = 'windows-mf'\nextends = ['MF']\nplatform = 'windows'\n[storage]\naddress = 4\n";

/// CALLS-1563 (article 10994 of the vendor's community, KB 4108): for Windows foo.cbl is found in any letters with NOCASE, and only by its own with CASE. The
/// same for check and the graph.
#[test]
fn windows_and_the_letters_of_a_file_kb_4108() {
    for (n, first, shown) in [(0, "$set nocase\n", ["bar1", "bar1"]), (1, "$set case\n", ["bar1", "none"])] {
        let f = Folder::with(&format!("windows-{n}"), &[("windows.toml", WINDOWS), ("foo.cbl", &bar(first))]);
        for (name, shown) in ["foo", "FOO"].into_iter().zip(shown) {
            for by_item in [false, true] {
                let statements = if by_item { format!("move \"{name}\" to x\ncall x on exception display \"none\" end-call") } else { call(name) };
                f.write("m.cbl", &main(first, &statements));
                let (ended, out, errors) = f.both(&["--rules", "windows.toml"], None, &["m.cbl", "foo.cbl"]);
                assert_eq!((ended, out.trim_end()), (true, shown), "{first}{name} {by_item}: {errors}");
                let (jended, jout, jerrors) = f.java(&["--rules", "windows.toml"], &["m.cbl", "foo.cbl"], "M");
                assert_eq!((jended, jout.trim_end()), (true, shown), "{first}{name} {by_item} java: {jerrors}");
                let (called, missed, _) = f.graph("rules = [\"windows.toml\"]\n", &["m.cbl", "foo.cbl"]);
                assert_eq!((called.len(), missed), if shown == "none" { (0, true) } else { (1, false) }, "{first}{name} {by_item}: {called:?}");
            }
        }
        // check compares the argument with the program which the run calls.
        f.write("foo.cbl", &format!("{first}program-id. bar.\ndata division.\nlinkage section.\n01 l pic x(5).\nprocedure division using l.\ndisplay l\ngoback.\n"));
        f.write("m.cbl", &main(first, "call \"FOO\" using a on exception display \"none\" end-call"));
        assert_eq!(f.told(&["check", "--rules", "windows.toml"], "check.calls.size", &["m.cbl", "foo.cbl"]).len(), 1 - n, "{first}");
    }
}

/// CALLS-1563, 1574 (article 10994 of the vendor's community, KB 4108; HRLHLHPDF804): on Windows with NOCASE, FOO.cbl and foo.cbl are two files
/// of one name, so an item CALL and invoke stop with several programs, and an item CANCEL does nothing, in Java too.
#[test]
fn windows_and_two_files_in_other_letters_prcall() {
    let item = |statements: &str| format!("program-id. M.\ndata division.\nworking-storage section.\n01 n pic x(8) value \"FOO\".\nprocedure division.\n{statements}\nstop run.\n");
    let invoke = "program-id. M.\nenvironment division.\nobject section.\nclass-control.\nentryCallback is class \"entrycll\".\ndata division.\nworking-storage section.\n01 c object reference.\n01 n pic x(80) value \"FOO\".\nprocedure division.\ninvoke entryCallback \"new\" using n returning c\ninvoke c \"invoke\"\ndisplay \"done\"\nstop run.\n";
    let f = Folder::with("windows-two", &[("windows.toml", WINDOWS), ("FOO.cbl", &bar("")), ("foo.cbl", &bar("").replace("program-id. bar", "program-id. zed"))]);
    for (name, statements) in [
        ("call", item("call n on exception display \"none\" end-call")),
        ("invoke", invoke.to_string()),
        ("cancel", item("call \"bar\"\ncancel n\ncall \"bar\"")),
    ] {
        f.write("m.cbl", &statements);
        let expected = match name {
            "cancel" => "bar1\nbar2\n",
            _ => "",
        };
        let (ended, out, errors) = f.both(&["--rules", "windows.toml"], None, &["m.cbl", "FOO.cbl", "foo.cbl"]);
        if name == "cancel" {
            assert_eq!((ended, out.as_str()), (true, expected), "{name}: {errors}");
        } else {
            assert!(!ended && out.is_empty() && errors.contains("there are several programs FOO"), "{name}: {ended} {out:?} {errors}");
        }
        let (jended, jout, jerrors) = f.java(&["--rules", "windows.toml"], &["m.cbl", "FOO.cbl", "foo.cbl"], "M");
        if name == "cancel" {
            assert_eq!((jended, jout.as_str()), (true, expected), "{name} java: {jerrors}");
        } else {
            assert!(!jended && jout.is_empty() && jerrors.contains("there are several programs FOO"), "{name} java: {jended} {jout:?} {jerrors}");
        }
    }
}

/// CALLS-1578, 1595 (HRCDRHCDIR3R): INT, GNT and OBJ, given to the command, which name another file, and those which keep that of the source.
#[test]
fn executable_file_named_by_a_directive_hrcdrhcdir3r() {
    let f = Folder::with("executable", &[("m.cbl", &main("", &call("FOO"))), ("FOO.cbl", &bar(""))]);
    for (directive, shown) in [("INT\"OTHER\"", "none"), ("GNT\"OTHER.gnt\"", "none"), ("OBJ\"lib/OTHER.o\"", "none"), ("INT\"lib/\"", "bar1"), ("INT\"lib/FOO.int\"", "bar1"), ("INT()", "bar1"), ("INT\"OTHER\" NOINT", "bar1")] {
        let (ended, out, errors) = f.both(&["--directives", directive], None, &["m.cbl", "FOO.cbl"]);
        assert_eq!((ended, out.trim_end()), (true, shown), "{directive}: {errors}");
        let (jended, jout, jerrors) = f.java(&["--directives", directive], &["m.cbl", "FOO.cbl"], "M");
        assert_eq!((jended, jout.trim_end()), (true, shown), "{directive} java: {jerrors}");
    }
}

/// CALLS-1579, 1589 (prcall of Server Express 2.0): an answer of the description comes before the file; one which does not tell of the name does not end the run.
#[test]
fn a_description_of_the_input_and_a_file_prcall() {
    let f = Folder::with("described", &[("m.cbl", &main("", &call("FOO"))), ("FOO.cbl", &bar("")), ("empty.toml", "format = 1\n"), ("answers.toml", "format = 1\n[[calls]]\nprogram = \"FOO\"\n")]);
    for (description, shown) in [("empty.toml", "bar1\n"), ("answers.toml", "")] {
        let (ended, out, errors) = f.both(&[], Some(description), &["m.cbl", "FOO.cbl"]);
        assert_eq!((ended, out.as_str()), (true, shown), "{description}: {errors}");
    }
}

/// CALLS-1582 (prcall of Server Express 2.0): the file with the statement and that of the program both have to be of Micro Focus.
#[test]
fn files_of_two_dialects_prcall() {
    let f = Folder::with("dialects", &[("m.cbl", &main("", &call("FOO"))), ("FOO.cbl", &bar(""))]);
    for file in ["m.cbl", "FOO.cbl"] {
        let (called, missed, _) = f.graph(&format!("\n[[override]]\nfiles = \"{file}\"\ndialect = \"ibm\"\n"), &["m.cbl", "FOO.cbl"]);
        assert_eq!((called.len(), missed), (0, true), "{file}: {called:?}");
        let (_, out, errors) = done(&f.cobaltite(&["run", "--project", ".", "m.cbl", "FOO.cbl"]));
        assert_eq!(out.lines().next(), Some("none"), "{file}: {errors}");
        if let Ok(native) = native::options() {
            let made = done(&f.cobaltite(&[&["compile", "--project", "."][..], &native.iter().map(String::as_str).collect::<Vec<_>>(), &["-o", "program", "m.cbl", "FOO.cbl"]].concat()));
            assert!(!made.0 && made.2.contains("not supported when compiling: programs which are compiled with different rules for CALL"), "{file} compiled: {}", made.2);
        }
        let _ = std::fs::remove_dir_all(f.0.join("java"));
        let made = done(&f.cobaltite(&["java", "--project", ".", "-o", "java", "m.cbl", "FOO.cbl"]));
        assert!(made.0, "{file} java: {}", made.2);
        let sources: Vec<String> = std::fs::read_dir(f.0.join("java")).unwrap().flatten().filter_map(|e| e.file_name().into_string().ok()).filter(|n| n.ends_with(".java")).collect();
        let javac = done(&Command::new("javac").args(["-J-XX:-UsePerfData", "-nowarn", "-encoding", "UTF-8", "-d", "."]).args(&sources).current_dir(f.0.join("java")).output().unwrap());
        assert!(javac.0, "{file} javac: {}", javac.2);
        let (_, out, errors) = done(&Command::new("java").args(["-XX:TieredStopAtLevel=1", "-XX:+UseSerialGC", "-XX:-UsePerfData", "-cp", ".", "M"]).current_dir(f.0.join("java")).output().unwrap());
        assert_eq!(out.lines().next(), Some("none"), "{file} java: {errors}");
    }
}

/// CALLS-1585 (prcall of Server Express 2.0): the file is the one given to the command, not the copybook which has the program.
#[test]
fn a_program_from_a_copybook_prcall() {
    let f = Folder::with("copybook", &[("m.cbl", &main("", &(call("FOO") + &call("BODY")))), ("FOO.cbl", "copy \"BODY.cpy\".\n"), ("BODY.cpy", &bar(""))]);
    let (ended, out, errors) = f.both(&["--preprocess"], None, &["m.cbl", "FOO.cbl"]);
    assert_eq!((ended, out.as_str()), (true, "bar1\nnone\n"), "{errors}");
}

/// CALLS-1584 (ours: as today): LINK names a program of the table of CICS, and no file.
#[test]
fn cics_names_no_file_prcall() {
    let link = "exec cics link program(\"FOO\") resp(r) end-exec\nif r = dfhresp(pgmiderr) display \"pgmiderr\" end-if\nexec cics return end-exec";
    let source = main("", link).replace("01 x pic", "01 r pic s9(8) comp.\n01 x pic");
    let f = Folder::with("link", &[("m.cbl", &source), ("FOO.cbl", &bar("")), ("cics.toml", "format = 1\n[cics]\n[[calls]]\nprogram = 'FOO'\nmissing = true\n")]);
    let (_, out, errors) = f.run(&["--input", "cics.toml"], &["m.cbl", "FOO.cbl"]);
    assert_eq!(out.trim_end(), "pgmiderr", "{errors}");
}

/// CALLS-1592 (ours: as for CALL "bar" at two levels): each link level of CICS has its own program, and its own name for it.
#[test]
fn each_link_level_has_its_own_name_prcall() {
    let source = main("", "call \"bar\"\nexec cics link program(\"SECOND\") end-exec\ncall \"bar\"\nexec cics return end-exec");
    let second = "program-id. SECOND.\nprocedure division.\ncall \"FOO\"\nexec cics return end-exec.\n";
    let f = Folder::with("levels", &[("m.cbl", &source), ("second.cbl", second), ("FOO.cbl", &bar("")), ("cics.toml", "format = 1\n[cics]\n")]);
    let (ended, out, errors) = f.both(&[], Some("cics.toml"), &["m.cbl", "second.cbl", "FOO.cbl"]);
    assert_eq!((ended, out.as_str()), (true, "bar1\nbar1\nbar2\n"), "{errors}");
}

/// CALLS-1590 (HRCDRHCDIR6S; HRLHLHPDF804; HHMXCHMIXL19): what is refused for the program which is called is refused by either name;
/// STICKY-LINKAGE"2" is refused for the own name by compiled programs and Java, not for a name only a file has, and the call
/// convention 1024 in both programs runs in the three ways as for the own name (Java refuses the convention itself).
#[test]
fn conventions_and_kept_links_of_a_program_called_by_its_file_hrcdrhcdir6s() {
    let kept = "$set sticky-linkage\"2\"\nprogram-id. bar.\ndata division.\nlinkage section.\n01 l pic x(2).\nprocedure division using l.\ndisplay \"bar\"\ngoback.\n";
    let f = Folder::with("kept", &[("FOO.cbl", kept)]);
    for name in ["bar", "FOO"] {
        f.write("m.cbl", &main("", &format!("call \"{name}\" using by content a")));
        let (ended, out, errors) = f.run(&[], &["m.cbl", "FOO.cbl"]);
        assert_eq!((ended, out.as_str()), (true, "bar\n"), "{name}: {errors}");
        let (jended, jout, jerrors) = f.java(&[], &["m.cbl", "FOO.cbl"], "M");
        match name {
            "bar" => assert!(!jended && jerrors.contains("STICKY-LINKAGE\"2\""), "{name} java: {jended} {jout:?} {jerrors}"),
            _ => assert_eq!((jended, jout.as_str()), (true, "bar\n"), "{name} java: {jerrors}"),
        }
        if let Ok(native) = native::options() {
            let made = done(&f.cobaltite(&[&["compile", "--format", "free", "--dialect", "MF"][..], &native.iter().map(String::as_str).collect::<Vec<_>>(), &["-o", "program", "m.cbl", "FOO.cbl"]].concat()));
            if name == "bar" {
                assert!(!made.0 && made.2.contains("STICKY-LINKAGE\"2\""), "{name}: {made:?}");
            } else {
                assert!(made.0, "{name}: {}", made.2);
                let ran = done(&Command::new(f.0.join("program")).current_dir(&f.0).output().unwrap());
                assert_eq!((ran.0, ran.1.as_str()), (true, "bar\n"), "{name}: {}", ran.2);
            }
        }
    }
    // An answer of the description comes before the file: a file-named program which is never called is no refusal of compiled programs.
    let f = Folder::with("kept-described", &[("FOO.cbl", kept), ("answers.toml", "format = 1\n[[calls]]\nprogram = \"FOO\"\n")]);
    f.write("m.cbl", &main("", "call \"FOO\" using by content a"));
    let (ended, out, errors) = f.both(&[], Some("answers.toml"), &["m.cbl", "FOO.cbl"]);
    assert_eq!((ended, out.as_str()), (true, ""), "sticky described: {errors}");
    let convention = "$set defaultcalls\"1024\"\nprogram-id. bar.\ndata division.\nlinkage section.\n01 l pic x(2).\nprocedure division using l.\ndisplay \"bar\"\ngoback.\n";
    let f = Folder::with("convention", &[("FOO.cbl", convention)]);
    for name in ["bar", "FOO"] {
        f.write("m.cbl", &main("$set defaultcalls\"1024\"\n", &format!("call \"{name}\" using a\ndisplay \"done\"")));
        let (ended, out, errors) = f.both(&[], None, &["m.cbl", "FOO.cbl"]);
        assert_eq!((ended, out.as_str()), (true, "bar\ndone\n"), "{name}: {errors}");
        let (jended, _, jerrors) = f.java(&[], &["m.cbl", "FOO.cbl"], "M");
        assert!(!jended && jerrors.contains("the call convention 1024"), "{name} java: {jended} {jerrors}");
    }
    // A CALL by the name of a file is not refused before the run for the convention of the program which it finds:
    // the run shows what is before the CALL, and the CALL tells UCA018. The own name is refused before anything.
    let plain = "$set defaultcalls\"1024\"\nprogram-id. bar.\ndata division.\nprocedure division.\ndisplay \"bar\"\ngoback.\n";
    let calls = "program-id. M.\ndata division.\nworking-storage section.\n01 r pic 9(5).\nprocedure division.\ndisplay \"start\"\ncall \"NAME\" returning r\ndisplay \"done\"\nstop run.\n";
    let f = Folder::with("convention-mismatch", &[("FOO.cbl", plain)]);
    f.write("m.cbl", &format!("$set defaultcalls\"1024\"\n{}", calls.replace("NAME", "FOO")));
    let (ended, out, errors) = f.both(&[], None, &["m.cbl", "FOO.cbl"]);
    assert!(!ended && out == "start\n" && errors.contains("UCA018"), "FOO: {ended} {out:?} {errors}");
    f.write("answers.toml", "format = 1\n[[calls]]\nprogram = \"FOO\"\nreturning = 0\n");
    let (ended, out, errors) = f.both(&[], Some("answers.toml"), &["m.cbl", "FOO.cbl"]);
    assert_eq!((ended, out.as_str()), (true, "start\ndone\n"), "FOO described: {errors}");
    f.write("m.cbl", &format!("$set defaultcalls\"1024\"\n{}", calls.replace("NAME", "bar")));
    let (ended, out, errors) = f.run(&[], &["m.cbl", "FOO.cbl"]);
    assert!(!ended && out.is_empty() && errors.contains("UCA018"), "bar: {ended} {out:?} {errors}");
    if let Ok(native) = native::options() {
        let made = done(&f.cobaltite(&[&["compile", "--format", "free", "--dialect", "MF"][..], &native.iter().map(String::as_str).collect::<Vec<_>>(), &["-o", "program", "m.cbl", "FOO.cbl"]].concat()));
        assert!(!made.0 && made.2.contains("UCA018"), "bar compile: {:?}", made);
    }
}

/// CALLS-1590, 1560 (HRCDRHCDIR6S; HRCDRHCDIR2J for Java): the kept link of STICKY-LINKAGE"2" is used after a call BY
/// CONTENT by the name of the file; and the unlinked records of a file-called program get their address in Java as with `run`.
#[test]
fn kept_copy_of_a_file_call_and_unlinked_linkage_java_hrcdrhcdir6s() {
    let uses = "$set sticky-linkage\"2\"\nprogram-id. bar.\ndata division.\nlinkage section.\n01 l pic x(2).\nprocedure division using l.\ndisplay l\ngoback.\n";
    let f = Folder::with("kept-used", &[("FOO.cbl", uses)]);
    f.write("m.cbl", &main("", "call \"FOO\" using by content a\ncall \"FOO\""));
    let kept = "not supported: L is not passed, and with STICKY-LINKAGE\"2\"";
    let (ended, _, errors) = f.run(&[], &["m.cbl", "FOO.cbl"]);
    assert!(!ended && errors.contains(kept) && errors.contains("(HRCDRHCDIR6S)"), "run: {ended} {errors}");
    let (jended, _, jerrors) = f.java(&[], &["m.cbl", "FOO.cbl"], "M");
    assert!(!jended && jerrors.contains(kept), "java FOO: {jended} {jerrors}");
    if let Ok(native) = native::options() {
        let made = done(&f.cobaltite(&[&["compile", "--format", "free", "--dialect", "MF"][..], &native.iter().map(String::as_str).collect::<Vec<_>>(), &["-o", "program", "m.cbl", "FOO.cbl"]].concat()));
        assert!(made.0, "compiled: {}", made.2);
        let ran = done(&Command::new(f.0.join("program")).current_dir(&f.0).output().unwrap());
        assert!(!ran.0 && ran.2.contains(kept), "compiled run: {:?}", ran);
    }
    // The own name keeps the refusal of the program by compiled programs and Java, as before.
    f.write("m.cbl", &main("", "call \"bar\" using by content a\ncall \"bar\""));
    let (ended, _, errors) = f.run(&[], &["m.cbl", "FOO.cbl"]);
    assert!(!ended && errors.contains(kept), "run bar: {ended} {errors}");
    let (jended, _, jerrors) = f.java(&[], &["m.cbl", "FOO.cbl"], "M");
    assert!(!jended && jerrors.contains("STICKY-LINKAGE\"2\" in a program which is called with copies"), "java bar: {jended} {jerrors}");
    if let Ok(native) = native::options() {
        let made = done(&f.cobaltite(&[&["compile", "--format", "free", "--dialect", "MF"][..], &native.iter().map(String::as_str).collect::<Vec<_>>(), &["-o", "program", "m.cbl", "FOO.cbl"]].concat()));
        assert!(!made.0 && made.2.contains("STICKY-LINKAGE\"2\" which is called with copies"), "compiled bar: {:?}", made);
    }
    // The same with STICKY-LINKAGE"1", at the call of an ENTRY, whose USING does not have the parameter.
    let entry = "$set sticky-linkage\"1\"\nprogram-id. bar.\ndata division.\nlinkage section.\n01 l pic x(2).\nprocedure division using l.\ndisplay l\ngoback.\nentry \"ent\".\ndisplay l\ngoback.\n";
    let f = Folder::with("kept-entry", &[("FOO.cbl", entry)]);
    f.write("m.cbl", &main("", "call \"FOO\" using by content a\ncall \"ent\""));
    let kept_entry = "not supported: L is not passed, and with STICKY-LINKAGE\"1\"";
    let (ended, out, errors) = f.run(&[], &["m.cbl", "FOO.cbl"]);
    assert!(!ended && out == "ab\n" && errors.contains(kept_entry), "run entry: {ended} {out:?} {errors}");
    let (jended, jout, jerrors) = f.java(&[], &["m.cbl", "FOO.cbl"], "M");
    assert!(!jended && jout == "ab\n" && jerrors.contains(kept_entry), "java entry: {jended} {jout:?} {jerrors}");
    if let Ok(native) = native::options() {
        let made = done(&f.cobaltite(&[&["compile", "--format", "free", "--dialect", "MF"][..], &native.iter().map(String::as_str).collect::<Vec<_>>(), &["-o", "program", "m.cbl", "FOO.cbl"]].concat()));
        assert!(made.0, "compiled entry: {}", made.2);
        let ran = done(&Command::new(f.0.join("program")).current_dir(&f.0).output().unwrap());
        assert!(!ran.0 && ran.1 == "ab\n" && ran.2.contains(kept_entry), "compiled run entry: {:?}", ran);
    }
    // [MF] A record of the LINKAGE SECTION which is not a parameter and gets an address, of the first program of a file called by
    // its name (HRCDRHCDIR6S).
    let unlinked = "program-id. bar.\ndata division.\nlinkage section.\n01 p pointer.\n01 d pic x(3).\nprocedure division using p.\nset address of d to p\ndisplay d\ngoback.\n";
    let f = Folder::with("unlinked", &[("FOO.cbl", unlinked)]);
    let calls = "program-id. M.\ndata division.\nworking-storage section.\n01 a pic x(3) value \"abc\".\n01 q pointer.\nprocedure division.\nset q to address of a\ncall \"FOO\" using q on exception display \"none\" end-call\nstop run.\n";
    f.write("m.cbl", calls);
    assert_eq!(f.both(&[], None, &["m.cbl", "FOO.cbl"]).1, "abc\n");
    let (jended, jout, jerrors) = f.java(&[], &["m.cbl", "FOO.cbl"], "M");
    assert!(jended && jout == "abc\n", "unlinked java: {jended} {jout:?} {jerrors}");
}

/// CALLS-1657 (ours: a name of a routine is never that of a file): a CALL of the MQI is told and refused as without a file of that name.
#[test]
fn a_call_of_the_mqi_is_no_file_prcall() {
    let f = Folder::with("mqi", &[("m.cbl", &main("", "call \"MQPUT\" using a")), ("MQPUT.cbl", &bar("")), ("mq.toml", "format = 1\n[mq]\nmode = \"ibm-mq\"\n")]);
    for options in [&["--input", "mq.toml"][..], &[]] {
        let [without, with] = [&["m.cbl"][..], &["m.cbl", "MQPUT.cbl"]].map(|files| f.run(options, files));
        assert!(!with.0 && !with.1.contains("bar"), "{with:?}");
        assert_eq!(without, with, "{options:?}");
        let described = options.get(1).copied();
        let [without, with] = [&["m.cbl"][..], &["m.cbl", "MQPUT.cbl"]].map(|files| (f.compiled(&[], described, files), f.java(options, files, "M")));
        assert!(with.0.iter().all(|c| !c.0 && !c.1.contains("bar")) && !with.1.0 && !with.1.1.contains("bar"), "{with:?}");
        assert_eq!(without, with, "{options:?}");
    }
    let sized = "program-id. bar.\ndata division.\nlinkage section.\n01 l pic x(5).\nprocedure division using l.\ndisplay l\ngoback.\n";
    f.write("MQPUT.cbl", sized);
    assert!(f.told(&["check"], "check.calls.size", &["m.cbl", "MQPUT.cbl"]).is_empty());
    assert!(f.graph("", &["m.cbl", "MQPUT.cbl"]).0.iter().all(|c| c != "program:BAR"));
}

/// CALLS-1596 (ours: a CALL as others): WHENEVER ... DO CALL of the name of a file, up to the check before the run; `check` compares nothing else.
#[test]
fn whenever_do_call_of_a_file_prcall() {
    // Pro*COBOL reads the format VARIABLE (FORMAT=VARIABLE, from 11.1 on) for a source of Micro Focus in free format, which is not ANSI.
    let source = concat!(
        "       program-id. M.\n",
        "       data division.\n",
        "       working-storage section.\n",
        "       01 x pic x(12).\n",
        "       01 a pic x(2) value \"ab\".\n",
        "       exec sql include sqlca end-exec.\n",
        "       procedure division.\n",
        "           exec sql whenever sqlerror do call \"FOO\" end-exec\n",
        "           exec sql commit end-exec\n",
        "           stop run.\n",
    );
    let called = concat!(
        "       program-id. bar.\n",
        "       data division.\n",
        "       working-storage section.\n",
        "       01 n pic 9 value 0.\n",
        "       procedure division.\n",
        "           add 1 to n\n",
        "           display \"bar\" n\n",
        "           goback.\n",
    );
    let f = Folder::with("whenever", &[("m.cbl", source), ("FOO.cbl", called), ("sql.toml", "format = 1\n[[sql]]\nstatement = \"COMMIT\"\nsqlcode = -1\n")]);
    let o = f.cobaltite(&["run", "--format", "VARIABLE", "--dialect", "MF", "--sql", "oracle", "--precompiler-option", "FORMAT=VARIABLE", "--preprocess", "--input", "sql.toml", "m.cbl", "FOO.cbl"]);
    let (ended, out, errors) = done(&o);
    assert_eq!((ended, out.as_str()), (true, "bar1\n"), "{errors}");
}

/// CALLS-1660 (ours: as for two programs of one name): `check --for` tells two files of one name, at the CALL, and nothing of two names for one, as only the
/// run knows what is there.
#[test]
fn check_before_the_run_prcall() {
    let f = Folder::with("before", &[("a/FOO.cbl", &bar("")), ("b/FOO.cbl", &bar("").replace("program-id. bar", "program-id. zed"))]);
    f.write("m.cbl", &main("", &call("FOO")));
    let of = |files: &[&str]| f.told(&["check", "--for", "run,compile,java"], "run.program.shared-name", files);
    let told = of(&["m.cbl", "a/FOO.cbl", "b/FOO.cbl"]);
    assert!(told.len() == 1 && told[0].starts_with("there are several programs FOO"), "{told:?}");
    f.write("m.cbl", &main("", &(call("FOO") + &call("bar"))));
    assert!(of(&["m.cbl", "a/FOO.cbl"]).is_empty());
    let o = done(&f.cobaltite(&["check", "--json", "--for", "run,compile,java", "--format", "free", "--dialect", "MF", "m.cbl", "a/FOO.cbl"]));
    assert!(!o.1.contains("UCA083"), "{}", o.1);
}

/// CALLS-1583, GRF-142 (prcall and cycomp of Server Express 2.0; HRLHLHPDF804): check and lint compare the arguments, and the graph has CALLS and PASSES, for the
/// first program of the file; not for SET ... TO ENTRY.
#[test]
fn check_lint_and_graph_know_the_file_prcall() {
    let takes = "program-id. bar.\ndata division.\nlinkage section.\n01 l pic x(5).\nprocedure division using l.\ndisplay l\ngoback.\nend program bar.\nprogram-id. two.\nprocedure division.\ngoback.\nend program two.\n";
    let f = Folder::with("known", &[("FOO.cbl", takes)]);
    for statements in ["call \"FOO\" using a", "move \"FOO\" to x\ncall x using a"] {
        f.write("m.cbl", &main("", statements));
        for command in ["check", "lint"] {
            assert_eq!(f.told(&[command], "check.calls.size", &["m.cbl", "FOO.cbl"]), ["BAR uses 5 bytes of L, but a has only 2 bytes"], "{command} {statements}");
        }
        let (called, missed, all) = f.graph("", &["m.cbl", "FOO.cbl"]);
        assert_eq!((called, missed), (vec!["program:BAR".to_string()], false), "{statements}");
        assert!(all.iter().any(|v| v["label"] == "PASSES" && v["start"]["id"] == "data:M/A" && v["end"]["id"] == "data:BAR/L"), "{statements}");
        assert!(!all.iter().any(|v| v["id"] == "program:FOO" || v["id"] == "missing:FOO"), "{statements}");
    }
    f.write("m.cbl", &main("", "set p to entry \"FOO\"").replace("01 x pic", "01 p procedure-pointer.\n01 x pic"));
    assert!(f.graph("", &["m.cbl", "FOO.cbl"]).0.is_empty());
}

/// CALLS-1562 (article 10994 of the vendor's community): where the rules name no platform, the letters of a file count as on UNIX.
#[test]
fn letters_without_a_platform_kb_4108() {
    for (n, first, shown) in [(0, "$set case\n", ["bar1", "none"]), (1, "", ["none", "none"])] {
        let f = Folder::with(&format!("no-platform-{n}"), &[("foo.cbl", &bar(first))]);
        for by_item in [false, true] {
            let statement = |name: &str| if by_item { format!("move \"{name}\" to x\ncall x on exception display \"none\" end-call\n") } else { call(name) };
            f.write("m.cbl", &main(first, &(statement("foo") + &statement("FOO"))));
            let expected = format!("{}\n{}\n", shown[0], shown[1]);
            let (ended, out, errors) = f.both(&[], None, &["m.cbl", "foo.cbl"]);
            assert_eq!((ended, out.as_str()), (true, expected.as_str()), "{first}{by_item}: {errors}");
            let (jended, jout, jerrors) = f.java(&[], &["m.cbl", "foo.cbl"], "M");
            assert_eq!((jended, jout.as_str()), (true, expected.as_str()), "{first}{by_item} java: {jerrors}");
        }
    }
}

/// CALLS-1659 (article 10994 of the vendor's community, KB 4108): for Windows with CASE, BAR.cbl is found as "BAR" and not as "bar", in either order.
#[test]
fn windows_two_names_which_differ_by_letters_kb_4108() {
    let f = Folder::with("windows-bar", &[("windows.toml", WINDOWS), ("BAR.cbl", &bar("$set case\n").replace("program-id. bar", "program-id. \"BAR\""))]);
    for (names, expected) in [(["BAR", "bar"], "bar1\nnone\n"), (["bar", "BAR"], "none\nbar1\n")] {
        f.write("m.cbl", &main("$set case\n", &(call(names[0]) + &call(names[1]))));
        let (ended, out, errors) = f.both(&["--rules", "windows.toml"], None, &["m.cbl", "BAR.cbl"]);
        assert_eq!((ended, out.as_str()), (true, expected), "{names:?}: {errors}");
        let (jended, jout, jerrors) = f.java(&["--rules", "windows.toml"], &["m.cbl", "BAR.cbl"], "M");
        assert_eq!((jended, jout.as_str()), (true, expected), "{names:?} java: {jerrors}");
    }
}

/// CALLS-1564 (prcall of Server Express 2.0; HRCDRHCDIR1R): with CASE the name is as written, so CALL "SUB" with a phrase finds no program `sub`
/// and takes SUB.cbl by the name of its file: `sub` is called.
#[test]
fn a_phrase_finds_the_program_by_its_file_prcall() {
    let f = Folder::with("two-readings", &[("m.cbl", &main("$set case\n", &call("SUB"))), ("SUB.cbl", &bar("$set case\n").replace("program-id. bar", "program-id. sub"))]);
    for (way, done) in [("run", Some(f.run(&[], &["m.cbl", "SUB.cbl"]))), ("compiled", f.compiled(&[], None, &["m.cbl", "SUB.cbl"])), ("java", Some(f.java(&[], &["m.cbl", "SUB.cbl"], "M")))] {
        if let Some((ended, out, errors)) = done {
            assert!(ended && out == "bar1\n" && !errors.contains("UCA082"), "{way}: {ended} {out:?} {errors}");
        }
    }
}

/// CALLS-1952 (article 10994 of the vendor's community, KB 4108): of two copies of a program, Windows with NOCASE takes the one in the file of the name in any
/// letters; with foo.cbl and FOO.cbl both files have it.
#[test]
fn windows_and_a_copy_of_a_program_kb_4108() {
    let f = Folder::with("windows-copy", &[("windows.toml", WINDOWS), ("a/foo.cbl", &copy("", "FOO", "foo")), ("foo_old.cbl", &copy("", "FOO", "copy")), ("b/FOO.cbl", &copy("", "FOO", "other"))]);
    for statement in ["call \"foo\"", "move \"Foo\" to x\ncall x"] {
        f.write("m.cbl", &main("", statement));
        f.all_ways(&["--rules", "windows.toml"], &["m.cbl", "foo_old.cbl", "a/foo.cbl"], "M", (true, "foo1\n", ""));
        f.all_ways(&["--rules", "windows.toml"], &["m.cbl", "a/foo.cbl", "b/FOO.cbl"], "M", (false, "", "there are several programs "));
    }
}

/// CALLS-1958 (prcall and cycomp of Server Express 2.0; HRLHLHPDF804): check and lint compare the arguments with the parameters of the program in the file of
/// the name, and `check --for` tells of no name of several programs.
#[test]
fn check_and_lint_know_the_copy_in_the_file_prcall() {
    let takes = |size: usize| format!("program-id. OLD.\ndata division.\nlinkage section.\n01 l pic x({size}).\nprocedure division using l.\ndisplay l\ngoback.\n");
    let files = ["m.cbl", "NEW.cbl", "OLD.cbl"];
    for statements in ["call \"OLD\" using a", "move \"OLD\" to x\ncall x using a"] {
        for (old, new, told) in [(5, 2, &["OLD uses 5 bytes of L, but a has only 2 bytes"][..]), (2, 5, &[])] {
            let f = Folder::with("known-copy", &[("m.cbl", &main("", statements)), ("OLD.cbl", &takes(old)), ("NEW.cbl", &takes(new))]);
            for command in ["check", "lint"] {
                assert_eq!(f.told(&[command], "check.calls.size", &files), told, "{command} {statements}");
            }
            let before = ["check", "--for", "run,compile,java"];
            assert_eq!(f.told(&before, "check.calls.size", &files), told, "{statements}");
            assert!(f.told(&before, "run.program.shared-name", &files).is_empty(), "{statements}");
        }
    }
}

/// GRF-157 (prcall and cycomp of Server Express 2.0; HRLHLHPDF804): the graph has the edge to the program in the file of the name alone, and to each where no
/// file tells which it is.
#[test]
fn the_graph_knows_the_copy_in_the_file_prcall() {
    let takes = |id: &str| format!("program-id. {id}.\ndata division.\nlinkage section.\n01 l pic x(2).\nprocedure division using l.\ndisplay l\ngoback.\n");
    let pointer = main("", "set p to entry \"OLD\"").replace("01 x pic", "01 p procedure-pointer.\n01 x pic");
    let both = ["program:OLD@NEW.cbl", "program:OLD@OLD.cbl"];
    let of = |name: &str| main("", &format!("call \"{name}\" using a"));
    for (n, (source, files, ends)) in [
        (of("OLD"), [("OLD.cbl", takes("OLD")), ("NEW.cbl", takes("OLD"))], &both[1..]),
        (main("", "move \"OLD\" to x\ncall x using a"), [("OLD.cbl", takes("OLD")), ("NEW.cbl", takes("OLD"))], &both[1..]),
        (of("OLD"), [("OLD.cbl", takes("OLD").replace("program-id. OLD.\n", "")), ("NEW.cbl", takes("OLD"))], &both[1..]),
        (pointer, [("OLD.cbl", takes("OLD")), ("NEW.cbl", takes("OLD"))], &[][..]),
        (of("OLD"), [("Y.cbl", takes("OLD")), ("NEW.cbl", takes("OLD"))], &["program:OLD@NEW.cbl", "program:OLD@Y.cbl"][..]),
        (of("A") + "\n", [("A.cbl", takes("TPL")), ("B.cbl", takes("TPL"))], &["program:TPL@A.cbl"][..]),
        (of("B") + "\n", [("A.cbl", takes("TPL")), ("B.cbl", takes("TPL"))], &["program:TPL@B.cbl"][..]),
    ]
    .into_iter()
    .enumerate()
    {
        let f = Folder::with(&format!("graph-copy-{n}"), &[("m.cbl", &source), (files[0].0, &files[0].1), (files[1].0, &files[1].1)]);
        let (called, missed, all) = f.graph("", &[]);
        assert_eq!((called.iter().map(String::as_str).collect::<Vec<_>>().as_slice(), missed), (ends, false), "{n}");
        let is_ambiguous = all.iter().any(|v| v["label"] == "CALLS" && v["properties"]["ambiguous"] == true);
        assert_eq!(is_ambiguous, ends.len() > 1, "{n}");
        let mut passed: Vec<String> = all.iter().filter(|v| v["label"] == "PASSES" && v["start"]["id"] == "data:M/A").map(|v| v["end"]["id"].as_str().unwrap().to_string()).collect();
        passed.sort();
        assert_eq!(passed, ends.iter().map(|e| format!("{}/L", e.replace("program:", "data:"))).collect::<Vec<_>>(), "{n}");
    }
    // AS gives one of them the name of the other (CALLS-1956).
    let f = Folder::with("graph-copy-as", &[("m.cbl", &of("OLD")), ("OLD.cbl", &takes("OLD")), ("NEW.cbl", &takes("N1 as \"OLD\""))]);
    let (called, _, all) = f.graph("", &[]);
    assert_eq!(called.len(), 2, "{called:?}");
    assert!(all.iter().filter(|v| v["label"] == "CALLS").all(|v| v["properties"]["ambiguous"] == true));
}

/// CALLS-1963 (ours: as CALLS-1592): each link level of CICS has its own programs, so the copy of the level above is not there.
#[test]
fn each_link_level_has_its_own_copy_prcall() {
    let source = main("", "call \"NEW\"\nexec cics link program(\"SECOND\") end-exec\nexec cics return end-exec");
    let second = "program-id. SECOND.\nprocedure division.\ncall \"OLD\"\nexec cics return end-exec.\n";
    let f = Folder::with("levels-copy", &[("m.cbl", &source), ("second.cbl", second), ("OLD.cbl", &copy("", "OLD", "old")), ("NEW.cbl", &copy("", "OLD", "new")), ("cics.toml", "format = 1\n[cics]\n")]);
    let (ended, out, errors) = f.both(&[], Some("cics.toml"), &["m.cbl", "second.cbl", "OLD.cbl", "NEW.cbl"]);
    assert_eq!((ended, out.as_str()), (true, "new1\nold1\n"), "{errors}");
}

/// CALLS-1966, 1967 (prcall of Server Express 2.0; HRLHLHPDFX02): the main program is OLD.cbl, and NEW.cbl has its PROGRAM-ID. NEW.cbl is called by its file; a CALL
/// "OLD" finds the main program, as without NEW.cbl.
#[test]
fn a_copy_of_the_main_program_prcall() {
    let start = |statement: &str| main("", statement).replace("program-id. M.", "program-id. OLD.");
    let sub = |by_item: bool| main("", if by_item { "move \"OLD\" to x\ncall x" } else { "call \"OLD\"" }).replace("program-id. M.", "program-id. SUB.");
    let f = Folder::with("main-copy", &[("OLD.cbl", &start("call \"NEW\"")), ("NEW.cbl", &copy("", "OLD", "new"))]);
    f.all_ways(&[], &["OLD.cbl", "NEW.cbl"], "Old", (true, "new1\n", ""));
    f.write("OLD.cbl", &start("display \"main\"\ncall \"SUB\""));
    for by_item in [false, true] {
        f.write("SUB.cbl", &sub(by_item));
        for (way, done) in [("run", [Some(f.run(&[], &["OLD.cbl", "SUB.cbl"])), Some(f.run(&[], &["OLD.cbl", "SUB.cbl", "NEW.cbl"]))]), ("compiled", [f.compiled(&[], None, &["OLD.cbl", "SUB.cbl"]), f.compiled(&[], None, &["OLD.cbl", "SUB.cbl", "NEW.cbl"])]), ("java", [Some(f.java(&[], &["OLD.cbl", "SUB.cbl"], "Old")), Some(f.java(&[], &["OLD.cbl", "SUB.cbl", "NEW.cbl"], "Old"))])] {
            let [Some(without), Some(with)] = done else { continue };
            assert!(!with.0 && (with.0, &with.1, &with.2) == (without.0, &without.1, &without.2), "{way} {by_item}: {with:?} {without:?}");
        }
    }
}

/// CALLS-1968 (ours: the name is one of a table of OpenTP1): a service of the description names no file, so two programs of its name are refused before the run.
#[test]
fn a_service_names_no_file_prcall() {
    let service = |program: &str| format!("format = 1\n[opentp1]\natomic-update = true\n[[opentp1.services]]\ngroup = \"G\"\nname = \"S\"\nprogram = \"{program}\"\n");
    let f = Folder::with("service", &[("m.cbl", &main("", "display \"main\"")), ("OLD.cbl", &copy("", "OLD", "old")), ("NEW.cbl", &copy("", "OLD", "new")), ("in.toml", &service("OLD"))]);
    let (ended, out, errors) = f.run(&["--input", "in.toml"], &["m.cbl", "OLD.cbl", "NEW.cbl"]);
    assert!(!ended && out.is_empty() && errors.contains("there are several programs OLD"), "{out} {errors}");
}

/// CALLS-1971, 1973 (HRLHLHPDFX01; HRLHLHCLANU008): the main program has no PROGRAM-ID, so its name is that of its file, or no name of its file for a CALL.
#[test]
fn a_main_program_without_a_name_of_its_own_prcall() {
    let start = |first: &str, statements: &str| main(first, statements).replace("program-id. M.\n", "");
    for by_item in [false, true] {
        let call = |name: &str| if by_item { format!("move \"{name}\" to x\ncall x\n") } else { format!("call \"{name}\"\n") };
        let sub = |first: &str| main(first, &format!("display \"sub\"\n{}", call("OLD"))).replace("program-id. M.", "program-id. SUB.");
        let f = Folder::with(&format!("nameless-{by_item}"), &[("OLD.cbl", &start("", &format!("display \"old\"\n{}", call("NEW")))), ("NEW.cbl", &copy("", "OLD", "new"))]);
        f.all_ways(&[], &["OLD.cbl", "NEW.cbl"], "Old", (true, "old\nnew1\n", ""));
        // x.y.cbl has no name which a CALL gives, so no file tells which program OLD is.
        f.write("x.y.cbl", &main("", &format!("{}call \"SUB\"", call("NEW"))).replace("program-id. M.", "program-id. OLD."));
        f.write("SUB.cbl", &sub(""));
        f.write("OLD.cbl", &copy("", "OLD", "old"));
        f.all_ways(&[], &["x.y.cbl", "OLD.cbl", "NEW.cbl", "SUB.cbl"], "Old", (false, "new1\nsub\n", "there are several programs OLD"));
        // UNIX, NOCASE: old.cbl is OLD too, and it is there.
        f.write("a/old.cbl", &start("$set nocase\n", "call \"SUB\""));
        f.write("b/OLD.cbl", &copy("$set nocase\n", "OLD", "new"));
        f.write("SUB.cbl", &sub("$set nocase\n"));
        f.all_ways(&[], &["a/old.cbl", "b/OLD.cbl", "SUB.cbl"], "Old", (false, "sub\n", &other_copy("OLD", "OLD", "old")));
    }
}
