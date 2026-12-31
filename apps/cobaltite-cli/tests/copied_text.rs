//! Where text came from which COPY, EXEC SQL INCLUDE, `-INC` or `++INCLUDE` copied in: the rows of design/cases/copied-text.tsv, by their ids.
//! Each program is written with its members into a folder of its own and goes through the ways its row names. The counts of coverage are in
//! coverage.rs, the flow trace is in flow_trace.rs.

mod native;
mod parallel;

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

use serde_json::{json, Value};

const ORACLE: &str = "dialect = \"mf\"\nsql = \"oracle\"";
const LIBRARIES: &str = "dialect = \"mf\"\ndirectives = [\"LIBRARIAN\\\"2\\\"\", \"PANVALET\\\"2\\\"\"]";

/// The members, in fixed format.
const MEMBERS: &[(&str, &str)] = &[
    ("DISP", "           DISPLAY 'P'.\n"),
    ("PARA", "           CALL 'NOPROG'.\n"),
    ("OUTR", "           EXEC SQL INCLUDE PARA END-EXEC.\n"),
    ("OUTC", "           COPY PARA.\n"),
    ("OUTD", "           EXEC SQL INCLUDE DISP END-EXEC.\n           COPY DISP.\n"),
    ("OUTU", "           EXEC SQL INCLUDE UND END-EXEC.\n"),
    ("UND", "           DISPLAY NOT-THERE.\n"),
    ("RP", "           DISPLAY TXT.\n           DISPLAY 'K'.\n"),
    ("IFS", "           IF W = 'A'\n               DISPLAY 'Y'\n           ELSE\n               DISPLAY 'N'\n           END-IF.\n"),
    ("WHN", "               WHEN 'A'\n"),
    ("B", "       01 B1 PIC X(4).\n"),
    ("CV", "       01 CV1 PIC X(4).\n"),
    ("HV", "       01 HV1 PIC X(4).\n"),
    ("NESI", "           COPY CV.\n           EXEC SQL INCLUDE HV END-EXEC.\n"),
    ("N", "       01 ONE PIC X.\n       COPY S REPLACING ==SLV== BY ==01==.\n       RLV FOUR PIC X.\n"),
    ("S", "       SLV TWO PIC X.\n       01 THREE PIC X.\n"),
    ("SEVEN", "           MOVE 7 TO R.\n"),
];

fn include(name: &str) -> String {
    format!("           EXEC SQL INCLUDE {name} END-EXEC.\n")
}

fn copy(name: &str) -> String {
    format!("           COPY {name}.\n")
}

/// A program with W and V, whose PROCEDURE DIVISION begins on line 7 with its first statement.
fn program(name: &str, statements: &str) -> String {
    format!("       IDENTIFICATION DIVISION.\n       PROGRAM-ID. {name}.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n       01 W PIC X(4). 01 V PIC X(4).\n       PROCEDURE DIVISION.\n{statements}           STOP RUN.\n")
}

/// The same with these items from line 5 on.
fn with_items(name: &str, items: &str) -> String {
    format!("       IDENTIFICATION DIVISION.\n       PROGRAM-ID. {name}.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n{items}       PROCEDURE DIVISION.\n           STOP RUN.\n")
}

/// A folder with a project and the members, which is there until the test succeeded.
struct Project(PathBuf);

