//! [MF] ADDRESS OF PROGRAM (HRLHLHCLANU045F012 of Enterprise Developer 2.1; design/mf-program-address.md) where the programs of
//! `program_address_cases.txt` cannot show it: the warnings that it is NULL, of `run`, the compiled program and Java, the document of `--json`,
//! the description of the input, `check`, `lint`, `uses` and the graph.

use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

mod native;

struct Folder(PathBuf);

impl Folder {
    fn with(name: &str, source: &str) -> Folder {
        let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("program-address-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("M.cbl"), source).unwrap();
        Folder(dir)
    }

    fn cobaltite(&self, arguments: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_cobaltite")).args(arguments).current_dir(&self.0).stdin(Stdio::null()).output().unwrap()
    }

    fn json(&self, arguments: &[&str]) -> serde_json::Value {
        let o = self.cobaltite(arguments);
        serde_json::from_slice(&o.stdout).unwrap_or_else(|e| panic!("{e}: {}{}", String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr)))
    }

    /// The program M which is translated in the folder `j`, compiled and run, with this description of the input.
    fn java(&self, input: Option<&str>) -> Output {
        let java = self.0.join("j");
        let files: Vec<String> = std::fs::read_dir(&java).unwrap().flatten().filter_map(|e| e.file_name().into_string().ok()).filter(|n| n.ends_with(".java")).collect();
        let built = Command::new("javac").args(["-J-XX:TieredStopAtLevel=1", "-J-XX:+UseSerialGC", "-J-XX:-UsePerfData", "-encoding", "UTF-8", "-nowarn"]).args(files).current_dir(&java).output().expect("javac has to be on the PATH");
        assert!(built.status.success(), "{}", String::from_utf8_lossy(&built.stderr));
        let mut java_command = Command::new("java");
        java_command.args(["-XX:TieredStopAtLevel=1", "-XX:+UseSerialGC", "-XX:-UsePerfData", "-cp", ".", "M"]).current_dir(&java);
        if let Some(input) = input {
            java_command.env("COBALTITE_INPUT", input);
        }
        java_command.output().unwrap()
    }

    /// `run`, the compiled program and Java with these options and the description `in.toml`, if there is one: whether it ended well, what it showed,
    /// and what was told when it was made and when it ran. One which is refused when it is made shows nothing.
    fn each_way(&self, options: &[&str]) -> Vec<(&'static str, bool, String, String)> {
        let input = self.0.join("in.toml").exists();
        let of = |way: &'static str, before: &str, o: &Output| (way, o.status.success(), String::from_utf8_lossy(&o.stdout).replace('\r', ""), format!("{before}{}", String::from_utf8_lossy(&o.stderr)));
        let given = options;
        let of_run: &[&str] = if input { &["--input", "in.toml"] } else { &[] };
        let mut out = vec![of("run", "", &self.cobaltite(&[&["run"], &given[..], of_run, &["M.cbl"]].concat()))];
        match native::options() {
            Err(why) => eprintln!("Skipped: compiled programs: {why}."),
            Ok(more) => {
                let made = Command::new(env!("CARGO_BIN_EXE_cobaltite")).arg("compile").args(given).args(more).args(["-o", "program", "M.cbl"]).current_dir(&self.0).output().unwrap();
                let before = String::from_utf8_lossy(&made.stderr).to_string();
                let mut program = Command::new(self.0.join("program"));
                if input {
                    program.env("COBALTITE_INPUT", "in.toml");
                }
                out.push(if made.status.success() { of("compiled", &before, &program.current_dir(&self.0).output().unwrap()) } else { of("compiled", "", &made) });
            }
        }
        let made = self.cobaltite(&[&["java"], &given[..], &["-o", "j", "M.cbl"]].concat());
        let before = String::from_utf8_lossy(&made.stderr).to_string();
        out.push(if made.status.success() { of("java", &before, &self.java(input.then_some("../in.toml"))) } else { of("java", "", &made) });
        out
    }

    /// `run`, the compiled program and Java: what each shows, and its warnings of this form. What is told when the program is made comes first.
    fn all(&self) -> Vec<(&'static str, String, Vec<String>)> {
        self.all_in("MF")
    }

