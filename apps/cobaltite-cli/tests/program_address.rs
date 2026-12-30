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

    /// The compiled program, made with the rules of Micro Focus and run with the description `in.toml`: what it told when it was made and when it ran.
    fn compiled_with_input(&self) -> Option<(String, Output)> {
        let options = native::options().inspect_err(|why| eprintln!("Skipped: compiled programs: {why}.")).ok()?;
        let made = Command::new(env!("CARGO_BIN_EXE_cobaltite")).args(["compile", "--format", "FREE", "--dialect", "MF"]).args(options).args(["-o", "program", "M.cbl"]).current_dir(&self.0).output().unwrap();
        assert!(made.status.success(), "{}", String::from_utf8_lossy(&made.stderr));
        let o = Command::new(self.0.join("program")).env("COBALTITE_INPUT", "in.toml").current_dir(&self.0).output().unwrap();
        Some((String::from_utf8_lossy(&made.stderr).to_string(), o))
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
/// each; a name in an item, and a literal which only the settled reading makes NULL, at the end of the run with how often, once for each text.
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
        ("settled", format!("$SET CASE\n{}", program("CALL \"sub\" SET P TO ADDRESS OF PROGRAM \"SUB\"", SUB)), vec![format!("{} (reached 1 times)", literal("SUB"))]),
        // The point ends the run, and nothing is said of NULL.
        ("point", format!("$SET CASE\n{}", program("SET P TO ADDRESS OF PROGRAM \"SUB\"", SUB)), vec![]),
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
    assert_eq!(count("letters", &format!("$SET CASE\n{}", program(&conditions("sub"), SUB)), "run.program.letters"), 3);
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

const OF_ROUTINE: &str = "a routine of the run-time system, which Cobaltite executes only for a CALL of its name";

/// PGA-160: what `[[calls]]` of the description answers has an address which CALL can use, also for a routine of the run-time system (as LIB-051).
#[test]
fn a_routine_which_the_description_answers_lib_051() {
    let f = Folder::with("routine-described", &program("SET P TO ENTRY \"MQCONN\"\nCALL P USING N\nDISPLAY N(1:1)", ""));
    std::fs::write(f.0.join("in.toml"), "format = 1\n[[calls]]\nprogram = \"MQCONN\"\n[calls.sets]\nN = \"k\"\n").unwrap();
    let o = f.cobaltite(&["run", "--format", "FREE", "--dialect", "MF", "--input", "in.toml", "M.cbl"]);
    let errors = String::from_utf8_lossy(&o.stderr);
    assert!(String::from_utf8_lossy(&o.stdout) == "k\n" && !errors.contains(OF_ROUTINE), "{errors}");
    if let Some((made, o)) = f.compiled_with_input() {
        assert_eq!(made.matches(OF_ROUTINE).count(), 1, "{made}");
        assert_eq!(String::from_utf8_lossy(&o.stdout), "k\n", "{}", String::from_utf8_lossy(&o.stderr));
    }
}

/// PGA-161: with `[opentp1]` too a pointer does not call CBLDCRPC, and a CALL of its name in the place of the pointer does (OPEN gives 00000, PCBL0124
/// of OpenTP1 3000-3-D55-A0).
#[test]
fn a_routine_is_executed_for_a_call_of_its_name_pcbl0124() {
    let area = "01 A.\n02 C PIC X(8) VALUE \"OPEN\".\n02 R PIC X(5).\n02 FILLER PIC X(3).\n02 D PIC S9(9) COMP VALUE 0.\n02 E PIC S9(9) COMP VALUE 0.\n02 G PIC X(64).\n";
    let by_pointer = program("SET P TO ENTRY \"CBLDCRPC\"\nCALL P USING A\nDISPLAY R", "").replace("PROCEDURE DIVISION", &format!("{area}PROCEDURE DIVISION"));
    for (name, source, is_called) in [("routine-pointer", by_pointer.clone(), false), ("routine-name", by_pointer.replace("CALL P", "CALL \"CBLDCRPC\""), true)] {
        let f = Folder::with(name, &source);
        std::fs::write(f.0.join("in.toml"), "format = 1\n[opentp1]\natomic-update = true\n").unwrap();
        let o = f.cobaltite(&["run", "--format", "FREE", "--dialect", "MF", "--input", "in.toml", "M.cbl"]);
        let (shown, errors) = (String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr));
        assert_eq!((o.status.success(), shown.as_ref()), (is_called, if is_called { "00000\n" } else { "" }), "{name}: {errors}");
        assert_eq!(errors.contains(&format!("P is called, but it has the address that SET ... TO ENTRY gave for \"CBLDCRPC\", {OF_ROUTINE}")), !is_called, "{name}: {errors}");
    }
}

/// PGA-162: the address of an error procedure is a rule of Micro Focus alone (HRLHLHPDFC03).
#[test]
fn a_routine_in_ibm_and_gnucobol() {
    let source = format!("IDENTIFICATION DIVISION.\n{}", program("SET P TO ENTRY \"MQCONN\"\nDISPLAY \"a\"\nCALL P", ""));
    let f = Folder::with("routine-others", &source);
    for (dialect, shown, told) in [("IBM", "", "there is no program \"MQCONN\""), ("GC", "a\n", "the program in P is called, but it is NULL")] {
        let o = f.cobaltite(&["run", "--format", "FREE", "--dialect", dialect, "M.cbl"]);
        let errors = String::from_utf8_lossy(&o.stderr);
        assert!(!o.status.success() && String::from_utf8_lossy(&o.stdout) == shown && errors.contains(told) && !errors.contains(OF_ROUTINE), "{dialect}: {errors}");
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
        assert_eq!(d["text"], format!("SET ... TO ENTRY \"MQCONN\", {OF_ROUTINE}. A CALL of the pointer ends the run"), "{command:?}");
    }
    assert_eq!(of(&["run"])["exit"], 0);
    for command in ["check", "lint"] {
        assert_eq!(told(&of(&[command])).len(), 0, "{command}");
    }
    // In a suite, before its cases (GUID-E6B7EBE0): the routines for unit tests are such ones too, and a CALL of the name is executed.
    let suite = |call: &str| format!("$set case\nprogram-id. TestCases.\ndata division.\nworking-storage section.\ncopy \"mfunit.cpy\".\n01 p procedure-pointer.\n01 x pic x(9) value z\"by name\".\nprocedure division.\ngoback.\nentry MFU-TC-PREFIX & \"One\".\ngoback returning MFU-PASS-RETURN-CODE.\nentry MFU-TC-PREFIX & \"Two\".\nset p to entry \"MFU_ASSERT_FAIL_Z\"\ncall {call} using x\ngoback returning MFU-PASS-RETURN-CODE.\nend program TestCases.\n");
    for (call, message) in [("p", "P is called, but it has the address that SET ... TO ENTRY gave for"), ("\"MFU_ASSERT_FAIL_Z\"", "by name")] {
        let fixed: String = suite(call).lines().map(|l| if l.starts_with('$') { format!("      {l}\n") } else { format!("       {l}\n") }).collect();
        let f = Folder::with("routine-suite", &fixed);
        let document = f.json(&["test", "--json", "-report:noprintfile", "M.cbl"]);
        assert_eq!(told(&document).iter().filter(|d| d["id"] == "run.program.routine-address").count(), 1, "{document:#}");
        assert!(document.to_string().to_lowercase().contains(&message.to_lowercase()), "{document:#}");
        // The other test case goes on.
        assert!(document.to_string().contains("MFUT_One"), "{document:#}");
    }
}