impl Project {
    fn new(name: &str, settings: &str) -> Project {
        let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("copied-text-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(folder.join("copy")).unwrap();
        fs::write(folder.join("cobaltite.toml"), format!("[project]\nname = \"p\"\nsources = [\".\"]\n[source]\nformat = \"fixed\"\n{settings}\n[copybooks]\npaths = [\"copy\"]\n")).unwrap();
        MEMBERS.iter().for_each(|(name, text)| fs::write(folder.join(format!("copy/{name}.cpy")), text).unwrap());
        Project(folder)
    }

    /// Writes the source `<name>.cbl`.
    fn with(&self, name: &str, text: &str) -> &Project {
        fs::write(self.0.join(format!("{name}.cbl")), text).unwrap();
        self
    }

    fn output(&self, mut command: Command) -> Output {
        command.current_dir(&self.0).stdin(Stdio::null()).env_remove("ORACLE_HOME").output().unwrap()
    }

    fn cobaltite(&self, command: &str, more: &[&str]) -> Output {
        let mut c = Command::new(env!("CARGO_BIN_EXE_cobaltite"));
        c.args([command, "--project", "."]).args(more);
        self.output(c)
    }

    fn run(&self, name: &str) -> Output {
        self.cobaltite("run", &[&format!("{name}.cbl")])
    }

    /// Compiles `<name>.cbl` to `<name>.exe`; none where nothing can be compiled.
    fn compile(&self, name: &str) -> Option<Output> {
        let options = native::options().map_err(|why| eprintln!("Skipped: compiled programs: {why}.")).ok()?;
        let mut words: Vec<String> = options.to_vec();
        words.extend(["-o".into(), format!("{name}.exe"), format!("{name}.cbl")]);
        Some(self.cobaltite("compile", &words.iter().map(String::as_str).collect::<Vec<_>>()))
    }

    fn compiled(&self, name: &str) -> Option<Output> {
        let made = self.compile(name)?;
        assert!(made.status.success(), "{name}: {}", shown(&made));
        Some(self.output(Command::new(self.0.join(format!("{name}.exe")))))
    }

    /// Translates these sources, each a run of its own, and gives what each does in Java.
    fn java(&self, names: &[String]) -> Vec<Output> {
        let files: Vec<String> = names.iter().map(|n| format!("{n}.cbl")).collect();
        let words: Vec<&str> = ["--classes", "-o", "java"].into_iter().chain(files.iter().map(String::as_str)).collect();
        let made = self.cobaltite("java", &words);
        assert!(made.status.success(), "{}", shown(&made));
        let start = |name: &String| {
            let mut c = Command::new("java");
            c.args(["-XX:-UsePerfData", "-cp", "java"]).arg(format!("{}{}", &name[..1], name[1..].to_lowercase()));
            self.output(c)
        };
        names.iter().map(start).collect()
    }

    /// `position.copy` of the first message with this text in the JSON of a command.
    fn copy_told(&self, command: &str, name: &str, text: &str) -> Value {
        let out = self.cobaltite(command, &["--json", &format!("{name}.cbl")]);
        let all: Value = serde_json::from_slice(&out.stdout).unwrap_or_else(|e| panic!("{name}: {e}: {}", shown(&out)));
        let told = find(&all, &|v| v["text"].as_str().is_some_and(|t| t.contains(text)) && v["position"].is_object());
        told.unwrap_or_else(|| panic!("{name}: {text} is not in {all}"))["position"]["copy"].clone()
    }

    /// The vertices and edges of the graph of the project.
    fn graph(&self) -> Vec<Value> {
        let out = self.cobaltite("analyze", &["--compress", "none", "-o", "graph"]);
        assert!(out.status.success(), "{}", shown(&out));
        fs::read_to_string(self.0.join("graph/graph.ndjson")).unwrap().lines().map(|l| serde_json::from_str(l).unwrap()).collect()
    }

    fn done(self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}

fn shown(o: &Output) -> String {
    format!("{:?}\n{}{}", o.status.code(), String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr))
}

fn find<'a>(v: &'a Value, is: &dyn Fn(&Value) -> bool) -> Option<&'a Value> {
    if is(v) {
        return Some(v);
    }
    match v {
        Value::Array(all) => all.iter().find_map(|v| find(v, is)),
        Value::Object(all) => all.values().find_map(|v| find(v, is)),
        _ => None,
    }
}

/// The steps as the JSON output has them, from `file:line:column`.
fn steps(all: &[&str]) -> Value {
    let step = |s: &&str| {
        let [file, line, column] = s.split(':').collect::<Vec<_>>()[..] else { panic!("{s}") };
        json!({ "file": file, "line": line.parse::<u32>().unwrap(), "column": column.parse::<u32>().unwrap() })
    };
    Value::Array(all.iter().map(step).collect())
}