    fn all_in(&self, dialect: &str) -> Vec<(&'static str, String, Vec<String>)> {
        let given = ["--format", "FREE", "--dialect", dialect];
        let of = |way: &'static str, before: Option<&Output>, o: &Output| {
            let errors: String = before.into_iter().chain([o]).map(|o| String::from_utf8_lossy(&o.stderr).to_string()).collect();
            let warnings = errors.lines().filter(|l| l.contains("warning: ADDRESS OF PROGRAM")).map(String::from).collect();
            (way, String::from_utf8_lossy(&o.stdout).replace('\r', ""), warnings)
        };
        let mut out = vec![of("run", None, &self.cobaltite(&[&["run"], &given[..], &["M.cbl"]].concat()))];
        match native::options() {
            Err(why) => eprintln!("Skipped: compiled programs: {why}."),
            Ok(options) => {
                let made = Command::new(env!("CARGO_BIN_EXE_cobaltite")).arg("compile").args(given).args(options).args(["-o", "program", "M.cbl"]).current_dir(&self.0).output().unwrap();
                assert!(made.status.success(), "{}", String::from_utf8_lossy(&made.stderr));
                out.push(of("compiled", Some(&made), &Command::new(self.0.join("program")).current_dir(&self.0).output().unwrap()));
            }
        }
        let made = self.cobaltite(&[&["java"], &given[..], &["-o", "j", "M.cbl"]].concat());
        assert!(made.status.success(), "{}", String::from_utf8_lossy(&made.stderr));
        out.push(of("java", Some(&made), &self.java(None)));
        out
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

const ITEMS: &str = "01 P USAGE PROCEDURE-POINTER.\n01 N PIC X(20) VALUE \"S\".\n01 I PIC 9 VALUE 0.\n01 T PIC X(9) VALUE \"NOWHERE\".\n";

fn program(statements: &str, others: &str) -> String {
    format!("PROGRAM-ID. M.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{ITEMS}PROCEDURE DIVISION.\n{statements}\nSTOP RUN.\nEND PROGRAM M.\n{others}")
}

const S: &str = "PROGRAM-ID. S.\nPROCEDURE DIVISION.\nDISPLAY \"S\"\nGOBACK.\nEND PROGRAM S.\n";
const SUB: &str = "PROGRAM-ID. sub.\nPROCEDURE DIVISION.\nDISPLAY \"sub\"\nGOBACK.\nEND PROGRAM sub.\n";
const LITERAL: &str = "no separate program of that name was given, so its value is NULL (HRLHLHCLANU045F012)";

/// PGA-015, 016, 017, 019, 020, 024, 046, 049, 071, 078, 079, 102, 107: a literal is told before the first statement with its place, once for
/// each; a name in an item at the end of the run with how often, once for each text.
#[test]
fn warnings_in_each_way_hrlhlhclanu045f012() {
    let item = |name: &str, times: u32| format!("warning: ADDRESS OF PROGRAM N: no separate program \"{name}\" was given, so its value is NULL (HRLHLHCLANU045F012) (reached {times} times)");
    let literal = |name: &str| format!("warning: ADDRESS OF PROGRAM \"{name}\": {LITERAL}");
    let contained = "PROGRAM-ID. C.\nPROCEDURE DIVISION.\nGOBACK.\nEND PROGRAM C.\n";
    for (id, source, told) in [
        ("literal", program("SET P TO ADDRESS OF PROGRAM \"NOWHERE\"", S), vec![literal("NOWHERE")]),
        ("given", program("SET P TO ADDRESS OF PROGRAM \"S\" SET P TO ADDRESS OF PROGRAM N", S), vec![]),
        ("condition", program("IF ADDRESS OF PROGRAM \"NOWHERE\" = NULL OR ADDRESS OF PROGRAM \"QQ\" = NULL DISPLAY \"T\" END-IF", S), vec![literal("NOWHERE"), literal("QQ")]),
        ("item", program("MOVE T TO N\nPERFORM 2 TIMES SET P TO ADDRESS OF PROGRAM N END-PERFORM\nMOVE SPACES TO N SET P TO ADDRESS OF PROGRAM N", S), vec![item("NOWHERE", 2), item("", 1)]),
        ("contained", program("SET P TO ADDRESS OF PROGRAM \"C\" MOVE \"C\" TO N SET P TO ADDRESS OF PROGRAM N", "").replace("END PROGRAM M.", &format!("{contained}END PROGRAM M.")), vec![literal("C"), item("C", 1)]),
        ("entry", program("SET P TO ADDRESS OF PROGRAM \"E2\"", "PROGRAM-ID. S.\nPROCEDURE DIVISION.\nGOBACK.\nENTRY \"E2\".\nGOBACK.\nEND PROGRAM S.\n"), vec![literal("E2")]),
        ("quoted", format!("$SET CASE\n{}", program("SET P TO ADDRESS OF PROGRAM \"SUB\"", &SUB.replace("sub.", "\"sub\"."))), vec![literal("SUB")]),
        // With CASE the name is as it is written: the literal is not found, and is told before the first statement.
        ("settled", format!("$SET CASE\n{}", program("CALL \"sub\" SET P TO ADDRESS OF PROGRAM \"SUB\"", SUB)), vec![literal("SUB")]),
        ("point", format!("$SET CASE\n{}", program("SET P TO ADDRESS OF PROGRAM \"SUB\"", SUB)), vec![literal("SUB")]),
        ("lower", format!("$SET FOLDCALLNAME\"LOWER\"\n{}", program("SET P TO ADDRESS OF PROGRAM \"SUB\"", SUB)), vec![]),
        ("lower-found", format!("$SET FOLDCALLNAME\"LOWER\"\n{}", program("SET P TO ADDRESS OF PROGRAM \"sub\"", SUB)), vec![]),
        // Also where the run fails after it.
        ("fails", program("MOVE T TO N SET P TO ADDRESS OF PROGRAM N CALL P", S), vec![item("NOWHERE", 1)]),
        ("stops-elsewhere", program("MOVE T TO N SET P TO ADDRESS OF PROGRAM N CALL \"S\"", &S.replace("GOBACK", "STOP RUN")), vec![item("NOWHERE", 1)]),
        ("routine", program("IF I = 1 SET P TO ADDRESS OF PROGRAM \"CBL_THREAD_CREATE\" SET P TO ADDRESS OF PROGRAM \"MQCONN\" END-IF", S), vec!["warning: ADDRESS OF PROGRAM \"CBL_THREAD_CREATE\": a routine of the Micro Focus library".to_string()]),
    ] {
        let f = Folder::with(id, &source);
        for (way, _, warnings) in f.all() {
            assert_eq!(warnings.len(), told.len(), "{id} {way}: {warnings:#?}");
            for (is, wanted) in warnings.iter().zip(&told) {
                assert!(is.contains(wanted) && is.starts_with("warning") == wanted.contains("(reached"), "{id} {way}: {is}\n{wanted}");
            }
        }
    }
}

/// PGA-107: FOLDCALLNAME"LOWER" without CASE, PROGRAM-ID sub: SET P TO ADDRESS OF PROGRAM "SUB" IF P = NULL. Default: UCA082 (NameOfSet) stops
/// the run at the SET, with no warning of NULL. `unguaranteed`: the name is as written, NULL with the warning of UCA082 and of NULL at the end.
/// `measured`: refused, as no source may be measured for Micro Focus. Java refuses the accepted level before translation.
#[test]
fn pga_107_has_the_levels_hrcdrhcdir3f_hrcdrhcdir1r() {
    let source = format!("$SET FOLDCALLNAME\"LOWER\"\n{}", program("SET P TO ADDRESS OF PROGRAM \"SUB\" IF P = NULL DISPLAY \"T\" ELSE DISPLAY \"F\" END-IF", SUB));
    let f = Folder::with("levels", &source);
    for (way, ended, out, errors) in f.each_way(&["--format", "FREE", "--dialect", "MF"]) {
        assert!(!ended && out.is_empty() && errors.contains("UCA082"), "{way}: {errors}");
        assert!(!errors.contains("no separate program"), "{way}: {errors}");
    }
    for (way, ended, out, errors) in f.each_way(&["--format", "FREE", "--dialect", "MF", "--unspecified", "UCA082=unguaranteed"]) {
        if way == "java" {
            assert!(!ended && errors.contains("UCA082 is accepted, which Java does not follow"), "{way}: {errors}");
        } else {
            assert_eq!((ended, out.trim_end()), (true, "T"), "{way}: {errors}");
            assert!(errors.contains("UCA082") && errors.contains("ADDRESS OF PROGRAM \"SUB\": no separate program of that name was given, so its value is NULL (HRLHLHCLANU045F012) (reached 1 times)") && !errors.contains("before the first statement"), "{way}: {errors}");
        }
    }
    for (way, ended, out, errors) in f.each_way(&["--format", "FREE", "--dialect", "MF", "--unspecified", "UCA082=measured"]) {
        assert!(!ended && out.is_empty() && errors.contains("UCA082") && errors.contains("measured"), "{way}: {errors}");
        assert!(!errors.contains("no separate program"), "{way}: {errors}");
    }
}

/// A condition which is not reached looks nothing up and tells nothing, and one in a loop reads the name in each round (PGA-036, PGA-048); not in
/// Java, which refuses a name in an item there.
#[test]
fn a_condition_is_only_asked_where_it_is_reached_hrlhlhpdf60e() {
    let source = program("IF I = 1 AND P = ADDRESS OF PROGRAM T DISPLAY \"no\" END-IF\nMOVE \"Q\" TO N SET P TO ENTRY \"S\"\nPERFORM UNTIL P = ADDRESS OF PROGRAM N\nDISPLAY N(1:1) MOVE \"S\" TO N\nEND-PERFORM", S);
    let f = Folder::with("lazy", &source);
    let o = f.cobaltite(&["run", "--format", "FREE", "--dialect", "MF", "M.cbl"]);
    let errors = String::from_utf8_lossy(&o.stderr);
    assert_eq!(String::from_utf8_lossy(&o.stdout).trim_end(), "Q", "{errors}");
    assert!(errors.matches("so its value is NULL").count() == 1 && errors.contains("no separate program \"Q\""), "{errors}");
    if let Ok(options) = native::options() {
        let made = Command::new(env!("CARGO_BIN_EXE_cobaltite")).args(["compile", "--format", "FREE", "--dialect", "MF"]).args(options).args(["-o", "program", "M.cbl"]).current_dir(&f.0).output().unwrap();
        assert!(made.status.success(), "{}", String::from_utf8_lossy(&made.stderr));
        let o = Command::new(f.0.join("program")).current_dir(&f.0).output().unwrap();
        let errors = String::from_utf8_lossy(&o.stderr);
        assert_eq!(String::from_utf8_lossy(&o.stdout).trim_end(), "Q", "{errors}");
        assert!(errors.matches("so its value is NULL").count() == 1 && errors.contains("no separate program \"Q\""), "{errors}");
    }
}

/// PGA-103, 104: with `--json` they are in `diagnostics`, each with the position of its first statement, and not in `unspecified`; `check --for`
/// tells the literal.
#[test]
fn warnings_of_the_run_in_the_document_hrlhlhclanu045f012() {
    let source = program("MOVE T TO N\nSET P TO ADDRESS OF PROGRAM N\nSET P TO ADDRESS OF PROGRAM N\nMOVE \"QQ\" TO N\nSET P TO ADDRESS OF PROGRAM N\nSET P TO ADDRESS OF PROGRAM \"NOWHERE\"", S);
    let f = Folder::with("document", &source);
    let document = f.json(&["run", "--json", "--format", "FREE", "--dialect", "MF", "M.cbl"]);
    let told = |document: &serde_json::Value| {
        let all = document["diagnostics"].as_array().unwrap().iter().filter(|d| d["id"] == "run.program.not-given");
        all.map(|d| {
            assert!(d["severity"] == "warning" && d["kind"] == "uncertain" && !d["text"].as_str().unwrap().contains("reached"), "{d}");
            (d["position"]["line"].as_u64().unwrap(), d["text"].as_str().unwrap().split(',').next().unwrap().to_string())
        })
        .collect::<Vec<_>>()
    };
    let first = source.lines().position(|l| l == "SET P TO ADDRESS OF PROGRAM N").unwrap() as u64 + 1;
    let literal = (first + 4, "ADDRESS OF PROGRAM \"NOWHERE\": no separate program of that name was given".to_string());
    let item = |line, name: &str| (line, format!("ADDRESS OF PROGRAM N: no separate program \"{name}\" was given"));
    assert_eq!(told(&document), [literal.clone(), item(first, "NOWHERE"), item(first + 3, "QQ")], "{document:#}");
    assert_eq!(document["unspecified"], serde_json::json!([]));
    let checked = f.json(&["check", "--json", "--for", "run,compile,java", "--format", "FREE", "--dialect", "MF", "M.cbl"]);
    assert_eq!(told(&checked), [literal], "{checked:#}");
}

/// Each test case of a suite is a run of its own (GUID-E6B7EBE0): the warning is told for each.
#[test]
fn each_test_case_tells_its_own_guid_e6b7ebe0() {
    let case = |name: &str| format!("entry MFU-TC-PREFIX & \"{name}\".\nmove \"NOWHERE\" to x\nset p to address of program x\ngoback returning MFU-PASS-RETURN-CODE.\n");
    let suite = format!("$set case\nprogram-id. TestCases.\ndata division.\nworking-storage section.\ncopy \"mfunit.cpy\".\n01 p procedure-pointer.\n01 x pic x(8).\nprocedure division.\ngoback.\n{}{}end program TestCases.\n", case("One"), case("Two"));
    let fixed: String = suite.lines().map(|l| if l.starts_with('$') { format!("      {l}\n") } else { format!("       {l}\n") }).collect();
    let f = Folder::with("suite", &fixed);
    let o = f.cobaltite(&["test", "M.cbl"]);
    let errors = String::from_utf8_lossy(&o.stderr);
    assert!(errors.matches("no separate program \"NOWHERE\" was given").count() == 2 && errors.matches("(reached 1 times)").count() == 2, "{errors}");
    let document = f.json(&["test", "--json", "M.cbl"]);
    assert_eq!(document["diagnostics"].as_array().unwrap().iter().filter(|d| d["id"] == "run.program.not-given").count(), 2, "{document:#}");
}

/// PGA-035: what `[[calls]]` of the description answers has an address, which CALL can use, and is not NULL (as LIB-051 for SET ... TO ENTRY).
/// Java refuses a description with calls.
#[test]
fn an_answer_of_the_description_lib_051() {
    let source = program("SET P TO ADDRESS OF PROGRAM \"NOWHERE\"\nIF P = NULL DISPLAY \"T\" ELSE DISPLAY \"F\" END-IF\nCALL P USING N\nDISPLAY N(1:1)", "");
    let f = Folder::with("described", &source);
    std::fs::write(f.0.join("in.toml"), "format = 1\n[[calls]]\nprogram = \"NOWHERE\"\n[calls.sets]\nN = \"k\"\n").unwrap();
    let o = f.cobaltite(&["run", "--format", "FREE", "--dialect", "MF", "--input", "in.toml", "M.cbl"]);
    let errors = String::from_utf8_lossy(&o.stderr);
    assert!(String::from_utf8_lossy(&o.stdout) == "F\nk\n" && !errors.contains("ADDRESS OF PROGRAM"), "{errors}");
    if let Ok(options) = native::options() {
        let made = Command::new(env!("CARGO_BIN_EXE_cobaltite")).args(["compile", "--format", "FREE", "--dialect", "MF"]).args(options).args(["-o", "program", "M.cbl"]).current_dir(&f.0).output().unwrap();
        assert!(made.status.success(), "{}", String::from_utf8_lossy(&made.stderr));
        let o = Command::new(f.0.join("program")).env("COBALTITE_INPUT", "in.toml").current_dir(&f.0).output().unwrap();
        assert_eq!(String::from_utf8_lossy(&o.stdout), "F\nk\n", "{}", String::from_utf8_lossy(&o.stderr));
    }
    // Java ends the run before the first statement, as it does not follow `[[calls]]`.
    let made = f.cobaltite(&["java", "--format", "FREE", "--dialect", "MF", "-o", "j", "M.cbl"]);
    assert!(made.status.success(), "{}", String::from_utf8_lossy(&made.stderr));
    let o = f.java(Some("../in.toml"));
    let errors = String::from_utf8_lossy(&o.stderr);
    assert!(!o.status.success() && o.stdout.is_empty() && errors.contains("in.toml, line 2: calls is not taken by a program translated to Java"), "{errors}");
}

/// PGA-068: the item is read (HRLHLHCLANU045F012), so one which never gets a value is told, and `uses` has it as used and not as set.
#[test]
fn a_name_which_never_gets_a_value_hrlhlhclanu045f012() {
    let source = program("SET P TO ADDRESS OF PROGRAM X", "").replace("01 I PIC 9 VALUE 0.\n", "01 X PIC X(8).\n");
    let f = Folder::with("unset", &source);
    let document = f.json(&["check", "--json", "--format", "FREE", "--dialect", "MF", "M.cbl"]);
    let told = document["diagnostics"].as_array().unwrap().iter().filter(|d| d["text"].as_str().unwrap().contains("X is used, but never given a value")).count();
    assert_eq!(told, 1, "{document:#}");
    let line = source.lines().position(|l| l.starts_with("SET P")).unwrap() + 1;
    let uses = String::from_utf8_lossy(&f.cobaltite(&["uses", "--format", "FREE", "--dialect", "MF", "M.cbl"]).stdout).to_string();
    let of_x: Vec<&str> = uses.lines().filter(|l| l.split_whitespace().any(|w| w == "X")).collect();
    assert!(of_x.len() == 1 && of_x[0].contains(&line.to_string()), "{uses}");
}

/// PGA-069: a routine of the library which Cobaltite does not have is told once at each place, in SET, in a condition and in a statement within that, by `check` and `lint`.
#[test]
fn routines_in_check_and_lint() {
    let statements = "SET P TO ADDRESS OF PROGRAM \"CBL_THREAD_CREATE\"\nIF P = ADDRESS OF PROGRAM \"CBL_THREAD_CREATE\"\nSET P TO ADDRESS OF PROGRAM \"CBL_THREAD_CREATE\"\nEND-IF";
    let f = Folder::with("routines", &program(statements, ""));
    for command in [&["check", "--json"][..], &["check", "--json", "--for", "run"], &["lint", "--json"]] {
        let document = f.json(&[command, &["--format", "FREE", "--dialect", "MF", "M.cbl"]].concat());
        let text = document.to_string();
        assert_eq!(text.matches("ADDRESS OF PROGRAM \\\"CBL_THREAD_CREATE\\\": a routine of the Micro Focus library").count(), 3, "{command:?}: {document:#}");
    }
}

/// PGA-070: what the pointer has is not followed, and that is told; nor is the item with the name taken for one whose address is passed on.
#[test]
fn the_graph_follows_no_pointer_hrlhlhpdf40q() {
    let f = Folder::with("graph", &program("SET P TO ADDRESS OF PROGRAM \"S\"\nCALL P", S));
    std::fs::create_dir(f.0.join("src")).unwrap();
    std::fs::rename(f.0.join("M.cbl"), f.0.join("src/M.cbl")).unwrap();
    std::fs::write(f.0.join("cobaltite.toml"), "[project]\nname = \"p\"\nsources = [\"src\"]\n\n[source]\nformat = \"free\"\ndialect = \"mf\"\n").unwrap();
    let o = f.cobaltite(&["analyze", "--compress", "none", "--project", ".", "-o", "out"]);
    let graph = std::fs::read_to_string(Path::new(&f.0).join("out/graph.ndjson")).unwrap_or_else(|e| panic!("{e}: {}", String::from_utf8_lossy(&o.stderr)));
    assert!(graph.contains("call-target"), "{graph}");
    assert!(!graph.lines().any(|l| l.contains("\"CALLS\"") && l.contains("program:S")), "{graph}");
}

/// PGA-101: with `--strict` a release below level 12 gets the warning of the grammar (lrclan of Net Express 3.1 does not have the form, that of 4.0 has).
#[test]
fn strict_at_level_11_lrclan() {
    let f = Folder::with("strict", &program("SET P TO ADDRESS OF PROGRAM \"S\"", S));
    for (release, told) in [("MF:NE-3.1", 1), ("MF:NE-4.0", 0)] {
        let o = f.cobaltite(&["check", "--strict", "--format", "FREE", "--dialect", release, "--rules", "MF", "M.cbl"]);
        let text = format!("{}{}", String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr));
        assert_eq!(text.matches("does not have this address of, which came with 12").count(), told, "{release}: {text}");
    }
}

