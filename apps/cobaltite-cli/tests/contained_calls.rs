//! Which program a CALL goes to in the tables of `export` and in `find`, where programs are contained in others (design/index.md,
//! design/cases/index.tsv; HRLHLHCLANU008, HRLHLHPDF804). `cobaltite run` is beside each kind of CALL as the control.

use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

struct Project(PathBuf);

impl Project {
    fn new(dialect: &str, files: &[(&str, &str)]) -> Project {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let root = std::env::temp_dir().join(format!("cobaltite-contained-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed)));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        let p = Project(root);
        p.write("cobaltite.toml", &format!("[project]\nsources = [\"src\"]\n\n[source]\nformat = \"free\"\ndialect = \"{dialect}\"\n\n[copybooks]\npaths = [\"copy\"]\n"));
        files.iter().for_each(|(name, text)| p.write(&format!("src/{name}.cbl"), text));
        p
    }

    fn write(&self, name: &str, text: &str) {
        let file = self.0.join(name);
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(file, text).unwrap();
    }

    fn cobaltite(&self, args: &[&str]) -> (String, String, Option<i32>) {
        let out = Command::new(env!("CARGO_BIN_EXE_cobaltite")).env_remove("ORACLE_HOME").args(args).current_dir(&self.0).output().unwrap();
        (String::from_utf8(out.stdout).unwrap(), String::from_utf8(out.stderr).unwrap(), out.status.code())
    }

    /// The rows of `find`, without the first one, which is that of `header`.
    fn find(&self, args: &[&str], header: &str) -> Vec<String> {
        let (out, errors, code) = self.cobaltite(&[&["find"], args, &["--project", "."]].concat());
        assert_eq!(code, Some(0), "{args:?}: {errors}");
        rows(&out, header)
    }

    fn calls(&self, args: &[&str]) -> Vec<String> {
        self.find(args, CALLS)
    }

    fn chain(&self, from: &str, to: &str) -> Vec<String> {
        self.find(&["path", from, to], "step,program,file,line,within")
    }

    fn has_no_chain(&self, from: &str, to: &str) {
        let (out, errors, code) = self.cobaltite(&["find", "path", from, to, "--project", "."]);
        assert_eq!((out.as_str(), errors.trim(), code), ("", format!("No calls which are known lead from {from} to {to}.").as_str(), Some(1)));
    }

    /// The rows of a table of `export`.
    fn exported(&self, table: &str, header: &str) -> Vec<String> {
        let (_, errors, code) = self.cobaltite(&["export", "-o", "out", "--project", "."]);
        assert_eq!(code, Some(0), "{errors}");
        rows(&std::fs::read_to_string(self.0.join("out").join(table)).unwrap(), header)
    }

    /// What `run` displays, and what it tells when it ends with an error. The first file has the first program.
    fn run(&self, files: &[&str]) -> (String, String) {
        let files: Vec<String> = files.iter().map(|f| format!("src/{f}.cbl")).collect();
        let args: Vec<&str> = ["run"].into_iter().chain(files.iter().map(String::as_str)).chain(["--project", "."]).collect();
        let (out, errors, _) = self.cobaltite(&args);
        (out.lines().map(str::trim_end).collect::<Vec<_>>().join("|"), errors)
    }

    /// `run` displays `shown` and then does not find the program `name`.
    fn reaches_none(&self, files: &[&str], shown: &str, name: &str) {
        let (out, errors) = self.run(files);
        assert!(out == shown && errors.contains(&format!("there is no program \"{name}\"")), "{files:?}: {out}\n{errors}");
    }

    fn displays(&self, files: &[&str], shown: &str) {
        let (out, errors) = self.run(files);
        assert_eq!(out, shown, "{files:?}: {errors}");
    }
}

impl Drop for Project {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

const CALLS: &str = "file,line,caller,callee,kind,name,found,unknown,known,within,caller within";
const GRAPH: &str = "caller,callee,calls,known,within,caller within";

/// The rows behind the first one, sorted by file and line, as the order of the files is not told.
fn rows(text: &str, header: &str) -> Vec<String> {
    let mut lines = text.lines().map(str::to_string);
    assert_eq!(lines.next().as_deref(), Some(header));
    let mut out: Vec<String> = lines.collect();
    out.sort_by_key(|r| {
        let mut fields = r.split(',');
        (fields.next().map(str::to_string), fields.next().and_then(|line| line.parse::<u32>().ok()))
    });
    out
}

/// A program with its statements, one on each line from the third one on, and the programs in it behind them.
fn program(id: &str, statements: &[&str], inside: &str) -> String {
    with_data(id, "", statements, inside)
}

/// `data` stands on the second line.
fn with_data(id: &str, data: &str, statements: &[&str], inside: &str) -> String {
    let name = id.split(' ').next().unwrap();
    let statements: String = statements.iter().map(|s| format!("{s}\n")).collect();
    format!("IDENTIFICATION DIVISION. PROGRAM-ID. {id}.\n{data} PROCEDURE DIVISION.\n{statements}{inside}END PROGRAM {name}.\n")
}

const NOTHING: [&str; 0] = [];

/// OUTER with INNER and SIB, which is COMMON; OUT2 with an INNER of its own; SEPA and MAIN, which are separate.
fn three_files() -> [(&'static str, String); 3] {
    // OUTER is line 1, INNER line 6, SIB line 13.
    let inner = program("INNER", &["DISPLAY 'INNER OF OUTER'.", "CALL 'SIB'.", "CALL 'SEPA'.", "GOBACK."], "");
    let sib = program("SIB COMMON", &["DISPLAY 'SIB'.", "CALL 'INNER'.", "GOBACK."], "");
    let outer = program("OUTER", &["CALL 'INNER'.", "CALL 'SIB'.", "GOBACK."], &format!("{inner}{sib}"));
    let own = program("INNER", &["DISPLAY 'INNER OF OUT2'.", "CALL 'SEPA'.", "GOBACK."], "");
    [("OUTER", outer), ("OUT2", program("OUT2", &["CALL 'INNER'.", "GOBACK."], &own)), ("SEPA", program("SEPA", &["DISPLAY 'SEPA'.", "GOBACK."], ""))]
}

fn with_main(dialect: &str, main: &[&str]) -> Project {
    let main = program("MAIN", main, "");
    let files = three_files();
    let all: Vec<(&str, &str)> = [("MAIN", main.as_str())].into_iter().chain(files.iter().map(|(n, t)| (*n, t.as_str()))).collect();
    Project::new(dialect, &all)
}

const ALL: [&str; 4] = ["MAIN", "OUTER", "OUT2", "SEPA"];

/// IDX-001 to 005, 013 to 019 and 035: each CALL goes to the program which `run` finds.
#[test]
fn each_call_has_the_program_in_its_scope_hrlhlhclanu008_hrlhlhpdf804() {
    for dialect in ["mf", "ibm", "gc"] {
        let p = with_main(dialect, &["CALL 'INNER'.", "CALL 'GONE'.", "STOP RUN."]);
        p.reaches_none(&ALL, "", "INNER");
        // OUTER its own, INNER the COMMON one beside it, and that one not INNER.
        p.reaches_none(&["OUTER", "MAIN", "OUT2", "SEPA"], "INNER OF OUTER|SIB", "INNER");
        p.displays(&["OUT2", "MAIN", "OUTER", "SEPA"], "INNER OF OUT2|SEPA");

        let of_main = ["src/MAIN.cbl,3,MAIN,INNER,static,'INNER',,,yes,,", "src/MAIN.cbl,4,MAIN,GONE,static,'GONE',,,yes,,"];
        let of_out2 = "src/OUT2.cbl,3,OUT2,INNER,static,'INNER',src/OUT2.cbl,,yes,OUT2,";
        let of_inner_2 = "src/OUT2.cbl,8,INNER,SEPA,static,'SEPA',src/SEPA.cbl,,yes,,OUT2";
        let of_outer = ["src/OUTER.cbl,3,OUTER,INNER,static,'INNER',src/OUTER.cbl,,yes,OUTER,", "src/OUTER.cbl,4,OUTER,SIB,static,'SIB',src/OUTER.cbl,,yes,OUTER,"];
        let of_inner = ["src/OUTER.cbl,9,INNER,SIB,static,'SIB',src/OUTER.cbl,,yes,OUTER,OUTER", "src/OUTER.cbl,10,INNER,SEPA,static,'SEPA',src/SEPA.cbl,,yes,,OUTER"];
        let of_sib = "src/OUTER.cbl,16,SIB,INNER,static,'INNER',,,yes,,OUTER";
        let all = [&of_main[..], &[of_out2, of_inner_2], &of_outer, &of_inner, &[of_sib]].concat();
        assert_eq!(p.exported("calls.csv", CALLS), all, "{dialect}");
        assert_eq!(p.exported("external.csv", "program,caller,file,line"), ["GONE,MAIN,src/MAIN.cbl,4", "INNER,MAIN,src/MAIN.cbl,3", "INNER,SIB,src/OUTER.cbl,16"]);
        let mut graph = p.exported("call-graph.csv", GRAPH);
        graph.sort();
        let expected = [
            "INNER,SEPA,1,yes,,OUT2",
            "INNER,SEPA,1,yes,,OUTER",
            "INNER,SIB,1,yes,OUTER,OUTER",
            "MAIN,GONE,1,yes,,",
            "MAIN,INNER,1,yes,,",
            "OUT2,INNER,1,yes,OUT2,",
            "OUTER,INNER,1,yes,OUTER,",
            "OUTER,SIB,1,yes,OUTER,",
            "SIB,INNER,1,yes,,OUTER",
        ];
        assert_eq!(graph, expected, "{dialect}");

        assert_eq!(p.calls(&["callers", "INNER"]), [of_main[0], of_out2, of_outer[0], of_sib]);
        assert_eq!(p.calls(&["callers", "outer/inner"]), [of_outer[0]]);
        assert_eq!(p.calls(&["callees", "INNER"]), [of_inner_2, of_inner[0], of_inner[1]]);
        assert_eq!(p.calls(&["callees", "OUTER/INNER"]), of_inner);
        for none in ["OUTER/NONE", "/INNER", "MAIN/INNER", "INNER/OUTER", "OUTER/", "NONE"] {
            assert_eq!(p.calls(&["callers", none]), NOTHING, "{none}");
            assert_eq!(p.calls(&["callees", none]), NOTHING, "{none}");
        }
        // Nothing leads from MAIN on: it reaches no INNER.
        for to in ["SIB", "SEPA", "INNER", "OUTER/INNER", "OUT2/INNER"] {
            p.has_no_chain("MAIN", to);
        }
        // IDX-037: a program outside of the project ends a chain, but only by its name alone.
        assert_eq!(p.chain("MAIN", "GONE"), ["1,MAIN,src/MAIN.cbl,4,", "2,GONE,,,"]);
        p.has_no_chain("MAIN", "OUTER/GONE");
        // The two of one name are not mixed.
        assert_eq!(p.chain("OUT2", "SEPA"), ["1,OUT2,src/OUT2.cbl,3,", "2,INNER,src/OUT2.cbl,8,OUT2", "3,SEPA,,,"]);
        p.has_no_chain("OUT2", "SIB");
        p.has_no_chain("OUT2/INNER", "SIB");
        assert_eq!(p.chain("OUTER/INNER", "SIB"), ["1,INNER,src/OUTER.cbl,9,OUTER", "2,SIB,,,OUTER"]);
        assert_eq!(p.chain("OUTER/INNER", "OUTER/INNER"), ["1,INNER,,,OUTER"]);
    }
}

/// IDX-020, 036 and 017: the chain of known calls leads over OUTER, also where MAIN calls INNER itself, which it does not reach.
#[test]
fn a_chain_leads_into_a_contained_program_hrlhlhclanu008() {
    let p = with_main("mf", &["CALL 'OUTER'.", "CALL 'INNER'.", "STOP RUN."]);
    p.reaches_none(&ALL, "INNER OF OUTER|SIB", "INNER");
    assert_eq!(p.chain("MAIN", "SIB"), ["1,MAIN,src/MAIN.cbl,3,", "2,OUTER,src/OUTER.cbl,4,", "3,SIB,,,OUTER"]);
    let inner = ["1,MAIN,src/MAIN.cbl,3,", "2,OUTER,src/OUTER.cbl,3,", "3,INNER,,,OUTER"];
    assert_eq!(p.chain("MAIN", "INNER"), inner);
    assert_eq!(p.chain("MAIN", "OUTER/INNER"), inner);
    p.has_no_chain("MAIN", "OUT2/INNER");
}

/// IDX-021: which of two separate programs of one name is loaded the source does not tell, so a chain leads through both.
#[test]
fn a_chain_leads_through_both_separate_programs_of_one_name() {
    let main = program("MAIN", &["CALL 'DUP'.", "STOP RUN."], "");
    let dup = |to: &str| program("DUP", &[&format!("CALL '{to}'."), "GOBACK."], "");
    let p = Project::new("mf", &[("MAIN", &main), ("a/DUP", &dup("ONE")), ("b/DUP", &dup("TWO"))]);
    assert_eq!(p.calls(&["callers", "DUP"]), ["src/MAIN.cbl,3,MAIN,DUP,static,'DUP',src/a/DUP.cbl src/b/DUP.cbl,,yes,,"]);
    for (to, file) in [("ONE", "a"), ("TWO", "b")] {
        assert_eq!(p.chain("MAIN", to), ["1,MAIN,src/MAIN.cbl,3,".to_string(), format!("2,DUP,src/{file}/DUP.cbl,3,"), format!("3,{to},,,")]);
    }
}

/// IDX-043: a separate program in the file of the CALL is no contained one, so `found` has each file with the name.
#[test]
fn a_separate_program_in_the_file_of_the_call() {
    let sub = program("SUB", &["GOBACK."], "");
    let p = Project::new("mf", &[("MAIN", &format!("{}{sub}", program("MAIN", &["CALL 'SUB'.", "STOP RUN."], ""))), ("SUB", &sub)]);
    assert_eq!(p.calls(&["callers", "SUB"]), ["src/MAIN.cbl,3,MAIN,SUB,static,'SUB',src/MAIN.cbl src/SUB.cbl,,yes,,"]);
    assert_eq!(p.chain("MAIN", "SUB"), ["1,MAIN,src/MAIN.cbl,3,", "2,SUB,,,"]);
}

/// IDX-006: with a separate INNER as well, MAIN and SIB get that one and OUTER its own.
#[test]
fn a_separate_program_beside_a_contained_one_hrlhlhpdf804() {
    for dialect in ["mf", "ibm", "gc"] {
        let p = with_main(dialect, &["CALL 'INNER'.", "STOP RUN."]);
        p.write("src/INNER.cbl", &program("INNER", &["DISPLAY 'SEPARATE'.", "GOBACK."], ""));
        p.displays(&["MAIN", "OUTER", "OUT2", "SEPA", "INNER"], "SEPARATE");
        p.displays(&["OUTER", "MAIN", "OUT2", "SEPA", "INNER"], "INNER OF OUTER|SIB|SEPARATE|SEPA|SIB|SEPARATE");
        let expected = [
            "src/MAIN.cbl,3,MAIN,INNER,static,'INNER',src/INNER.cbl,,yes,,",
            "src/OUT2.cbl,3,OUT2,INNER,static,'INNER',src/OUT2.cbl,,yes,OUT2,",
            "src/OUTER.cbl,3,OUTER,INNER,static,'INNER',src/OUTER.cbl,,yes,OUTER,",
            "src/OUTER.cbl,16,SIB,INNER,static,'INNER',src/INNER.cbl,,yes,,OUTER",
        ];
        assert_eq!(p.calls(&["callers", "INNER"]), expected, "{dialect}");
        assert_eq!(p.exported("external.csv", "program,caller,file,line"), NOTHING);
        assert_eq!(p.chain("MAIN", "INNER"), ["1,MAIN,src/MAIN.cbl,3,", "2,INNER,,,"]);
        p.has_no_chain("MAIN", "OUTER/INNER");
    }
}

/// IDX-007, 038 and 055: two levels down the programs around it are both told, and are both part of its name for `find`.
#[test]
fn a_program_two_levels_down_hrlhlhclanu008() {
    for dialect in ["mf", "ibm", "gc"] {
        let inner = program("INNER", &["DISPLAY 'DEEP'.", "GOBACK."], "");
        let mid = program("MID", &["CALL 'INNER'.", "GOBACK."], &inner);
        let p = Project::new(dialect, &[("OUTER", &program("OUTER", &["COPY REC.", "CALL 'MID'.", "GOBACK."], &mid))]);
        p.write("copy/REC.cpy", "CONTINUE.\n");
        p.displays(&["OUTER"], "DEEP");
        let call = "src/OUTER.cbl,8,MID,INNER,static,'INNER',src/OUTER.cbl,,yes,OUTER/MID,OUTER";
        assert_eq!(p.calls(&["callers", "OUTER/MID/INNER"]), [call], "{dialect}");
        assert_eq!(p.calls(&["callees", "OUTER/MID"]), [call]);
        for part in ["MID/INNER", "OUTER/INNER"] {
            assert_eq!(p.calls(&["callers", part]), NOTHING, "{part}");
        }
        assert_eq!(p.chain("OUTER", "INNER"), ["1,OUTER,src/OUTER.cbl,4,", "2,MID,src/OUTER.cbl,8,OUTER", "3,INNER,,,OUTER/MID"]);
        let copybooks = |name: &str| p.find(&["copybooks", name], "copybook,path,file,programs,copied in,line").len();
        assert_eq!((copybooks("OUTER/MID/INNER"), copybooks("INNER"), copybooks("MID/INNER"), copybooks("OUTER/INNER")), (1, 1, 0, 0));
    }
}

/// IDX-008: a contained program finds itself only if it is recursive: by RECURSIVE for IBM (Language Reference SC27-8713-03, p. 102), by a
/// LOCAL-STORAGE SECTION in it or around it too for Micro Focus, and always for GnuCOBOL (measured, GC-run.toml).
#[test]
fn a_contained_program_which_calls_itself_hrlhlhclanu008_hrlhlhpdf804() {
    const AGAIN: &str = "INNER is called again before it came back";
    const REFUSED: &str = "not supported: INNER is RECURSIVE";
    const THREE: &str = "1|2|3";
    // The clause, where the LOCAL-STORAGE SECTION is, whether INNER finds itself, what run displays and tells.
    let cases = [
        ("mf", "", "", false, "1", "there is no program \"INNER\""),
        ("mf", "", "inner", true, THREE, ""),
        ("mf", "", "outer", true, THREE, ""),
        ("mf", " RECURSIVE", "", true, "", REFUSED),
        ("mf", " RECURSIVE", "inner", true, THREE, ""),
        ("ibm", "", "", false, "1", "there is no program \"INNER\""),
        ("ibm", "", "inner", false, "1", "there is no program \"INNER\""),
        ("ibm", "", "outer", false, "1", "there is no program \"INNER\""),
        ("ibm", " RECURSIVE", "", true, THREE, ""),
        ("gc", "", "", true, "1", AGAIN),
        ("gc", " RECURSIVE", "", true, "", REFUSED),
    ];
    for (dialect, clause, storage, is_found, shown, told) in cases {
        let what = format!("{dialect}{clause}, LOCAL-STORAGE in {storage:?}");
        let local = |at: &str| if at == storage { "LOCAL-STORAGE SECTION. 01 L PIC X." } else { "" };
        let data = format!("DATA DIVISION. WORKING-STORAGE SECTION. 01 N PIC 9 VALUE 0. {}", local("inner"));
        let inner = with_data(&format!("INNER{clause}"), &data, &["ADD 1 TO N DISPLAY N.", "IF N < 3 CALL 'INNER'.", "GOBACK."], "");
        let p = Project::new(dialect, &[("OUTER", &with_data("OUTER", &format!("DATA DIVISION. {}", local("outer")), &["CALL 'INNER'.", "GOBACK."], &inner))]);
        let (out, errors) = p.run(&["OUTER"]);
        assert!(out == shown && errors.contains(told), "{what}: {out}\n{errors}");
        let (found, within) = if is_found { ("src/OUTER.cbl", "OUTER") } else { ("", "") };
        assert_eq!(p.calls(&["callees", "INNER"]), [format!("src/OUTER.cbl,8,INNER,INNER,static,'INNER',{found},,yes,{within},OUTER")], "{what}");
    }
}

/// IDX-009, 010 and 015: each value of an item has its own answer; with a value which is not known both are candidates.
#[test]
fn an_item_with_a_contained_and_a_separate_program_hrlhlhclanu008() {
    for (accept, rest) in [("CONTINUE.", ",yes"), ("ACCEPT W.", "W is set by ACCEPT,partly")] {
        let data = "DATA DIVISION. WORKING-STORAGE SECTION. 01 W PIC X(8) VALUE 'INNER'.";
        let inner = program("INNER", &["DISPLAY 'OWN'.", "GOBACK."], "");
        let outer = with_data("OUTER", data, &["CALL W.", "MOVE 'SEPB' TO W.", "PERFORM TWICE.", "STOP RUN.", "TWICE.", accept, "CALL W."], &inner);
        let p = Project::new("mf", &[("OUTER", &outer), ("SEPB", &program("SEPB", &["DISPLAY 'SEPARATE'.", "GOBACK."], ""))]);
        if accept == "CONTINUE." {
            p.displays(&["OUTER", "SEPB"], "OWN|SEPARATE");
        }
        let expected = |line: usize| [format!("src/OUTER.cbl,{line},OUTER,INNER,dynamic,W,src/OUTER.cbl,{rest},OUTER,"), format!("src/OUTER.cbl,{line},OUTER,SEPB,dynamic,W,src/SEPB.cbl,{rest},,")];
        let calls = [expected(3), expected(9)].concat();
        assert_eq!(p.calls(&["callees", "OUTER"]), calls, "{accept}");
        assert_eq!(p.exported("external.csv", "program,caller,file,line"), NOTHING);
        // Those which are known only in part have the columns too.
        assert_eq!(p.calls(&["unresolved"]), if accept == "CONTINUE." { Vec::new() } else { calls });
    }
}

/// IDX-015: a call of which no program is known has the two columns as well.
#[test]
fn a_call_which_is_not_known_in_a_contained_program() {
    let inner = with_data("INNER", "DATA DIVISION. WORKING-STORAGE SECTION. 01 W PIC X(8).", &["ACCEPT W.", "CALL W.", "GOBACK."], "");
    let p = Project::new("mf", &[("OUTER", &program("OUTER", &["CALL 'INNER'.", "GOBACK."], &inner))]);
    let unresolved = ["src/OUTER.cbl,8,INNER,,dynamic,W,,W is set by ACCEPT,no,,OUTER"];
    assert_eq!(p.calls(&["unresolved"]), unresolved);
    assert_eq!(p.calls(&["callees", "OUTER/INNER"]), unresolved);
}

/// IDX-011: CICS knows no contained program, so LINK and XCTL reach a separate one or none.
#[test]
fn link_and_xctl_reach_no_contained_program() {
    for command in ["LINK", "XCTL"] {
        let start = format!("EXEC CICS {command} PROGRAM('INNER') END-EXEC.");
        let outer = program("OUTER", &["CALL 'INNER'.", &start, "GOBACK."], &program("INNER", &["GOBACK."], ""));
        let p = Project::new("ibm", &[("OUTER", &outer)]);
        let call = "src/OUTER.cbl,3,OUTER,INNER,static,'INNER',src/OUTER.cbl,,yes,OUTER,";
        assert_eq!(p.calls(&["callers", "INNER"]), [call, "src/OUTER.cbl,4,OUTER,INNER,static,'INNER',,,yes,,"], "{command}");
        assert_eq!(p.exported("external.csv", "program,caller,file,line"), ["INNER,OUTER,src/OUTER.cbl,4"]);
        p.write("src/INNER.cbl", &program("INNER", &["GOBACK."], ""));
        assert_eq!(p.calls(&["callers", "INNER"]), [call, "src/OUTER.cbl,4,OUTER,INNER,static,'INNER',src/INNER.cbl,,yes,,"], "{command}");
    }
}

/// IDX-012, 031 and 032: letters and the name after AS. For Micro Focus (HRLHLHPDFX02) and IBM a contained program is found in any letters. For
/// GnuCOBOL (GC-run.toml, cobc 3.2) it is found by the name after AS, and `run` finds it only as it is written.
#[test]
fn letters_and_as_of_a_contained_program_hrlhlhpdfx02() {
    let of = |dialect: &str, id: &str, name: &str| {
        let p = Project::new(dialect, &[("OUTER", &program("OUTER", &[&format!("CALL '{name}'."), "GOBACK."], &program(id, &["DISPLAY 'IN'.", "GOBACK."], "")))]);
        let call = p.calls(&["callees", "OUTER"]);
        (p, call)
    };
    for dialect in ["mf", "ibm"] {
        let (p, call) = of(dialect, "INNER", "inner");
        p.displays(&["OUTER"], "IN");
        assert_eq!(call, ["src/OUTER.cbl,3,OUTER,INNER,static,'inner',src/OUTER.cbl,,yes,OUTER,"], "{dialect}");
    }
    let (p, call) = of("gc", "INNER AS 'XX'", "XX");
    p.displays(&["OUTER"], "IN");
    assert_eq!(call, ["src/OUTER.cbl,3,OUTER,XX,static,'XX',src/OUTER.cbl,,yes,OUTER,"]);
    assert_eq!(p.calls(&["callers", "OUTER/XX"]), call);
    // A limit which the guide names: the file is told, although run finds none.
    let (p, call) = of("gc", "INNER", "inner");
    p.reaches_none(&["OUTER"], "", "inner");
    assert_eq!(call, ["src/OUTER.cbl,3,OUTER,INNER,static,'inner',src/OUTER.cbl,,yes,OUTER,"]);
}

/// IDX-033 and 034: OUTER with INNER in two files. call-graph.csv has no file, so their rows are one; `find` tells them apart by it, and a
/// chain keeps them apart. The guide names the limit.
#[test]
fn the_same_programs_around_in_two_files() {
    let outer = |to: &str| program("OUTER", &["CALL 'INNER'.", "GOBACK."], &program("INNER", &[&format!("CALL '{to}'."), "GOBACK."], ""));
    let p = Project::new("mf", &[("O1", &outer("SEP1")), ("O2", &outer("SEP2"))]);
    let mut graph = p.exported("call-graph.csv", GRAPH);
    graph.sort();
    assert_eq!(graph, ["INNER,SEP1,1,yes,,OUTER", "INNER,SEP2,1,yes,,OUTER", "OUTER,INNER,2,yes,OUTER,"]);
    let callers = ["O1", "O2"].map(|f| format!("src/{f}.cbl,3,OUTER,INNER,static,'INNER',src/{f}.cbl,,yes,OUTER,"));
    assert_eq!(p.calls(&["callers", "OUTER/INNER"]), callers);
    let callees = [("O1", "SEP1"), ("O2", "SEP2")].map(|(f, to)| format!("src/{f}.cbl,7,INNER,{to},static,'{to}',,,yes,,OUTER"));
    assert_eq!(p.calls(&["callees", "OUTER/INNER"]), callees);
    assert_eq!(p.chain("OUTER/INNER", "SEP2"), ["1,INNER,src/O2.cbl,7,OUTER", "2,SEP2,,,"]);
    // IDX-044: no OUTER calls the INNER of the second file any more, so what that one calls is not reached.
    p.write("src/O2.cbl", &outer("SEP2").replacen("CALL 'INNER'", "CONTINUE", 1));
    assert_eq!(p.chain("OUTER", "SEP1"), ["1,OUTER,src/O1.cbl,3,", "2,INNER,src/O1.cbl,7,OUTER", "3,SEP1,,,"]);
    p.has_no_chain("OUTER", "SEP2");
}

/// IDX-024: the entries of an earlier version, whose key has the hash of another program, are made anew.
#[test]
fn an_index_of_an_earlier_version() {
    fn without(v: &mut serde_json::Value) {
        match v {
            serde_json::Value::Object(o) => {
                ["around", "caller_around", "contained"].iter().for_each(|k| _ = o.remove(*k));
                o.values_mut().for_each(without);
            }
            serde_json::Value::Array(a) => a.iter_mut().for_each(without),
            _ => {}
        }
    }
    let p = with_main("mf", &["CALL 'OUTER'.", "STOP RUN."]);
    let before = p.calls(&["callers", "INNER"]);
    assert!(before.iter().any(|r| r.ends_with(",OUTER,")), "{before:?}");
    let file = p.0.join(".cobaltite/index.json");
    let mut kept: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&file).unwrap()).unwrap();
    without(&mut kept);
    // With the key of this version the entries would be taken as they are, so the fields are what is looked at.
    std::fs::write(&file, kept.to_string()).unwrap();
    assert!(!p.calls(&["callers", "INNER"]).iter().any(|r| r.ends_with(",OUTER,")));
    kept["files"].as_object_mut().unwrap().values_mut().for_each(|f| f["key"] = "of an earlier version".into());
    std::fs::write(&file, kept.to_string()).unwrap();
    assert_eq!(p.calls(&["callers", "INNER"]), before);
}

/// IDX-042: a literal can give a program a name with a `/`: it is found by it, in a file or not, beside a B contained in A.
#[test]
fn a_program_with_a_slash_in_its_name() {
    let slash = |statement: &str| format!("IDENTIFICATION DIVISION. PROGRAM-ID. 'A/B'.\nPROCEDURE DIVISION.\n{statement}\nGOBACK.\nEND PROGRAM 'A/B'.\n");
    let main = program("MAIN", &["CALL 'A/B'.", "CALL 'C/D'.", "STOP RUN."], "");
    let p = Project::new("mf", &[("MAIN", &main), ("SLASH", &slash("CALL 'LATER'."))]);
    let (call, later) = ("src/MAIN.cbl,3,MAIN,A/B,static,'A/B',src/SLASH.cbl,,yes,,", "src/SLASH.cbl,3,A/B,LATER,static,'LATER',,,yes,,");
    assert_eq!(p.calls(&["callers", "a/b"]), [call]);
    assert_eq!(p.calls(&["callees", "A/B"]), [later]);
    assert_eq!(p.chain("MAIN", "A/B"), ["1,MAIN,src/MAIN.cbl,3,", "2,A/B,,,"]);
    assert_eq!(p.chain("A/B", "LATER"), ["1,A/B,src/SLASH.cbl,3,", "2,LATER,,,"]);
    // In no file.
    assert_eq!(p.chain("MAIN", "C/D"), ["1,MAIN,src/MAIN.cbl,4,", "2,C/D,,,"]);
    p.write("src/SLASH.cbl", &slash("DISPLAY 'SLASH'."));
    p.reaches_none(&["MAIN", "SLASH"], "SLASH", "C/D");
    // Both are asked for by one argument, and the columns tell them apart.
    p.write("src/A.cbl", &program("A", &["CALL 'B'.", "GOBACK."], &program("B", &["GOBACK."], "")));
    assert_eq!(p.calls(&["callers", "A/B"]), ["src/A.cbl,3,A,B,static,'B',src/A.cbl,,yes,A,", call]);
}

/// IDX-040 and 041: what the lists do not tell, as the guide says. With CASE (HRCDRHCDIR1R) the file of a separate program is told for a
/// name in other letters, though `run` finds none; no chain goes on through an ENTRY.
#[test]
fn what_the_lists_do_not_tell_hrcdrhcdir1r() {
    let main = format!("$SET CASE\n{}", program("MAIN", &["CALL 'sub'.", "STOP RUN."], ""));
    let sub = "$SET CASE\nIDENTIFICATION DIVISION. PROGRAM-ID. 'SUB'.\nPROCEDURE DIVISION.\nCALL 'LATER'.\nGOBACK.\nENTRY 'E1'.\nCALL 'LATER'.\nGOBACK.\nEND PROGRAM 'SUB'.\n";
    let other = program("OTHER", &["CALL 'E1'.", "STOP RUN."], "");
    let p = Project::new("mf", &[("MAIN", &main), ("SUB", sub), ("OTHER", &other)]);
    p.reaches_none(&["MAIN", "SUB"], "", "sub");
    assert_eq!(p.calls(&["callers", "SUB"]), ["src/MAIN.cbl,4,MAIN,SUB,static,'sub',src/SUB.cbl,,yes,,"]);
    assert_eq!(p.chain("OTHER", "E1"), ["1,OTHER,src/OTHER.cbl,3,", "2,E1,,,"]);
    p.has_no_chain("OTHER", "LATER");
}

/// The example of the guide (docs/using/contained-calls.md), the same in the three languages: the sources, the commands and what they print, and
/// the message without the CALL of OUTER.
#[test]
fn the_guide_shows_what_find_prints() {
    let pages = [
        include_str!("../../../docs/using/contained-calls.md"),
        include_str!("../../../docs/zh/using/contained-calls.md"),
        include_str!("../../../docs/ja/using/contained-calls.md"),
    ];
    let [english, chinese, japanese] = pages.map(|page| page.replace('\r', "").split("```").skip(1).step_by(2).map(|b| b.split_once('\n').unwrap().1.to_string()).collect::<Vec<_>>());
    assert!(english == chinese && english == japanese);
    let [main, outer, callers, called, path, chain, none] = &english[..] else { panic!("{english:?}") };
    let p = Project::new("mf", &[]);
    p.write("cobaltite.toml", "[source]\ndialect = \"mf\"\n");
    p.write("MAIN.cbl", main);
    p.write("OUTER.cbl", outer);
    let run = |command: &str| p.cobaltite(&command.trim().strip_prefix("cobaltite ").unwrap().split(' ').collect::<Vec<_>>());
    for (command, printed) in [(callers, called), (path, chain)] {
        let (out, errors, code) = run(command);
        assert_eq!((&out, code), (printed, Some(0)), "{command}: {errors}");
    }
    let (out, errors, _) = p.cobaltite(&["run", "MAIN.cbl", "OUTER.cbl", "--project", "."]);
    let told = "there is no program \"INNER\"";
    assert!(out.trim_end() == "INNER" && errors.contains(told) && pages.iter().all(|page| page.contains(told)), "{out}\n{errors}");
    assert_eq!(p.cobaltite(&["export", "-o", "out", "--project", "."]).2, Some(0));
    assert_eq!(std::fs::read_to_string(p.0.join("out/external.csv")).unwrap(), "program,caller,file,line\nINNER,MAIN,MAIN.cbl,5\n");
    p.write("MAIN.cbl", &main.replace("           CALL 'OUTER'.\n", ""));
    for asked in ["INNER", "OUTER/INNER"] {
        let (out, errors, code) = p.cobaltite(&["find", "path", "MAIN", asked, "--project", "."]);
        assert_eq!((out.as_str(), errors.as_str(), code), ("", none.replace("to INNER", &format!("to {asked}")).as_str(), Some(1)));
    }
}

/// IDX-045 to 047: an ENTRY in a contained program is reached where that program is: by OUTER, not by MAIN. Micro Focus does not execute such a source
/// (HRLHLHPDF902), so there is no `run` beside it.
#[test]
fn an_entry_in_a_contained_program_hrlhlhpdf902() {
    let inner = program("INNER", &["GOBACK.", "ENTRY 'E1'.", "GOBACK."], "");
    let outer = program("OUTER", &["CALL 'E1'.", "GOBACK."], &inner);
    let main = program("MAIN", &["CALL 'E1'.", "STOP RUN."], "");
    for dialect in ["mf", "ibm", "gc"] {
        let p = Project::new(dialect, &[("MAIN", &main), ("OUTER", &outer)]);
        let calls = ["src/MAIN.cbl,3,MAIN,E1,static,'E1',,,yes,,", "src/OUTER.cbl,3,OUTER,E1,static,'E1',src/OUTER.cbl,,yes,OUTER,"];
        assert_eq!(p.calls(&["callers", "E1"]), calls, "{dialect}");
        assert_eq!(p.calls(&["callers", "OUTER/E1"]), [calls[1]]);
        assert_eq!(p.exported("external.csv", "program,caller,file,line"), ["E1,MAIN,src/MAIN.cbl,3"]);
        assert_eq!(p.chain("OUTER", "E1"), ["1,OUTER,src/OUTER.cbl,3,", "2,E1,,,OUTER"]);
        p.has_no_chain("MAIN", "E1");
    }
}

/// IDX-053: spaces at the ends of the literal in PROGRAM-ID do not count, for a contained and for a separate program, also as a caller and around one.
#[test]
fn a_name_with_a_space_at_its_end() {
    let quoted = |id: &str, statement: &str, inside: &str| format!("IDENTIFICATION DIVISION. PROGRAM-ID. {id}.\nPROCEDURE DIVISION.\n{statement}\nGOBACK.\n{inside}END PROGRAM {id}.\n");
    let outer = quoted("\"Outer \"", "CALL 'INNER'.", &quoted("\"Inner \"", "CALL 'SEPA'.", ""));
    let p = Project::new("mf", &[("OUTER", &outer), ("SEPA", &quoted("\"Sepa \"", "DISPLAY 'IN'.", ""))]);
    p.displays(&["OUTER", "SEPA"], "IN");
    let calls = ["src/OUTER.cbl,3,OUTER,INNER,static,'INNER',src/OUTER.cbl,,yes,OUTER,", "src/OUTER.cbl,7,INNER,SEPA,static,'SEPA',src/SEPA.cbl,,yes,,OUTER"];
    assert_eq!(p.exported("calls.csv", CALLS), calls);
    assert_eq!(p.chain("OUTER", "SEPA"), ["1,OUTER,src/OUTER.cbl,3,", "2,INNER,src/OUTER.cbl,7,OUTER", "3,SEPA,,,"]);
    // The graph has the names without the space, and both calls.
    let (_, errors, code) = p.cobaltite(&["analyze", "--compress", "none", "-o", "graph", "--project", "."]);
    assert_eq!(code, Some(0), "{errors}");
    let graph = std::fs::read_to_string(p.0.join("graph/graph.ndjson")).unwrap();
    for name in ["OUTER", "INNER", "SEPA"] {
        assert_eq!(graph.matches(&format!("\"entries\":[\"{name}\"]")).count(), 1, "{name}");
    }
    assert_eq!(graph.matches("\"label\":\"CALLS\"").count(), 2);
    // With SEPA beside it these are two of one name, as for the run.
    p.write("src/TWO.cbl", &program("SEPA", &["GOBACK."], ""));
    assert_eq!(p.calls(&["callers", "SEPA"]), ["src/OUTER.cbl,7,INNER,SEPA,static,'SEPA',src/SEPA.cbl src/TWO.cbl,,yes,,OUTER"]);
    let (out, errors) = p.run(&["OUTER", "SEPA", "TWO"]);
    assert!(out.is_empty() && errors.contains("there are several programs SEPA"), "{out}\n{errors}");
}

/// IDX-054 and 056 (HRLHLHPDFX02): around a program counts the name after AS, and around a method the class alone.
#[test]
fn the_names_around_a_program_hrlhlhpdfx02() {
    let outer = program("OUTER AS 'XX'", &["CALL 'INNER'.", "GOBACK."], &program("INNER", &["DISPLAY 'IN'.", "GOBACK."], ""));
    let p = Project::new("mf", &[("OUTER", &outer)]);
    p.displays(&["OUTER"], "IN");
    assert_eq!(p.calls(&["callers", "XX/INNER"]), ["src/OUTER.cbl,3,XX,INNER,static,'INNER',src/OUTER.cbl,,yes,XX,"]);
    assert_eq!(p.calls(&["callers", "OUTER/INNER"]), NOTHING);
    let method = |to: &str| format!("METHOD-ID. M1.\nPROCEDURE DIVISION.\nCALL '{to}'.\nGOBACK.\nEND METHOD M1.\n");
    let class = format!("CLASS-ID. CLS.\nFACTORY.\nPROCEDURE DIVISION.\n{}END FACTORY.\nOBJECT.\nPROCEDURE DIVISION.\n{}END OBJECT.\nEND CLASS CLS.\n", method("ONE"), method("TWO"));
    let p = Project::new("mf", &[("CLS", &class)]);
    assert_eq!(p.calls(&["callees", "CLS/M1"]), ["src/CLS.cbl,6,M1,ONE,static,'ONE',,,yes,,CLS", "src/CLS.cbl,14,M1,TWO,static,'TWO',,,yes,,CLS"]);
}

/// IDX-050 to 052: a separate program E1 beside the ENTRY of a contained one; an ENTRY of OUTER itself, which is separate, called from outside and
/// by its INNER; and one in a method, which no CALL reaches (HRLHLHPDF902).
#[test]
fn entries_of_separate_programs_and_of_methods_hrlhlhpdf902() {
    let entry = |name: &str| format!("ENTRY '{name}'.");
    let inner = program("INNER", &["CALL 'E2'.", "GOBACK.", &entry("E1"), "GOBACK."], "");
    let outer = program("OUTER", &["CALL 'E1'.", "GOBACK.", &entry("E2"), "GOBACK."], &inner);
    let main = program("MAIN", &["CALL 'E1'.", "CALL 'E2'.", "CALL 'EM'.", "STOP RUN."], "");
    let class = "CLASS-ID. CLS.\nOBJECT.\nPROCEDURE DIVISION.\nMETHOD-ID. M1.\nPROCEDURE DIVISION.\nGOBACK.\nENTRY 'EM'.\nGOBACK.\nEND METHOD M1.\nEND OBJECT.\nEND CLASS CLS.\n";
    let p = Project::new("mf", &[("MAIN", &main), ("OUTER", &outer), ("E1", &program("E1", &["GOBACK."], "")), ("CLS", class)]);
    let expected = [
        "src/MAIN.cbl,3,MAIN,E1,static,'E1',src/E1.cbl,,yes,,",
        "src/MAIN.cbl,4,MAIN,E2,static,'E2',src/OUTER.cbl,,yes,,",
        "src/MAIN.cbl,5,MAIN,EM,static,'EM',,,yes,,",
        "src/OUTER.cbl,3,OUTER,E1,static,'E1',src/OUTER.cbl,,yes,OUTER,",
        "src/OUTER.cbl,9,INNER,E2,static,'E2',src/OUTER.cbl,,yes,,OUTER",
    ];
    assert_eq!(p.exported("calls.csv", CALLS), expected);
    assert_eq!(p.exported("external.csv", "program,caller,file,line"), ["EM,MAIN,src/MAIN.cbl,5"]);
}

/// IDX-057 (HRLHLHPDF601, HRLHLHPDF804): a limit which the guide names: the file of a call prototype, a class and a function is told, though `run` finds no
/// program of the name, or refuses the CALL of the function (UCA079).
#[test]
fn a_prototype_and_a_class_are_told_as_programs_hrlhlhpdf601_hrlhlhpdf804() {
    let prototype = "IDENTIFICATION DIVISION. PROGRAM-ID. SUBP IS EXTERNAL.\nEND PROGRAM SUBP.\n";
    let main = format!("{prototype}{}", program("MAIN", &["CALL 'SUBP'.", "STOP RUN."], ""));
    let other = program("OTHER", &["CALL 'CLS'.", "STOP RUN."], "");
    let class = "CLASS-ID. CLS.\nCLASS-CONTROL.\nCLS IS CLASS 'CLS'.\nOBJECT.\nPROCEDURE DIVISION.\nMETHOD-ID. M1.\nPROCEDURE DIVISION.\nGOBACK.\nEND METHOD M1.\nEND OBJECT.\nEND CLASS CLS.\n";
    let function = "IDENTIFICATION DIVISION.\nFUNCTION-ID. FUNC1.\nDATA DIVISION.\nLINKAGE SECTION.\n01 R PIC 9.\nPROCEDURE DIVISION RETURNING R.\nMOVE 1 TO R.\nGOBACK.\nEND FUNCTION FUNC1.\n";
    let third = format!("{function}{}", program("THIRD", &["CALL 'FUNC1'.", "STOP RUN."], ""));
    let p = Project::new("mf", &[("MAIN", &main), ("OTHER", &other), ("CLS", class), ("THIRD", &third)]);
    p.reaches_none(&["MAIN", "CLS"], "", "SUBP");
    p.reaches_none(&["OTHER", "CLS"], "", "CLS");
    let (out, errors) = p.run(&["THIRD"]);
    assert!(out.is_empty() && errors.contains("UCA079"), "{out}\n{errors}");
    let calls = ["src/MAIN.cbl,5,MAIN,SUBP,static,'SUBP',src/MAIN.cbl,,yes,,", "src/OTHER.cbl,3,OTHER,CLS,static,'CLS',src/CLS.cbl,,yes,,", "src/THIRD.cbl,12,THIRD,FUNC1,static,'FUNC1',src/THIRD.cbl,,yes,,"];
    assert_eq!(p.exported("calls.csv", CALLS), calls);
}