/// CPT-001 to CPT-008 and CPT-010 (Pro*COBOL Programmer's Guide 26, p. 54; HRDBRHESQL0J; SC27-8859-02, PDF p. 2140; HRLHLHCOMP02, HRLHLHCOMP0H,
/// HRLHLHCOMP0I): a run which stops in a member names the statements which copied it in, the outermost first, and compiled programs and Java
/// stop at the same place of the member. CPT-013 and CPT-014: what is refused before the run is told once, at the first text.
#[test]
fn places_of_run() {
    let over = |first: String, second: String| format!("           GO TO B.\n       A.\n{first}       B.\n{second}");
    let four = || {
        vec![
            ("INCL", include("PARA"), vec!["INCL.cbl:7:12"]),
            ("NESTED", include("OUTR"), vec!["NESTED.cbl:7:12", "copy/OUTR.cpy:1:12"]),
            ("COPIES", include("OUTC"), vec!["COPIES.cbl:7:12", "copy/OUTC.cpy:1:12"]),
            ("COPYINCL", over(copy("PARA"), include("PARA")), vec!["COPYINCL.cbl:11:12"]),
        ]
    };
    let mut oracle = four();
    oracle.push(("INCLCOPY", over(include("PARA"), copy("PARA")), vec!["INCLCOPY.cbl:11:12"]));
    oracle.push(("INCLINCL", over(include("PARA"), include("PARA")), vec!["INCLINCL.cbl:11:12"]));
    let libraries = vec![("LIBR", "-INC PARA\n".to_string(), vec!["LIBR.cbl:7:1"]), ("PANV", "      *++INCLUDE PARA\n".to_string(), vec!["PANV.cbl:7:8"])];
    let groups = [
        ("oracle", ORACLE, oracle),
        ("libraries", LIBRARIES, libraries),
        ("openesql", "dialect = \"mf\"\nsql = \"openesql\"", four()),
        ("db2", "dialect = \"ibm\"\nsql = \"db2\"", four()),
        ("mf", "dialect = \"mf\"", four()),
        ("gc", "dialect = \"gc\"", four()),
    ];
    parallel::each(&groups, || (), |_, (group, settings, programs)| {
        let project = Project::new(&format!("run-{group}"), settings);
        let names: Vec<String> = programs.iter().map(|p| p.0.to_string()).collect();
        programs.iter().for_each(|(name, statements, _)| { project.with(name, &program(name, statements)); });
        let java = project.java(&names);
        for ((name, _, expected), java) in programs.iter().zip(java) {
            assert_eq!(project.copy_told("run", name, "there is no program \"NOPROG\""), steps(expected), "{group} {name}");
            for (way, out) in [("run", Some(project.run(name))), ("compiled", project.compiled(name)), ("java", Some(java))] {
                let Some(out) = out else { continue };
                let told = String::from_utf8_lossy(&out.stderr).replace('\\', "/");
                assert!(!out.status.success() && told.contains("PARA.cpy:1:12: ") && told.contains("there is no program \"NOPROG\""), "{group} {name} {way}: {}", shown(&out));
            }
        }
        project.done();
    });

    let project = Project::new("refused", ORACLE);
    for (name, first) in [("UNDTWICE", include("UND")), ("UNDCOPY", copy("UND"))] {
        project.with(name, &program(name, &format!("{first}{}", include("UND"))));
        assert_eq!(project.copy_told("run", name, "NOT-THERE"), steps(&[&format!("{name}.cbl:7:12")]), "{name}");
        let java = project.cobaltite("java", &["-o", "java", &format!("{name}.cbl")]);
        for (way, out) in [("run", Some(project.run(name))), ("compile", project.compile(name)), ("java", Some(java))] {
            let Some(out) = out else { continue };
            let told = String::from_utf8_lossy(&out.stderr).replace('\\', "/");
            assert!(!out.status.success() && out.stdout.is_empty() && told.matches("UND.cpy:1:20: ").count() == 1 && told.contains("NOT-THERE"), "{name} {way}: {}", shown(&out));
        }
    }
    project.done();
}

/// An EVALUATE of `subject` whose WHEN is `when`, which displays the subject.
fn evaluate(subject: &str, when: &str) -> String {
    format!("           EVALUATE {subject}\n{when}               DISPLAY '{subject}'\n           END-EVALUATE.\n")
}