/// What asks before the run finds the form in a condition as in SET, also within AND, NOT, SEARCH WHEN and PERFORM UNTIL: a routine, a name of
/// several programs and one whose letters decide (HRLHLHPDF60E; HRLHLHCLANU008; UCA082).
#[test]
fn conditions_are_looked_at_before_the_run_hrlhlhpdf60e() {
    let count = |name: &str, source: &str, id: &str| {
        let f = Folder::with(name, source);
        let document = f.json(&["check", "--json", "--for", "run,compile", "--format", "FREE", "--dialect", "MF", "M.cbl"]);
        document["diagnostics"].as_array().unwrap().iter().filter(|d| d["id"] == id).count()
    };
    let conditions = |name: &str| {
        format!("IF I = 1 AND NOT P = ADDRESS OF PROGRAM \"{name}\" DISPLAY \"a\" END-IF\nPERFORM UNTIL P = ADDRESS OF PROGRAM \"{name}\"\nEXIT PERFORM\nEND-PERFORM\nEVALUATE TRUE\nWHEN P = ADDRESS OF PROGRAM \"{name}\" DISPLAY \"b\"\nEND-EVALUATE")
    };
    assert_eq!(count("several", &program(&conditions("S"), &format!("{S}{S}")), "run.program.shared-name"), 3);
    // With CASE the name is as it is written: no point. The point remains for a name in a SET with FOLD-CALL-NAME"LOWER".
    assert_eq!(count("case", &format!("$SET CASE\n{}", program(&conditions("sub"), SUB)), "run.program.letters"), 0);
    assert_eq!(count("letters", &format!("$SET FOLDCALLNAME\"LOWER\"\n{}", program(&conditions("SUB"), SUB)), "run.program.letters"), 3);
    assert_eq!(count("missing", &program(&conditions("NOWHERE"), S), "run.program.not-given"), 3);
    // The warning of the run itself for a routine.
    let f = Folder::with("routine", &program(&format!("IF I = 1\n{}\nEND-IF", conditions("CBL_THREAD_CREATE")), S));
    let o = f.cobaltite(&["run", "--format", "FREE", "--dialect", "MF", "M.cbl"]);
    let errors = String::from_utf8_lossy(&o.stderr);
    assert_eq!(errors.matches("warning: ADDRESS OF PROGRAM \"CBL_THREAD_CREATE\": a routine of the Micro Focus library").count(), 3, "{errors}");
}

/// The release decides whether the form is there (lrclan of Net Express 3.1 and 4.0). MF"11" in a source only chooses the reserved words of that
/// level (HRCDRHCDIR4E), so the form of the newest release stays, as without it.
#[test]
fn a_level_of_the_source_chooses_words_alone_hrcdrhcdir4e() {
    let source = program("SET P TO ADDRESS OF PROGRAM \"S\" CALL P", S);
    for level in ["11", "12"] {
        let f = Folder::with(&format!("level-{level}"), &format!("$SET MF\"{level}\"\n{source}"));
        let o = f.cobaltite(&["run", "--format", "FREE", "--dialect", "MF", "M.cbl"]);
        assert_eq!(String::from_utf8_lossy(&o.stdout), "S\n", "{level}: {}", String::from_utf8_lossy(&o.stderr));
    }
}

/// PGA-119 for the other dialects: a CALL of a pointer which SET ... TO ENTRY gave the separate S finds it in a program which contains an S of its
/// own (IBM: Enterprise COBOL 6.4 Language Reference, "SET statement", format 6; GnuCOBOL: measured with cobc 3.2, each program in its own
/// file, as cobc does not take two programs S in one).
#[test]
fn a_pointer_in_a_program_with_the_same_name_in_ibm_and_gnucobol() {
    let part = |name: &str, statement: &str| format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. {name}.\nDATA DIVISION.\nLINKAGE SECTION.\n01 LP USAGE PROCEDURE-POINTER.\nPROCEDURE DIVISION USING LP.\n{statement}\nGOBACK.\nIDENTIFICATION DIVISION.\nPROGRAM-ID. S.\nPROCEDURE DIVISION.\nDISPLAY 'INNER'\nGOBACK.\nEND PROGRAM S.\nEND PROGRAM {name}.\n");
    let source = format!(
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 P USAGE PROCEDURE-POINTER.\nPROCEDURE DIVISION.\nSET P TO ENTRY 'S'\nCALL 'C2' USING P\nCALL 'C3' USING P\nSTOP RUN.\nEND PROGRAM M.\nIDENTIFICATION DIVISION.\n{S}{}{}",
        part("C2", "CALL LP"),
        part("C3", "CALL LP ON EXCEPTION DISPLAY 'NONE' END-CALL")
    );
    for dialect in ["IBM", "GC"] {
        let f = Folder::with(&format!("same-name-{dialect}"), &source);
        for (way, shown, _) in f.all_in(dialect) {
            assert_eq!(shown, "S\nS\n", "{dialect} {way}");
        }
    }
}