/// CPT-015 to CPT-019, CPT-021, CPT-022, CPT-041 and CPT-042 (Pro*COBOL Programmer's Guide 26, p. 54; HRLHLHCOMP02, HRLHLHCOMP0H, HRLHLHCOMP0I): each text of a
/// member which is copied in several times is executed once, in all ways, and a WHEN asks for the subject of its own EVALUATE.
#[test]
fn texts_copied_twice() {
    let (i, c) = (include("DISP"), copy("DISP"));
    let when = |statement: String| statement.replace(".\n", "\n");
    let set = |values: &str| format!("           MOVE 'A' TO W. MOVE '{values}' TO V.\n");
    let two = |first: &str, second: &str| format!("{}{}{}", set("B"), evaluate("W", first), evaluate("V", second));
    let whole = |name: &str, statements: String| (name.to_string(), program(name, &statements));
    let calls = program("CALLS", &format!("{i}           CALL 'INNER'.\n")) + "       END PROGRAM CALLS.\n" + &program("INNER", &i).replace("STOP RUN", "GOBACK") + "       END PROGRAM INNER.\n";
    let oracle = vec![
        (whole("TWOINCL", format!("{i}{i}")), "P\nP\n"),
        (whole("COPYINCL", format!("{c}{i}")), "P\nP\n"),
        (whole("THREE", format!("{i}{i}{i}")), "P\nP\nP\n"),
        (whole("INCLCOPY", format!("{i}{c}")), "P\nP\n"),
        (whole("TWOCOPY", format!("{c}{c}")), "P\nP\n"),
        (whole("REPLACED", "           COPY RP REPLACING ==TXT== BY =='A'==.\n           COPY RP REPLACING ==TXT== BY =='B'==.\n".into()), "A\nK\nB\nK\n"),
        (whole("BRANCHES", format!("           MOVE 'A' TO W.\n{0}           MOVE 'B' TO W.\n{0}", include("IFS"))), "Y\nN\n"),
        (whole("WITHIN", format!("           IF W = SPACE\n{0}           END-IF.\n{0}", when(include("SHOWP")))), "P\nP\n"),
        (whole("NESTED", include("OUTD").repeat(2)), "P\nP\nP\nP\n"),
        (("CALLS".into(), calls), "P\nP\n"),
        (whole("WHENS", two(&when(include("WHN")), &when(include("WHN")))), "W\n"),
        (whole("WHENCOPY", two(&copy("WHN"), &when(include("WHN")))), "W\n"),
    ];
    let libraries = vec![
        (whole("TWOINC", "-INC DISP\n-INC DISP\n".into()), "P\nP\n"),
        (whole("COPYINC", format!("{c}-INC DISP\n")), "P\nP\n"),
        (whole("TWOPAN", "       ++INCLUDE DISP\n       ++INCLUDE DISP\n".into()), "P\nP\n"),
        (whole("COMMENTS", format!("      *++INCLUDE DISP\n{c}      *++INCLUDE DISP\n")), "P\nP\nP\n"),
    ];
    parallel::each(&[("oracle", ORACLE, oracle), ("libraries", LIBRARIES, libraries)], || (), |_, (group, settings, programs)| {
        let project = Project::new(&format!("twice-{group}"), settings);
        // Without a period, as it is within a statement.
        fs::write(project.0.join("copy/SHOWP.cpy"), "           DISPLAY 'P'\n").unwrap();
        programs.iter().for_each(|((name, text), _)| { project.with(name, text); });
        let names: Vec<String> = programs.iter().map(|p| p.0 .0.clone()).collect();
        for (((name, _), expected), java) in programs.iter().zip(project.java(&names)) {
            for (way, out) in [("run", Some(project.run(name))), ("compiled", project.compiled(name)), ("java", Some(java))] {
                let Some(out) = out else { continue };
                assert_eq!((out.status.success(), String::from_utf8_lossy(&out.stdout).replace("\r\n", "\n").as_str()), (true, *expected), "{name} {way}: {}", shown(&out));
            }
        }
        project.done();
    });
}

/// CPT-020 (HRLHLHCOMP03): a statement which REPLACE writes as a whole has the place of the text in REPLACE, so two of them have one place. The run and the
/// compiled program execute both; Java finds what a statement means by its place, and refuses them.
#[test]
fn a_statement_which_replace_writes_twice() {
    let project = Project::new("statement", ORACLE);
    let text = format!("       REPLACE ==SHOW== BY ==DISPLAY 'A'==.\n{}", program("SHOWN", "           SHOW.\n           SHOW.\n"));
    project.with("SHOWN", &text);
    for out in [Some(project.run("SHOWN")), project.compiled("SHOWN")].into_iter().flatten() {
        assert_eq!(String::from_utf8_lossy(&out.stdout).replace("\r\n", "\n"), "A\nA\n", "{}", shown(&out));
    }
    let java = project.cobaltite("java", &["-o", "java", "SHOWN.cbl"]);
    let refusal = "not supported in Java: two statements at the same place of the source, brought in by the same COPY statements";
    assert!(!java.status.success() && String::from_utf8_lossy(&java.stderr).contains(refusal) && !project.0.join("java").exists(), "{}", shown(&java));
    project.done();
}

/// CPT-043 (HRLHLHCOMP03): a WHEN which REPLACE writes in two EVALUATE asks for the subject of each. Not so in Java (CPT-044).
#[test]
fn a_when_which_replace_writes_twice() {
    let project = Project::new("when", ORACLE);
    let isa = "               ISA\n";
    let statements = format!("           MOVE 'A' TO W. MOVE 'B' TO V.\n{}{}", evaluate("W", isa), evaluate("V", isa));
    project.with("WHENS", &format!("       REPLACE ==ISA== BY ==WHEN 'A'==.\n{}", program("WHENS", &statements)));
    for out in [Some(project.run("WHENS")), project.compiled("WHENS")].into_iter().flatten() {
        assert_eq!(String::from_utf8_lossy(&out.stdout).replace("\r\n", "\n"), "W\n", "{}", shown(&out));
    }
    project.done();
}

/// CPT-023 (design/copied-text.md, Data): an INCLUDE which was done has no node in the tree, so a function of the user whose statement comes by one, and an INCLUDE in
/// area A with AREACHECK, run.
#[test]
fn no_node_for_an_include() {
    let project = Project::new("no-node", ORACLE);
    let function = format!(
        "       IDENTIFICATION DIVISION.\n       FUNCTION-ID. SEVENTH.\n       DATA DIVISION.\n       LINKAGE SECTION.\n       01 R PIC 9.\n       PROCEDURE DIVISION RETURNING R.\n{}           GOBACK.\n       END FUNCTION SEVENTH.\n\
         \x20      IDENTIFICATION DIVISION.\n       PROGRAM-ID. ASKS.\n       ENVIRONMENT DIVISION.\n       CONFIGURATION SECTION.\n       REPOSITORY.\n           FUNCTION SEVENTH.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n       01 W PIC 9.\n       PROCEDURE DIVISION.\n           MOVE SEVENTH TO W. DISPLAY W.\n           STOP RUN.\n       END PROGRAM ASKS.\n",
        include("SEVEN")
    );
    let area = format!("      $SET AREACHECK\n{}", program("AREA1", "           DISPLAY 'A'.\n       EXEC SQL INCLUDE DISP END-EXEC.\n"));
    project.with("ASKS", &function).with("AREA1", &area);
    for (name, expected) in [("ASKS", "7\n"), ("AREA1", "A\nP\n")] {
        let out = project.run(name);
        assert_eq!((out.status.success(), String::from_utf8_lossy(&out.stdout).replace("\r\n", "\n").as_str()), (true, expected), "{name}: {}", shown(&out));
    }
    project.done();
}

/// The `copy` of the vertices of this kind, each with the end of its id, in the order of the graph; or of the edges of this label, with the end of the vertex they go to.
fn copies(graph: &[Value], kind: &str, program: &str) -> Vec<String> {
    let of = |v: &Value| {
        let id = match v["type"].as_str() {
            Some("node") => v["labels"][0].as_str().filter(|l| *l == kind).and(v["id"].as_str()),
            _ => v["label"].as_str().filter(|l| *l == kind).and(v["end"]["id"].as_str()),
        };
        let from = v["start"]["id"].as_str().or(v["id"].as_str()).unwrap_or_default();
        let is_in = |id: &str| id.split(':').nth(1).is_some_and(|n| n == program || n.starts_with(&format!("{program}/")));
        let steps: Vec<&str> = v["properties"]["copy"].as_array().into_iter().flatten().map(|c| c.as_str().unwrap()).collect();
        id.filter(|_| is_in(from)).map(|id| format!("{} {}", id.rsplit(['/', '#', ':']).next().unwrap(), steps.join(" ")).trim_end().to_string())
    };
    graph.iter().filter_map(of).collect()
}