/// Items whose names go on behind PROGRAM, PROCEDURE and FUNCTION with a digit or `_` are items after ADDRESS OF, in SET, in a condition and
/// BY VALUE, for Micro Focus, IBM and GnuCOBOL (user-defined words, HRLHLHCLANU005 of Enterprise Developer 2.1; cobc 3.2, measured:
/// design/probes/quoted-words/cobc-3.2.txt). GnuCOBOL has an address BY VALUE only from a pointer. Rows PGA-180 and PGA-181.
#[test]
fn items_whose_names_begin_with_program_hrlhlhclanu005() {
    let names = ["PROGRAM1", "PROCEDURE1", "FUNCTION1", "PROGRAM_X"];
    let texts = ["PROG", "PROC", "FUNC", "UNDE"];
    let items: String = names.iter().zip(texts).map(|(n, t)| format!("01 {n} PIC X(4) VALUE \"{t}\".\n")).collect();
    let shows: String = names.iter().map(|n| format!("SET P TO ADDRESS OF {n}\nSET ADDRESS OF L TO P\nDISPLAY L\n")).collect();
    let source = format!(
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{items}01 P USAGE POINTER.\nLINKAGE SECTION.\n01 L PIC X(4).\nPROCEDURE DIVISION.\n{shows}\
         IF ADDRESS OF PROGRAM_X = P DISPLAY \"same\" END-IF\nIF ADDRESS OF PROGRAM1 = P DISPLAY \"wrong\" END-IF\nSET P TO ADDRESS OF PROCEDURE1\nIF ADDRESS OF PROCEDURE1 = P DISPLAY \"proc\" END-IF\nSET P TO ADDRESS OF FUNCTION1\nIF ADDRESS OF FUNCTION1 = P DISPLAY \"func\" END-IF\nSTOP RUN.\nEND PROGRAM M.\n"
    );
    // A record of the LINKAGE SECTION which gets an address in a program that is called is not yet in Java for Micro Focus (PGA-181).
    let not_yet = "not supported in Java: records of the LINKAGE SECTION which are not parameters and get an address";
    for dialect in ["MF", "IBM", "GC"] {
        let f = Folder::with(&format!("begins-{dialect}"), &source);
        for (way, ended, shown, told) in f.each_way(&["--format", "FREE", "--dialect", dialect]) {
            assert!(ended && shown == "PROG\nPROC\nFUNC\nUNDE\nsame\nproc\nfunc\n", "{dialect} {way}: {shown}{told}");
        }
    }
    let by_reference = "IDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nDATA DIVISION.\nLINKAGE SECTION.\n01 PROGRAM1 PIC X(4).\n01 PROCEDURE1 PIC X(4).\n01 FUNCTION1 PIC X(4).\nPROCEDURE DIVISION.\nCALL \"S\" USING BY REFERENCE ADDRESS OF PROGRAM1 ADDRESS OF PROCEDURE1 ADDRESS OF FUNCTION1\nDISPLAY \"OK\"\nSTOP RUN.\nEND PROGRAM M.\nIDENTIFICATION DIVISION.\nPROGRAM-ID. S.\nDATA DIVISION.\nLINKAGE SECTION.\n01 P1 USAGE POINTER.\n01 P2 USAGE POINTER.\n01 P3 USAGE POINTER.\nPROCEDURE DIVISION USING P1 P2 P3.\nGOBACK.\nEND PROGRAM S.\n";
    for dialect in ["MF", "IBM", "GC"] {
        let f = Folder::with(&format!("begins-ref-{dialect}"), by_reference);
        for (way, ended, shown, told) in f.each_way(&["--format", "FREE", "--dialect", dialect]) {
            assert!(ended && shown == "OK\n", "{dialect} {way}: {shown}{told}");
        }
    }
    let by_value = format!(
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{items}PROCEDURE DIVISION.\nCALL \"S\" USING BY VALUE ADDRESS OF PROGRAM1\nCALL \"S\" USING BY VALUE ADDRESS OF PROCEDURE1\nCALL \"S\" USING BY VALUE ADDRESS OF FUNCTION1\n\
        STOP RUN.\nEND PROGRAM M.\nIDENTIFICATION DIVISION.\nPROGRAM-ID. S.\nDATA DIVISION.\nLINKAGE SECTION.\n01 P USAGE POINTER.\n01 L PIC X(4).\nPROCEDURE DIVISION USING BY VALUE P.\nSET ADDRESS OF L TO P\nDISPLAY L\nGOBACK.\nEND PROGRAM S.\n"
    );
    for dialect in ["MF", "IBM"] {
        let f = Folder::with(&format!("begins-value-{dialect}"), &by_value);
        for (way, ended, shown, told) in f.each_way(&["--format", "FREE", "--dialect", dialect]) {
            if dialect == "MF" && way == "java" {
                assert!(!ended && shown.is_empty() && told.contains(not_yet), "{dialect} {way}: {told}");
                continue;
            }
            assert!(ended && shown == "PROG\nPROC\nFUNC\n", "{dialect} {way}: {shown}{told}");
        }
    }
}

/// ADDRESS OF PROGRAM in EVALUATE and after BY of INITIALIZE is of level 12 as in SET: lrclan.htm of Net Express 3.1 does not have it, that of 4.0
/// has. Row PGA-189.
#[test]
fn evaluate_and_initialize_at_level_11_and_12_lrclan() {
    let evaluate = program("SET P TO ENTRY \"S\"\nEVALUATE ADDRESS OF PROGRAM \"S\"\nWHEN P DISPLAY \"T\"\nWHEN OTHER DISPLAY \"F\"\nEND-EVALUATE", S);
    let initialize = program("INITIALIZE P REPLACING PROGRAM-POINTER BY ADDRESS OF PROGRAM \"S\"\nCALL P", S);
    for (name, source, out) in [("evaluate", evaluate, "T\n"), ("initialize", initialize, "S\n")] {
        let f = Folder::with(&format!("levels-{name}"), &source);
        for release in ["MF:NE-3.1", "MF:NE-4.0", "MF"] {
            let options: &[&str] = &["--format", "FREE", "--dialect", release, "--rules", "MF"];
            for (way, ended, shown, told) in f.each_way(if release == "MF" { &options[..4] } else { options }) {
                if release == "MF:NE-3.1" {
                    let why = "not supported: ADDRESS OF PROGRAM \"S\" at level 11 of Micro Focus, as it came with Net Express 4.0";
                    assert!(!ended && shown.is_empty() && told.contains(why), "{name} {release} {way}: {shown}{told}");
                } else {
                    assert!(ended && shown == out, "{name} {release} {way}: {shown}{told}");
                }
            }
        }
    }
}

/// IBM and GnuCOBOL refuse the form in EVALUATE as in SET, before anything is executed, and not as text which cannot be parsed (as PGA-066).
/// Row PGA-191.
#[test]
fn evaluate_in_ibm_and_gnucobol() {
    let source = |statements: &str| format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 P USAGE POINTER.\nPROCEDURE DIVISION.\nDISPLAY \"a\"\nSET P TO NULL\n{statements}\nSTOP RUN.\nEND PROGRAM M.\nIDENTIFICATION DIVISION.\n{S}");
    for (form, statements) in [
        ("object", "EVALUATE P\nWHEN ADDRESS OF PROGRAM \"S\" DISPLAY \"T\"\nEND-EVALUATE"),
        ("subject", "EVALUATE ADDRESS OF PROGRAM \"S\"\nWHEN P DISPLAY \"T\"\nEND-EVALUATE"),
        ("not", "EVALUATE P ALSO TRUE\nWHEN NOT ADDRESS OF PROGRAM \"S\" ALSO TRUE DISPLAY \"T\"\nEND-EVALUATE"),
    ] {
        for dialect in ["IBM", "GC"] {
            let f = Folder::with(&format!("others-{form}-{dialect}"), &source(statements));
            for (way, ended, shown, told) in f.each_way(&["--format", "FREE", "--dialect", dialect]) {
                assert!(!ended && shown.is_empty() && told.contains("not supported: ADDRESS OF PROGRAM \"S\"") && !told.contains("Incomplete parse"), "{form} {dialect} {way}: {shown}{told}");
            }
        }
    }
}

/// A name behind the literal of ENTRY is of Micro Focus alone: cobc 3.2 has a syntax error there (design/probes/quoted-words/cobc-3.2.txt), and
/// the ENTRY statement of IBM (Enterprise COBOL 6.4 Language Reference) has none. C0 and CONV are refused alike. Row CALLS-1762.
#[test]
fn entry_with_a_name_in_ibm_and_gnucobol() {
    for name in ["C0", "PASCAL1", "C_X", "CONV"] {
        let source = format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nENVIRONMENT DIVISION.\nCONFIGURATION SECTION.\nSPECIAL-NAMES.\nCALL-CONVENTION 0 IS {name}.\nPROCEDURE DIVISION.\nDISPLAY \"a\"\nGOBACK.\nENTRY \"E\" {name}.\nGOBACK.\n");
        for dialect in ["IBM", "GC"] {
            let f = Folder::with(&format!("entry-{name}-{dialect}"), &source);
            for (way, ended, shown, told) in f.each_way(&["--format", "FREE", "--dialect", dialect]) {
                assert!(!ended && shown.is_empty() && told.contains(&format!("not supported: ENTRY \"E\" {name}")) && !told.contains("Incomplete parse"), "{name} {dialect} {way}: {shown}{told}");
            }
        }
    }
}

/// Of the two names which `Notices` counts by, that of the diagnostic is the one of the runtime.
#[test]
fn the_id_is_one() {
    assert_eq!(cobaltite_semantics::ids::RUN_NOT_GIVEN, cobaltite_runtime::programs::NOT_GIVEN);
}

/// PGA-135: a program without a Procedure Division has an address, and does nothing when it is called (HRLHLHPDF601); a function has none; a program without
/// PROGRAM-ID has that of its file (HRLHLHPDFX01), as it is written with CASE (HRCDRHCDIR1R); and the text before a program is found by no name, so the
/// address is NULL with its warning (HRLHLHPDF101, STR-253). Java refuses the function, and does the same without it.
#[test]
fn addresses_of_what_is_hardly_a_program_hrlhlhpdf601_hrlhlhpdfx01_hrlhlhpdf101() {
    let function = "IDENTIFICATION DIVISION.\nFUNCTION-ID. F2.\nDATA DIVISION.\nLINKAGE SECTION.\n01 R PIC 9.\nPROCEDURE DIVISION RETURNING R.\nMOVE 1 TO R\nGOBACK.\nEND FUNCTION F2.\n";
    let nil = "IDENTIFICATION DIVISION.\nPROGRAM-ID. NIL.\nEND PROGRAM NIL.\n";
    let of_function = "IF ADDRESS OF PROGRAM \"F2\" = NULL DISPLAY \"none\" END-IF\n";
    for (case, plain, text) in [("", "PLAIN", "TEXT"), ("$SET CASE\n", "plain", "text")] {
        for has_function in [true, false] {
            let (first, asks) = if has_function { (function, of_function) } else { ("", "") };
            let source = format!("{case}{first}IDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 P USAGE PROCEDURE-POINTER.\nPROCEDURE DIVISION.\nSET P TO ADDRESS OF PROGRAM \"NIL\"\nIF P NOT = NULL DISPLAY \"is\" END-IF\nCALL P\nDISPLAY \"back\"\n{asks}\
                                  SET P TO ADDRESS OF PROGRAM \"{plain}\"\nCALL P\nSET P TO ADDRESS OF PROGRAM \"{text}\"\nIF P = NULL DISPLAY \"no text\" END-IF\nSTOP RUN.\nEND PROGRAM M.\n{nil}");
            let f = Folder::with(&format!("hardly-{plain}-{has_function}"), &source);
            std::fs::write(f.0.join("plain.cbl"), format!("{case}DATA DIVISION.\nWORKING-STORAGE SECTION.\n01 X PIC X.\nPROCEDURE DIVISION.\nDISPLAY \"plain\"\nGOBACK.\n")).unwrap();
            std::fs::write(f.0.join("text.cbl"), format!("{case}ENVIRONMENT DIVISION.\nIDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nPROCEDURE DIVISION.\nDISPLAY \"T\"\nGOBACK.\n")).unwrap();
            let given = ["--format", "FREE", "--dialect", "MF", "M.cbl", "plain.cbl", "text.cbl"];
            let expected = format!("is\nback\n{}plain\nno text\n", if has_function { "none\n" } else { "" });
            let errors = |o: &Output| String::from_utf8_lossy(&o.stderr).to_string();
            let holds = |way: &str, told: String, o: &Output| {
                assert_eq!((o.status.code(), String::from_utf8_lossy(&o.stdout).replace('\r', "")), (Some(0), expected.clone()), "{way}: {told}");
                let warnings: Vec<&str> = told.lines().filter(|l| l.contains("warning: ADDRESS OF PROGRAM")).collect();
                let wanted: Vec<String> = has_function.then(|| "\"F2\"".to_string()).into_iter().chain([format!("\"{text}\"")]).collect();
                assert!(warnings.len() == wanted.len() && wanted.iter().all(|w| warnings.iter().any(|l| l.contains(w.as_str()))), "{way}: {told}");
            };
            let ran = f.cobaltite(&[&["run"], &given[..]].concat());
            holds("run", errors(&ran), &ran);
            match native::options() {
                Err(why) => eprintln!("Skipped: compiled programs: {why}."),
                Ok(options) => {
                    let options: Vec<&str> = options.iter().map(|o| &**o).collect();
                    let made = f.cobaltite(&[&["compile", "-o", "program"], &options[..], &given[..]].concat());
                    assert!(made.status.success(), "{}", errors(&made));
                    let ran = Command::new(f.0.join("program")).current_dir(&f.0).output().unwrap();
                    holds("compiled", errors(&made) + &errors(&ran), &ran);
                }
            }
            let made = f.cobaltite(&[&["java", "-o", "j"], &given[..]].concat());
            if has_function {
                assert!(!made.status.success() && errors(&made).contains("not supported yet: the user function F2 in Java"), "{}", errors(&made));
            } else {
                assert!(made.status.success(), "{}", errors(&made));
                let ran = f.java(None);
                holds("java", errors(&made) + &errors(&ran), &ran);
            }
            let checked = f.json(&[&["check", "--json"], &given[..]].concat());
            assert!(!checked["diagnostics"].as_array().unwrap().iter().any(|d| d["id"] == "check.program.does-nothing" && d["position"]["file"] == "M.cbl"), "{checked}");
        }
    }
}

const OF_ROUTINE: &str = "a routine of the run-time system, which no pointer can call in Cobaltite";
const MF: [&str; 4] = ["--format", "FREE", "--dialect", "MF"];

/// PGA-160: what `[[calls]]` of the description answers has an address which CALL can use, also for a routine of the run-time system (as LIB-051).
/// `compile` does not know the description, so it warns; Java takes no `[[calls]]`.
#[test]
fn a_routine_which_the_description_answers_lib_051() {
    let f = Folder::with("routine-described", &program("SET P TO ENTRY \"MQCONN\"\nCALL P USING N\nDISPLAY N(1:1)", ""));
    std::fs::write(f.0.join("in.toml"), "format = 1\n[[calls]]\nprogram = \"MQCONN\"\n[calls.sets]\nN = \"k\"\n").unwrap();
    for (way, ended, shown, told) in f.each_way(&MF) {
        assert_eq!((ended, shown.as_str()), if way == "java" { (false, "") } else { (true, "k\n") }, "{way}: {told}");
        assert_eq!(told.matches(OF_ROUTINE).count(), usize::from(way != "run"), "{way}: {told}");
        assert_eq!(told.contains("in.toml, line 2: calls is not taken by a program translated to Java"), way == "java", "{way}: {told}");
    }
}