/// CPT-024 to CPT-027, CPT-029 and CPT-033 (docs/ai/graph-export/README.md, "Positions"; HRLHLHCOMP02, HRLHLHCOMP03, HRLHLHCOMP0C, HRLHLHCOMP0H, HRLHLHCOMP0I): `copy` of each
/// vertex and edge has the statements which copied its first word in.
#[test]
fn places_of_the_graph() {
    let project = Project::new("graph", ORACLE);
    let twice = |first: &str| format!("{first}{}", include("DISP"));
    project.with("TWOINCL", &program("TWOINCL", &twice(&include("DISP")))).with("COPYINCL", &program("COPYINCL", &twice(&copy("DISP"))));
    project.with("ITEMSCI", &with_items("ITEMSCI", &format!("{}{}", copy("CV"), include("CV")))).with("ITEMSIC", &with_items("ITEMSIC", &format!("{}{}", include("B"), copy("B"))));
    project.with("NESTED", &with_items("NESTED", &include("NESI").repeat(2)));
    let graph = project.graph();
    for name in ["TWOINCL", "COPYINCL"] {
        assert_eq!(copies(&graph, "Statement", name), [format!("1 {name}.cbl:7:12"), format!("2 {name}.cbl:8:12"), "3".to_string()]);
    }
    let sorted = |mut all: Vec<String>| { all.sort(); all };
    let items = |name: &str| sorted(copies(&graph, "DataItem", name).iter().map(|i| i.split_once(' ').map_or(String::new(), |(_, steps)| steps.to_string())).collect());
    assert_eq!(items("ITEMSCI"), ["ITEMSCI.cbl:5:12", "ITEMSCI.cbl:6:12"]);
    assert_eq!(items("ITEMSIC"), ["ITEMSIC.cbl:5:12", "ITEMSIC.cbl:6:12"]);
    assert_eq!(items("NESTED"), ["NESTED.cbl:5:12 copy/NESI.cpy:1:12", "NESTED.cbl:5:12 copy/NESI.cpy:2:12", "NESTED.cbl:6:12 copy/NESI.cpy:1:12", "NESTED.cbl:6:12 copy/NESI.cpy:2:12"]);
    assert_eq!(sorted(copies(&graph, "COPIES", "NESTED")), ["CV.cpy NESTED.cbl:5:12", "CV.cpy NESTED.cbl:6:12", "HV.cpy NESTED.cbl:5:12", "HV.cpy NESTED.cbl:6:12", "NESI.cpy", "NESI.cpy"]);
    project.done();

    // GnuCOBOL, as Micro Focus allows REPLACING in only one of the COPY statements which stand in each other (HRLHLHCOMP02).
    let project = Project::new("graph-replacing", "dialect = \"gc\"");
    project.with("WRITTEN", &("       REPLACE ==RLV== BY ==01==.\n".to_string() + &with_items("WRITTEN", "       COPY N REPLACING ==ONE== BY ==UNO==.\n")));
    let graph = project.graph();
    // UNO, whose level is a word of N.cpy; TWO, whose level is a word of the COPY in N.cpy; THREE of S.cpy; FOUR, whose level is a word of the program.
    let of = |item: &str| {
        let v = graph.iter().find(|v| v["labels"][0] == "DataItem" && v["id"].as_str().unwrap().contains("WRITTEN") && v["properties"]["name"] == item).unwrap_or_else(|| panic!("{item}"));
        let p = &v["properties"];
        (p["file"].as_str().unwrap().to_string(), p["line"].as_u64().unwrap(), p["copy"].as_array().cloned().unwrap_or_default())
    };
    let at = |file: &str, line: u64, copy: &[&str]| (file.to_string(), line, copy.iter().map(|c| json!(c)).collect::<Vec<_>>());
    let (outer, inner) = ("WRITTEN.cbl:6:8", "copy/N.cpy:2:8");
    assert_eq!([of("UNO"), of("TWO"), of("THREE"), of("FOUR")], [at("copy/N.cpy", 1, &[outer]), at("copy/N.cpy", 2, &[outer]), at("copy/S.cpy", 2, &[outer, inner]), at("WRITTEN.cbl", 1, &[])]);
    project.done();

    let project = Project::new("graph-libraries", LIBRARIES);
    project.with("ITEMS", &with_items("ITEMS", &format!("{}-INC CV\n       ++INCLUDE HV\n      *++INCLUDE CV\n", copy("CV"))));
    let mut found: Vec<String> = copies(&project.graph(), "DataItem", "ITEMS").iter().map(|i| i.split_once(' ').unwrap().1.to_string()).collect();
    found.sort();
    assert_eq!(found, ["ITEMS.cbl:5:12", "ITEMS.cbl:6:1", "ITEMS.cbl:7:8", "ITEMS.cbl:8:8"]);
    project.done();

    let project = Project::new("graph-basis", &ORACLE.replace("sql = \"oracle\"", "sql = \"oracle\"\ndirectives = [\"PREPROCESS(BASIS)\"]\n[unspecified.rules]\nUSR003 = \"unguaranteed\""));
    let subject = with_items("SUBJ", &format!("{}       01 OWN PIC X.\n", include("CV")));
    fs::create_dir_all(project.0.join("subject")).unwrap();
    fs::write(project.0.join("subject/SUBJ.txt"), subject.lines().enumerate().map(|(i, l)| format!("{:06}{}\n", (i + 1) * 100, &l[6..])).collect::<String>()).unwrap();
    project.with("CONTROL", "       BASIS \"subject/SUBJ.txt\"\n       INSERT 000600\n       01 PUT PIC X.\n");
    let graph = project.graph();
    let of = |item: &str| {
        let v = graph.iter().find(|v| v["labels"][0] == "DataItem" && v["properties"]["name"] == item).unwrap_or_else(|| panic!("{item} is not in {graph:?}"));
        v["properties"]["copy"].as_array().cloned().unwrap_or_default()
    };
    assert_eq!((of("CV1"), of("OWN"), of("PUT")), (vec![json!("subject/SUBJ.txt:5:12")], vec![], vec![]));
    project.done();
}

/// CPT-045 to CPT-049 (HRLHLHCOMP02; Pro*COBOL Programmer's Guide 26, p. 54): text which is separated or put together anew keeps by which statement it was copied in: behind a literal
/// which is closed in column 72 and continued with two quotation marks, behind a comment with a quotation mark in EXEC SQL, and a word whose end REPLACING TRAILING writes. A
/// word whose start REPLACING LEADING writes has the place of its operand in the program, and no `copy`. In the run, compiled and in Java, in coverage and in the graph.
#[test]
fn texts_which_are_put_together_anew() {
    let project = Project::new("joined", ORACLE);
    let literal = |start: &str| format!("{start}{}'\n", "X".repeat(71 - start.len()));
    let long = |start: &str| format!("{}'B\n", "X".repeat(71 - start.len()));
    let display = "           DISPLAY '";
    let member = |name: &str, text: String| fs::write(project.0.join(format!("copy/{name}.cpy")), text).unwrap();
    member("CLOSED", format!("{}      -    ''B'. DISPLAY 'C'.\n", literal(display)));
    let when = "               WHEN 'Z' DISPLAY '";
    member("WHENS", format!("{}      -    ''B' WHEN 'A'\n", literal(when)));
    member("COMMENT", "           EXEC SQL WHENEVER SQLERROR\n               CONTINUE /* don't */ END-EXEC. DISPLAY 'C'.\n".into());
    member("TRAIL", "       PARA-OLD.\n           DISPLAY 'T'.\n".into());
    member("LEAD", "       OLD-PARA.\n           DISPLAY 'T'.\n".into());
    let set = "           MOVE 'A' TO W. MOVE 'B' TO V.\n";
    let evaluates = |statement: &str| format!("{set}{}{}", evaluate("W", statement), evaluate("V", statement));
    let sqlca = |name: &str, statements: String| program(name, &statements).replace("       PROCEDURE", "           EXEC SQL INCLUDE SQLCA END-EXEC.\n       PROCEDURE");
    let (closed, twice) = (format!("{}C\n", long(display)), |text: &str| text.repeat(2));
    // The name, the program, what it shows, and for each line of a member the lines of the statements which copied it in.
    let programs: Vec<(&str, String, String, &str, u64, Vec<u64>)> = vec![
        ("CLOSEDC", program("CLOSEDC", &twice(&copy("CLOSED"))), twice(&closed), "copy/CLOSED.cpy", 2, vec![7, 8]),
        ("CLOSEDI", program("CLOSEDI", &twice(&include("CLOSED"))), twice(&closed), "copy/CLOSED.cpy", 2, vec![7, 8]),
        ("WHENC", program("WHENC", &evaluates(&copy("WHENS"))), "W\n".into(), "copy/WHENS.cpy", 2, vec![9, 13]),
        ("WHENI", program("WHENI", &evaluates(&include("WHENS").replace(".\n", "\n"))), "W\n".into(), "copy/WHENS.cpy", 2, vec![9, 13]),
        ("COMMENTI", sqlca("COMMENTI", twice(&include("COMMENT"))), "C\nC\n".into(), "copy/COMMENT.cpy", 2, vec![8, 9]),
        ("TRAILING", program("TRAILING", "           COPY TRAIL REPLACING TRAILING ==-OLD== BY ==-NEW==.\n"), "T\n".into(), "copy/TRAIL.cpy", 1, vec![7]),
        ("LEADING", program("LEADING", "           COPY LEAD REPLACING LEADING ==OLD-== BY ==NEW-==.\n"), "T\n".into(), "LEADING.cbl", 7, vec![]),
    ];
    programs.iter().for_each(|(name, text, ..)| { project.with(name, text); });
    let names: Vec<String> = programs.iter().map(|p| p.0.to_string()).collect();
    let java = project.java(&names);
    let graph = project.graph();
    for ((name, _, expected, file, line, copied_at), java) in programs.iter().zip(java) {
        for (way, out) in [("run", Some(project.run(name))), ("compiled", project.compiled(name)), ("java", Some(java))] {
            let Some(out) = out else { continue };
            assert_eq!((out.status.success(), String::from_utf8_lossy(&out.stdout).replace("\r\n", "\n")), (true, expected.clone()), "{name} {way}: {}", shown(&out));
        }
        let counted = project.cobaltite("run", &["--coverage=counts.json", &format!("{name}.cbl")]);
        assert!(counted.status.success(), "{name}: {}", shown(&counted));
        let counts: Value = serde_json::from_str(&fs::read_to_string(project.0.join("counts.json")).unwrap()).unwrap();
        fs::remove_file(project.0.join("counts.json")).unwrap();
        // Coverage has a statement of a file which is copied in twice once, with the first of the statements, and a branch for each.
        let is_there = |p: &Value| p["file"] == *file && p["line"] == *line;
        let in_coverage = |list: &str| -> Vec<Vec<u64>> {
            let all = counts["programs"][0][list].as_array().unwrap().iter().map(|e| &e["position"]).filter(|p| is_there(p));
            all.map(|p| p["copy"].as_array().unwrap().iter().map(|c| c["line"].as_u64().unwrap()).collect()).collect()
        };
        let each: Vec<Vec<u64>> = copied_at.iter().map(|n| vec![*n]).collect();
        let once: Vec<Vec<u64>> = each.iter().take(1).cloned().collect();
        let in_graph: Vec<Vec<String>> = graph.iter().filter(|v| ["Statement", "Paragraph"].iter().any(|l| v["labels"][0] == *l) && v["id"].as_str().unwrap().split(['/', ':']).nth(1) == Some(name) && is_there(&v["properties"]))
            .map(|v| v["properties"]["copy"].as_array().into_iter().flatten().map(|c| c.as_str().unwrap().to_string()).collect()).collect();
        let steps: Vec<Vec<String>> = copied_at.iter().map(|n| vec![format!("{name}.cbl:{n}:12")]).collect();
        match *name {
            "CLOSEDC" | "CLOSEDI" | "COMMENTI" => assert_eq!((in_coverage("statements"), in_graph), (once, steps), "{name}"),
            "WHENC" | "WHENI" => assert_eq!(in_coverage("decisions"), each, "{name}"),
            "TRAILING" => assert_eq!((in_coverage("procedures"), in_graph), (each, steps), "{name}"),
            _ => assert_eq!((in_coverage("procedures"), in_graph), (vec![vec![]], vec![vec![]]), "{name}"),
        }
    }
    project.done();
}