/// PGA-161: with `[opentp1]` too a pointer does not call CBLDCRPC, and a CALL of its name in the place of the pointer does (OPEN gives 00000, PCBL0124
/// of OpenTP1 3000-3-D55-A0); compiled programs do the same with an S1 description, and without `[opentp1]` as before. Java takes no `[opentp1]`.
#[test]
fn a_routine_is_executed_for_a_call_of_its_name_pcbl0124() {
    let area = "01 A.\n02 C PIC X(8) VALUE \"OPEN\".\n02 R PIC X(5).\n02 FILLER PIC X(3).\n02 D PIC S9(9) COMP VALUE 0.\n02 E PIC S9(9) COMP VALUE 0.\n02 G PIC X(64).\n";
    let by_pointer = program("SET P TO ENTRY \"CBLDCRPC\"\nCALL P USING A\nDISPLAY R", "").replace("PROCEDURE DIVISION", &format!("{area}PROCEDURE DIVISION"));
    let told_of_pointer = format!("P is called, but it has the address that SET ... TO ENTRY gave for \"CBLDCRPC\", {OF_ROUTINE}");
    for (name, source, is_called) in [("routine-pointer", by_pointer.clone(), false), ("routine-name", by_pointer.replace("CALL P", "CALL \"CBLDCRPC\""), true)] {
        let f = Folder::with(name, &source);
        std::fs::write(f.0.join("in.toml"), "format = 1\n[opentp1]\natomic-update = true\n").unwrap();
        for (way, ended, shown, told) in f.each_way(&MF) {
            let runs = matches!(way, "run" | "compiled") && is_called;
            assert_eq!((ended, shown.as_str()), (runs, if runs { "00000\n" } else { "" }), "{name} {way}: {told}");
            assert_eq!(told.contains(&told_of_pointer), matches!(way, "run" | "compiled") && !is_called, "{name} {way}: {told}");
            // Java refuses the CALL of the name when it is translated or, with the pointer, the description.
            let refusal = match (way, is_called) {
                ("java", false) => "opentp1 is not taken by a program translated to Java",
                _ => "",
            };
            assert!(told.contains(refusal), "{name} {way}: {told}");
        }
        // Without [opentp1] compiled programs do as run does today: the pointer calls no routine, the name is no program.
        let f = Folder::with(&format!("{name}-none"), &source);
        let ways = f.each_way(&MF);
        let of = |way: &str| ways.iter().find(|w| w.0 == way).unwrap();
        let (run, compiled) = (of("run"), of("compiled"));
        assert_eq!((run.1, &run.2), (compiled.1, &compiled.2), "{name} none: {} / {}", run.3, compiled.3);
        assert!(!run.1 && run.2.is_empty(), "{name} none: {}", run.3);
        let told = if is_called { "there is no program \"CBLDCRPC\"" } else { &told_of_pointer };
        assert!(run.3.contains(told) && compiled.3.contains(told), "{name} none: {} / {}", run.3, compiled.3);
    }
}

/// PGA-162: the address of an error procedure is a rule of Micro Focus alone (HRLHLHPDFC03). For IBM Java refuses a literal which it does not find
/// when it translates.
#[test]
fn a_routine_in_ibm_and_gnucobol() {
    let of_ibm = "there is no program \"MQCONN\"";
    for (dialect, name, shown, told) in [("IBM", "\"MQCONN\"", "", of_ibm), ("IBM", "T", "", of_ibm), ("GC", "\"MQCONN\"", "a\n", "the program in P is called, but it is NULL"), ("GC", "T", "a\n", "the program in P is called, but it is NULL")] {
        let source = format!("IDENTIFICATION DIVISION.\n{}", program(&format!("SET P TO ENTRY {name}\nDISPLAY \"a\"\nCALL P"), "")).replace("NOWHERE", "MQCONN");
        let f = Folder::with(&format!("routine-others-{dialect}-{}", name.len()), &source);
        for (way, ended, out, errors) in f.each_way(&["--format", "FREE", "--dialect", dialect]) {
            let is_refused = dialect == "IBM" && way == "java" && name != "T";
            let told = if is_refused { "the address of MQCONN, which is not among the given programs" } else { told };
            assert!(!ended && out == shown && errors.contains(told) && !errors.contains(OF_ROUTINE), "{dialect} {name} {way}: {out}{errors}");
        }
    }
}

/// PGA-167: the example of docs/using/program-names.md with its remedy: a CALL of the name of a routine of SQLLIB runs in each way of a Pro*COBOL program;
/// with the pointer each way tells the warning, and the CALL ends the run.
#[test]
fn the_call_of_sqllib_by_its_name() {
    let source = "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. M.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n       01 P PROCEDURE-POINTER.\n       01 LEN PIC S9(9) COMP VALUE 1794.\n       01 PRE PIC S9(9) COMP VALUE 0.\n       01 SCA PIC S9(9) COMP VALUE 0.\n       PROCEDURE DIVISION.\n           SET P TO ENTRY \"SQLPRC\"\n           DISPLAY \"address set\"\n           CALL P USING LEN PRE SCA\n           DISPLAY PRE\n           STOP RUN.\n       END PROGRAM M.\n";
    assert!(include_str!("../../../docs/using/program-names.md").replace('\r', "").contains(&source.replace(" M.", " MAIN.")));
    for (name, source, is_called) in [("sqllib-pointer", source.to_string(), false), ("sqllib-name", source.replace("CALL P USING", "CALL \"SQLPRC\" USING"), true)] {
        let f = Folder::with(name, &source);
        for (way, ended, shown, told) in f.each_way(&["--dialect", "MF", "--sql", "oracle"]) {
            assert_eq!((ended, shown.as_str()), (is_called, if is_called { "address set\n+000000007\n" } else { "address set\n" }), "{name} {way}: {told}");
            assert_eq!(told.matches(&format!("SET ... TO ENTRY \"SQLPRC\", {OF_ROUTINE}. A CALL of this address ends the run")).count(), 1, "{name} {way}: {told}");
            assert_eq!(told.contains(&format!("P is called, but it has the address that SET ... TO ENTRY gave for \"SQLPRC\", {OF_ROUTINE}")), !is_called, "{name} {way}: {told}");
        }
    }
}

/// PGA-170: with an answer of `[[calls]]` for SQLPRC the pointer has the address of what is described, and a Pro*COBOL program executes the routine itself
/// for it, in `run` and compiled; `run` tells that the answer is not used. Java takes no `[[calls]]`.
#[test]
fn an_answer_for_a_routine_of_sqllib() {
    let source = "       PROGRAM-ID. M.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n       01 P PROCEDURE-POINTER.\n       01 LEN PIC S9(9) COMP VALUE 1794.\n       01 PRE PIC S9(9) COMP VALUE 0.\n       01 SCA PIC S9(9) COMP VALUE 0.\n       PROCEDURE DIVISION.\n           SET P TO ENTRY \"SQLPRC\"\n           CALL P USING LEN PRE SCA\n           DISPLAY PRE\n           STOP RUN.\n       END PROGRAM M.\n";
    let f = Folder::with("sqllib-answered", source);
    std::fs::write(f.0.join("in.toml"), "format = 1\n[[calls]]\nprogram = \"SQLPRC\"\nreturn-code = 0\n").unwrap();
    for (way, ended, shown, told) in f.each_way(&["--dialect", "MF", "--sql", "oracle"]) {
        assert_eq!((ended, shown.as_str()), if way == "java" { (false, "") } else { (true, "+000000007\n") }, "{way}: {told}");
        assert!(way != "run" || told.contains("not used: the call of SQLPRC in line 2"), "{way}: {told}");
        assert!(way != "java" || told.contains("calls is not taken by a program translated to Java"), "{told}");
    }
}