/// CPT-034 (docs/using/json.md, "Positions"): `check` and `lint` give a finding in a member of a member both steps.
#[test]
fn places_of_check_and_lint() {
    let project = Project::new("check", ORACLE);
    fs::write(project.0.join("copy/OUTN.cpy"), include("NEVER")).unwrap();
    fs::write(project.0.join("copy/NEVER.cpy"), "       NEVER.\n           DISPLAY 'N'.\n").unwrap();
    project.with("UNDEF", &program("UNDEF", &include("OUTU")));
    project.with("NEVERS", &(program("NEVERS", "") + &include("OUTN")));
    assert_eq!(project.copy_told("check", "UNDEF", "NOT-THERE"), steps(&["UNDEF.cbl:7:12", "copy/OUTU.cpy:1:12"]));
    assert_eq!(project.copy_told("lint", "NEVERS", "NEVER is never executed"), steps(&["NEVERS.cbl:8:12", "copy/OUTN.cpy:1:12"]));
    project.done();
}

/// The section of docs/using/other-results.md on EXEC SQL INCLUDE, in each language: its program, translated and started as the page has it, shows what the page says, as `run` does,
/// and `run --json` tells the `copy` of the page.
#[test]
fn the_guide_on_included_files() {
    let docs = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs");
    let mut first: Option<Vec<String>> = None;
    for (page, title) in [("using/other-results.md", "A file which EXEC SQL INCLUDE copies in"), ("zh/using/other-results.md", "由 EXEC SQL INCLUDE 复制进来的文件"), ("ja/using/other-results.md", "EXEC SQL INCLUDE が取り込むファイル")] {
        let text = fs::read_to_string(docs.join(page)).unwrap().replace('\r', "");
        let section = text.split(&format!("\n## {title}\n")).nth(1).unwrap_or_else(|| panic!("{page}: {title}")).split("\n## ").next().unwrap().to_string();
        let blocks: Vec<String> = section.split("```").skip(1).step_by(2).map(|b| b.split_once('\n').unwrap().1.to_string()).collect();
        assert_eq!(first.get_or_insert_with(|| blocks.clone()), &blocks, "{page}");
    }
    let blocks = first.unwrap();
    let [program, line1, isa, last1, settings, commands, shows, told] = &blocks[..] else { panic!("{blocks:?}") };
    let project = Project::new("guide", ORACLE);
    for (name, text) in [("CHOICES.cbl", program), ("LINE1.cpy", line1), ("ISA.cpy", isa), ("LAST1.cpy", last1), ("cobaltite.toml", settings)] {
        fs::write(project.0.join(name), text).unwrap();
    }
    let outs: Vec<Output> = commands.lines().map(|line| {
        let words: Vec<&str> = line.split(' ').collect();
        let mut c = Command::new(if words[0] == "cobaltite" { env!("CARGO_BIN_EXE_cobaltite") } else { words[0] });
        c.args(&words[1..]);
        project.output(c)
    }).collect();
    assert!(outs.len() == 2 && outs[0].status.success(), "{}", outs.iter().map(shown).collect::<String>());
    for out in [Some(&outs[1]), Some(&project.run("CHOICES")), project.compiled("CHOICES").as_ref()].into_iter().flatten() {
        assert_eq!(String::from_utf8_lossy(&out.stdout).replace("\r\n", "\n"), *shows, "{}", shown(out));
        assert!(!out.status.success() && String::from_utf8_lossy(&out.stderr).contains("there is no program \"NOWHERE\""), "{}", shown(out));
    }
    assert_eq!(project.copy_told("run", "CHOICES", "there is no program \"NOWHERE\""), serde_json::from_str::<Value>(told).unwrap());
    project.done();
}