/// PGA-168: a CALL of CBLTDLI by its name runs with `ims` in the description, in `run` and compiled; Java refuses it (IMS 10 Application Programming
/// Guide, SC18-9698-01, pp. 45-48).
#[test]
fn the_call_of_dl_i_by_its_name_sc18_9698_01() {
    let source = "PROGRAM-ID. M.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 P PROCEDURE-POINTER.\n01 GU PIC X(4) VALUE \"GU\".\n01 A PIC X(10).\nLINKAGE SECTION.\n01 PCB PIC X(36).\nPROCEDURE DIVISION.\nENTRY \"DLITCBL\" USING PCB.\nSET P TO ENTRY \"CBLTDLI\"\nCALL P USING GU PCB A\nDISPLAY A\nSTOP RUN.\nEND PROGRAM M.\n";
    let input = "format = 1\n[[ims.pcbs]]\ntype = \"db\"\nname = \"SHOP\"\ndatabase = \"SHOPDB\"\nprocopt = \"AP\"\n[[ims.databases]]\nname = \"SHOPDB\"\norganization = \"HIDAM\"\n\
                 segments = [{ name = \"CUST\", length = 10, key = { name = \"CUSTNO\", start = 1, length = 3 } }]\nrecords = [[\"CUST\", \"001ALICE  \"]]\n";
    for (name, source, is_called) in [("dli-pointer", source.to_string(), false), ("dli-name", source.replace("CALL P", "CALL \"CBLTDLI\""), true)] {
        let f = Folder::with(name, &source);
        std::fs::write(f.0.join("in.toml"), input).unwrap();
        for (way, ended, shown, told) in f.each_way(&MF) {
            let runs = is_called && way != "java";
            assert_eq!((ended, shown.as_str()), (runs, if runs { "001ALICE  \n" } else { "" }), "{name} {way}: {told}");
            let wanted = match (way, is_called) {
                ("java", _) => "not supported in Java: ",
                (_, false) => "P is called, but it has the address that SET ... TO ENTRY gave for \"CBLTDLI\"",
                _ => "",
            };
            assert!(told.contains(wanted), "{name} {way}: {told}");
        }
    }
}

/// PGA-169: a CALL of a routine for unit tests by its name is executed in a test case, in each way of `cobaltite test` (GUID-E42A30E9); with the pointer
/// that test case alone is in error.
#[test]
fn a_routine_for_unit_tests_by_its_name_guid_e42a30e9() {
    let suite = |call: &str| format!("$set case\nprogram-id. TestCases.\ndata division.\nworking-storage section.\ncopy \"mfunit.cpy\".\n01 p procedure-pointer.\n01 x pic x(9) value z\"by name\".\nprocedure division.\ngoback.\nentry MFU-TC-PREFIX & \"One\".\ngoback returning MFU-PASS-RETURN-CODE.\nentry MFU-TC-PREFIX & \"Two\".\nset p to entry \"MFU_ASSERT_FAIL_Z\"\ncall {call} using x\ngoback returning MFU-PASS-RETURN-CODE.\nend program TestCases.\n");
    let compiled: Option<Vec<String>> = native::options().inspect_err(|why| eprintln!("Skipped: compiled programs: {why}.")).ok().map(|o| std::iter::once("--compiled".to_string()).chain(o.iter().map(|o| o.to_string())).collect());
    let ways = [Some(vec![]), compiled, Some(vec!["--java".to_string()])];
    for (call, state, message) in [("p", "errored", "P is called, but it has the address that SET ... TO ENTRY gave for"), ("\"MFU_ASSERT_FAIL_Z\"", "failed", "by name")] {
        let fixed: String = suite(call).lines().map(|l| if l.starts_with('$') { format!("      {l}\n") } else { format!("       {l}\n") }).collect();
        for way in ways.iter().flatten() {
            let f = Folder::with(&format!("routine-suite-{state}"), &fixed);
            let way: Vec<&str> = way.iter().map(String::as_str).collect();
            let document = f.json(&[&["test", "--json", "-report:noprintfile"], &way[..], &["M.cbl"]].concat());
            assert_eq!((&document["summary"]["passed"], &document["summary"][state]), (&serde_json::json!(1), &serde_json::json!(1)), "{way:?}: {document:#}");
            assert!(document.to_string().to_lowercase().contains(&message.to_lowercase()), "{way:?}: {document:#}");
            assert_eq!(document["diagnostics"].as_array().unwrap().iter().filter(|d| d["id"] == "run.program.routine-address").count(), 1, "{way:?}: {document:#}");
        }
    }
}

/// PGA-163: the warning before the run has an ID of its own in the documents and refuses nothing; `check` without `--for` and `lint` do not tell it.
#[test]
fn a_routine_in_the_documents() {
    let source = program("SET P TO ENTRY \"MQCONN\"\nMOVE \"SQLADR\" TO N\nSET P TO ENTRY N", "");
    let f = Folder::with("routine-document", &source);
    let line = source.lines().position(|l| l.starts_with("SET P")).unwrap() + 1;
    let of = |command: &[&str]| f.json(&[command, &["--json", "--format", "FREE", "--dialect", "MF", "M.cbl"]].concat());
    let told = |document: &serde_json::Value| document["diagnostics"].as_array().unwrap().iter().filter(|d| d["text"].as_str().unwrap().contains(OF_ROUTINE)).cloned().collect::<Vec<_>>();
    for command in [&["run"][..], &["check", "--for", "run,compile"]] {
        let document = of(command);
        let all = told(&document);
        let [d] = &all[..] else { panic!("{command:?}: {document:#}") };
        assert!(d["id"] == "run.program.routine-address" && d["severity"] == "warning" && d["kind"] == "not-executable" && d["refused_by"].is_null() && d["position"]["line"] == line, "{d}");
        assert_eq!(d["text"], format!("SET ... TO ENTRY \"MQCONN\", {OF_ROUTINE}. A CALL of this address ends the run"), "{command:?}");
    }
    assert_eq!(of(&["run"])["exit"], 0);
    for command in ["check", "lint"] {
        assert_eq!(told(&of(&[command])).len(), 0, "{command}");
    }
    // Of `--for` it takes `run` or `compile`: `java` alone does not tell it, nor that ADDRESS OF PROGRAM is NULL.
    let source = program("SET P TO ENTRY \"MQCONN\"\nSET P TO ADDRESS OF PROGRAM \"NOWHERE\"", "");
    let f = Folder::with("routine-for", &source);
    for (asked, told) in [("run", 1), ("compile", 1), ("java", 0)] {
        let document = f.json(&["check", "--json", "--for", asked, "--format", "FREE", "--dialect", "MF", "M.cbl"]);
        for id in ["run.program.routine-address", "run.program.not-given"] {
            assert_eq!(document["diagnostics"].as_array().unwrap().iter().filter(|d| d["id"] == id).count(), told, "{asked} {id}: {document:#}");
        }
    }
}
