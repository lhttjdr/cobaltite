//! Functions of the user of Micro Focus, `FUNCTION-ID`: the rows of `design/cases/mf-user-functions.tsv`, by their ids. Each program goes through all the
//! ways ([`differs`]): `run` and the compiled program show the same and end alike; what is refused is refused by both and told by `check --for` before
//! anything is executed; and Java refuses each source with a function and writes nothing.
//!
//! The programs are made from two sources, [`ADDUP`] and [`F`], by changes of their text, so that a row shows what is special in it.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

use cobaltite_semantics::user_functions::{TAKEN_IN_FUNCTION, TAKEN_WITH_REFERENCE};
use serde_json::Value;

mod native;
mod parallel;

/// A function of two numbers, and a program which refers to it.
const ADDUP: &str = "\
IDENTIFICATION DIVISION.
FUNCTION-ID. addup.
DATA DIVISION.
LINKAGE SECTION.
01 a PIC 9(4).
01 b PIC 9(4).
01 r PIC 9(5).
PROCEDURE DIVISION USING a b RETURNING r.
    COMPUTE r = a + b.
    GOBACK.
END FUNCTION addup.
IDENTIFICATION DIVISION.
PROGRAM-ID. M.
ENVIRONMENT DIVISION.
CONFIGURATION SECTION.
REPOSITORY.
    FUNCTION addup.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 X PIC 9(4) VALUE 12.
01 Y PIC 9(4) VALUE 30.
01 Z PIC 9(5) VALUE 0.
PROCEDURE DIVISION.
    COMPUTE Z = addup (X Y).
    DISPLAY Z.
    STOP RUN.
END PROGRAM M.
";

/// A function of one item.
const F: &str = "\
IDENTIFICATION DIVISION.
FUNCTION-ID. F.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 W PIC 9(4) VALUE 0.
LINKAGE SECTION.
01 P PIC 9(4).
01 R PIC 9(4).
PROCEDURE DIVISION USING P RETURNING R.
F-BEGIN.
    COMPUTE R = P + 1.
    GOBACK.
END FUNCTION F.
IDENTIFICATION DIVISION.
PROGRAM-ID. M.
ENVIRONMENT DIVISION.
CONFIGURATION SECTION.
REPOSITORY.
    FUNCTION F.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 X PIC 9(4) VALUE 5.
01 Z PIC 9(4) VALUE 0.
PROCEDURE DIVISION.
M-BEGIN.
    MOVE F (X) TO Z.
    DISPLAY Z.
    STOP RUN.
END PROGRAM M.
";

const DO: &str = "    COMPUTE R = P + 1.\n";
const USE: &str = "    MOVE F (X) TO Z.\n    DISPLAY Z.\n";
const PARAMETER: &str = "01 P PIC 9(4).\n";
const RESULT: &str = "01 R PIC 9(4).\n";
const HEADER: &str = "USING P RETURNING R";
const ITEMS: &str = "01 X PIC 9(4) VALUE 5.\n01 Z PIC 9(4) VALUE 0.\n";
const REPOSITORY: &str = "REPOSITORY.\n    FUNCTION F.\n";
const PROGRAM: &str = "IDENTIFICATION DIVISION.\nPROGRAM-ID. M.\n";
/// ENTCOBOL has the fixed format, and DISPLAY needs NOOUTDD there (UDI030).
const ENTCOBOL: &str = "$SET DIALECT\"ENTCOBOL\" NOOUTDD SOURCEFORMAT\"FREE\"\n";

/// The source with each text, which is in it once, in the place of another.
fn with(source: &str, changes: &[(&str, &str)]) -> String {
    let mut out = source.to_string();
    for (from, to) in changes {
        assert_eq!(out.matches(from).count(), 1, "{from:?} in\n{out}");
        out = out.replace(from, to);
    }
    out
}

/// `F` with other statements in the program, and its items.
fn uses(items: &str, statements: &str) -> String {
    with(F, &[(ITEMS, items), (USE, statements)])
}

/// A function `name` and a program M, for the cases of a parameter which can be left. `data` is the DATA DIVISION of the
/// function up to LINKAGE SECTION, `linkage` its parameters (`result` its returning item), `body` the statements before GOBACK,
/// and `more` programs after M.
#[allow(clippy::too_many_arguments)]
fn made(name: &str, sets: &str, data: &str, linkage: &str, result: &str, header: &str, body: &str, items: &str, statements: &str, more: &str) -> String {
    format!(
        "{sets}IDENTIFICATION DIVISION.\nFUNCTION-ID. {name}.\nDATA DIVISION.\n{data}LINKAGE SECTION.\n{linkage}{result}PROCEDURE DIVISION {header}.\nF-BEGIN.\n{body}    GOBACK.\nEND FUNCTION {name}.\nIDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nENVIRONMENT DIVISION.\nCONFIGURATION SECTION.\nREPOSITORY.\n    FUNCTION {name}.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{items}PROCEDURE DIVISION.\nM-BEGIN.\n{statements}    STOP RUN.\nEND PROGRAM M.\n{more}"
    )
}

/// The returning item of the number which many functions give back.
const NUM: &str = "01 R PIC 9(4).\n";

/// The WORKING-STORAGE of a function which uses none of it.
const NO_DATA: &str = "WORKING-STORAGE SECTION.\n01 W PIC 9(4) VALUE 0.\n";

enum Ends {
    /// Shows this, and ends with the status 0.
    Runs(&'static str),
    /// Shows this, and ends with this status.
    Exits(&'static str, i32),
    /// Shows this, and ends at a statement with a message which has the text.
    Stops(&'static str, &'static str),
    /// Refused before the run, with this text in the message.
    Refused(&'static str),
}

use Ends::{Exits, Refused, Runs, Stops};

struct Case {
    id: &'static str,
    dialect: &'static str,
    /// `--unspecified`.
    level: Option<&'static str>,
    /// More options.
    options: &'static [&'static str],
    source: String,
    ends: Ends,
}

const NOW: &str = "MF";
const EARLY: &str = "MF:VC-2.3-U2";
const LATE: &str = "MF:VC-12.0";

fn case(id: &'static str, source: String, ends: Ends) -> Case {
    Case { id, dialect: NOW, level: None, options: &[], source, ends }
}

/// The same program at the oldest release whose storage rules were read, and at the newest one.
fn at_both(id: &'static str, source: String, ends: impl Fn() -> Ends) -> [Case; 2] {
    [EARLY, LATE].map(|dialect| Case { id, dialect, level: None, options: &[], source: source.clone(), ends: ends() })
}

fn folder(name: &str) -> PathBuf {
    let here = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("user-functions-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&here);
    fs::create_dir_all(&here).unwrap();
    here
}

fn cobaltite(here: &Path, arguments: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_cobaltite")).args(arguments).current_dir(here).stdin(Stdio::null()).output().unwrap()
}

fn errors(o: &Output) -> String {
    String::from_utf8_lossy(&o.stderr).into_owned()
}

fn shown(o: &Output) -> String {
    String::from_utf8_lossy(&o.stdout).replace("\r\n", "\n").trim_end().to_string()
}

fn told(o: &Output) -> String {
    format!("{:?}\n{}\n{}", o.status.code(), shown(o), errors(o))
}

/// The texts of `check --json --for run,compile`.
fn checked(here: &Path, options: &[&str]) -> Vec<Value> {
    let o = cobaltite(here, &[&["check", "--json", "--for", "run,compile"][..], options, &["m.cbl"]].concat());
    let document: Value = serde_json::from_slice(&o.stdout).unwrap_or_else(|e| panic!("{e}: {}", told(&o)));
    document["diagnostics"].as_array().unwrap().clone()
}

fn has_text(diagnostics: &[Value], text: &str) -> bool {
    diagnostics.iter().any(|d| d["text"].as_str().is_some_and(|t| t.contains(text)))
}

/// What differs from the case, in all ways.
fn differs(here: &Path, case: &Case) -> Vec<String> {
    fs::write(here.join("m.cbl"), &case.source).unwrap();
    let mut options = vec!["--format", "FREE", "--dialect", case.dialect];
    options.extend(case.level.iter().flat_map(|l| ["--unspecified", l]));
    options.extend(case.options);
    let mut out = Vec::new();
    let mut fails = |is_right: bool, what: &str, o: &Output| {
        if !is_right {
            out.push(format!("{}, {}: {what}: {}", case.id, case.dialect, told(o)));
        }
    };
    let run = cobaltite(here, &[&["run"][..], &options, &["m.cbl"]].concat());
    let compiled = native::options().ok().map(|native| {
        let native: Vec<&str> = native.iter().map(String::as_str).collect();
        let made = cobaltite(here, &[&["compile"][..], &options, &native, &["-o", "program", "m.cbl"]].concat());
        match made.status.success() {
            true => (made, Some(Command::new(here.join("program")).current_dir(here).stdin(Stdio::null()).output().unwrap())),
            false => (made, None),
        }
    });
    match case.ends {
        Runs(shows) | Exits(shows, _) | Stops(shows, _) => {
            let ends = |o: &Output| match case.ends {
                Stops(_, why) => !o.status.success() && errors(o).contains(why),
                Exits(_, status) => o.status.code() == Some(status),
                _ => o.status.success(),
            };
            let is_right = |o: &Output| shown(o) == shows && ends(o);
            fails(is_right(&run), "run", &run);
            match &compiled {
                Some((_, Some(ran))) => fails(is_right(ran), "the compiled program", ran),
                Some((made, None)) => fails(false, "compile", made),
                None => {}
            }
            let diagnostics = checked(here, &options);
            fails(diagnostics.iter().all(|d| d["refused_by"].is_null()), &format!("check --for refuses it: {diagnostics:?}"), &run);
        }
        Refused(text) => {
            fails(!run.status.success() && run.stdout.is_empty() && errors(&run).contains(text), "run does not refuse it", &run);
            if let Some((made, ran)) = &compiled {
                fails(ran.is_none() && errors(made).contains(text), "compile does not refuse it", made);
            }
            let diagnostics = checked(here, &options);
            fails(has_text(&diagnostics, text), &format!("check --for does not tell it: {diagnostics:?}"), &run);
        }
    }
    let java = cobaltite(here, &[&["java"][..], &options, &["-o", "j", "m.cbl"]].concat());
    let is_told = match case.ends {
        Refused(text) => errors(&java).contains(text) || errors(&java).contains(" in Java"),
        _ => errors(&java).contains("not supported yet: the user function ") && errors(&java).contains(" in Java"),
    };
    let has_files = fs::read_dir(here.join("j")).is_ok_and(|f| f.count() > 0);
    fails(!java.status.success() && is_told && !has_files, "java", &java);
    out
}

/// `run` and the compiled program, for what [`differs`] cannot give: a switch which both get when they are executed, or a file which
/// must not be there afterwards.
fn run_and_compiled(name: &str, id: &str, source: &str, switches: &[&str], shows: &str, no_file: &str) {
    let here = folder(name);
    fs::write(here.join("m.cbl"), source).unwrap();
    let options = ["--format", "FREE", "--dialect", "MF"];
    let is_right = |o: &Output, way: &str| assert!(o.status.success() && shown(o) == shows && !here.join(no_file).exists(), "{id}, {way}: {}", told(o));
    is_right(&cobaltite(&here, &[&["run"][..], &options, switches, &["m.cbl"]].concat()), "run");
    match native::options() {
        Ok(native) => {
            let native: Vec<&str> = native.iter().map(String::as_str).collect();
            let made = cobaltite(&here, &[&["compile"][..], &options, &native, &["-o", "program", "m.cbl"]].concat());
            assert!(made.status.success(), "{id}: {}", told(&made));
            // A compiled program takes the switch for USE FOR DEBUGGING from its environment.
            let debugging = switches.contains(&"--debugging").then_some(("COBALTITE_DEBUGGING", "1"));
            is_right(&Command::new(here.join("program")).envs(debugging).current_dir(&here).stdin(Stdio::null()).output().unwrap(), "the compiled program");
        }
        Err(why) => eprintln!("Skipped: compiled programs: {why}."),
    }
    fs::remove_dir_all(&here).unwrap();
}

fn all_hold(name: &str, cases: Vec<Case>) {
    if let Err(why) = native::options() {
        eprintln!("Skipped: compiled programs: {why}.");
    }
    let work = folder(name);
    let numbered: Vec<(usize, Case)> = cases.into_iter().enumerate().collect();
    let wrong: Vec<String> = parallel::each(&numbered, || (), |_, (n, case)| {
        let here = work.join(n.to_string());
        fs::create_dir_all(&here).unwrap();
        differs(&here, case)
    })
    .concat();
    fs::remove_dir_all(&work).unwrap();
    assert!(wrong.is_empty(), "{} of {} programs:\n{}", wrong.len(), numbered.len(), wrong.join("\n\n"));
}

/// `UCA067=unguaranteed`: the run accepts the reference with a warning, and the compiled program refuses it at emission where
/// the two storages are known (`compile_refusal`), or runs it where they depend on the run (`compile_refusal` empty).
fn accepted_by_run(name: &str, id: &str, source: String, shows: &str, compile_refusal: &str, warnings: usize) {
    let here = folder(name);
    fs::write(here.join("m.cbl"), &source).unwrap();
    let level = ["--format", "FREE", "--dialect", "MF", "--unspecified", "UCA067=unguaranteed"];
    let run = cobaltite(&here, &[&["run"][..], &level, &["m.cbl"]].concat());
    assert!(run.status.success() && shown(&run) == shows, "{id}, run: {}", told(&run));
    let warning = errors(&run).lines().find(|l| l.starts_with("warning: UCA067 ")).unwrap_or_else(|| panic!("{id}, warning: {}", told(&run))).to_string();
    assert!(warning.ends_with(&format!("(reached {warnings} times)")), "{id}, {warnings} warning(s): {}", told(&run));
    match native::options() {
        Ok(native) => {
            let native: Vec<&str> = native.iter().map(String::as_str).collect();
            let made = cobaltite(&here, &[&["compile"][..], &level, &native, &["-o", "program", "m.cbl"]].concat());
            if compile_refusal.is_empty() {
                assert!(made.status.success(), "{id}, compile: {}", told(&made));
                let ran = Command::new(here.join("program")).current_dir(&here).stdin(Stdio::null()).output().unwrap();
                assert!(ran.status.success() && shown(&ran) == shows, "{id}, the compiled program: {}", told(&ran));
            } else {
                assert!(!made.status.success() && errors(&made).contains(compile_refusal) && !here.join("program").exists(), "{id}, compile: {}", told(&made));
            }
        }
        Err(why) => eprintln!("Skipped: compiled programs: {why}."),
    }
    fs::remove_dir_all(&here).unwrap();
}

/// The names: HRLHLHPDFX08, HRLHLHPDF101, HRLHLHCLANU013 (`yga1742953018859` of Visual COBOL 12.0), HRLHLHPDF206, HRLHLHEXAM05.
#[test]
fn definitions_and_names() {
    let keyword = with(ADDUP, &[("= addup (X Y)", "= FUNCTION addup (X Y)")]);
    let without = with(&keyword, &[("REPOSITORY.\n    FUNCTION addup.\n", "")]);
    let bare = with(ADDUP, &[("REPOSITORY.\n    FUNCTION addup.\n", "")]);
    let (function, program) = ADDUP.split_at(ADDUP.find("IDENTIFICATION DIVISION.\nPROGRAM-ID").unwrap());
    let behind = format!("{program}{function}");
    let nested = with(
        ADDUP,
        &[
            ("    COMPUTE Z = addup (X Y).\n    DISPLAY Z.\n    STOP RUN.\n", "    CALL \"N\".\n    STOP RUN.\nIDENTIFICATION DIVISION.\nPROGRAM-ID. N.\nPROCEDURE DIVISION.\n    COMPUTE Z = addup (X Y).\n    DISPLAY Z.\n    CALL \"O\".\n    GOBACK.\nIDENTIFICATION DIVISION.\nPROGRAM-ID. O.\nPROCEDURE DIVISION.\n    COMPUTE Z = addup (X 1).\n    DISPLAY Z.\n    GOBACK.\nEND PROGRAM O.\nEND PROGRAM N.\n"),
            ("01 X PIC 9(4) VALUE 12.", "01 X PIC 9(4) GLOBAL VALUE 12."),
            ("01 Y PIC 9(4) VALUE 30.", "01 Y PIC 9(4) GLOBAL VALUE 30."),
            ("01 Z PIC 9(5) VALUE 0.", "01 Z PIC 9(5) GLOBAL VALUE 0."),
            ("addup (X Y).\n    DISPLAY Z.\n    CALL", "addup (3 4).\n    DISPLAY Z.\n    CALL"),
            ("addup (X 1)", "addup (3 1)"),
        ],
    );
    let two_programs = format!(
        "{}IDENTIFICATION DIVISION.\nPROGRAM-ID. N.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 Q PIC 9(5).\nPROCEDURE DIVISION.\n    COMPUTE Q = FUNCTION addup (1 2).\n    DISPLAY Q.\n    GOBACK.\nEND PROGRAM N.\n",
        with(ADDUP, &[("    DISPLAY Z.\n", "    DISPLAY Z.\n    CALL \"N\".\n")])
    );
    let inner = "IDENTIFICATION DIVISION.\nFUNCTION-ID. G.\nENVIRONMENT DIVISION.\nCONFIGURATION SECTION.\nREPOSITORY.\n    FUNCTION F.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 T PIC 9(4).\nLINKAGE SECTION.\n01 Q PIC 9(4).\n01 S PIC 9(4).\nPROCEDURE DIVISION USING Q RETURNING S.\n    MOVE F (5) TO T.\n    COMPUTE S = T * 2 + Q.\n    GOBACK.\nEND FUNCTION G.\n";
    let both = with(F, &[(REPOSITORY, "REPOSITORY.\n    FUNCTION F\n    FUNCTION G.\n"), (USE, "    MOVE F (X) TO Z.\n    DISPLAY Z.\n    MOVE G (X) TO Z.\n    DISPLAY Z.\n")]);
    let both = with(&both, &[(PROGRAM, &format!("{inner}{PROGRAM}"))]);
    let own = with(F, &[("FUNCTION-ID. F.", "FUNCTION-ID. factorial."), ("END FUNCTION F.", "END FUNCTION factorial."), (DO, "    MOVE 1 TO R.\n"), ("    FUNCTION F.\n", "    FUNCTION factorial.\n"), ("F (X)", "factorial (5)")]);
    let intrinsic = with(&own, &[("REPOSITORY.\n    FUNCTION factorial.\n", ""), ("MOVE factorial (5) TO Z", "COMPUTE Z = FUNCTION factorial (5)")]);
    let missing = "SOMEWHERE is named in REPOSITORY and not defined in the source, and the external repository is not built";
    let mut all = Vec::new();
    all.extend(at_both("MUF-001", ADDUP.into(), || Runs("00042")));
    all.extend(at_both("MUF-002", keyword.clone(), || Runs("00042")));
    all.push(case("MUF-003", with(ADDUP, &[("FUNCTION-ID. addup", "FUNCTION-ID. ADDUP"), ("= addup (X Y)", "= AddUp (X Y)"), ("END FUNCTION addup", "END FUNCTION aDDUP")]), Runs("00042")));
    all.extend(at_both("MUF-004", without.clone(), || Refused("ADDUP is a function of this source, but REPOSITORY does not name it, which it has to (HRLHLHCLANU013): write CONFIGURATION SECTION. REPOSITORY. FUNCTION ADDUP.")));
    all.push(case("MUF-005", format!("{ENTCOBOL}{without}"), Runs("00042")));
    all.push(case("MUF-006", format!("{ENTCOBOL}{bare}"), Refused("FUNCTION ADDUP. in the environment division, or write FUNCTION in front of ADDUP")));
    all.extend(at_both("MUF-007", behind.clone(), || Refused("the function ADDUP is defined behind this program; it has to stand in front of it in the source (HRLHLHPDF206)")));
    all.extend(at_both("MUF-008", with(ADDUP, &[("    FUNCTION addup.\n", "    FUNCTION addup\n    FUNCTION somewhere.\n"), ("= addup (X Y)", "= somewhere (X Y)")]), || Refused(missing)));
    all.push(case("MUF-010", nested, Runs("00007\n00004")));
    all.push(case("MUF-011", two_programs, Refused("ADDUP is a function of this source, but REPOSITORY does not name it")));
    all.push(case("MUF-012", both, Runs("0006\n0017")));
    all.push(case("MUF-013", own, Runs("0001")));
    all.push(case("MUF-015", intrinsic, Runs("0120")));
    // So what the page of the intrinsic function excludes is refused, as without the definition.
    let trim = with(F, &[("FUNCTION-ID. F.", "FUNCTION-ID. TRIM."), ("END FUNCTION F.", "END FUNCTION TRIM."), (REPOSITORY, ""), (USE, "    DISPLAY FUNCTION TRIM (X).\n")]);
    all.push(case("MUF-015", trim, Refused("X is a number, but the argument of TRIM has to be of letters or other characters (GUID-9DE0BF67)")));
    // The example of the chapter, qve1742953075164 of Visual COBOL 12.0, whose page prints a point.
    all.push(case(
        "MUF-090",
        format!("{ENTCOBOL}Identification division.\nFunction-id. usedef.\nData division.\nLinkage section.\n01 Bal pic 999v999.\n01 Spend pic 999v999.\n01 res pic 999v999.\nProcedure division\n    using Bal Spend\n    returning res.\n    compute res = Bal - Spend\n    goback.\nEnd function usedef.\nIdentification division.\nProgram-id. 'caller'.\nEnvironment division.\nConfiguration section.\nData division.\nWorking-storage section.\n01 result pic 999v999 usage display.\n01 dis-res pic 999v999.\nProcedure division.\n    compute result = function usedef(10 9.99).\n    move result to dis-res.\n    display \"Current balance = \" dis-res.\n    goback.\nEnd program 'caller'.\n"),
        Runs("Current balance = 000010"),
    ));
    all_hold("names", all);
}

/// The header, the end of a function, and which unit starts: HRLHLHDPF602, HRLHLHPDF907, HRLHLHPDF908, HRLHLHPDFX08.
#[test]
fn header_and_end() {
    let seven = with(F, &[(PARAMETER, ""), (HEADER, "RETURNING R"), (DO, "    MOVE 7 TO R.\n"), (USE, "    COMPUTE Z = F.\n    DISPLAY Z.\n    COMPUTE Z = FUNCTION F.\n    DISPLAY Z.\n")]);
    let ends = |statement: &str| with(F, &[("    GOBACK.\nEND FUNCTION", &format!("{statement}END FUNCTION"))]);
    let function = &F[..F.find(PROGRAM).unwrap()];
    let overrun = with(F, &[("01 W PIC 9(4) VALUE 0.", "01 G.\n   05 T PIC 9(4) OCCURS 5.\n01 I PIC 9 VALUE 6."), (DO, "    DISPLAY \"IN\".\n    MOVE T (I) TO R.\n")]);
    let mut all = Vec::new();
    all.extend(at_both("MUF-020", with(F, &[(HEADER, "USING P"), (DO, "    ADD 1 TO P.\n")]), || Refused("the function F has no RETURNING in its procedure division header, which a function has to have (HRLHLHDPF602)")));
    all.push(case("MUF-022", seven, Runs("0007\n0007")));
    let sums = with(ADDUP, &[("    COMPUTE Z = addup (X Y).\n    DISPLAY Z.\n", "    COMPUTE Z = addup (X, Y).\n    DISPLAY Z.\n    COMPUTE Z = addup (X Y).\n    DISPLAY Z.\n    COMPUTE Z = addup ((X - 1) Y).\n    DISPLAY Z.\n    COMPUTE Z = addup (X - 1, Y).\n    DISPLAY Z.\n")]);
    all.push(case("MUF-024", sums, Runs("00042\n00042\n00041\n00041")));
    for statement in ["    GOBACK.\n", "    EXIT FUNCTION.\n", ""] {
        all.extend(at_both("MUF-025", ends(statement), || Runs("0006")));
    }
    all.extend(at_both("MUF-026", with(F, &[("    STOP RUN.\n", "    EXIT FUNCTION.\n")]), || Refused("EXIT FUNCTION can only stand in a function (HRLHLHPDF907)")));
    for (statement, told) in [
        ("    EXIT PROGRAM.\n", "not supported yet: the function F has EXIT PROGRAM; EXIT FUNCTION and GOBACK end a function"),
        ("    EXIT PROGRAM RETURNING 1.\n", "not supported yet: the function F has EXIT PROGRAM RETURNING 1; EXIT FUNCTION and GOBACK end a function"),
        ("    GOBACK RETURNING 1.\n", "not supported yet: the function F has GOBACK RETURNING 1; EXIT FUNCTION and GOBACK end a function"),
    ] {
        all.push(case("MUF-027", ends(statement), Refused(told)));
    }
    all.push(case("MUF-028", with(F, &[(DO, "    DISPLAY \"IN\".\n    STOP RUN.\n"), (USE, "    DISPLAY \"M\".\n    MOVE F (X) TO Z.\n    DISPLAY Z.\n")]), Runs("M\nIN")));
    all.push(case("MUF-029", overrun, Stops("IN", "m.cbl:14:5: a subscript of T is 6, and has to be from 1 to 5")));
    let second = "IDENTIFICATION DIVISION.\nPROGRAM-ID. N.\nPROCEDURE DIVISION.\n    DISPLAY \"N\".\n    GOBACK.\nEND PROGRAM N.\n";
    all.push(case("MUF-030", format!("{}{second}", with(F, &[(DO, "    DISPLAY \"F\".\n    MOVE 1 TO R.\n"), (USE, "    DISPLAY \"M\".\n")])), Runs("M")));
    all.push(case("MUF-031", function.to_string(), Refused("there is no program to start, only functions, which run where a program refers to them (HRLHLHPDFX08)")));
    all_hold("header", all);
}

/// The points UCA079 and UCA080: HRLHLHPDF804, HRLHLHPDFX08, HRLHLHPDF206. No level accepts them.
#[test]
fn a_function_is_no_program() {
    let by_item = |statement: &str| with(F, &[(ITEMS, "01 X PIC 9(4) VALUE 5.\n01 NAMED PIC X(8) VALUE \"F\".\n"), (USE, &format!("    DISPLAY \"M\".\n    {statement}.\n    DISPLAY \"BACK\".\n"))]);
    let of_one_name = format!("{F}IDENTIFICATION DIVISION.\nPROGRAM-ID. F.\nPROCEDURE DIVISION.\n    GOBACK.\nEND PROGRAM F.\n");
    let mut all = Vec::new();
    for level in [None, Some("unguaranteed")] {
        let mut add = |id, source: String, ends| all.push(Case { level, ..case(id, source, ends) });
        add("MUF-032", with(F, &[(USE, "    CALL \"F\" USING X.\n")]), Refused("which is a function of this source; refer to it as in MOVE F (X) TO Y (UCA079 "));
        add("MUF-032", with(F, &[(USE, "    CANCEL \"F\".\n")]), Refused("which is a function of this source; refer to it as in MOVE F (X) TO Y (UCA079 "));
        add("MUF-032", by_item("CALL NAMED"), Stops("M", "not supported: CALL of F, which is a function of this source; refer to it as in MOVE F (X) TO Y (UCA079 "));
        add("MUF-032", by_item("CANCEL NAMED"), Stops("M", "not supported: CANCEL of F, which is a function of this source; refer to it as in MOVE F (X) TO Y (UCA079 "));
        add("MUF-033", of_one_name.clone(), Refused("not supported: F is a program and a function of this source; give one of them another name (UCA080 "));
    }
    all_hold("no-program", all);
}

/// How the arguments arrive: HRLHLHCLANU045F004 (`vka1742953022502` of 12.0), HRLHLHPDF620S001 to HRLHLHPDF620S005.
#[test]
fn arguments() {
    let changes = |do_it: &str, statements: &str| with(F, &[(DO, do_it), (USE, statements)]);
    let shows_p = |picture: &str, argument: &str| {
        with(F, &[(PARAMETER, &format!("01 P {picture}.\n")), (DO, "    DISPLAY \"[\" P \"]\".\n    MOVE 0 TO R.\n"), (USE, &format!("    MOVE F ({argument}) TO Z.\n"))])
    };
    let kind = |parameter: &str, item: &str| with(F, &[(PARAMETER, &format!("01 P {parameter}.\n")), ("01 X PIC 9(4) VALUE 5.", item), (DO, "    MOVE 1 TO R.\n")]);
    let mut all = Vec::new();
    all.extend(at_both("MUF-034", changes("    ADD 1 TO P.\n    MOVE P TO R.\n", "    MOVE F (X) TO Z.\n    DISPLAY Z X.\n"), || Runs("00060006")));
    let content = with(
        F,
        &[(DO, "    ADD 1 TO P.\n    MOVE P TO R.\n"), ("01 Z PIC 9(4) VALUE 0.\n", "01 Z PIC 9(4) VALUE 0.\n78 K VALUE 8.\n"), (USE, "    MOVE F (3) TO Z.\n    DISPLAY Z X.\n    MOVE F (X + 1) TO Z.\n    DISPLAY Z X.\n    MOVE F (K) TO Z.\n    DISPLAY Z X.\n")],
    );
    all.extend(at_both("MUF-035", content, || Runs("00040005\n00070005\n00090005")));
    all.push(case("MUF-035", changes("    ADD 1 TO P.\n    MOVE P TO R.\n", "    MOVE F (FUNCTION INTEGER (7)) TO Z.\n    DISPLAY Z X.\n"), Runs("00080005")));
    for (id, picture, argument, ends) in [
        ("MUF-036", "PIC 999V999", "10", Runs("[010000]")),
        ("MUF-036", "PIC 999V999", "9.99", Runs("[009990]")),
        ("MUF-037", "PIC 9V99", "1.239", Runs("[123]")),
        ("MUF-037", "PIC 9", "-5", Runs("[5]")),
        ("MUF-037", "PIC 999V999", "1000", Stops("", "a size error without ON SIZE ERROR")),
        ("MUF-038", "PIC X(4)", "\"AB\"", Runs("[AB  ]")),
        ("MUF-038", "PIC X(4)", "\"ABCDEF\"", Runs("[ABCD]")),
        ("MUF-038", "PIC X(4)", "SPACES", Runs("[    ]")),
        ("MUF-038", "PIC X(4)", "ALL \"xy\"", Runs("[xyxy]")),
        ("MUF-040", "PIC X(4)", "X + 1", Refused("is an arithmetic expression, and the parameter P of F is no number (PIC X(4))")),
        ("MUF-040", "PIC 9(4)", "\"AB\"", Refused("\"AB\" is no number, and the parameter P of F is one (PIC 9(4))")),
    ] {
        all.push(case(id, shows_p(picture, argument), ends));
    }
    for (parameter, item, told) in [
        ("PIC 9(5)", "01 X PIC 9(4) VALUE 5.", "X is described as PIC 9(4), and the parameter P of F as PIC 9(5)"),
        ("PIC 9(4)", "01 X PIC S9(4) VALUE 5.", "X is described as PIC S9(4), and the parameter P of F as PIC 9(4)"),
        ("PIC 9(4)", "01 X PIC 9(4) COMP VALUE 5.", "X is described as PIC 9(4) COMP, and the parameter P of F as PIC 9(4)"),
        ("PIC S9(4)", "01 X PIC S9(4) SIGN LEADING VALUE 5.", "X is described as PIC S9(4) SIGN LEADING, and the parameter P of F as PIC S9(4)"),
        ("PIC S9(4)", "01 G SIGN LEADING SEPARATE.\n   05 X PIC S9(4) VALUE 5.", "X is described as PIC S9(4) SIGN LEADING SEPARATE, and the parameter P of F as PIC S9(4):"),
        ("PIC 9(4)", "01 X PIC 9(4) BLANK WHEN ZERO VALUE 5.", "and the parameter P of F as PIC 9(4): an argument BY REFERENCE has the PICTURE, USAGE, SIGN, JUSTIFIED and BLANK clauses"),
        ("PIC X(4)", "01 X PIC X(4) JUSTIFIED.", "X is described as PIC X(4) JUSTIFIED, and the parameter P of F as PIC X(4)"),
    ] {
        all.push(case("MUF-041", kind(parameter, item), Refused(told)));
    }
    all.push(case("MUF-041", kind("PIC 9(5)", "01 X PIC 9(4) VALUE 5."), Refused("give an expression, as in (X + 0), or MOVE it to an item described as the parameter")));
    for (parameter, item) in [
        ("PIC 9(4)", "01 X PIC 9999 VALUE 5."),
        ("PIC 9(4)", "01 X PICTURE 9(4) VALUE 5."),
        ("PIC 9(4) COMP", "01 X PIC 9(4) BINARY VALUE 5."),
        ("PIC 9(4) COMP", "01 G COMP.\n   05 X PIC 9(4) VALUE 5."),
        // SIGN of a group is for its signed numeric items (HRLHLHPDF40M).
        ("PIC 9(4)", "01 G SIGN LEADING SEPARATE.\n   05 X PIC 9(4) VALUE 5.\n   05 S PIC S9."),
        ("PIC X(4)", "01 G SIGN LEADING SEPARATE.\n   05 X PIC X(4) VALUE \"0005\".\n   05 S PIC S9."),
    ] {
        all.push(case("MUF-042", kind(parameter, item), Runs("0001")));
    }
    // T (I) and I itself: the element is that of the reference to the end.
    let element = with(
        F,
        &[
            (PARAMETER, "01 P PIC 9(4).\n01 Q PIC 9.\n"),
            (HEADER, "USING P Q RETURNING R"),
            (DO, "    MOVE 3 TO Q.\n    MOVE 9 TO P.\n    MOVE P TO R.\n"),
            (ITEMS, "01 G.\n   05 T PIC 9(4) OCCURS 5 VALUE 1.\n01 I PIC 9 VALUE 2.\n01 Z PIC 9(4) VALUE 0.\n"),
            (USE, "    MOVE F (T (I) I) TO Z.\n    DISPLAY Z I T (2) T (3).\n"),
        ],
    );
    all.push(case("MUF-048", element, Runs("0009300090001")));
    let outside = with(F, &[(DO, "    DISPLAY \"IN\".\n    MOVE P TO R.\n"), (ITEMS, "01 G.\n   05 T PIC 9(4) OCCURS 5 VALUE 1.\n01 I PIC 9 VALUE 6.\n01 Z PIC 9(4) VALUE 0.\n"), ("F (X)", "F (T (I))")]);
    all.push(case("MUF-049", outside, Stops("", "a subscript of T is 6, and has to be from 1 to 5")));
    all.extend(at_both("MUF-053", with(ADDUP, &[("    COMPUTE r = a + b.", "    ADD 1 TO a.\n    MOVE b TO r."), ("(X Y)", "(X X)")]), || Runs("00013")));
    let fewer = |do_it: &str| with(ADDUP, &[("    COMPUTE r = a + b.\n", do_it), ("(X Y)", "(X)")]);
    all.extend(at_both("MUF-058", fewer("    MOVE a TO r.\n"), || Runs("00012")));
    all.extend(at_both("MUF-058", fewer("    DISPLAY \"IN\".\n    MOVE b TO r.\n"), || Stops("IN", " is used, but the program was called without it")));
    all.push(case("MUF-059", with(F, &[("F (X)", "FUNCTION F (OMITTED)")]), Refused("not supported yet: the function F with OMITTED as argument")));
    all.push(case("MUF-059", with(F, &[(HEADER, "USING OPTIONAL P RETURNING R")]), Refused("not supported yet: the function F has the parameter P with OPTIONAL")));
    all.push(case("MUF-061", with(F, &[(HEADER, "USING W RETURNING R"), (DO, "    MOVE W TO R.\n")]), Refused("not supported yet: the function F with W, which is not in LINKAGE")));
    all.push(case("MUF-061", with(F, &[(HEADER, "USING P P RETURNING R")]), Refused("not supported yet: the function F has the parameter P twice")));
    for (parameter, told) in [
        ("PIC X ANY LENGTH", "not supported yet: the function F with P, which is ANY LENGTH"),
        ("POINTER", "not supported yet: the function F with P, which is a pointer"),
        ("OBJECT REFERENCE", "not supported yet: the function F with P, which is an object reference"),
        ("INDEX", "not supported yet: the function F with P, which is an index"),
    ] {
        all.push(case("MUF-062", with(F, &[(PARAMETER, &format!("01 P {parameter}.\n")), (DO, "    MOVE 1 TO R.\n")]), Refused(told)));
    }
    all.push(case("MUF-062", with(F, &[(RESULT, "01 R POINTER.\n"), (DO, "    CONTINUE.\n"), ("MOVE F (X) TO Z", "DISPLAY F (X)")]), Refused("not supported yet: the function F gives back R, which is a pointer")));
    all_hold("arguments", all);
}

/// What the statement gets: HRLHLHCLANU045F004, HRLHLHPDFA02 (`ipv1742952255825` of 12.0).
#[test]
fn results() {
    const EDITED: &str = "01 X PIC 9(4) VALUE 5.\n01 Z PIC S9(3)V99 VALUE 0.\n01 E PIC -9.99.\n01 C PIC X(5).\n";
    let signed = |statements: &str| with(F, &[(RESULT, "01 R PIC S9(3)V99.\n"), (DO, "    MOVE -1.5 TO R.\n"), (ITEMS, EDITED), (USE, statements)]);
    let shows = "    MOVE Z TO E.\n    DISPLAY E.\n";
    let all_verbs = ["COMPUTE Z = F (X) + 1", "ADD F (X) TO Z", "SUBTRACT F (X) FROM Z", "MULTIPLY F (X) BY Z", "DIVIDE F (X) INTO Z"].map(|s| format!("    {s}.\n{shows}")).concat();
    let text = with(F, &[(RESULT, "01 R PIC X(5).\n"), (DO, "    MOVE \"HELLO\" TO R.\n"), (ITEMS, "01 X PIC 9(4) VALUE 5.\n01 C PIC X(5).\n"), (USE, "    MOVE F (X) TO C.\n    DISPLAY C.\n    DISPLAY F (X).\n    DISPLAY F (X) (2:3).\n    IF F (X) = \"HELLO\" DISPLAY \"SAME\".\n")]);
    let counts = with(
        F,
        &[(DO, "    ADD 1 TO W.\n    MOVE W TO R.\n"), (ITEMS, "01 X PIC 9(4) VALUE 5.\n01 A PIC 9(4).\n01 B PIC 9(4).\n"), (USE, "    MOVE F (X) TO A B.\n    DISPLAY A B.\n    COMPUTE A B = F (X).\n    DISPLAY A B.\n")],
    );
    let mut all = vec![
        case("MUF-063", signed(&all_verbs), Runs("-0.50\n-2.00\n-0.50\n 0.75\n-0.50")),
        case("MUF-063", signed("    IF F (X) < 0 DISPLAY \"LESS\" ELSE DISPLAY \"NOT\".\n"), Runs("LESS")),
        case("MUF-064", signed("    MOVE F (X) TO Z.\n    DISPLAY Z.\n    MOVE F (X) TO E.\n    DISPLAY E.\n"), Runs("00150-\n-1.50")),
        case("MUF-064", signed("    MOVE F (X) TO C.\n    DISPLAY C.\n"), Refused("moving the number from a function to C, which is neither numeric nor numeric-edited (HRLHLHPDFA02); MOVE its result to a numeric item, for decimals to a numeric-edited one, in a statement before")),
        case("MUF-066", text, Runs("HELLO\nHELLO\nELL\nSAME")),
        case("MUF-069", with(ADDUP, &[("COMPUTE Z = addup (X Y)", "MOVE 1 TO addup (X Y)")]), Refused("the function ADDUP is a receiver here, which a function must not be (HRLHLHCLANU045F004)")),
        case("MUF-130", with(F, &[(DO, "    MOVE 7 TO R.\n    MOVE 3 TO P.\n"), (USE, "    COMPUTE X = F (X).\n    DISPLAY X.\n")]), Runs("0007")),
        case("MUF-113", with(F, &[(USE, "    MOVE 7 TO RETURN-CODE.\n    MOVE F (X) TO Z.\n    MOVE RETURN-CODE TO Z.\n    DISPLAY Z.\n    MOVE 0 TO RETURN-CODE.\n")]), Runs("0007")),
    ];
    // The result is an integer, so that only its being a function keeps it from these places.
    const PLACES: &str = "01 X PIC 9(4) VALUE 5.\n01 Z PIC 9(4) VALUE 0.\n01 E PIC ZZZ9.\n01 K PIC 9(4) COMP-3.\n01 C PIC X(5) VALUE \"0006\".\n01 G.\n   05 G1 PIC X(5).\n";
    let integer = |statement: &str| uses(PLACES, &format!("    {statement}.\n"));
    for (statement, told) in [
        ("MOVE F (X) TO C", "moving the number from a function to C, which is neither numeric nor numeric-edited (HRLHLHPDFA02); MOVE its result to a numeric item, for decimals to a numeric-edited one, in a statement before"),
        ("MOVE F (X) TO G", "moving the number from a function to G, which is neither numeric nor numeric-edited (HRLHLHPDFA02); MOVE its result to a numeric item, for decimals to a numeric-edited one"),
        ("MOVE F (X) TO Z C", "moving the number from a function to C, which is neither numeric nor numeric-edited (HRLHLHPDFA02); MOVE its result to a numeric item, for decimals to a numeric-edited one"),
    ] {
        all.extend(at_both("MUF-304", integer(statement), || Refused(told)));
    }
    for condition in ["F (X) = \"0006\"", "\"0006\" = F (X)", "F (X) = C", "F (X) = G", "F (X) = SPACES", "F (X) = E"] {
        let statement = format!("IF {condition} DISPLAY \"SAME\"");
        all.push(case("MUF-305", integer(&statement), Refused("an arithmetic expression cannot be compared with characters: a numeric operand compared with characters must be an integer data item or an integer literal (Micro Focus HRLHLHPDF60C")));
        all.push(case("MUF-305", integer(&statement), Refused("p. 282); MOVE its result to a numeric item, for decimals to a numeric-edited one, in a statement before, and use the item")));
    }
    for class in ["NUMERIC", "NOT NUMERIC", "ALPHABETIC"] {
        let statement = format!("IF F (X) IS {class} DISPLAY \"IT IS\"");
        all.extend(at_both("MUF-306", integer(&statement), || Refused("which gives a number, outside an arithmetic expression (HRLHLHCLANU045F004, HRLHLHPDF60H); MOVE its result to a numeric item in a statement before")));
    }
    // The ways out which these messages name.
    let by_item = "MOVE F (X) TO Z.\n    MOVE Z TO C.\n    DISPLAY C.\n    MOVE Z TO G.\n    IF Z = \"0006\" DISPLAY \"SAME\".\n    IF Z IS NUMERIC DISPLAY \"NUMERIC\"";
    all.extend(at_both("MUF-304", integer(by_item), || Runs("0006 \nSAME\nNUMERIC")));
    let by_edited = "    MOVE F (X) TO E.\n    MOVE E TO C.\n    DISPLAY C.\n    IF E = \"-1.50\" DISPLAY \"SAME\".\n    MOVE F (X) TO Z.\n    IF Z IS NUMERIC DISPLAY \"NUMERIC\".\n";
    all.extend(at_both("MUF-064", signed(by_edited), || Runs("-1.50\nSAME\nNUMERIC")));
    let taken = "MOVE F (X) TO Z E K.\n    DISPLAY Z E K.\n    IF F (X) = 6 DISPLAY \"A\".\n    IF F (X) = ZERO DISPLAY \"B\".\n    IF F (X) IS POSITIVE DISPLAY \"C\".\n    IF F (X) = Z DISPLAY \"D\".\n    IF F (X) + 1 > 6 DISPLAY \"E\"";
    all.extend(at_both("MUF-307", integer(taken), || Runs("0006   60006\nA\nC\nD\nE")));
    let letters = with(F, &[(RESULT, "01 R PIC X(4).\n"), (DO, "    MOVE \"abcd\" TO R.\n"), (ITEMS, "01 X PIC 9(4) VALUE 5.\n01 C PIC X(4) VALUE \"abcd\".\n"), (USE, "    IF F (X) = C DISPLAY \"SAME\".\n    IF F (X) IS ALPHABETIC DISPLAY \"LETTERS\".\n    IF F (X) IS NUMERIC DISPLAY \"DIGITS\".\n")]);
    all.push(case("MUF-307", letters, Runs("SAME\nLETTERS")));
    all.extend(at_both("MUF-065", with(F, &[(USE, "    DISPLAY F (X).\n")]), || Refused("not supported: DISPLAY of the function F, which gives a number")));
    all.extend(at_both("MUF-070", counts, || Runs("00010001\n00020002")));
    all_hold("results", all);
}

/// The state between activations: HRLHLHCPRO01U052, HRLHLHCPRO01U955 (`lyz1742953030681` and `wcf1742953030910` of 12.0), `gvz1742953016628`.
#[test]
fn state() {
    let counts = |statements: &str| with(F, &[(DO, "    ADD 1 TO W.\n    MOVE W TO R.\n"), (USE, statements)]);
    let other = |ends: &str| format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. N.\nENVIRONMENT DIVISION.\nCONFIGURATION SECTION.\nREPOSITORY.\n    FUNCTION F.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 Q PIC 9(4) VALUE 0.\n01 OWN PIC 9 VALUE 0.\nPROCEDURE DIVISION.\n    ADD 1 TO OWN.\n    MOVE F (Q) TO Q.\n    DISPLAY Q OWN.\n{ends}END PROGRAM N.\n");
    let ranges = with(
        F,
        &[
            (DO, "    MOVE 0 TO R.\n    IF P = 1 PERFORM A1.\n    GO TO A1.\nA1.\n    ADD 1 TO R.\n    IF P = 1 EXIT FUNCTION.\nA2.\n    ADD 10 TO R.\n"),
            (USE, "    PERFORM TWICE 2 TIMES.\n    DISPLAY \"END\".\n    STOP RUN.\nTWICE.\n    MOVE F (1) TO Z.\n    DISPLAY Z.\n    MOVE F (2) TO Z.\n    DISPLAY Z.\nLAST-ONE.\n    DISPLAY \"NOT REACHED\".\n"),
        ],
    );
    let altered = with(
        F,
        &[
            ("F-BEGIN.\n", "F-BEGIN.\n    IF P = 1 ALTER B1 TO PROCEED TO D1.\nB1.\n    GO TO C1.\nD1.\n    MOVE 2 TO R.\n    GOBACK.\nC1.\n"),
            (DO, "    MOVE 1 TO R.\n"),
            (USE, "    MOVE F (1) TO Z.\n    DISPLAY Z.\n    MOVE F (2) TO Z.\n    DISPLAY Z.\n"),
        ],
    );
    let missing = "the returning item R of the function F is used, but nothing has given it a value in this activation; MOVE a value to it first, also in front of a CALL which passes it (UCA081 ";
    let none = with(F, &[(DO, "    CONTINUE.\n"), (USE, "    DISPLAY \"M\".\n    MOVE F (X) TO Z.\n    DISPLAY Z.\n")]);
    let early = with(F, &[(DO, "    ADD 1 TO R.\n")]);
    let text = with(F, &[(RESULT, "01 R PIC X(3).\n"), (DO, "    CONTINUE.\n"), (USE, "    DISPLAY \"[\" F (X) \"]\".\n")]);
    let second = with(F, &[(DO, "    IF P = 1 MOVE 9 TO R.\n"), (USE, "    MOVE F (1) TO Z.\n    DISPLAY Z.\n    MOVE F (2) TO Z.\n    DISPLAY Z.\n")]);
    let accepted = |id, source: &str, shows| Case { level: Some("UCA081=unguaranteed"), ..case(id, source.into(), Runs(shows)) };
    let all = vec![
        case("MUF-074", format!("{}{}", counts("    MOVE F (X) TO Z.\n    DISPLAY Z.\n    CALL \"N\".\n    MOVE F (X) TO Z.\n    DISPLAY Z.\n"), other("    GOBACK.\n")), Runs("0001\n00021\n0003")),
        case("MUF-140", format!("{}{}", counts("    CALL \"N\".\n    CANCEL \"N\".\n    CALL \"N\".\n"), other("    GOBACK.\n")), Runs("00011\n00021")),
        case("MUF-076", ranges, Runs("0001\n0011\n0001\n0011\nEND")),
        case("MUF-076", altered, Runs("0002\n0001")),
        case("MUF-072", none.clone(), Stops("M", missing)),
        case("MUF-072", early.clone(), Stops("", missing)),
        case("MUF-072", text.clone(), Stops("", missing)),
        case("MUF-073", second.clone(), Stops("0009", missing)),
        accepted("MUF-072", &none, "M\n0000"),
        accepted("MUF-072", &early, "0001"),
        accepted("MUF-072", &text, "[   ]"),
        accepted("MUF-073", &second, "0009\n0000"),
    ];
    all_hold("state", all);
    // An accepted level is told by run, and by compile when it is lowered.
    let here = folder("accepted");
    fs::write(here.join("m.cbl"), &none).unwrap();
    let options = ["--format", "FREE", "--dialect", "MF", "--unspecified", "UCA081=unguaranteed"];
    let o = cobaltite(&here, &[&["run"][..], &options, &["m.cbl"]].concat());
    assert!(errors(&o).contains("UCA081"), "MUF-072, the warning of run: {}", told(&o));
    if let Ok(native) = native::options() {
        let native: Vec<&str> = native.iter().map(String::as_str).collect();
        let o = cobaltite(&here, &[&["compile"][..], &options, &native, &["-o", "program", "m.cbl"]].concat());
        assert!(errors(&o).contains("UCA081"), "MUF-072, the warning of compile: {}", told(&o));
    }
    fs::remove_dir_all(&here).unwrap();
}

/// Each statement which the gate takes in a function, run there. STRING and UNSTRING give the returning item its value: HRLHLHPDFC07 (STRING changes
/// only what it fills), HRLHLHDPF602.
#[test]
fn statements_of_a_function() {
    const TEXT: &str = "01 X PIC 9(4) VALUE 5.\n01 C PIC X(5).\n";
    let gives = |data: &str, do_it: &str, result: &str| with(F, &[("01 W PIC 9(4) VALUE 0.\n", data), (RESULT, &format!("01 R {result}.\n")), (DO, do_it), (ITEMS, TEXT), (USE, "    DISPLAY \"[\" F (X) \"]\".\n")]);
    let number = |data: &str, do_it: &str| with(F, &[("01 W PIC 9(4) VALUE 0.\n", data), (DO, do_it)]);
    let missing = "the returning item R of the function F is used, but nothing has given it a value in this activation; MOVE a value to it first, also in front of a CALL which passes it (UCA081 ";
    let some = "    STRING \"abc\" DELIMITED BY SIZE INTO R.\n";
    let own = "01 W PIC 9(4) VALUE 7.\n";
    let table = "01 G.\n   05 T PIC 9 OCCURS 3 INDEXED BY IX.\n01 W PIC 9(4) VALUE 0.\n   88 IS-SET VALUE 9.\n";
    let filled = "    MOVE 1 TO T (1).\n    MOVE 5 TO T (2).\n    MOVE 8 TO T (3).\n";
    let mut all = Vec::new();
    all.extend(at_both("MUF-308", gives("", "    STRING \"abc\" \"de\" DELIMITED BY SIZE INTO R.\n", "PIC X(5)"), || Runs("[abcde]")));
    all.extend(at_both("MUF-309", gives("", some, "PIC X(5)"), || Stops("", missing)));
    all.push(case("MUF-309", gives("", &format!("{some}    DISPLAY R (1:3).\n    DISPLAY R (3:2).\n"), "PIC X(5)"), Stops("abc", missing)));
    all.push(Case { level: Some("UCA081=unguaranteed"), ..case("MUF-309", gives("", some, "PIC X(5)"), Runs("[abc  ]")) });
    let pointed = "    MOVE 3 TO W.\n    STRING \"cde\" DELIMITED BY SIZE INTO R WITH POINTER W.\n    MOVE \"ab\" TO R (1:2).\n";
    all.push(case("MUF-309", gives(own, pointed, "PIC X(5)"), Runs("[abcde]")));
    for (source, shows) in [
        (gives("01 S PIC X(5) VALUE \"ab,cd\".\n", "    UNSTRING S DELIMITED BY \",\" INTO R.\n", "PIC X(5)"), "[ab   ]"),
        (gives("", "    MOVE \"abcab\" TO R.\n    INSPECT R REPLACING ALL \"a\" BY \"x\".\n", "PIC X(5)"), "[xbcxb]"),
        (gives("", "    MOVE \"abcab\" TO R.\n    INSPECT R CONVERTING \"abc\" TO \"ABC\".\n", "PIC X(5)"), "[ABCAB]"),
        (gives("", "    INITIALIZE R.\n", "PIC X(5)"), "[     ]"),
        (number(table, &format!("{filled}    SET IX TO 1.\n    MOVE 0 TO R.\n    SEARCH T AT END MOVE 99 TO R WHEN T (IX) = P MOVE 7 TO R.\n")), "0007"),
        (number(table, "    SET IS-SET TO TRUE.\n    MOVE W TO R.\n"), "0009"),
        (number(own, "    EVALUATE P WHEN 4 MOVE 40 TO R WHEN 5 MOVE 50 TO R WHEN OTHER MOVE 60 TO R END-EVALUATE.\n"), "0050"),
        (number(own, "    ADD 1 P GIVING R.\n    ADD 1 TO R.\n"), "0007"),
        (number(own, "    SUBTRACT 2 FROM P GIVING R.\n    SUBTRACT 1 FROM R.\n"), "0002"),
        (number(own, "    MULTIPLY 3 BY P GIVING R.\n    MULTIPLY 2 BY R.\n"), "0030"),
        (number(own, "    DIVIDE P BY 2 GIVING R REMAINDER W.\n    ADD W TO R.\n    DIVIDE 3 INTO R.\n"), "0001"),
        (number(own, "    CONTINUE.\n    MOVE 0 TO R.\n    PERFORM 3 TIMES ADD P TO R END-PERFORM.\n    PERFORM VARYING W FROM 1 BY 1 UNTIL W > 2 ADD 1 TO R END-PERFORM.\n"), "0017"),
    ] {
        all.push(case("MUF-310", source, Runs(shows)));
    }
    // The condition of a group, by OF and by `::` (format 5 of HRLHLHCLANU045F001 of 9.0).
    let inner = "01 G.\n   05 W PIC 9(4) VALUE 0.\n      88 IS-SET VALUE 9.\n";
    for name in ["IS-SET OF G", "G::IS-SET", "G::W::IS-SET"] {
        all.push(case("MUF-322", number(inner, &format!("    SET {name} TO TRUE.\n    MOVE W TO R.\n")), Runs("0009")));
    }
    all_hold("statements", all);
}

/// A program which `F` calls: its parameter `Q`, and what it does.
fn called(name: &str, parameter: &str, statements: &str) -> String {
    let (linkage, using) = if parameter.is_empty() { (String::new(), "") } else { (format!("LINKAGE SECTION.\n01 Q {parameter}.\n"), " USING Q") };
    format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. {name}.\nDATA DIVISION.\n{linkage}PROCEDURE DIVISION{using}.\n{statements}    GOBACK.\nEND PROGRAM {name}.\n")
}

/// `S` adds 1 to its parameter.
fn adds() -> String {
    called("S", "PIC 9(4)", "    ADD 1 TO Q.\n")
}

/// `F` with these statements, a program with these items and statements, and the programs behind it.
fn calling(function: &str, items: &str, statements: &str, behind: &str) -> String {
    format!("{}{behind}", with(F, &[(DO, function), (ITEMS, items), (USE, statements)]))
}

/// A function in front of `F`, which `F` refers to: `F` itself has no CALL.
fn through_g(g: &str, function: &str, items: &str, statements: &str, behind: &str) -> String {
    let (own, _) = F.split_at(F.find(PROGRAM).unwrap());
    let g = with(own, &[("FUNCTION-ID. F.", "FUNCTION-ID. G."), ("END FUNCTION F.", "END FUNCTION G."), ("F-BEGIN.\n", "G-BEGIN.\n"), (DO, g)]);
    let f = with(&calling(function, items, statements, behind), &[("FUNCTION-ID. F.\nDATA DIVISION.\n", "FUNCTION-ID. F.\nENVIRONMENT DIVISION.\nCONFIGURATION SECTION.\nREPOSITORY.\n    FUNCTION G.\nDATA DIVISION.\n")]);
    format!("{g}{f}")
}

/// `F` calls `S` with an item of its own, and gives its parameter and 1.
const CALLS: &str = "    CALL \"S\" USING W.\n    COMPUTE R = P + 1.\n";
/// The same with its parameter.
const PASSES: &str = "    CALL \"S\" USING P.\n    COMPUTE R = P + 1.\n";
/// `X` and `Z`, which has room for a sum.
const WIDE: &str = "01 X PIC 9(4) VALUE 5.\n01 Z PIC 9(6) VALUE 0.\n";

/// CALL in a function: HRLHLHPDF804, HRLHLHDPF602, HRCLRHCALL18, mki1742952461633, `lyz1742953030681` of 12.0.
#[test]
fn a_function_calls_a_program() {
    let one = |function: &str, behind: &str| calling(function, ITEMS, USE, behind);
    let shows_x = |function: &str, behind: &str| calling(function, ITEMS, "    COMPUTE Z = F (X).\n    DISPLAY X.\n", behind);
    let text = |function: &str, behind: &str| format!("{}{behind}", with(F, &[(RESULT, "01 R PIC X(4).\n"), (DO, function), (USE, "    DISPLAY F (X).\n")]));
    let missing = "the returning item R of the function F is used, but nothing has given it a value in this activation; MOVE a value to it first, also in front of a CALL which passes it (UCA081 ";
    let sets = called("S", "PIC 9(4)", "    DISPLAY \"S\" Q.\n    MOVE 12 TO Q.\n");
    let returns = "IDENTIFICATION DIVISION.\nPROGRAM-ID. S.\nDATA DIVISION.\nLINKAGE SECTION.\n01 Q PIC 9(4).\nPROCEDURE DIVISION RETURNING Q.\n    MOVE 12 TO Q.\n    GOBACK.\nEND PROGRAM S.\n";
    let by_value = "IDENTIFICATION DIVISION.\nPROGRAM-ID. S.\nDATA DIVISION.\nLINKAGE SECTION.\n01 Q PIC S9(9) COMP-5.\nPROCEDURE DIVISION USING BY VALUE Q.\n    IF Q = 12 DISPLAY \"TWELVE\".\n    GOBACK.\nEND PROGRAM S.\n";
    let upper = "    CALL \"CBL_TOUPPER\" USING P BY VALUE 3.\n    MOVE P TO R.\n";
    let upper = with(F, &[(PARAMETER, "01 P PIC X(3).\n"), (RESULT, "01 R PIC X(3).\n"), (DO, upper), ("01 X PIC 9(4) VALUE 5.\n01 Z PIC 9(4) VALUE 0.\n", "01 X PIC X(3) VALUE \"abc\".\n"), (USE, "    DISPLAY F (X).\n    DISPLAY X.\n")]);
    let stops = |id, function: &str, statements: &str, behind: &str, status| case(id, calling(function, ITEMS, statements, behind), Exits("BEFORE", status));
    let referred = "    MOVE F (X) TO Z.\n    DISPLAY \"NOT REACHED\".\n";
    let all = vec![
        case("MUF-078", one("    MOVE 1 TO W.\n    CALL \"S\" USING W.\n    DISPLAY W.\n    MOVE W TO R.\n", &adds()), Runs("0002\n0002")),
        case("MUF-330", shows_x("    CALL \"S\" USING P.\n    MOVE P TO R.\n", &adds()), Runs("0006")),
        case("MUF-330", shows_x("    CALL \"S\" USING P (2:3).\n    MOVE P TO R.\n", &called("S", "PIC X(3)", "    MOVE \"777\" TO Q.\n")), Runs("0777")),
        case("MUF-330", shows_x("    CALL \"S\" USING BY CONTENT P.\n    MOVE P TO R.\n", &adds()), Runs("0005")),
        case("MUF-331", one("    MOVE 0 TO R.\n    CALL \"S\" USING R.\n", &called("S", "PIC 9(4)", "    MOVE 12 TO Q.\n")), Runs("0012")),
        case("MUF-331", text("    MOVE SPACES TO R.\n    CALL \"S\" USING R.\n", &called("S", "PIC X(4)", "    MOVE \"text\" TO Q.\n")), Runs("text")),
        case("MUF-332", one("    CALL \"S\" USING R.\n", &sets), Stops("", missing)),
        case("MUF-332", one("    CALL \"S\" USING R.\n", &called("S", "PIC 9(4)", "    DISPLAY \"S\".\n")), Stops("", missing)),
        case("MUF-332", one("    CALL \"S\" USING BY CONTENT R.\n", &sets), Stops("", missing)),
        Case { level: Some("UCA081=unguaranteed"), ..case("MUF-332", one("    CALL \"S\" USING R.\n", &sets), Runs("S0000\n0012")) },
        case("MUF-333", one("    CALL \"S\" RETURNING R.\n", returns), Runs("0012")),
        case("MUF-333", calling("    CALL \"S\" GIVING R.\n", ITEMS, "    MOVE 4 TO RETURN-CODE.\n    MOVE F (X) TO Z.\n    DISPLAY Z.\n    IF RETURN-CODE = 4 DISPLAY \"KEPT\".\n    MOVE 0 TO RETURN-CODE.\n", returns), Runs("0012\nKEPT")),
        case("MUF-334", one("    CALL \"NOPE\" ON EXCEPTION MOVE 7 TO R END-CALL.\n", ""), Runs("0007")),
        case("MUF-334", one("    CALL \"NOPE\" ON EXCEPTION MOVE 7 TO R NOT ON EXCEPTION MOVE 8 TO R END-CALL.\n", ""), Runs("0007")),
        case("MUF-334", one("    MOVE 1 TO R.\n    CALL \"NOPE\".\n", ""), Stops("", "there is no program \"NOPE\"")),
        case("MUF-335", upper, Runs("ABC\nABC")),
        case("MUF-336", with(&one("    CALL V USING P.\n    MOVE P TO R.\n", &adds()), &[("01 W PIC 9(4) VALUE 0.\n", "01 V PIC X(8) VALUE \"S\".\n")]), Runs("0006")),
        case("MUF-336", with(&one("    CALL \"S\" USING BY VALUE N.\n    MOVE 1 TO R.\n", by_value), &[("01 W PIC 9(4) VALUE 0.\n", "01 N PIC S9(9) COMP-5 VALUE 12.\n")]), Runs("TWELVE\n0001")),
        case("MUF-336", one("    CALL \"S\" USING OMITTED.\n    MOVE 1 TO R.\n", &called("S", "PIC 9(4)", "    DISPLAY \"S\".\n")), Runs("S\n0001")),
        stops("MUF-338", "    DISPLAY \"BEFORE\".\n    CALL \"S\".\n    MOVE 1 TO R.\n", referred, &called("S", "", "    MOVE 6 TO RETURN-CODE.\n    STOP RUN.\n"), 6),
        stops("MUF-338", "    CALL \"S\".\n    DISPLAY \"BEFORE\".\n    STOP RUN.\n", referred, &called("S", "", "    MOVE 4 TO RETURN-CODE.\n"), 4),
        stops("MUF-338", "    DISPLAY \"BEFORE\".\n    STOP RUN.\n", &format!("    MOVE 4 TO RETURN-CODE.\n{referred}"), "", 0),
        case("MUF-339", through_g("    CALL \"S\" USING P.\n    MOVE P TO R.\n", "    COMPUTE R = G (P + 0).\n", ITEMS, "    COMPUTE Z = F (X).\n    DISPLAY Z.\n", &adds()), Runs("0006")),
        case("MUF-352", one("    CALL \"F\".\n    MOVE 1 TO R.\n", ""), Refused("CALL \"F\", which is a function of this source; refer to it as in MOVE F (X) TO Y (UCA079 ")),
        case("MUF-352", through_g("    MOVE 1 TO R.\n", "    CALL \"G\".\n    MOVE 1 TO R.\n", ITEMS, USE, ""), Refused("CALL \"G\", which is a function of this source; refer to it as in MOVE F (X) TO Y (UCA079 ")),
        case("MUF-352", one("    CALL \"M\".\n    MOVE 1 TO R.\n", ""), Stops("", "M is called again before it came back, but it is not RECURSIVE")),
        case("MUF-353", one("    CALL \"S\".\n    CANCEL \"S\".\n", &adds()), Refused("not supported yet: the function F has CANCEL")),
        case("MUF-353", one("    CALL \"S\" USING RETURN-CODE.\n", &adds()), Refused("not supported yet: the function F uses RETURN-CODE")),
        case("MUF-353", one("    CALL \"S\" GIVING RETURN-CODE.\n", &adds()), Refused("not supported yet: the function F uses RETURN-CODE")),
        case("MUF-353", one("    CALL \"S\" USING ADDRESS OF P.\n", &adds()), Refused("not supported yet: the function F has ADDRESS OF")),
        // MUF-353 and 469: CALL "S" USING P (1:W) in a function is taken, and reaches the level 01 of the argument.
        case("MUF-353", made("F", "", NO_DATA, "01 P PIC X(4).\n", NUM, "USING P RETURNING R", "    MOVE 2 TO W.\n    CALL \"S\" USING P (1:W).\n    MOVE 1 TO R.\n", "01 X PIC X(4) VALUE \"abcd\".\n01 Z PIC 9(4) VALUE 0.\n", "    MOVE F (X) TO Z.\n    DISPLAY Z.\n", "IDENTIFICATION DIVISION.\nPROGRAM-ID. S.\nDATA DIVISION.\nLINKAGE SECTION.\n01 Q PIC X(4).\nPROCEDURE DIVISION USING Q.\n    MOVE \"1234\" TO Q.\n    GOBACK.\nEND PROGRAM S.\n"), Runs("0001")),
        case("MUF-469", made("F", "", NO_DATA, "01 P PIC X.\n", NUM, "USING P RETURNING R", "    CALL \"S2\" USING P (1:2).\n    MOVE 1 TO R.\n", "01 G.\n   05 A PIC X VALUE \"a\".\n   05 B PIC 9 VALUE 2.\n01 Z PIC 9(4) VALUE 0.\n", "    MOVE F (A) TO Z.\n    DISPLAY A B.\n", "IDENTIFICATION DIVISION.\nPROGRAM-ID. S2.\nDATA DIVISION.\nLINKAGE SECTION.\n01 Q2 PIC X.\nPROCEDURE DIVISION USING Q2.\n    MOVE \"z9\" TO Q2 (1:2).\n    GOBACK.\nEND PROGRAM S2.\n"), Runs("z9")),
    ];
    all_hold("calls", all);
}

/// docs/using/other-results.md, "Two names of one storage": the record of another file with SAME AREA beside a function (HRLHLHPDF20A), and its remedy,
/// MUF-658. The other program there is in `call_cases.rs`.
#[test]
fn same_area_beside_a_function_as_the_guide_tells_hrlhlhpdf20a() {
    let page = include_str!("../../../docs/using/other-results.md").replace("\r\n", "\n");
    let section = page.split_once("\n## Two names of one storage\n").unwrap().1.split("\n## ").next().unwrap().to_string();
    let blocks: Vec<&str> = section.split("```").skip(1).step_by(2).map(|b| b.split_once('\n').unwrap().1).collect();
    let [_, _, _, _, fees, refused, before, ..] = blocks[..] else { panic!("{} blocks", blocks.len()) };
    const REFUSED: &str = "not supported yet: the function PRICE can change the operand BILL-FEE beside it; MOVE its result to an item in a statement before, and use the item";
    assert_eq!(refused.trim(), REFUSED);
    let all = vec![case("MUF-658", fees.to_string(), Refused(REFUSED)), case("MUF-658", with(fees, &[("    COMPUTE Z = BILL-FEE + PRICE (QTY).\n", before)]), Runs("000400"))];
    all_hold("same-area-beside", all);
}

/// What a program which the function calls can change of the unit with the reference, and what it cannot: HRLHLHEXAM04, HRCDRHCDIR6S, HRLHLHPDFC03,
/// HRLHLHPDF306, wcf1742953030910.
#[test]
fn what_a_called_program_can_change() {
    let external = &format!("{WIDE}01 E PIC 9(4) EXTERNAL.\n");
    let table = &format!("{WIDE}01 ET EXTERNAL.\n   05 T PIC 9 OCCURS 9 INDEXED BY IX.\n");
    let own_table = &format!("{WIDE}01 E PIC 9(4) EXTERNAL.\n01 TT.\n   05 T PIC 9(4) OCCURS 9.\n01 A PIC X(9).\n");
    let beside = |items: &str, statements: &str| calling(CALLS, items, statements, &adds());
    let without = |items: &str, statements: &str| calling(DO, items, statements, "");
    let text = |source: String| with(&source, &[(RESULT, "01 R PIC X(4).\n")]).replace("COMPUTE R = P + 1", "MOVE \"text\" TO R");
    let record = "01 G.\n   02 A2 PIC 9 VALUE 3.\n   02 A PIC 9 VALUE 1.\n   02 B PIC 9 VALUE 2.\n01 V REDEFINES G.\n   02 V1 PIC X.\n   02 V2 PIC 99.\n01 Z PIC 9(6) VALUE 0.\n";
    let of_digit = |source: String| with(&source, &[(PARAMETER, "01 P PIC 9.\n")]);
    let longer = |function: &str, statements: &str, behind: &str| of_digit(calling(function, record, statements, behind));
    let two_digits = called("S", "PIC 99", "    MOVE 0 TO Q.\n");
    let kept = |more: &str, before: &str| calling(CALLS, &format!("{WIDE}{more}"), &format!("{before}    COMPUTE Z = K + F (X).\n    DISPLAY Z.\n"), &format!("{}{}", adds(), called("T", "PIC 9(4)", "    CONTINUE.\n")));
    let k = "01 K PIC 9(4) VALUE 3.\n";
    // A second function of the source, H, which gives its parameter to a program or does not.
    let with_h = |h: &str, source: String| {
        let (own, _) = F.split_at(F.find(PROGRAM).unwrap());
        let h = with(own, &[("FUNCTION-ID. F.", "FUNCTION-ID. H."), ("END FUNCTION F.", "END FUNCTION H."), ("F-BEGIN.\n", "H-BEGIN.\n"), (DO, h)]);
        format!("{h}{}", with(&source, &[(REPOSITORY, "REPOSITORY.\n    FUNCTION F\n    FUNCTION H.\n")]))
    };
    // EXTINDEX (0107 of Object COBOL 4.1) is a directive up to level 12, whose storage rules are given.
    let extindex = |id, source: String, ends| Case { dialect: "MF:LEVEL-12", options: &["--rules", "MF"], ..case(id, format!("$SET EXTINDEX\n{source}"), ends) };
    let file = with(
        &beside(WIDE, "    COMPUTE Z = REC + F (X).\n    DISPLAY Z.\n"),
        &[("REPOSITORY.\n    FUNCTION F.\nDATA DIVISION.\n", "REPOSITORY.\n    FUNCTION F.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n    SELECT FL ASSIGN TO \"f.dat\".\nDATA DIVISION.\nFILE SECTION.\nFD FL EXTERNAL.\n01 REC PIC 9(4).\n")],
    );
    // A program which keeps the address of FR, and adds 1 there when the function calls it; FX is another record.
    let keeps = "IDENTIFICATION DIVISION.\nPROGRAM-ID. S.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 PT POINTER VALUE NULL.\nLINKAGE SECTION.\n01 Q PIC 9(4).\n01 V PIC 9(4).\n\
        PROCEDURE DIVISION USING Q.\n    IF PT = NULL SET PT TO ADDRESS OF Q\n    ELSE SET ADDRESS OF V TO PT ADD 1 TO V END-IF.\n    GOBACK.\nEND PROGRAM S.\n";
    let areas = |clause: &str, second: &str, statements: &str| {
        let clause = if clause.is_empty() { String::new() } else { format!("I-O-CONTROL.\n    {clause} FOR FL GL.\n") };
        let source = calling("    CALL \"S\" USING W.\n    MOVE P TO R.\n", WIDE, &format!("    MOVE 9 TO FR.\n    MOVE 2 TO FX.\n    CALL \"S\" USING FR.\n{statements}    DISPLAY Z.\n"), keeps);
        let files = format!("    SELECT FL ASSIGN TO \"f.dat\".\n    SELECT GL ASSIGN TO \"g.dat\".\n{clause}DATA DIVISION.\nFILE SECTION.\nFD FL.\n01 FR PIC 9(4).\n{second}");
        with(&source, &[("REPOSITORY.\n    FUNCTION F.\nDATA DIVISION.\n", &format!("REPOSITORY.\n    FUNCTION F.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n{files}"))])
    };
    let (of_another, of_the_same) = ("FD GL.\n01 FX PIC 9(4).\n", "01 FX PIC 9(4).\nFD GL.\n01 GR PIC 9(4).\n");
    let nested = |data: &str, first: &str, second_data: &str, second: &str| {
        with(
            &calling(CALLS, &format!("{WIDE}{data}"), "    CALL \"M1\".\n    CALL \"M2\".\n", ""),
            &[("END PROGRAM M.\n", &format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. M1.\nPROCEDURE DIVISION.\n{first}    GOBACK.\nEND PROGRAM M1.\nIDENTIFICATION DIVISION.\nPROGRAM-ID. M2.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 X2 PIC 9(4) VALUE 5.\n01 Z2 PIC 9(6).\n{second_data}PROCEDURE DIVISION.\n{second}    GOBACK.\nEND PROGRAM M2.\nEND PROGRAM M.\n{}{}", adds(), called("T", "PIC 9(4)", "    CONTINUE.\n")))],
        )
    };
    let shows = "    DISPLAY Z.\n";
    let mut all = vec![
        case("MUF-340", beside(external, &format!("    MOVE 10 TO E.\n    COMPUTE Z = E + F (X).\n{shows}")), Refused("not supported yet: the function F can change the operand E beside it; MOVE its result to an item in a statement before, and use the item")),
        case("MUF-340", beside(external, &format!("    MOVE 10 TO E.\n    MOVE F (X) TO Z.\n    COMPUTE Z = E + Z.\n{shows}")), Runs("000016")),
        case("MUF-340", text(beside(external, "    DISPLAY E F (X).\n")), Refused("the function F can change the operand E beside it")),
        case("MUF-340", beside(external, "    IF E = F (X) DISPLAY \"Y\".\n"), Refused("the function F can change the operand E beside it")),
        extindex("MUF-340", beside(table, "    SET IX TO 2.\n    IF IX = F (1) DISPLAY \"Y\".\n"), Refused("the function F can change the operand IX beside it")),
        case("MUF-340", file, Refused("the function F can change the operand REC beside it")),
        case("MUF-658", areas("SAME AREA", of_another, "    COMPUTE Z = FX + F (X).\n"), Refused("not supported yet: the function F can change the operand FX beside it; MOVE its result to an item in a statement before, and use the item")),
        case("MUF-658", areas("SAME RECORD AREA", of_another, "    COMPUTE Z = FX + F (X).\n"), Refused("the function F can change the operand FX beside it")),
        case("MUF-658", areas("", of_the_same, "    COMPUTE Z = FX + F (X).\n"), Refused("the function F can change the operand FX beside it")),
        case("MUF-658", areas("", of_another, "    COMPUTE Z = FX + F (X).\n"), Runs("000007")),
        case("MUF-658", areas("SAME AREA", of_another, "    MOVE F (X) TO Z.\n    COMPUTE Z = FX + Z.\n"), Runs("000008")),
        case("MUF-658", areas("SAME RECORD AREA", of_another, "    MOVE F (X) TO Z.\n    COMPUTE Z = FX + Z.\n"), Runs("000008")),
        case("MUF-658", areas("", of_the_same, "    MOVE F (X) TO Z.\n    COMPUTE Z = FX + Z.\n"), Runs("000008")),
        case("MUF-341", through_g(CALLS, "    COMPUTE R = G (P + 0).\n", external, &format!("    COMPUTE Z = E + F (X).\n{shows}"), &adds()), Refused("the function F can change the operand E beside it")),
        case("MUF-341", beside(own_table, "    MOVE F (X) TO T (E).\n"), Refused("the function F can change E, which tells where the receiver T (E) is")),
        case("MUF-341", text(beside(own_table, "    MOVE F (X) TO A (E:1).\n")), Refused("the function F can change E, which tells where the receiver A (E:1) is")),
        case("MUF-341", beside(external, "    ADD F (X) TO E.\n"), Refused("the function F can change the receiver E, which is an operand too")),
        case("MUF-342", longer(PASSES, &format!("    COMPUTE Z = B + F (A).\n{shows}"), &two_digits), Refused("the function F can change the operand B beside it")),
        case("MUF-342", longer(PASSES, &format!("    COMPUTE Z = A2 + F (A).\n{shows}"), &two_digits), Refused("the function F can change the operand A2 beside it")),
        case("MUF-342", longer(PASSES, &format!("    COMPUTE Z = V2 + F (A).\n{shows}"), &two_digits), Refused("the function F can change the operand V2 beside it")),
        case("MUF-342", longer(PASSES, "    IF V1 = \"3\" COMPUTE Z = B + F (A).\n", ""), Refused("the function F can change the operand B beside it")),
        case("MUF-342", with(&longer("    CALL N USING P.\n    MOVE 1 TO R.\n", "    COMPUTE Z = B + F (A).\n", &two_digits), &[("01 W PIC 9(4) VALUE 0.\n", "01 N PIC X(8) VALUE \"S\".\n")]), Refused("the function F can change the operand B beside it")),
        case("MUF-343", kept(k, "    CALL \"T\" USING K.\n"), Refused("the function F can change the operand K beside it")),
        case("MUF-343", with_h("    CALL \"S\" USING P.\n    MOVE 1 TO R.\n", kept(k, "    MOVE H (K) TO Z.\n")), Refused("the function F can change the operand K beside it")),
        case("MUF-343", kept(k, "    CALL \"T\" RETURNING K.\n"), Refused("the function F can change the operand K beside it")),
        case("MUF-343", kept(&format!("{k}01 PT POINTER.\n"), "    SET PT TO ADDRESS OF K.\n"), Refused("the function F can change the operand K beside it")),
        case("MUF-343", kept("01 KR.\n   02 K PIC 9(4) VALUE 3.\n   02 K2 PIC 9(4).\n", "    CALL \"T\" USING K2.\n"), Refused("the function F can change the operand K beside it")),
        case("MUF-343", nested("01 K PIC 9(4) VALUE 3 GLOBAL.\n", "    CALL \"T\" USING K.\n", "", "    COMPUTE Z2 = K + F (X2).\n"), Refused("the function F can change the operand K beside it")),
        case("MUF-344", without(external, &format!("    MOVE 10 TO E.\n    COMPUTE Z = E + F (X).\n{shows}")), Runs("000016")),
        case("MUF-344", of_digit(without(record, &format!("    COMPUTE Z = B + F (A).\n{shows}"))), Runs("000004")),
        case("MUF-344", format!("{}{}", without(&format!("{WIDE}{k}"), &format!("    CALL \"T\" USING K.\n    COMPUTE Z = K + F (X).\n{shows}")), called("T", "PIC 9(4)", "    CONTINUE.\n")), Runs("000009")),
        extindex("MUF-344", without(table, "    SET IX TO 2.\n    IF IX = F (1) DISPLAY \"Y\".\n"), Runs("Y")),
        case("MUF-344", calling("    CALL \"S\" GIVING W.\n    COMPUTE R = P + 1.\n", WIDE, &format!("    MOVE 4 TO RETURN-CODE.\n    COMPUTE Z = RETURN-CODE + F (X).\n{shows}    MOVE 0 TO RETURN-CODE.\n"), &called("S", "", "    MOVE 9 TO RETURN-CODE.\n")).replace("01 W PIC 9(4) VALUE 0.\n", "01 W PIC S9(9) COMP-5.\n"), Runs("000010")),
        case("MUF-345", beside(external, "    COMPUTE E = F (X).\n    DISPLAY E.\n"), Runs("0006")),
        case("MUF-345", beside(&format!("{WIDE}01 Y PIC 9(4) VALUE 7.\n"), &format!("    COMPUTE Z = Y + F (X).\n{shows}")), Runs("000013")),
        case("MUF-345", kept(k, "    CALL \"T\" USING BY CONTENT K.\n"), Runs("000009")),
        case("MUF-345", kept("01 K PIC 9(4) VALUE 3.\n01 KX REDEFINES K PIC X(4).\n", "    CALL \"CBL_TOUPPER\" USING KX BY VALUE 4.\n"), Runs("000009")),
        case("MUF-345", nested("", "    CONTINUE.\n", "01 Y PIC 9(4) VALUE 7.\nLOCAL-STORAGE SECTION.\n01 L PIC 9.\n", "    COMPUTE Z2 = Y + F (X2).\n    DISPLAY Z2.\n"), Runs("000013")),
    ];
    // The unit with the reference can be called again.
    let again = |items: &str, statements: &str, function: &str| calling(function, items, statements, &adds());
    let local = &format!("{WIDE}01 D PIC 9(4) VALUE 4.\n01 TT.\n   05 T PIC 9 OCCURS 9 INDEXED BY IX.\nLOCAL-STORAGE SECTION.\n01 L PIC 9(4) VALUE 7.\n");
    let global = nested("01 D PIC 9(4) VALUE 4 GLOBAL.\nLOCAL-STORAGE SECTION.\n01 L PIC 9.\n", "    CONTINUE.\n", "", "    COMPUTE Z2 = D + F (X2).\n");
    all.extend([
        case("MUF-356", again(local, "    COMPUTE Z = D + F (X).\n", CALLS), Refused("the function F can change the operand D beside it")),
        case("MUF-356", again(local, "    COMPUTE Z = RETURN-CODE + F (X).\n", CALLS), Refused("the function F can change the operand RETURN-CODE beside it")),
        case("MUF-356", again(local, "    SET IX TO 2.\n    IF IX = F (1) DISPLAY \"Y\".\n", CALLS), Refused("the function F can change the operand IX beside it")),
        case("MUF-356", again(local, &format!("    COMPUTE Z = L + F (X).\n{shows}"), CALLS), Runs("000013")),
        case("MUF-356", again(local, &format!("    COMPUTE Z = D + F (X).\n{shows}"), DO), Runs("000010")),
        // The value of a section used as a function is no item, and nothing which is called gets it.
        case("MUF-356", with(&again(local, "M1 SECTION.\n    COMPUTE Z = TWICE (VALUE 4) + F (X).\n    DISPLAY Z.\n    STOP RUN.\nTWICE SECTION (H AS BINARY-LONG) RETURNING V AS BINARY-LONG.\n    COMPUTE V = H * 2.\n", CALLS), &[("M-BEGIN.\n", ""), ("    COMPUTE V = H * 2.\n    STOP RUN.\n", "    COMPUTE V = H * 2.\n")]), Runs("000014")),
        case("MUF-356", global, Refused("the function F can change the operand D beside it")),
    ]);
    // An argument which is not passed on, or only as a copy.
    let item = "01 LINE-ITEM.\n   02 QTY PIC 9(3) VALUE 3.\n   02 ITEM PIC X(4) VALUE \"ab\".\n01 Z PIC 9(6).\n01 K PIC X(4) VALUE \"0007\".\n01 KN REDEFINES K PIC 9(4).\n";
    let price = |function: &str, statements: &str| with(&calling(function, item, statements, &format!("{}{}", adds(), called("TEXT-S", "PIC X(4)", "    MOVE \"zz\" TO Q.\n"))), &[(PARAMETER, "01 P PIC X(4).\n")]);
    let quantity = &format!("    COMPUTE Z = QTY * F (ITEM).\n{shows}");
    all.extend([
        case("MUF-362", price("    CALL \"S\" USING W.\n    COMPUTE R = W + 4.\n", quantity), Runs("000015")),
        case("MUF-362", price("    CALL \"TEXT-S\" USING BY CONTENT P.\n    MOVE 5 TO R.\n", quantity), Runs("000015")),
        case("MUF-362", price("    CALL \"CBL_TOUPPER\" USING P BY VALUE 4.\n    MOVE 5 TO R.\n", quantity), Runs("000015")),
        case("MUF-362", price("    CALL \"S\" USING W.\n    MOVE 5 TO R.\n", &format!("    MOVE F (K) TO Z.\n    COMPUTE Z = KN + F (ITEM).\n{shows}")), Runs("000012")),
    ]);
    // STICKY-LINKAGE"2": a parameter which is left out is still the argument of a reference before.
    let second = |items: &str, statements: &str| format!("$SET STICKY-LINKAGE\"2\"\n{}", with(F, &[(PARAMETER, "01 P PIC 9(4).\n01 Q PIC 9(4).\n"), (HEADER, "USING P Q RETURNING R"), (DO, "    ADD 1 TO Q.\n    COMPUTE R = P + 1.\n"), (ITEMS, items), (USE, statements)]));
    let left_out = |beside: &str| Refused(leaked(left_out_beside("F", "F", beside)));
    let sticky = &format!("{WIDE}01 KR.\n   02 K PIC 9(4) VALUE 10.\n   02 N PIC 9(4) VALUE 1.\n01 Y PIC 9(4) VALUE 0.\n");
    let around = with(
        &second(&format!("{WIDE}01 K PIC 9(4) VALUE 10.\n01 KG REDEFINES K PIC 9(4) GLOBAL.\n"), "    COMPUTE Z = F (X K).\n    CALL \"M1\".\n"),
        &[("END PROGRAM M.\n", "IDENTIFICATION DIVISION.\nPROGRAM-ID. M1.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 X1 PIC 9(4) VALUE 5.\n01 Z1 PIC 9(6).\nPROCEDURE DIVISION.\n    COMPUTE Z1 = KG + F (X1).\n    DISPLAY Z1.\n    GOBACK.\nEND PROGRAM M1.\nEND PROGRAM M.\n")],
    );
    all.extend([
        // Whose argument it is, and which item stands beside it, is not asked.
        case("MUF-358", second(sticky, &format!("    COMPUTE Z = F (K Y).\n    COMPUTE Z = K + F (X).\n{shows}")), left_out("K")),
        case("MUF-358", second(sticky, &format!("    COMPUTE Z = F (X K).\n    COMPUTE Z = N + F (X).\n{shows}")), left_out("N")),
        case("MUF-358", second(sticky, &format!("    COMPUTE Z = F (X K).\n    COMPUTE Z = K + F (X).\n{shows}")), left_out("K")),
        // Another occurrence of the table, by another name.
        case("MUF-358", second(&format!("{WIDE}01 TT.\n   02 T PIC 9(4) OCCURS 3 VALUE 1.\n01 TV REDEFINES TT.\n   02 T1 PIC 9(4).\n   02 T2 PIC 9(4).\n"), &format!("    COMPUTE Z = F (X T (2)).\n    COMPUTE Z = T2 + F (X).\n{shows}")), left_out("T2")),
        case("MUF-358", around, left_out("KG")),
        case("MUF-358", second(sticky, &format!("    COMPUTE Z = F (X K).\n    MOVE F (X) TO Z.\n    COMPUTE Z = K + Z.\n{shows}")), Runs("000018")),
        case("MUF-358", second(sticky, &format!("    COMPUTE Z = F (X K).\n    COMPUTE Z = Y + F (X K).\n{shows}")), Runs("000006")),
    ]);
    all_hold("reached", all);
}

/// The registers beside a function: HRLHLHPDF40E, mki1742952461633, HRLHLHPDF306, HRLHLHPDFC03.
#[test]
fn registers_beside_a_function() {
    let gives = "    CALL \"S\" GIVING N.\n    COMPUTE R = P + 1.\n";
    let of = |function: &str, more: &str, statements: &str| {
        let source = calling(function, &format!("{WIDE}{more}"), statements, &called("S", "", "    MOVE 3 TO RETURN-CODE.\n"));
        with(&source, &[("01 W PIC 9(4) VALUE 0.\n", "01 N PIC S9(9) COMP-5.\n")])
    };
    let printer = |source: String| {
        with(&source, &[("REPOSITORY.\n    FUNCTION F.\nDATA DIVISION.\n", "REPOSITORY.\n    FUNCTION F.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n    SELECT PR ASSIGN TO \"lin.out\".\nDATA DIVISION.\nFILE SECTION.\nFD PR LINAGE IS 20 LINES.\n01 PL PIC X(10).\n")])
    };
    let local = "01 TT.\n   05 T PIC 9(4) OCCURS 20.\nLOCAL-STORAGE SECTION.\n01 L PIC 9.\n";
    let sum = |register: &str| format!("    COMPUTE Z = {register} + F (X).\n    DISPLAY Z.\n    MOVE 0 TO RETURN-CODE.\n");
    let lines = &format!("    OPEN OUTPUT PR.\n{}    CLOSE PR.\n", sum("LINAGE-COUNTER"));
    let mut all = Vec::new();
    for function in [DO, gives] {
        all.push(case("MUF-359", of(function, "", &format!("    MOVE 4 TO RETURN-CODE.\n{}", sum("RETURN-CODE"))), Runs("000010")));
        all.push(case("MUF-359", of(function, "", &format!("    MOVE 4 TO SORT-RETURN.\n{}", sum("SORT-RETURN"))), Runs("000010")));
        all.push(case("MUF-359", printer(of(function, "", lines)), Runs("000007")));
        for register in ["JSON-CODE", "JSON-STATUS", "XML-CODE"] {
            all.push(case("MUF-359", of(function, "", &sum(register)), Runs("000006")));
        }
    }
    all.push(case("MUF-360", printer(of(gives, local, lines)), Refused("the function F can change the operand LINAGE-COUNTER beside it")));
    for (register, told) in [
        ("JSON-CODE", "the function F can change the operand JSON-CODE beside it"),
        ("JSON-STATUS", "the function F can change the operand JSON-STATUS beside it"),
        ("XML-CODE", "the function F can change the operand XML-CODE beside it"),
        ("SORT-RETURN", "the function F can change the operand SORT-RETURN beside it"),
    ] {
        all.push(case("MUF-360", of(gives, local, &sum(register)), Refused(told)));
    }
    all.push(case("MUF-360", printer(of(gives, local, "    MOVE F (X) TO T (LINAGE-COUNTER).\n")), Refused("the function F can change LINAGE-COUNTER, which tells where the receiver T (LINAGE-COUNTER) is")));
    all.push(case("MUF-360", of(gives, local, "    IF F (X) = JSON-CODE DISPLAY \"Y\".\n"), Refused("the function F can change the operand JSON-CODE beside it")));
    all.push(case("MUF-360", of(gives, local, "    ADD F (X) TO SORT-RETURN.\n"), Refused("the function F can change the receiver SORT-RETURN, which is an operand too")));
    let passed = of(gives, "", &format!("    CALL \"T\" USING RETURN-CODE.\n{}", sum("RETURN-CODE")));
    all.push(case("MUF-361", format!("$SET NOP64\n{passed}{}", called("T", "PIC S9(4) COMP", "    CONTINUE.\n")), Refused("the function F can change the operand RETURN-CODE beside it")));
    // Each other way in which a register is given away, and beside it one which gives its value.
    let section = |statement: &str| {
        let statements = format!("M1 SECTION.\n    {statement}.\n{}    STOP RUN.\nTAKES SECTION (REFERENCE H AS BINARY-LONG).\n    CALL \"T\" USING H.\nREADS SECTION (VALUE V AS BINARY-LONG).\n    DISPLAY \"READ\".\n", sum("RETURN-CODE"));
        let source = with(&of(gives, "", &statements), &[("M-BEGIN.\n", ""), ("    DISPLAY \"READ\".\n    STOP RUN.\n", "    DISPLAY \"READ\".\n")]);
        format!("$SET NOP64\n{source}{}", called("T", "PIC S9(9) COMP-5", "    CONTINUE.\n"))
    };
    all.push(case("MUF-366", section("PERFORM TAKES (RETURN-CODE)"), Refused("the function F can change the operand RETURN-CODE beside it")));
    all.push(case("MUF-366", section("PERFORM READS (RETURN-CODE)"), Runs("READ\n000006")));
    for (register, how, ends) in [
        ("RETURN-CODE", "USING RETURN-CODE", Refused("the function F can change the operand RETURN-CODE beside it")),
        ("JSON-CODE", "USING BY REFERENCE JSON-CODE", Refused("the function F can change the operand JSON-CODE beside it")),
        ("JSON-CODE", "RETURNING JSON-CODE", Refused("the function F can change the operand JSON-CODE beside it")),
        ("JSON-CODE", "USING BY VALUE JSON-CODE", Runs("000006")),
    ] {
        // The method is not there, so the statement stands on a path which is not taken. K is a class of the class library, so that compiled
        // programs can emit the INVOKE (a class which is not there is refused when compiling).
        let source = of(gives, "", &format!("    IF X = 9 INVOKE K \"take\" {how}.\n{}", sum(register)));
        let source = with(&source, &[("REPOSITORY.\n    FUNCTION F.\nDATA DIVISION.\n", "REPOSITORY.\n    FUNCTION F.\nOBJECT SECTION.\nCLASS-CONTROL.\n    K IS CLASS \"chararry\".\nDATA DIVISION.\n")]);
        all.push(case("MUF-367", format!("$SET NOP64\n{source}"), ends));
    }
    // An index is no item and no register.
    let index = |statement: &str| {
        let source = of(gives, "01 TT.\n   05 E PIC 9 OCCURS 9 INDEXED BY IX.\n", &format!("    SET IX TO 2.\n    {statement}.\n    IF IX = F (1) DISPLAY \"Y\".\n    MOVE 0 TO RETURN-CODE.\n"));
        let source = with(&source, &[("REPOSITORY.\n    FUNCTION F.\nDATA DIVISION.\n", "REPOSITORY.\n    FUNCTION F.\nOBJECT SECTION.\nCLASS-CONTROL.\n    K IS CLASS \"chararry\".\nDATA DIVISION.\n")]);
        format!("$SET NOP64\n{source}{}", called("T", "PIC S9(9) COMP-5", "    CONTINUE.\n"))
    };
    for (statement, is_kept) in [
        ("CALL \"T\" USING IX", true),
        ("CALL \"T\" USING BY CONTENT IX", false),
        ("IF X = 9 INVOKE K \"take\" USING IX", true),
        ("IF X = 9 INVOKE K \"take\" USING BY CONTENT IX", false),
    ] {
        all.push(case("MUF-369", index(statement), if is_kept { Refused("the function F can change the operand IX beside it") } else { Runs("Y") }));
    }
    // With RTNCODE-SIZE"2" an item PIC S9(4) COMP is described as RETURN-CODE, so that S can have its address.
    let returns = "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nDATA DIVISION.\nLINKAGE SECTION.\n01 Q PIC S9(4) COMP.\nPROCEDURE DIVISION RETURNING Q.\n    MOVE 0 TO Q.\n    GOBACK.\nEND PROGRAM T.\n";
    let returned = |to: &str| format!("$SET NOP64 RTNCODE-SIZE\"2\"\n{}{returns}", of(gives, "01 K PIC S9(4) COMP.\n", &format!("    CALL \"T\" RETURNING {to}.\n{}", sum("RETURN-CODE"))));
    all.push(case("MUF-368", returned("RETURN-CODE"), Refused("the function F can change the operand RETURN-CODE beside it")));
    all.push(case("MUF-368", returned("K"), Runs("000006")));
    all_hold("registers", all);
}

/// RETURN-CODE behind a function which called a program: mki1742952461633, xuk1742952401634, HRLHLHPDF908, HRLHLHPDF804, HRCLRHCALL18, HRCLRHCALL7J, HRCLRHCALL1K.
#[test]
fn return_code_behind_a_function_which_calls() {
    let code = |name: &str, code: &str| called(name, "", &format!("    MOVE {code} TO RETURN-CODE.\n"));
    let of = |function: &str, before: &str, behind: &str, programs: &str| calling(function, WIDE, &format!("    MOVE {before} TO RETURN-CODE.\n    MOVE F (X) TO Z.\n    DISPLAY Z.\n{behind}"), programs);
    let gets = "    CALL \"S\".\n    COMPUTE R = P + 1.\n";
    let four = &code("S", "4");
    let ends = "    MOVE 0 TO RETURN-CODE.\n";
    let look = "    IF RETURN-CODE = 0 DISPLAY \"LOOKED\".\n    MOVE 0 TO RETURN-CODE.\n";
    const TOLD: &str = "not supported yet: RETURN-CODE is used after the function F, which has the RETURN-CODE 4 of a program which it called, while M has 0; give the CALL in F the phrase GIVING with an item, which takes the number";
    let same = |source: String, shows| case("MUF-346", source, Stops(shows, TOLD));
    let mut all = vec![
        same(of(gets, "0", "    DISPLAY RETURN-CODE.\n", four), "000006"),
        same(of(gets, "0", "    MOVE RETURN-CODE TO Z.\n", four), "000006"),
        same(of(gets, "0", look, four), "000006"),
        same(calling(gets, WIDE, "    DISPLAY \"B\".\n    COMPUTE Z = RETURN-CODE + F (X).\n    DISPLAY Z.\n", four), "B"),
        Case { level: Some("unguaranteed"), ..same(of(gets, "0", look, four), "000006") },
        Case { level: Some("measured"), ..same(of(gets, "0", look, four), "000006") },
        case("MUF-346", of(gets, "7", look, four), Stops("000006", "which has the RETURN-CODE 4 of a program which it called, while M has 7;")),
        case("MUF-346", of(gets, "4", look, &code("S", "0")), Stops("000006", "which has the RETURN-CODE 0 of a program which it called, while M has 4;")),
        case("MUF-346", with(&of("    CALL \"S\" GIVING W.\n    COMPUTE R = P + 1.\n", "7", &format!("    IF RETURN-CODE = 7 DISPLAY \"KEPT\".\n{ends}"), four), &[("01 W PIC 9(4) VALUE 0.\n", "01 W PIC S9(9) COMP-5.\n")]), Runs("000006\nKEPT")),
        case("MUF-347", of(gets, "0", "", four), Stops("000006", TOLD)),
        case("MUF-347", with(&of(gets, "0", "", four), &[("    STOP RUN.\n", "    GOBACK.\n")]), Stops("000006", TOLD)),
        case("MUF-347", of(gets, "0", ends, four), Runs("000006")),
        case("MUF-348", of("    IF P = 9 CALL \"S\".\n    COMPUTE R = P + 1.\n", "4", &format!("    IF RETURN-CODE = 4 DISPLAY \"KEPT\".\n{ends}"), &code("S", "9")), Runs("000006\nKEPT")),
        case("MUF-348", of("    IF P = 5 CALL \"S\".\n    COMPUTE R = P + 1.\n", "4", "    MOVE 0 TO RETURN-CODE.\n    MOVE F (1) TO Z.\n    DISPLAY Z.\n    IF RETURN-CODE = 0 DISPLAY \"KEPT\".\n", four), Runs("000006\n000002\nKEPT")),
        case("MUF-348", of("    CALL \"NOPE\" ON EXCEPTION CONTINUE END-CALL.\n    COMPUTE R = P + 1.\n", "4", &format!("    IF RETURN-CODE = 4 DISPLAY \"KEPT\".\n{ends}"), ""), Runs("000006\nKEPT")),
        case("MUF-348", of("    CALL \"CBL_AND\" USING W W BY VALUE 4.\n    COMPUTE R = P + 1.\n", "4", &format!("    IF RETURN-CODE = 4 DISPLAY \"KEPT\".\n{ends}"), ""), Runs("000006\nKEPT")),
        case("MUF-351", refers_again(&["    IF P = 9 CALL \"S\".\n    COMPUTE R = P + 1.\n"], "\"S\"", ""), Runs("0006")),
    ];
    // A routine of the library gives the status 0.
    let upper = "    CALL \"CBL_TOUPPER\" USING W BY VALUE 4.\n    COMPUTE R = P + 1.\n";
    let of_text = |source: String| with(&source, &[("01 W PIC 9(4) VALUE 0.\n", "01 W PIC X(4) VALUE \"ab\".\n")]);
    all.extend([
        case("MUF-349", of_text(of(upper, "4", look, "")), Stops("000006", "which has the RETURN-CODE 0 of a program which it called, while M has 4;")),
        case("MUF-349", of_text(of(upper, "0", look, "")), Runs("000006\nLOOKED")),
        case("MUF-349", of(gets, "4", &format!("    IF RETURN-CODE = 4 DISPLAY \"KEPT\".\n{ends}"), four), Runs("000006\nKEPT")),
        case("MUF-349", of(gets, "0", look, &code("S", "0")), Runs("000006\nLOOKED")),
    ]);
    // One which is not told.
    let close = "    CALL \"CBL_CLOSE_FILE\" USING H.\n    COMPUTE R = P + 1.\n";
    let handle = "01 H PIC X(4) COMP-5 VALUE 0.\n";
    let of_handle = |source: String| with(&source, &[("01 W PIC 9(4) VALUE 0.\n", handle)]);
    let untold = "which has the RETURN-CODE one which is not told of a program which it called, while M has 0;";
    all.extend([
        case("MUF-350", of_handle(of(close, "0", look, "")), Stops("000006", untold)),
        Case { level: Some("UCA053=unguaranteed"), ..case("MUF-350", of_handle(of(close, "0", look, "")), Stops("000006", untold)) },
        case("MUF-350", of_handle(of(close, "0", ends, "")), Runs("000006")),
        case("MUF-350", with(&of_handle(of(&with(close, &[("USING H", "USING H RETURNING N")]), "0", look, "")), &[(handle, &format!("{handle}01 N PIC S9(9) COMP-5.\n"))]), Runs("000006\nLOOKED")),
    ]);
    // Through a second function.
    let through = |g: &str, first: &str, behind: &str, programs: &str| through_g(g, "    COMPUTE R = G (P + 0).\n", WIDE, &format!("{first}    MOVE 0 TO RETURN-CODE.\n    MOVE F (X) TO Z.\n    DISPLAY Z.\n{behind}"), programs);
    all.extend([
        case("MUF-363", through(gets, "", look, four), Stops("000006", untold)),
        case("MUF-363", with(&through(gets, "    MOVE 4 TO RETURN-CODE.\n    MOVE F (1) TO Z.\n", look, four), &[("    COMPUTE R = G (P + 0).\n", "    IF P = 1 CALL \"S\".\n    COMPUTE R = G (P + 0).\n")]), Stops("000006", TOLD)),
    ]);
    // The register of the program has a status which is not told.
    let failed = |look: &str| {
        let source = calling(gets, &format!("{WIDE}{handle}"), &format!("    CALL \"CBL_CLOSE_FILE\" USING H.\n    MOVE F (X) TO Z.\n    DISPLAY Z.\n{look}"), &code("S", "0"));
        case("MUF-364", source, if look == ends { Runs("000006") } else { Stops("000006", "which has the RETURN-CODE 0 of a program which it called, while M has one which is not told;") })
    };
    all.extend([failed(ends), failed("    DISPLAY RETURN-CODE.\n")]);
    // What gives the register a value, and what hands it on.
    let two = &format!("{four}{}", code("T", "2"));
    let hands = |from: &str, behind: &str| {
        // M refers to F, and U in front of it calls M.
        let first = format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. U.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 N PIC S9(9) COMP-5.\nPROCEDURE DIVISION.\n    CALL \"M\"{from}.\n    DISPLAY \"BACK\".\n{behind}    STOP RUN.\nEND PROGRAM U.\n");
        let source = with(&of(gets, "0", "", four), &[("    STOP RUN.\n", "    GOBACK.\n")]);
        let at = source.find(PROGRAM).unwrap();
        format!("{}{first}{}", &source[..at], &source[at..])
    };
    all.extend([
        case("MUF-365", of(gets, "0", &format!("    MOVE 1 TO RETURN-CODE.\n    IF RETURN-CODE = 1 DISPLAY \"ONE\".\n{ends}"), four), Runs("000006\nONE")),
        case("MUF-365", of(gets, "0", &format!("    CALL \"T\".\n    IF RETURN-CODE = 2 DISPLAY \"TWO\".\n{ends}"), two), Runs("000006\nTWO")),
        case("MUF-365", with(&of(gets, "0", "    CALL \"T\" GIVING N.\n    IF RETURN-CODE = 2 DISPLAY \"TWO\".\n", two), &[(WIDE, &format!("{WIDE}01 N PIC S9(9) COMP-5.\n"))]), Stops("000006", TOLD)),
        case("MUF-365", hands("", "    IF RETURN-CODE = 4 DISPLAY \"FOUR\".\n"), Stops("000006\nBACK", TOLD)),
        case("MUF-365", hands("", ends), Runs("000006\nBACK")),
        case("MUF-365", hands(" GIVING N", ends), Stops("000006", TOLD)),
        case("MUF-365", hands(" GIVING RETURN-CODE", ends), Stops("000006", TOLD)),
    ]);
    all_hold("codes", all);
}

/// A source in which `S` refers to `F`: the statements of `F`, or of `G` and `F`, which refers to G. `name` is what they call; `behind` more programs.
fn refers_again(functions: &[&str], name: &str, behind: &str) -> String {
    let refers = "IDENTIFICATION DIVISION.\nPROGRAM-ID. S.\nENVIRONMENT DIVISION.\nCONFIGURATION SECTION.\nREPOSITORY.\n    FUNCTION F.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 S1 PIC 9(4) VALUE 1.\n01 S2 PIC 9(4).\nPROCEDURE DIVISION.\n    DISPLAY \"S\".\n    MOVE F (S1) TO S2.\n    DISPLAY \"NOT REACHED\".\n    GOBACK.\nEND PROGRAM S.\n";
    let programs = format!("{refers}{behind}");
    let source = match functions {
        [f] => calling(f, ITEMS, USE, &programs),
        [g, f] => through_g(g, f, ITEMS, USE, &programs),
        _ => unreachable!("one or two functions"),
    };
    source.replace("CALL \"S\"", &format!("CALL {name}"))
}

/// A function which is referred to before it came back: HRLHLHCLANU013, HRLHLHCLANU045F004, lyz1742953030681; and its argument given to the unit which has it: HRLHLHPDFA02,
/// HRLHLHDPF602.
#[test]
fn a_function_reached_again() {
    const TOLD: &str = "not supported yet: the function F is activated again by S before it came back; write it as a loop";
    let calls = "    DISPLAY \"F\".\n    CALL \"S\".\n    MOVE 1 TO R.\n";
    let in_item = |source: String| with(&source, &[("FUNCTION-ID. F.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 W PIC 9(4) VALUE 0.\n", "FUNCTION-ID. F.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 V PIC X(8) VALUE \"S\".\n")]);
    // S is contained in the program called, and is called there by a pointer.
    let s = refers_again(&[calls], "\"S\"", "");
    let (front, own) = s.split_at(s.find("IDENTIFICATION DIVISION.\nPROGRAM-ID. S.").unwrap());
    let contained = format!("{front}IDENTIFICATION DIVISION.\nPROGRAM-ID. O.\nPROCEDURE DIVISION.\n    CALL \"S\".\n    GOBACK.\n{own}END PROGRAM O.\n").replacen("CALL \"S\"", "CALL \"O\"", 1);
    let pointer = format!("{front}IDENTIFICATION DIVISION.\nPROGRAM-ID. O.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 PP PROCEDURE-POINTER.\nPROCEDURE DIVISION.\n    SET PP TO ENTRY \"S\".\n    CALL PP.\n    GOBACK.\nEND PROGRAM O.\n{own}").replacen("CALL \"S\"", "CALL \"O\"", 1);
    let again = "IDENTIFICATION DIVISION.
FUNCTION-ID. F.
DATA DIVISION.
LINKAGE SECTION.
01 P PIC X(8).
01 R PIC 9.
PROCEDURE DIVISION USING P RETURNING R.
    CALL \"AGAIN\" USING P.
    MOVE 1 TO R.
    GOBACK.
END FUNCTION F.
IDENTIFICATION DIVISION.
PROGRAM-ID. M.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 A PIC X(8).
PROCEDURE DIVISION.
    CALL \"AGAIN\" USING A.
    STOP RUN.
END PROGRAM M.
IDENTIFICATION DIVISION.
PROGRAM-ID. AGAIN RECURSIVE.
ENVIRONMENT DIVISION.
CONFIGURATION SECTION.
REPOSITORY.
    FUNCTION F.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 W PIC X(8) VALUE \"ABCDEFGH\".
01 N PIC 9 VALUE 0.
01 Z PIC 9.
LOCAL-STORAGE SECTION.
01 L PIC 9.
LINKAGE SECTION.
01 P PIC X(8).
PROCEDURE DIVISION USING P.
    ADD 1 TO N.
    IF N = 2
        MOVE P (3:6) TO W (1:6)
        DISPLAY W
        GOBACK.
    MOVE F (W) TO Z.
    DISPLAY W.
    GOBACK.
END PROGRAM AGAIN.
";
    let all = vec![
        case("MUF-103", in_item(refers_again(&[calls], "V", "")), Stops("F\nS", TOLD)),
        case("MUF-103", contained, Stops("F\nS", TOLD)),
        case("MUF-103", pointer, Stops("F\nS", TOLD)),
        case("MUF-104", refers_again(&[calls], "\"S\"", ""), Stops("F\nS", TOLD)),
        case("MUF-104", refers_again(&["    CALL \"S\".\n    MOVE 1 TO R.\n", "    DISPLAY \"F\".\n    COMPUTE R = G (P + 0).\n"], "\"S\"", ""), Stops("F\nS", TOLD)),
        case("MUF-351", refers_again(&["    IF P = 9 CALL \"S\".\n    COMPUTE R = P + 1.\n", "    COMPUTE R = G (P + 0).\n"], "\"S\"", ""), Runs("0006")),
        case("MUF-357", again.into(), Stops("", "(URR061 ")),
    ];
    all_hold("again", all);
}

/// The program called is in a second source: HRLHLHPDF804. The second one has MUF-342 there, and the first MUF-337.
#[test]
fn a_function_calls_a_program_of_another_source() {
    let here = folder("two-sources");
    fs::write(here.join("s.cbl"), adds()).unwrap();
    let options = ["--format", "FREE", "--dialect", "MF"];
    fs::write(here.join("m.cbl"), calling("    MOVE 1 TO W.\n    CALL \"S\" USING W.\n    DISPLAY W.\n    MOVE W TO R.\n", ITEMS, USE, "")).unwrap();
    let o = cobaltite(&here, &[&["run"][..], &options, &["m.cbl", "s.cbl"]].concat());
    assert!(o.status.success() && shown(&o) == "0002\n0002", "MUF-337: {}", told(&o));
    let refused = with(&calling(PASSES, "01 G.\n   02 A PIC 9 VALUE 1.\n   02 B PIC 9 VALUE 2.\n01 Z PIC 9(6).\n", "    COMPUTE Z = B + F (A).\n    DISPLAY Z.\n", ""), &[(PARAMETER, "01 P PIC 9.\n")]);
    let text = "not supported yet: the function F can change the operand B beside it";
    fs::write(here.join("r.cbl"), &refused).unwrap();
    let o = cobaltite(&here, &[&["run"][..], &options, &["r.cbl", "s.cbl"]].concat());
    assert!(!o.status.success() && o.stdout.is_empty() && errors(&o).contains(text), "MUF-342: {}", told(&o));
    if let Ok(native) = native::options() {
        let native: Vec<&str> = native.iter().map(String::as_str).collect();
        let o = cobaltite(&here, &[&["compile"][..], &options, &native, &["-o", "program", "m.cbl", "s.cbl"]].concat());
        assert!(o.status.success(), "MUF-337: {}", told(&o));
        let o = Command::new(here.join("program")).current_dir(&here).stdin(Stdio::null()).output().unwrap();
        assert!(o.status.success() && shown(&o) == "0002\n0002", "MUF-337, compiled: {}", told(&o));
        let o = cobaltite(&here, &[&["compile"][..], &options, &native, &["-o", "refused", "r.cbl", "s.cbl"]].concat());
        assert!(!o.status.success() && errors(&o).contains(text), "MUF-342, compiled: {}", told(&o));
    }
    fs::remove_dir_all(&here).unwrap();
}

/// The graph has the CALL of a function and what it passes, and lint and `check --for` have nothing to tell of it.
#[test]
fn analyses_of_a_call_in_a_function() {
    let here = folder("graph-of-call");
    fs::create_dir_all(here.join("src")).unwrap();
    let source = calling("    MOVE 1 TO W.\n    CALL \"S\" USING W.\n    DISPLAY W.\n    MOVE W TO R.\n", ITEMS, "    COMPUTE Z = F (X).\n    DISPLAY Z.\n", &adds());
    fs::write(here.join("src/m.cbl"), &source).unwrap();
    fs::write(here.join("m.cbl"), &source).unwrap();
    fs::write(here.join("cobaltite.toml"), "[project]\nname = \"p\"\nsources = [\"src\"]\n\n[source]\nformat = \"free\"\ndialect = \"mf\"\n").unwrap();
    let o = cobaltite(&here, &["analyze", "--compress", "none", "--project", ".", "-o", "out"]);
    assert!(o.status.success(), "MUF-354: {}", told(&o));
    let lines: Vec<Value> = fs::read_to_string(here.join("out/graph.ndjson")).unwrap().lines().map(|l| serde_json::from_str(l).unwrap()).collect();
    let called: Vec<&Value> = lines.iter().filter(|l| l["label"] == "CALLS").collect();
    let [call] = called[..] else { panic!("MUF-354: {called:?}") };
    assert_eq!(call["properties"]["via"], "call", "MUF-354: {call}");
    let statement = if call["from"].is_null() { call["start"]["id"].clone() } else { call["from"].clone() };
    let passed: Vec<&Value> = lines.iter().filter(|l| l["label"] == "PASSES").collect();
    assert!(!passed.is_empty() && passed.iter().any(|p| p.to_string().contains("/W\"")) && passed.iter().any(|p| p.to_string().contains("/Q\"")), "MUF-354, of {statement}: {passed:?}");
    let marked: Vec<&Value> = lines.iter().filter(|l| l["properties"]["unknown"].to_string().contains("user-function")).collect();
    assert!(marked.len() == 1 && marked[0]["id"] != statement, "MUF-354: {marked:?}");
    let options = ["--format", "FREE", "--dialect", "MF"];
    let diagnostics = checked(&here, &options);
    assert!(diagnostics.iter().all(|d| d["refused_by"].is_null()), "MUF-354: {diagnostics:?}");
    let o = cobaltite(&here, &[&["lint"][..], &options, &["src/m.cbl"]].concat());
    assert!(!told(&o).contains(" F "), "MUF-354: {}", told(&o));
    fs::remove_dir_all(&here).unwrap();
}

fn leaked(text: String) -> &'static str {
    Box::leak(text.into_boxed_str())
}

/// `F` whose parameter and returning item are described so, with the items and statements of the program.
fn described(parameter: &str, result: &str, function: &str, items: &str, statements: &str) -> String {
    with(F, &[(PARAMETER, &format!("01 P {parameter}.\n")), (RESULT, &format!("01 R {result}.\n")), (DO, function), (ITEMS, items), (USE, statements)])
}

/// A number of any binary or packed usage as the result: HRLHLHPDF40Q, HRLHLHCLANU935, HRLHLHCLANU940, HRLHLHCLANU943, HRCDRHCDIR3M, HRCDRHCDIR73, HRCDRHCDIR20,
/// zms1742952256573.
#[test]
fn numbers_as_results() {
    let mut all = Vec::new();
    // The value in each statement which takes a number, with its sign and decimals.
    let in_statements = |result: &str, value: &str, more: &str, edited: &str| {
        let items = "01 X PIC 9(4) VALUE 5.\n01 Z PIC S9(7)V99.\n01 E PIC -(7)9.99.\n";
        let uses = format!(
            "    COMPUTE Z = F (X).\n    IF Z = {value} DISPLAY \"COMPUTED\".\n    MOVE F (X) TO Z.\n    IF Z = {value} DISPLAY \"MOVED\".\n    MOVE F (X) TO E.\n    DISPLAY E.\n    IF F (X) = {value} DISPLAY \"EQUAL\".\n    IF F (X) < 0 DISPLAY \"LESS\".\n    ADD F (X) 1 GIVING Z.\n    IF Z = {more} DISPLAY \"MORE\".\n"
        );
        (described("PIC 9(4)", result, &format!("    MOVE {value} TO R.\n"), items, &uses), leaked(format!("COMPUTED\nMOVED\n{edited}\nEQUAL\nLESS\nMORE")))
    };
    let decimals = ("-123.45", "-122.45", "    -123.45");
    let of = |usage: &str, (value, more, edited): (&str, &str, &str)| in_statements(usage, value, more, edited);
    for (usage, values) in [
        ("PIC S9(5)V99 COMP-3", decimals),
        ("PIC S9(5)V99 COMP", decimals),
        ("PIC S9(4) COMP", ("-1234", "-1233", "   -1234.00")),
        ("PIC S9(4) COMP-5", ("-32768", "-32767", "  -32768.00")),
        ("PIC S9(5)V99 COMP-5", decimals),
    ] {
        let (source, shows) = of(usage, values);
        all.extend(at_both("MUF-134", source, || Runs(shows)));
    }
    for (set, usage, values) in [
        ("IBMCOMP", "PIC S9(5)V99 COMP", decimals),
        ("NOTRUNC", "PIC S9(4) COMP", ("-12345", "-12344", "  -12345.00")),
        ("COMP\"UNPACKED\"", "PIC S9(5)V99 COMP", decimals),
    ] {
        let (source, shows) = of(usage, values);
        all.push(case("MUF-382", format!("$SET {set}\n{source}"), Runs(shows)));
    }
    let positive = described("PIC 9(4)", "PIC S9(4) COMP-5", "    MOVE 12345 TO R.\n", "01 X PIC 9(4) VALUE 5.\n01 Z PIC 9(6).\n", "    COMPUTE Z = F (X).\n    DISPLAY Z.\n");
    all.push(case("MUF-382", format!("$SET COMP-5\"1\"\n{positive}"), Runs("012345")));
    all.push(case("MUF-382", F.replace(PROGRAM, &format!("$SET NOTRUNC\n{PROGRAM}")), Refused("the option NOTRUNC, which is not before the first line of COBOL code")));
    // The value at the edge, with a parameter described alike: it is given back.
    let gives_back = |usage: &str, value: &str| {
        let items = format!("01 X {usage} VALUE {value}.\n01 Z PIC S9(18).\n");
        described(usage, usage, "    MOVE P TO R.\n", &items, &format!("    COMPUTE Z = F (X).\n    IF Z = {value} DISPLAY \"COMPUTED\".\n    IF F (X) = {value} DISPLAY \"EQUAL\".\n"))
    };
    for (usage, value) in [
        ("BINARY-CHAR", "-128"),
        ("BINARY-SHORT", "-32768"),
        ("BINARY-LONG", "-2147483648"),
        ("BINARY-DOUBLE", "-999999999999999999"),
        ("BINARY-CHAR UNSIGNED", "255"),
        ("BINARY-SHORT UNSIGNED", "65535"),
        ("BINARY-LONG UNSIGNED", "4294967295"),
        ("BINARY-DOUBLE UNSIGNED", "999999999999999999"),
    ] {
        all.push(case("MUF-370", gives_back(usage, value), Runs("COMPUTED\nEQUAL")));
    }
    all.push(case("MUF-372", gives_back("PIC 9(4) COMP-6", "1234"), Runs("COMPUTED\nEQUAL")));
    all.push(case("MUF-372", format!("$SET COMP\"UNPACKED\"\n{}", gives_back("PIC S9(4) COMP", "-1234")), Runs("COMPUTED\nEQUAL")));
    for usage in ["PIC S9(18) COMP", "PIC S9(18) COMP-3"] {
        all.push(case("MUF-373", gives_back(usage, "-999999999999999999"), Runs("COMPUTED\nEQUAL")));
    }
    for (usage, value, edited) in [("PIC 9(4) COMP-X", "9999", " 9999"), ("PIC X(2) COMP-X", "65535", "65535"), ("PIC X(2) COMP-5", "65535", "65535")] {
        let uses = format!("    COMPUTE Z = F (X).\n    IF Z = {value} DISPLAY \"COMPUTED\".\n    IF F (X) = {value} DISPLAY \"EQUAL\".\n    MOVE F (X) TO E.\n    DISPLAY E.\n");
        let source = described("PIC 9(4)", usage, &format!("    MOVE {value} TO R.\n"), "01 X PIC 9(4) VALUE 5.\n01 Z PIC 9(6).\n01 E PIC ZZZZ9.\n", &uses);
        all.push(case("MUF-371", source, Runs(leaked(format!("COMPUTED\nEQUAL\n{edited}")))));
    }
    // Without a value.
    let missing = "the returning item R of the function F is used, but nothing has given it a value in this activation; MOVE a value to it first, also in front of a CALL which passes it (UCA081 ";
    for usage in ["PIC S9(5) COMP-3", "PIC S9(4) COMP-5", "BINARY-LONG", "PIC X(2) COMP-X"] {
        let source = described("PIC 9(4)", usage, "    CONTINUE.\n", ITEMS, "    COMPUTE Z = F (X) + 1.\n    DISPLAY Z.\n");
        all.push(case("MUF-379", source.clone(), Stops("", missing)));
        all.push(Case { level: Some("UCA081=unguaranteed"), ..case("MUF-379", source, Runs("0001")) });
    }
    // The example of the vendor with a loop (HRLHLHEXAM05, edi1742953059744).
    let factorial = with(
        F,
        &[
            ("FUNCTION-ID. F.", "FUNCTION-ID. factorial."),
            ("END FUNCTION F.", "END FUNCTION factorial."),
            ("    FUNCTION F.\n", "    FUNCTION factorial.\n"),
            ("01 W PIC 9(4) VALUE 0.\n", "01 W BINARY-LONG.\n"),
            (PARAMETER, "01 P BINARY-LONG.\n"),
            (RESULT, "01 R BINARY-LONG.\n"),
            (DO, "    MOVE 1 TO R.\n    PERFORM VARYING W FROM 2 BY 1 UNTIL W > P\n        MULTIPLY W BY R\n    END-PERFORM.\n"),
            (ITEMS, "01 X BINARY-LONG.\n01 Z PIC Z(8)9.\n"),
            (USE, "    MOVE 5 TO X.\n    MOVE factorial (X) TO Z.\n    DISPLAY Z.\n    MOVE 10 TO X.\n    MOVE factorial (X) TO Z.\n    DISPLAY Z.\n"),
        ],
    );
    all.extend(at_both("MUF-381", factorial, || Runs("      120\n  3628800")));
    all_hold("numbers", all);
}

/// A number of any binary or packed usage as a parameter: HRLHLHPDF620S004, HRLHLHPDF620S005, HRLHLHPDF40Q.
#[test]
fn numbers_as_parameters() {
    let mut all = Vec::new();
    for usage in [
        "PIC S9(5)V99 COMP-3", "PIC S9(5)V99 COMP", "PIC S9(4) COMP", "PIC S9(4) COMP-5", "PIC S9(5)V99 COMP-5", "BINARY-CHAR", "BINARY-SHORT", "BINARY-LONG", "BINARY-DOUBLE", "BINARY-CHAR UNSIGNED",
        "BINARY-SHORT UNSIGNED", "BINARY-LONG UNSIGNED", "BINARY-DOUBLE UNSIGNED", "PIC 9(4) COMP-X", "PIC X(2) COMP-X", "PIC X(2) COMP-5", "PIC 9(4) COMP-6",
    ] {
        let source = described(usage, usage, "    ADD 1 TO P.\n    MOVE P TO R.\n", &format!("01 X {usage} VALUE 1.\n01 Z PIC 9(4).\n"), "    COMPUTE Z = F (X).\n    DISPLAY Z.\n    IF X = 2 DISPLAY \"CHANGED\".\n    COMPUTE Z = F (X).\n    DISPLAY Z.\n");
        all.push(case("MUF-374", source, Runs("0002\nCHANGED\n0003")));
    }
    for usage in ["BINARY-LONG", "PIC X(2) COMP-X", "PIC S9(4) COMP-5"] {
        let given = ["10", "X + 1", "X * 2 - 1", "FUNCTION LENGTH (A)", "H\"0A\"", "ZERO"];
        let uses: String = given.iter().map(|g| format!("    MOVE F ({g}) TO Z.\n    DISPLAY Z.\n")).collect();
        let source = described(usage, "PIC 9(4)", "    MOVE P TO R.\n    ADD 1 TO P.\n", &format!("{ITEMS}01 A PIC X(7).\n"), &format!("{uses}    DISPLAY X.\n"));
        all.push(case("MUF-375", source, Runs("0010\n0006\n0009\n0007\n0010\n0000\n0005")));
    }
    let changes = |x: &str, p: &str| described(p, "PIC 9(4)", "    ADD 1 TO P.\n    MOVE P TO R.\n", &format!("{x}01 Z PIC 9(4).\n"), "    MOVE 1 TO X.\n    MOVE F (X) TO Z.\n    IF X = 2 DISPLAY \"CHANGED\".\n");
    for (x, p) in [("01 X BINARY-LONG SIGNED.\n", "BINARY-LONG"), ("01 X BINARY-LONG.\n", "BINARY-LONG SIGNED"), ("01 GX USAGE BINARY-LONG.\n   02 X.\n", "BINARY-LONG")] {
        all.push(case("MUF-376", changes(x, p), Runs("CHANGED")));
    }
    // Another description, and the way out which the message names.
    const EXPRESSION: &str = "; give an expression, as in (X + 0), or MOVE it to an item described as the parameter";
    const ONLY_MOVE: &str = "; MOVE it to an item described as the parameter, and give that";
    for (x, p, remedy) in [
        ("BINARY-LONG UNSIGNED", "BINARY-LONG", EXPRESSION),
        ("PIC S9(4) COMP", "PIC S9(4) COMP-5", EXPRESSION),
        ("PIC S9(9) COMP-5", "BINARY-LONG", EXPRESSION),
        ("BINARY-LONG", "PIC S9(9) COMP-5", EXPRESSION),
        ("PIC X(2) COMP-X", "PIC 9(4) COMP-X", EXPRESSION),
        ("PIC X(2)", "PIC X(2) COMP-5", ONLY_MOVE),
        ("PIC X(4)", "PIC 9(4)", ONLY_MOVE),
    ] {
        let source = |items: &str, statements: &str| described(p, "PIC 9(4)", "    ADD 1 TO P.\n    MOVE P TO R.\n", &format!("01 X {x}.\n01 Z PIC 9(4).\n{items}"), statements);
        let told = format!("X is described as {x}, and the parameter P of F as {p}: an argument BY REFERENCE has the PICTURE, USAGE, SIGN, JUSTIFIED and BLANK clauses of its parameter (HRLHLHPDF620S004){remedy}");
        all.push(case("MUF-377", source("", "    MOVE F (X) TO Z.\n"), Refused(leaked(told))));
        if remedy == EXPRESSION {
            all.push(case("MUF-377", source("", "    MOVE 1 TO X.\n    MOVE F (X + 0) TO Z.\n    DISPLAY Z.\n    IF X = 1 DISPLAY \"KEPT\".\n"), Runs("0002\nKEPT")));
        } else {
            let put = if x == "PIC X(4)" { "    MOVE \"0001\" TO X.\n    MOVE X TO Y.\n" } else { "    MOVE \"1\" TO X.\n    MOVE 1 TO Y.\n" };
            all.push(case("MUF-377", source(&format!("01 Y {p}.\n"), &format!("{put}    MOVE F (Y) TO Z.\n    DISPLAY Z.\n")), Runs("0002")));
        }
    }
    let size = |usage: &str| described(usage, "PIC 9(4)", "    DISPLAY \"ENTERED\".\n    MOVE 1 TO R.\n", ITEMS, "    DISPLAY \"BEFORE\".\n    MOVE F (300) TO Z.\n    DISPLAY Z.\n");
    all.push(case("MUF-383", size("BINARY-CHAR"), Stops("BEFORE", "a size error without ON SIZE ERROR, where the result does not fit the bytes of the target")));
    all.push(case("MUF-383", size("PIC 9(2) COMP-3"), Stops("BEFORE", "a size error without ON SIZE ERROR, after which the value of a DISPLAY, COMP-3 or COMP-6 target is undefined")));
    all_hold("numbers-given", all);
}

/// Where a numeric result cannot stand, and what is no number which is taken: HRLHLHCLANU045F004, HRLHLHPDFA02, HRLHLHPDF60C, HRLHLHPDF60H.
#[test]
fn numbers_not_taken() {
    let mut all = Vec::new();
    const PLACES: &str = "01 X PIC 9(4) VALUE 5.\n01 Z PIC 9(4) VALUE 0.\n01 C PIC X(5).\n01 G.\n   05 G1 PIC X(5).\n";
    for usage in ["BINARY-LONG", "PIC S9(4) COMP-5", "PIC X(2) COMP-X"] {
        let of = |statement: &str| described("PIC 9(4)", usage, "    COMPUTE R = P + 1.\n", PLACES, &format!("    {statement}.\n"));
        for (statement, told) in [
            ("DISPLAY F (X)", "not supported: DISPLAY of the function F, which gives a number"),
            ("MOVE F (X) TO C", "moving the number from a function to C, which is neither numeric nor numeric-edited (HRLHLHPDFA02); MOVE its result to a numeric item"),
            ("MOVE F (X) TO G", "moving the number from a function to G, which is neither numeric nor numeric-edited (HRLHLHPDFA02); MOVE its result to a numeric item"),
            ("IF F (X) = \"0006\" DISPLAY \"SAME\"", "an arithmetic expression cannot be compared with characters"),
            ("IF F (X) IS NUMERIC DISPLAY \"IT IS\"", "which gives a number, outside an arithmetic expression (HRLHLHCLANU045F004, HRLHLHPDF60H); MOVE its result to a numeric item in a statement before"),
            ("DISPLAY F (X) (1:2)", "not supported yet: the function F with a reference modifier, and a numeric result"),
        ] {
            all.push(case("MUF-378", of(statement), Refused(told)));
        }
        all.push(case("MUF-378", of("MOVE F (X) TO Z.\n    DISPLAY Z.\n    MOVE Z TO C.\n    DISPLAY C.\n    IF Z = \"0006\" DISPLAY \"SAME\""), Runs("0006\n0006 \nSAME")));
    }
    for (usage, what) in [
        ("COMP-1", "COMP-1"),
        ("COMP-2", "COMP-2"),
        ("FLOAT-SHORT", "COMP-1"),
        ("INDEX", "an index"),
        ("POINTER", "a pointer"),
        ("PROCEDURE-POINTER", "a pointer"),
        ("OBJECT REFERENCE", "an object reference"),
    ] {
        let parameter = described(usage, "PIC 9(4)", "    MOVE 1 TO R.\n", &format!("01 X {usage}.\n01 Z PIC 9(4).\n"), USE);
        all.push(case("MUF-380", parameter, Refused(leaked(format!("not supported yet: the function F with P, which is {what}")))));
        let result = described("PIC 9(4)", usage, "    CONTINUE.\n", ITEMS, "    DISPLAY F (X).\n");
        all.push(case("MUF-380", result, Refused(leaked(format!("not supported yet: the function F gives back R, which is {what}")))));
    }
    for usage in ["BINARY-LONG", "PIC X(2) COMP-X"] {
        for text in ["\"AB\"", "SPACES"] {
            let source = described(usage, "PIC 9(4)", "    MOVE 1 TO R.\n", ITEMS, &format!("    MOVE F ({text}) TO Z.\n"));
            all.push(case("MUF-380", source, Refused(leaked(format!("{text} is no number, and the parameter P of F is one ({usage}): it cannot be computed for it (HRLHLHPDF620S005); give a number")))));
        }
    }
    all_hold("numbers-not-taken", all);
}

/// The lines of the graph of `src/m.cbl`.
fn graph_of(here: &Path, source: &str) -> Vec<Value> {
    fs::create_dir_all(here.join("src")).unwrap();
    fs::write(here.join("src/m.cbl"), source).unwrap();
    fs::write(here.join("m.cbl"), source).unwrap();
    fs::write(here.join("cobaltite.toml"), "[project]\nname = \"p\"\nsources = [\"src\"]\n\n[source]\nformat = \"free\"\ndialect = \"mf\"\n").unwrap();
    let o = cobaltite(here, &["analyze", "--compress", "none", "--project", ".", "-o", "out"]);
    assert!(o.status.success(), "{}", told(&o));
    fs::read_to_string(here.join("out/graph.ndjson")).unwrap().lines().map(|l| serde_json::from_str(l).unwrap()).collect()
}


/// The summary `can_leave` of each program of a project, and the `unknown` of every statement, with its program.
fn leaves_summary(here: &Path, source: &str) -> (Vec<(String, bool)>, Vec<(String, String, Vec<String>)>) {
    let lines = graph_of(here, source);
    let manifest: Value = serde_json::from_str(&fs::read_to_string(here.join("out/manifest.json")).unwrap()).unwrap();
    let mut programs = Vec::new();
    for unit in manifest["units"].as_object().into_iter().flat_map(|u| u.values()) {
        for s in unit["summary"].as_array().into_iter().flatten() {
            programs.push((s["program"].as_str().unwrap_or_default().to_string(), s["can_leave"] == serde_json::json!(true)));
        }
    }
    let statements = lines
        .iter()
        .filter_map(|l| {
            let (program, _) = l["id"].as_str()?.strip_prefix("statement:")?.split_once("//")?;
            let text = l["properties"]["text"].as_str().unwrap_or_default().to_string();
            let unknown: Vec<String> = l["properties"]["unknown"].as_array().into_iter().flatten().filter_map(|u| u.as_str().map(str::to_string)).collect();
            Some((program.to_string(), text, unknown))
        })
        .collect();
    (programs, statements)
}

/// The accesses of the statements to an item, by the edges USES.
fn accesses(lines: &[Value], item: &str) -> BTreeSet<String> {
    let of_item = |l: &&Value| l["label"] == "USES" && l.to_string().contains(&format!("/{item}\""));
    lines.iter().filter(of_item).map(|l| l["properties"]["access"].as_str().unwrap_or_default().to_string()).collect()
}

/// The graph says that it does not follow the function whose item BINARY-LONG it changes; and CORRESPONDING has the pairs of BINARY-LONG and of PIC X
/// COMP-X in `uses` and the graph: HRLHLHPDF60U, HRLHLHPDF40Q.
#[test]
fn analyses_of_numbers() {
    let here = folder("graph-of-numbers");
    let source = described("BINARY-LONG", "BINARY-LONG", "    ADD 1 TO P.\n    MOVE P TO R.\n", "01 X BINARY-LONG VALUE 1.\n01 Z PIC 9(4).\n", "    COMPUTE Z = F (X).\n    DISPLAY Z.\n");
    let lines = graph_of(&here, &source);
    let marked: Vec<&Value> = lines.iter().filter(|l| l["properties"]["unknown"].to_string().contains("user-function")).collect();
    assert_eq!(marked.len(), 1, "MUF-384: {marked:?}");
    assert!(accesses(&lines, "X").contains("update"), "MUF-384: {:?}", accesses(&lines, "X"));
    let options = ["--format", "FREE", "--dialect", "MF"];
    let diagnostics = checked(&here, &options);
    assert!(diagnostics.iter().all(|d| d["refused_by"].is_null()), "MUF-384: {diagnostics:?}");
    let o = cobaltite(&here, &[&["lint"][..], &options, &["m.cbl"]].concat());
    assert!(!told(&o).contains(" F "), "MUF-384: {}", told(&o));
    for usage in ["BINARY-LONG", "PIC X(2) COMP-X"] {
        let source = format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 G1.\n   05 A {usage} VALUE 1.\n   05 B PIC 9(4) VALUE 1.\n01 G2.\n   05 A {usage} VALUE 5.\n   05 B PIC 9(4) VALUE 5.\nPROCEDURE DIVISION.\n    ADD CORRESPONDING G1 TO G2.\n    GOBACK.\nEND PROGRAM M.\n"
        );
        let lines = graph_of(&here, &source);
        for item in ["A", "B"] {
            let found = [accesses(&lines, &format!("G1.{item}")), accesses(&lines, &format!("G2.{item}"))];
            assert!(found[0].contains("read") && found[1].contains("update"), "MUF-400, {usage}, {item}: {found:?}");
        }
        let o = cobaltite(&here, &[&["uses"][..], &options, &["m.cbl"]].concat());
        // Each item has its line with the ADD, line 12.
        let of_a: Vec<&str> = std::str::from_utf8(&o.stdout).unwrap().lines().filter(|l| l.ends_with(": 12")).collect();
        assert!(o.status.success() && of_a.len() == 4, "MUF-400, {usage}: {}", told(&o));
    }
    for (category, by, sets) in [("NUMERIC", "7", true), ("ALPHANUMERIC", "\"A\"", false)] {
        let source = format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 G.\n   05 A BINARY-LONG VALUE 5.\n   05 C PIC X(2) COMP-X VALUE 5.\nPROCEDURE DIVISION.\n    INITIALIZE G REPLACING {category} DATA BY {by}.\n    IF A = 7 AND C = 7 DISPLAY \"SET\".\n    IF A = 5 AND C = 5 DISPLAY \"KEPT\".\n    GOBACK.\nEND PROGRAM M.\n"
        );
        fs::write(here.join("m.cbl"), &source).unwrap();
        let o = cobaltite(&here, &[&["uses"][..], &options, &["m.cbl"]].concat());
        let set = std::str::from_utf8(&o.stdout).unwrap().lines().filter(|l| l.contains("set: 9") && !l.contains("maybe")).count();
        assert_eq!(set, if sets { 2 } else { 0 }, "MUF-401, {category}: {}", told(&o));
        let lines = graph_of(&here, &source);
        assert_eq!(["A", "C"].map(|i| accesses(&lines, &format!("G.{i}")).contains("write")), [sets; 2], "MUF-401, {category}");
        let o = cobaltite(&here, &[&["run"][..], &options, &["m.cbl"]].concat());
        assert_eq!(shown(&o), if sets { "SET" } else { "KEPT" }, "MUF-401, {category}: {}", told(&o));
    }
    // Without a phrase each is surely set, in every dialect: no other value than 0 can reach the IF.
    for (dialect, c) in [("MF", "PIC X(2) COMP-X"), ("GC", "PIC 9(4)"), ("IBM", "PIC 9(4)")] {
        let source = format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 G.\n   05 A BINARY-LONG.\n   05 C {c}.\nPROCEDURE DIVISION.\n    INITIALIZE G.\n    IF A = 0 AND C = 0 DISPLAY \"ZERO\".\n    GOBACK.\nEND PROGRAM M.\n");
        let results = cobaltite_parser::CobolParser::new(cobaltite_parser::ParserConfig { format: cobaltite_parser::SourceFormat::FREE, ..Default::default() }).unwrap().parse_string(&source);
        let options = cobaltite_semantics::Options::of(match dialect {
            "MF" => cobaltite_semantics::Dialect::MicroFocus,
            "GC" => cobaltite_semantics::Dialect::GnuCobol,
            _ => cobaltite_semantics::Dialect::Ibm,
        });
        let model = cobaltite_semantics::analyze(&results.tree.unwrap(), options);
        let p = &model.programs[0];
        let statement = (p.flow.steps.iter()).find_map(|s| if let cobaltite_semantics::flow::StepKind::Statement(t) = &s.kind { t.child_named("initializeStatement") } else { None }).unwrap();
        let set: Vec<(String, bool)> = cobaltite_semantics::initialized(p, 0, &statement).into_iter().map(|(i, is_sure)| (p.items[i].name.clone().unwrap(), is_sure)).collect();
        assert_eq!(set, [("A".to_string(), true), ("C".to_string(), true)], "MUF-401, {dialect}");
    }
    fs::remove_dir_all(&here).unwrap();
}

/// `F` which gives back the group R with these items, and the program with these items and statements.
fn grouped(group: &str, function: &str, items: &str, statements: &str) -> String {
    with(F, &[(RESULT, &format!("01 R.\n{group}")), (DO, function), (ITEMS, items), (USE, statements)])
}

/// A group as the result: HRLHLHCLANU045F004, HRLHLHPDFA02, HRLHLHPDF620S007, HRLHLHPDF40F, vka1742953022502.
#[test]
fn groups_as_results() {
    let mut all = Vec::new();
    let table = "   05 N PIC 9(2).\n   05 T PIC X(3) OCCURS 3.\n";
    let fills = "    MOVE 7 TO N.\n    MOVE \"abc\" TO T (1).\n    MOVE \"def\" TO T (2).\n    MOVE \"ghi\" TO T (3).\n";
    let own = "01 X PIC 9(4) VALUE 5.\n01 G.\n   05 N PIC 9(2).\n   05 T PIC X(3) OCCURS 3.\n01 C PIC X(11).\n";
    all.push(case("MUF-068", grouped(table, fills, own, "    MOVE F (X) TO G.\n    DISPLAY N T (1) T (2) T (3).\n    MOVE F (X) TO C.\n    DISPLAY C.\n"), Runs("07abcdefghi\n07abcdefghi")));
    // The largest length counts.
    let missing = "the returning item R of the function F is used, but nothing has given it a value in this activation; MOVE a value to it first, also in front of a CALL which passes it (UCA081 ";
    let counted = "   05 N PIC 9.\n   05 T PIC X(2) OCCURS 1 TO 5 DEPENDING ON N.\n";
    let outside = "   05 T PIC X(2) OCCURS 1 TO 5 DEPENDING ON W.\n";
    let c = "01 X PIC 9(4) VALUE 5.\n01 C PIC X(11).\n";
    let shows = "    MOVE F (X) TO C.\n    DISPLAY C \"]\".\n";
    let five = "    MOVE 5 TO N.\n    MOVE \"ab\" TO T (1).\n    MOVE \"cd\" TO T (2).\n    MOVE \"ef\" TO T (3).\n    MOVE \"gh\" TO T (4).\n    MOVE \"ij\" TO T (5).\n    MOVE 2 TO N.\n";
    let two = "    MOVE 2 TO N.\n    MOVE \"ab\" TO T (1).\n    MOVE \"cd\" TO T (2).\n";
    let of_w = |statements: &str| statements.replace("TO N.", "TO W.");
    all.push(case("MUF-139", grouped(counted, five, c, shows), Runs("2abcdefghij]")));
    all.push(case("MUF-139", grouped(counted, two, c, shows), Stops("", missing)));
    all.push(case("MUF-139", grouped(outside, &of_w(five), c, shows), Runs("abcdefghij ]")));
    all.push(case("MUF-139", grouped(outside, &of_w(two), c, shows), Stops("", missing)));
    all.push(case("MUF-390", grouped(counted, &format!("    INITIALIZE R.\n{two}"), c, shows), Runs("2abcd      ]")));
    all.push(case("MUF-390", grouped(outside, &format!("    MOVE 5 TO W.\n    INITIALIZE R.\n{}", of_w(two)), c, shows), Runs("abcd       ]")));
    // One item of two is set.
    let halves = "   05 A PIC X(2).\n   05 B PIC X(3).\n";
    let five_characters = "01 X PIC 9(4) VALUE 5.\n01 C PIC X(5).\n";
    let half = |statements: &str| grouped(halves, "    MOVE \"ab\" TO A.\n", five_characters, statements);
    let whole = "    MOVE F (X) TO C.\n    DISPLAY C \"]\".\n";
    all.push(case("MUF-237", half(whole), Stops("", missing)));
    all.push(case("MUF-238", half("    MOVE F (X) (1:2) TO C.\n    DISPLAY C \"]\".\n"), Runs("ab   ]")));
    let accepted = |source: String, ends| Case { level: Some("UCA081=unguaranteed"), ..case("MUF-394", source, ends) };
    all.push(accepted(half(whole), Runs("ab   ]")));
    let packed = grouped("   05 A PIC X(2).\n   05 B PIC S9(5) COMP-3.\n", "    MOVE \"ab\" TO A.\n", "01 X PIC 9(4) VALUE 5.\n01 G.\n   05 A PIC X(2).\n   05 B PIC S9(5) COMP-3.\n   05 BX REDEFINES B PIC X(3).\n01 Z PIC 9(6).\n", "    MOVE F (X) TO G.\n    IF BX = SPACES DISPLAY A.\n    COMPUTE Z = B + 1.\n    DISPLAY Z.\n");
    all.push(accepted(packed, Stops("ab", "B")));
    // FILLER, and the bytes in front of a SYNCHRONIZED item.
    let filled = "   05 A PIC X(2).\n   05 FILLER PIC X(3).\n   05 B PIC 9(3).\n";
    let sets = "    MOVE \"ab\" TO A.\n    MOVE 7 TO B.\n";
    let eight = "01 X PIC 9(4) VALUE 5.\n01 C PIC X(8).\n";
    let part = "    MOVE F (X) (1:2) TO C.\n    DISPLAY C (1:2).\n";
    // With IBMCOMP SYNCHRONIZED leaves slack bytes in front of B; without it, it is documentary (HRLHLHPDF40N).
    let aligned = "   05 A PIC X.\n   05 B PIC S9(9) COMP SYNC.\n";
    let of_aligned = |before: &str, statements: &str| format!("$SET IBMCOMP\n{}", grouped(aligned, &format!("{before}    MOVE \"a\" TO A.\n    MOVE 7 TO B.\n"), &format!("01 X PIC 9(4) VALUE 5.\n01 C PIC X(8).\n01 G.\n{aligned}"), statements));
    for (before, is_known) in [("", false), ("    INITIALIZE R.\n", false), ("    INITIALIZE R WITH FILLER.\n", true), ("    MOVE SPACES TO R.\n", true)] {
        all.push(case("MUF-391", grouped(filled, &format!("{before}{sets}"), eight, whole), if is_known { Runs("ab   007]") } else { Stops("", missing) }));
        all.push(case("MUF-391", grouped(filled, &format!("{before}{sets}"), eight, part), Runs("ab")));
    }
    all.push(case("MUF-391", of_aligned("", "    MOVE F (X) TO G.\n    DISPLAY A OF G.\n"), Stops("", missing)));
    all.push(case("MUF-391", of_aligned("    MOVE LOW-VALUES TO R.\n", "    MOVE F (X) TO G.\n    IF B OF G = 7 DISPLAY A OF G.\n"), Runs("a")));
    // How the function fills it.
    let source_group = "01 W.\n   05 A PIC X(2) VALUE \"ab\".\n   05 B PIC X(3) VALUE \"cde\".\n   05 Q PIC X VALUE \"q\".\n";
    let from_w = |statements: &str| with(&half(whole), &[("01 W PIC 9(4) VALUE 0.\n", source_group), ("    MOVE \"ab\" TO A.\n", statements)]);
    all.push(case("MUF-392", from_w("    MOVE W TO R.\n"), Runs("abcde]")));
    all.push(case("MUF-392", from_w("    MOVE CORRESPONDING W TO R.\n"), Runs("abcde]")));
    all.push(case("MUF-392", from_w("    MOVE \"xy\" TO A OF R.\n    STRING \"1\" \"23\" DELIMITED BY SIZE INTO B OF R.\n"), Runs("xy123]")));
    all.push(case("MUF-392", from_w("    MOVE \"xy\" TO A OF R.\n    STRING \"1\" DELIMITED BY SIZE INTO B OF R.\n"), Stops("", missing)));
    // A program which the function calls gets the group.
    let filler = called("S", "PIC X(8)", "    MOVE \"xy\" TO Q (1:2).\n    MOVE \"123\" TO Q (6:3).\n");
    for (before, by, ends) in [
        ("", "", Stops("", missing)),
        ("    INITIALIZE R.\n", "", Stops("", missing)),
        ("    INITIALIZE R WITH FILLER.\n", "", Runs("xy   123]")),
        ("    MOVE SPACES TO R.\n", "", Runs("xy   123]")),
        ("    INITIALIZE R.\n", "BY CONTENT ", Stops("", missing)),
        ("    INITIALIZE R WITH FILLER.\n", "BY CONTENT ", Runs("     000]")),
        ("    MOVE SPACES TO R.\n", "BY CONTENT ", Runs("        ]")),
    ] {
        let source = grouped(filled, &format!("{before}    CALL \"S\" USING {by}R.\n"), eight, whole);
        all.push(case("MUF-399", format!("{source}{filler}"), ends));
    }
    // The example of the guide.
    let guide = include_str!("../../../docs/using/functions.md").replace('\r', "");
    let example = guide.split("```cobol\n").skip(1).map(|b| b.split("```").next().unwrap()).find(|b| b.contains("DEPENDING ON HOW-MANY")).unwrap().to_string();
    all.extend(at_both("MUF-396", example, || Runs("2 red  blue")));
    all_hold("groups", all);
}

/// What the statement does with a group, and with PIC X: the bytes as they are, or converted: HRLHLHPDFA02, HRLHLHPDF60C, HRLHLHPDF60H.
#[test]
fn groups_in_statements() {
    let mut all = Vec::new();
    let receivers = |name: &str| format!("01 {name}.\n   05 A1 PIC 9(6).\n   05 X1 REDEFINES A1 PIC X(6).\n   05 A2 PIC S9(7) COMP-3.\n   05 X2 REDEFINES A2 PIC X(4).\n   05 A3 PIC XX/XX.\n   05 A4 PIC X(6) JUSTIFIED.\n   05 A5 PIC ZZZ9.\n   05 A6 PIC X(6).\n   05 A7 PIC S9(9) COMP-5.\n   05 X7 REDEFINES A7 PIC X(4).\n   05 A8.\n      10 A9 PIC X(6).\n");
    let moves = |from: &str, to: &str| (1..=8).map(|n| format!("    MOVE {from} TO A{n} OF {to}.\n")).collect::<String>();
    let items = |sender: &str| format!("01 X PIC 9(4) VALUE 5.\n{sender}{}{}", receivers("G1"), receivers("G2"));
    let same = "    IF G1 = G2 DISPLAY \"SAME\".\n";
    let bytes = "    DISPLAY X1 OF G1 \"/\" X2 OF G1 \"/\" A3 OF G1 \"/\" A4 OF G1 \"/\" A5 OF G1 \"/\" A6 OF G1 \"/\" X7 OF G1 \"/\" A8 OF G1 \"]\".\n";
    let group = grouped("   05 R1 PIC 9(4).\n", "    MOVE 12 TO R1.\n", &items("01 S.\n   05 S1 PIC 9(4) VALUE 12.\n"), &format!("{}{}{same}{bytes}", moves("F (1)", "G1"), moves("S", "G2")));
    all.push(case("MUF-385", group, Runs("SAME\n0012  /0012/0012 /  0012/0012/0012  /0012/0012  ]")));
    let values = "    IF X2 OF G1 = X\"0000012C\" DISPLAY \"PACKED\".\n    IF A7 OF G1 = 12 DISPLAY \"BINARY\".\n    DISPLAY A1 OF G1 \"/\" A3 OF G1 \"/\" A4 OF G1 \"/\" A5 OF G1 \"/\" A6 OF G1 \"/\" A8 OF G1 \"]\".\n";
    let text = described("PIC 9(4)", "PIC X(4)", "    MOVE \"0012\" TO R.\n", &items("01 S PIC X(4) VALUE \"0012\".\n"), &format!("{}{}{same}{values}", moves("F (1)", "G1"), moves("S", "G2")));
    all.push(case("MUF-386", text, Runs("SAME\nPACKED\nBINARY\n000012/00/12/  0012/  12/0012  /0012  ]")));
    let mixed = |statements: &str| grouped("   05 R1 PIC 9(2).\n   05 R2 PIC X(2).\n", "    MOVE 12 TO R1.\n    MOVE \"ab\" TO R2.\n", "01 X PIC 9(4) VALUE 5.\n01 G.\n   05 G1 PIC X(4) VALUE \"12ab\".\n01 A PIC X(4).\n01 B PIC X(4).\n", statements);
    all.push(case("MUF-387", mixed("    DISPLAY F (X).\n    IF F (X) = \"12ab\" DISPLAY \"TEXT\".\n    IF F (X) = G DISPLAY \"GROUP\".\n    IF F (X) IS ALPHABETIC DISPLAY \"LETTERS\" ELSE DISPLAY \"OTHERS\".\n    DISPLAY F (X) (1:2).\n    MOVE F (X) (3:2) TO A.\n    DISPLAY A.\n    MOVE F (X) TO A B.\n    DISPLAY A B.\n"), Runs("12ab\nTEXT\nGROUP\nOTHERS\n12\nab  \n12ab12ab")));
    let digits = grouped("   05 R1 PIC 9(4).\n", "    MOVE 12 TO R1.\n", "01 X PIC 9(4) VALUE 5.\n01 K PIC 9(4) VALUE 12.\n", "    IF F (X) IS NUMERIC DISPLAY \"NUMERIC\".\n    IF F (X) = K DISPLAY \"SAME\".\n");
    all.push(case("MUF-387", digits, Runs("NUMERIC\nSAME")));
    let kinds = "   05 V1 PIC S9(5)V99 COMP-3.\n   05 V2 PIC S9(4) COMP-5.\n   05 V3 PIC S9(3) SIGN LEADING SEPARATE.\n   05 V4 PIC X(4) JUSTIFIED.\n   05 V5 COMP-1.\n   05 V5X REDEFINES V5 PIC X(4).\n";
    // COMP-1 is compared through its bytes, as a comparison with it is the point UAR001: run, compiled and Java refuse it.
    let of_kinds = grouped(
        kinds,
        "    MOVE -1.25 TO V1.\n    MOVE -7 TO V2.\n    MOVE -12 TO V3.\n    MOVE \"ab\" TO V4.\n    MOVE 2.5 TO V5.\n",
        &format!("01 X PIC 9(4) VALUE 5.\n01 G.\n{kinds}01 E COMP-1 VALUE 2.5.\n01 EX REDEFINES E PIC X(4).\n"),
        "    MOVE F (X) TO G.\n    IF V1 = -1.25 AND V2 = -7 AND V3 = -12 AND V4 = \"  ab\" AND V5X OF G = EX DISPLAY \"ALL\".\n",
    );
    all.push(case("MUF-388", of_kinds, Runs("ALL")));
    // SIGN of a group is that of its items.
    let signed = grouped("   05 V1 PIC S9(3).\n", "    MOVE -12 TO V1.\n", "01 X PIC 9(4) VALUE 5.\n01 C PIC X(4).\n", "    MOVE F (X) TO C.\n    DISPLAY C.\n");
    all.push(case("MUF-388", with(&signed, &[("01 R.\n", "01 R SIGN LEADING SEPARATE.\n")]), Runs("-012")));
    let number = |statement: &str| grouped("   05 R1 PIC 9(4).\n", "    MOVE 12 TO R1.\n", "01 X PIC 9(4) VALUE 5.\n01 Z PIC 9(4) VALUE 1.\n01 G.\n   05 G1 PIC 9(4).\n", statement);
    all.push(case("MUF-389", number("    COMPUTE Z = F (X).\n"), Refused("is not a number")));
    all.push(case("MUF-389", number("    ADD F (X) TO Z.\n"), Refused("is not a number")));
    all.push(case("MUF-389", number("    MOVE F (X) TO G.\n    ADD G1 TO Z.\n    DISPLAY Z.\n"), Runs("0013")));
    // What stays refused.
    let of = |items: &str| grouped(items, "    CONTINUE.\n", ITEMS, "    DISPLAY F (X).\n");
    let bits = "   05 R1 PIC X.\n   05 R2 PIC 1(8) USAGE BIT.\n";
    for (source, told) in [
        (of("   05 R1 PIC 9.\n      88 IS-ONE VALUE 1.\n"), "not supported yet: the function F gives back R, which has a level 88"),
        (with(&of("   05 R1 PIC N(2) USAGE NATIONAL.\n"), &[("01 R.\n", "01 R GROUP-USAGE NATIONAL.\n")]), "not supported yet: the function F gives back R, which is a national group; describe the returning item as a number, as PIC X or as a group"),
        (of(bits), "not supported yet: the function F gives back R, which is a group with BIT"),
        (of("   05 R1 PIC X OCCURS 1 TO UNBOUNDED DEPENDING ON W.\n"), "not supported yet: the function F gives back R, which is a group with OCCURS UNBOUNDED"),
        (of("   05 PT POINTER.\n"), "not supported yet: the function F has the pointer PT"),
        (with(&of("   05 R1 PIC X.\n"), &[("PROCEDURE DIVISION USING", "01 V REDEFINES R PIC X.\nPROCEDURE DIVISION USING")]), "not supported yet: the function F gives back R, which V redefines"),
        (with(F, &[(PARAMETER, "01 P.\n   05 P1 PIC 9(4).\n"), (DO, "    MOVE 1 TO R.\n"), (ITEMS, "01 X.\n   05 X1 PIC 9(4).\n01 Z PIC 9(4).\n")]), "not supported yet: the function F with the group P"),
    ] {
        all.push(case("MUF-393", source, Refused(told)));
    }
    // DBCS: what a comparison and a MOVE ask of a group (HRLHLHDBCS0ZU902, 2s8S~et3iHn1YyA5TkIE8Q, HRCDRHCDIR2J).
    let double = |set: &str, is_group: bool, statements: &str| {
        let items = "01 X PIC 9(4) VALUE 5.\n01 G.\n   05 G1 PIC X(4).\n01 N1 PIC N(4).\n01 NX REDEFINES N1 PIC X(8).\n01 L PIC X(6) VALUE SPACES.\n";
        let source = match is_group {
            true => grouped("   05 R1 PIC X(4).\n", "    MOVE \"0012\" TO R1.\n", items, statements),
            false => described("PIC 9(4)", "PIC X(4)", "    MOVE \"0012\" TO R.\n", items, statements),
        };
        format!("$SET {set}\n{source}")
    };
    let japanese = |id, source: String, ends| Case { options: &["--encoding", "Shift_JIS"], ..case(id, source, ends) };
    let compares = "    MOVE \"0012\" TO NX.\n    MOVE X\"81408140\" TO NX (5:4).\n    IF F (X) = N1 DISPLAY \"EQUAL\" ELSE DISPLAY \"OTHER\".\n";
    let by_group = "    MOVE \"0012\" TO NX.\n    MOVE X\"81408140\" TO NX (5:4).\n    MOVE F (X) TO G.\n    IF G = N1 DISPLAY \"EQUAL\" ELSE DISPLAY \"OTHER\".\n";
    let moved = "    MOVE F (X) TO N1.\n    IF NX (1:4) = \"0012\" AND NX (5:4) = X\"81408140\" DISPLAY \"BYTES\".\n";
    // DBCS"3": a PIC X result compared with N1 is refused; a group result, and a group which the result went to, is padded with DBCS spaces and runs.
    let set = "DBCS\"3\"";
    all.push(japanese("MUF-395", double(set, false, compares), Refused("can only be compared with another, a group, a DBCS literal")));
    for (is_group, statements) in [(true, compares), (false, by_group)] {
        // As the same comparison of a group item.
        all.push(japanese("MUF-395", double(set, is_group, statements), Runs("EQUAL")));
    }
    for is_group in [false, true] {
        all.push(japanese("MUF-395", double(set, is_group, moved), Runs("BYTES")));
    }
    // NCHAR"2" (it excludes DBCS, HRCDRHCDIR4J): the PIC X result is refused with the same words. A group of another length than the item of class
    // NCHAR is refused (HRLHLHEDBC0T), the result being 4 bytes and N1 8, and the MOVE to N1 stops at the digit x"30", of one byte, which has no
    // double-byte character in the table of HRLHLHEDBC0Y.
    let set = "NCHAR\"2\"";
    all.push(japanese("MUF-395", double(set, false, compares), Refused("can only be compared with another, a group, a DBCS literal")));
    for (is_group, statements) in [(true, compares), (false, by_group)] {
        all.push(japanese("MUF-395", double(set, is_group, statements), Refused("with an item of class NCHAR of another length")));
    }
    for is_group in [false, true] {
        all.push(japanese("MUF-395", double(set, is_group, moved), Stops("", "moving the character x\"30\" of one byte to an item of class NCHAR")));
    }
    let spaces = "    IF F (X) = SPACES DISPLAY \"SPACES\".\n    IF F (X) = L DISPLAY \"SAME\" ELSE DISPLAY \"OTHER\".\n    IF F (X) (1:2) = SPACES DISPLAY \"FIRST\".\n";
    for is_group in [false, true] {
        let source = double("DBCS\"3\" DBSPACE\"MIXED\"", is_group, spaces).replace("MOVE \"0012\" TO", "MOVE X\"81402020\" TO");
        all.push(japanese("MUF-398", source, Runs("SPACES\nOTHER\nFIRST")));
        let source = double("ZEROLENGTHFALSE", is_group, "    IF F (X) = SPACES DISPLAY \"SPACES\".\n").replace("MOVE \"0012\" TO", "MOVE SPACES TO").replace("01 N1 PIC N(4).\n01 NX REDEFINES N1 PIC X(8).\n", "");
        all.push(case("MUF-398", source, Runs("SPACES")));
    }
    all_hold("groups-in-statements", all);
}

/// The graph of a function which gives back a group, as that of one with a number.
#[test]
fn analyses_of_a_group() {
    let here = folder("graph-of-group");
    let source = grouped("   05 A PIC X(2).\n   05 B PIC X(3).\n", "    MOVE \"ab\" TO A.\n    MOVE \"cde\" TO B.\n", "01 X PIC 9(4) VALUE 5.\n01 C PIC X(5).\n", "    MOVE F (X) TO C.\n    DISPLAY C.\n");
    let lines = graph_of(&here, &source);
    let marked: Vec<&Value> = lines.iter().filter(|l| l["properties"]["unknown"].to_string().contains("user-function")).collect();
    assert_eq!(marked.len(), 1, "MUF-397: {marked:?}");
    assert!(accesses(&lines, "X").contains("update"), "MUF-397: {:?}", accesses(&lines, "X"));
    let options = ["--format", "FREE", "--dialect", "MF"];
    let diagnostics = checked(&here, &options);
    assert!(diagnostics.iter().all(|d| d["refused_by"].is_null()), "MUF-397: {diagnostics:?}");
    let o = cobaltite(&here, &[&["lint"][..], &options, &["m.cbl"]].concat());
    assert!(!told(&o).contains(" F "), "MUF-397: {}", told(&o));
    fs::remove_dir_all(&here).unwrap();
}

/// What a function has which is not built. MUF-021: the grammar has no program contained in a function, so its message is that of the parser.
#[test]
fn what_a_function_cannot_have_yet() {
    let has = |statement: &str| with(F, &[(DO, &format!("    {statement}.\n    MOVE 1 TO R.\n"))]);
    let data = |item: &str| with(F, &[("01 W PIC 9(4) VALUE 0.\n", item)]);
    let recursive = with(ADDUP, &[("FUNCTION-ID. addup", "FUNCTION-ID. factorial"), ("END FUNCTION addup", "END FUNCTION factorial"), ("    COMPUTE r = a + b.", "    COMPUTE r = a * factorial (a b)."), ("    FUNCTION addup.", "    FUNCTION factorial."), ("= addup (X Y)", "= factorial (X Y)")]);
    let select = with(
        F,
        &[("FUNCTION-ID. F.\nDATA DIVISION.\n", "FUNCTION-ID. F.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n    SELECT FL ASSIGN TO \"f.dat\".\nDATA DIVISION.\nFILE SECTION.\nFD FL.\n01 REC PIC X(4).\n")],
    );
    let declaratives = with(&select, &[("F-BEGIN.\n", "DECLARATIVES.\nD1 SECTION.\n    USE AFTER ERROR PROCEDURE ON FL.\nD2.\n    CONTINUE.\nEND DECLARATIVES.\nMAIN-ONE SECTION.\nF-BEGIN.\n")]);
    let contained = with(F, &[("END FUNCTION F.\n", "IDENTIFICATION DIVISION.\nPROGRAM-ID. INNER.\nPROCEDURE DIVISION.\n    GOBACK.\nEND PROGRAM INNER.\nEND FUNCTION F.\n")]);
    let mut all = vec![
        case("MUF-021", contained, Refused("Incomplete parse")),
        case("MUF-084", recursive, Refused("not supported yet: the function FACTORIAL refers to itself, and so has several activations at once")),
        case("MUF-085", with(F, &[("LINKAGE SECTION.\n01 P", "LOCAL-STORAGE SECTION.\n01 L PIC 9.\nLINKAGE SECTION.\n01 P")]), Refused("not supported yet: the function F has a LOCAL-STORAGE SECTION")),
        case("MUF-088", has("EXEC SQL COMMIT END-EXEC"), Refused("not supported yet: the function F has EXEC SQL")),
        case("MUF-088", has("EXEC CICS SYNCPOINT END-EXEC"), Refused("not supported yet: the function F has EXEC CICS")),
        case("MUF-088", with(F, &[("PROCEDURE DIVISION USING", "SCREEN SECTION.\n01 S1.\n   05 LINE 1 COL 1 VALUE \"A\".\nPROCEDURE DIVISION USING")]), Refused("not supported yet: the function F has a SCREEN SECTION")),
        case("MUF-274", declaratives, Refused("not supported yet: the function F has DECLARATIVES")),
        case("MUF-274", select, Refused("not supported yet: the function F has a file")),
        case("MUF-274", data("01 E1 PIC 9(4) EXTERNAL.\n"), Refused("not supported yet: the function F has the EXTERNAL item E1")),
        case("MUF-274", data("01 G1 PIC 9(4) GLOBAL.\n"), Refused("not supported yet: the function F has the GLOBAL item G1")),
        case("MUF-274", with(&data("01 PT POINTER.\n"), &[(DO, "    SET PT TO ADDRESS OF P.\n    MOVE 1 TO R.\n")]), Refused("not supported yet: the function F has ADDRESS OF")),
        case("MUF-274", data("01 PT POINTER.\n01 W PIC 9(4).\n"), Refused("not supported yet: the function F has the pointer PT; keep it in the program, and pass the data as an argument")),
        case("MUF-274", data("01 OB OBJECT REFERENCE.\n01 W PIC 9(4).\n"), Refused("not supported yet: the function F has the object reference OB; keep it in the program")),
        case("MUF-274", with(&data("01 PT POINTER.\n"), &[(DO, "    SET PT TO NULL.\n    MOVE 1 TO R.\n")]), Refused("not supported yet: the function F has SET PT TO NULL; SET of an index or of a condition is taken")),
        case("MUF-274", with(F, &[("    GOBACK.\nEND FUNCTION", "    GOBACK.\nS1 SECTION (W2).\n    CONTINUE.\nEND FUNCTION"), ("01 W PIC 9(4) VALUE 0.\n", "01 W2 PIC 9(4) VALUE 0.\n")]), Refused("not supported yet: the function F has a section with parameters; write it as a function of its own")),
        case("MUF-274", with(&data("01 G2.\n   05 T PIC 9 OCCURS 3.\n"), &[(DO, "    SORT T ON ASCENDING KEY T.\n    MOVE 1 TO R.\n")]), Refused("not supported yet: the function F has SORT")),
    ];
    for (statement, told) in [
        ("MOVE 1 TO RETURN-CODE", "not supported yet: the function F uses RETURN-CODE"),
        ("ACCEPT W", "not supported yet: the function F has ACCEPT"),
        ("DISPLAY W UPON COMMAND-LINE", "not supported yet: the function F has DISPLAY with UPON COMMAND-LINE; DISPLAY on the console is taken"),
        ("STOP RUN 5", "not supported yet: the function F has STOP RUN 5; STOP RUN without a value is taken"),
    ] {
        all.push(case("MUF-274", has(statement), Refused(told)));
    }
    all_hold("not-yet", all);
}

/// The definition and its name in forms which are not built: HRLHLHPDFX08, HRLHLHPDF101, HRLHLHPDF206, HRLHLHEXAM05.
#[test]
fn definitions_not_yet() {
    let names: Vec<String> = (1..=63).map(|n| format!("P{n}")).collect();
    let items: String = names.iter().map(|n| format!("01 {n} PIC 9(4).\n")).collect();
    let many = with(F, &[(PARAMETER, &items), (HEADER, &format!("USING {} RETURNING R", names.join("\n    "))), (DO, "    MOVE 1 TO R.\n")]);
    let max = |repository: &str| {
        with(F, &[("FUNCTION-ID. F.", "FUNCTION-ID. MAX."), ("END FUNCTION F.", "END FUNCTION MAX."), (REPOSITORY, repository), ("MOVE F (X)", "COMPUTE Z = FUNCTION MAX (X). MOVE Z")])
    };
    let repository = |entries: &str| with(F, &[(REPOSITORY, &format!("REPOSITORY.\n{entries}"))]);
    let function = &F[..F.find(PROGRAM).unwrap()];
    let all = vec![
        case("MUF-280", with(F, &[("FUNCTION-ID. F.", "FUNCTION-ID. F AS \"G\".")]), Refused("not supported yet: the function F has AS in FUNCTION-ID")),
        case("MUF-280", with(F, &[("FUNCTION-ID. F.", "FUNCTION-ID. F ENTRY-NAME IS COMPAT.")]), Refused("not supported yet: the function F has ENTRY-NAME")),
        case("MUF-280", with(F, &[("FUNCTION-ID. F.", "FUNCTION-ID. F IS PROTOTYPE."), ("F-BEGIN.\n    COMPUTE R = P + 1.\n    GOBACK.\n", "")]), Refused("not supported yet: the function F is a prototype")),
        // The function behind the program is right then (HRLHLHPDFX08), so nothing else is told.
        case("MUF-280", format!("{}{}{}", with(function, &[("FUNCTION-ID. F.", "FUNCTION-ID. F IS PROTOTYPE."), ("F-BEGIN.\n    COMPUTE R = P + 1.\n    GOBACK.\n", "")]), &F[function.len()..], function), Refused("not supported yet: the function F is a prototype")),
        case("MUF-280", with(F, &[("END FUNCTION F.", "END FUNCTION G.")]), Refused("not supported yet: the function F ends with END FUNCTION G")),
        case("MUF-280", many, Refused("not supported yet: the function F has more than 62 parameters")),
        case("MUF-280", repository("    FUNCTION F\n    FUNCTION F.\n"), Refused("not supported yet: the function F is named twice in REPOSITORY")),
        case("MUF-280", max("REPOSITORY.\n    FUNCTION MAX INTRINSIC.\n"), Refused("not supported yet: the function MAX is named INTRINSIC in REPOSITORY")),
        case("MUF-280", repository("    FUNCTION F AS \"G\".\n"), Refused("not supported yet: the function F has AS in REPOSITORY")),
        case("MUF-280", max("REPOSITORY.\n    FUNCTION ALL INTRINSIC.\n"), Refused("not supported yet: the function MAX beside ALL INTRINSIC")),
        case("MUF-280", format!("{ENTCOBOL}{}", max("")), Refused("not supported yet: the function MAX has the name of an intrinsic function")),
        // Only the gate speaks: the parameter of this TRIM is a number.
        case("MUF-280", format!("{ENTCOBOL}{}", with(F, &[("FUNCTION-ID. F.", "FUNCTION-ID. TRIM."), ("END FUNCTION F.", "END FUNCTION TRIM."), (REPOSITORY, ""), ("MOVE F (X)", "MOVE FUNCTION TRIM (X)")])), Refused("not supported yet: the function TRIM has the name of an intrinsic function")),
        case("MUF-280", with(F, &[(ITEMS, "01 X PIC 9(4) VALUE 5.\n01 Z PIC 9(4) VALUE 0.\n01 F PIC 9(4).\n")]), Refused("not supported yet: the function F has the name of a data item")),
        case("MUF-280", with(F, &[(ITEMS, "01 X PIC 9(4) VALUE 5.\n01 Z PIC 9(4) VALUE 0.\n78 F VALUE 1.\n")]), Refused("not supported yet: the function F has the name of a constant; give one of them another name")),
        case("MUF-280", with(F, &[("    STOP RUN.\nEND PROGRAM M.", "    STOP RUN.\nF.\n    CONTINUE.\nEND PROGRAM M.")]), Refused("not supported yet: the function F has the name of a section or paragraph")),
        case("MUF-280", with(F, &[("    FUNCTION F.\nDATA DIVISION.\n", "    FUNCTION F.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n    SELECT F ASSIGN TO \"f.dat\".\nDATA DIVISION.\nFILE SECTION.\nFD F.\n01 REC PIC X.\n")]), Refused("not supported yet: the function F has the name of a file")),
        case("MUF-280", format!("{}{F}", &F[..F.find(PROGRAM).unwrap()]), Refused("not supported yet: the function F is defined twice in the source; leave one of them out, or give it another name")),
        case("MUF-311", format!("$SET DEFAULTCALLS\"1024\"\n{F}"), Refused("not supported yet: the function F with the call convention 1024 of DEFAULTCALLS; give $SET DEFAULTCALLS\"0\" in front of the function")),
        case("MUF-311", format!("$SET DEFAULTCALLS\"0\"\n{F}"), Runs("0006")),
        case("MUF-280", format!("$SET REPOSITORY\"UPDATE ON\"\n{F}"), Refused("not supported yet: the function F with the directive REPOSITORY")),
        case("MUF-301", with(F, &[(RESULT, "01 R REDEFINES P PIC 9(4).\n")]), Refused("the returning item R has REDEFINES, which its description must not have (HRLHLHDPF602)")),
        case("MUF-301", with(F, &[(HEADER, "USING P RETURNING P"), (DO, "    ADD 1 TO P.\n")]), Refused("P is the returning item and a parameter, which has to be another item (HRLHLHDPF602)")),
    ];
    all_hold("definitions", all);
}

/// Two parameters of a function with one storage, or a parameter and the returning item: UCA067 at a reference to a function;
/// HRLHLHDPF602, rxe1765796229471; rows 294, 295, 474, 475.
#[test]
fn two_parameters_with_one_storage() {
    let ws = NO_DATA;
    let ab_link = "01 A PIC X(4).\n01 B REDEFINES A PIC X(4).\n";
    let bc_link = "01 A PIC X(4).\n01 B REDEFINES A PIC X(4).\n01 C REDEFINES A PIC X(4).\n";
    let gxy = "01 G.\n   05 X PIC X(4) VALUE \"abcd\".\n   05 W PIC 9 VALUE 7.\n01 H.\n   05 Y PIC X(4) VALUE \"efgh\".\n   05 V PIC 9 VALUE 8.\n01 Z PIC 9(4) VALUE 0.\n";
    let p_ab_xy = "not supported: A and B, which have the same storage, are both after USING of F, and the reference to F gives them two storages, X as argument 1 and Y as argument 2: no page tells which one counts (HRLHLHDPF602)";
    let p_bc_xy = "not supported: B and C, which have the same storage, are both after USING of F, and the reference to F gives them two storages, X as argument 1 and Y as argument 2: no page tells which one counts (HRLHLHDPF602)";
    let p_ar_x = "not supported: the parameter A and the returning item R, which have the same storage, are after USING and RETURNING of F, and the reference to F gives them two storages, X as argument 1 and the result of F as the returning item: no page tells which one counts (HRLHLHDPF602)";
    let p_pr_x = "not supported: the parameter P and the returning item R, which have the same storage, are after USING and RETURNING of F, and the reference to F gives them two storages, X as argument 1 and the result of F as the returning item: no page tells which one counts (HRLHLHDPF602)";
    let p_pr_2 = "not supported: the parameter P and the returning item R, which have the same storage, are after USING and RETURNING of F, and the reference to F gives them two storages, X as argument 2 and the result of F as the returning item: no page tells which one counts (HRLHLHDPF602)";
    let compile_words = "not supported when compiling: a reference to the function F which gives one parameter two storages: UCA067 is accepted, which compiled programs do not follow yet, as they cannot give its warning";
    let muf = |b: &str| -> &'static str {
        match b {
            "V" => "not supported yet: the function F can change the operand V beside it; MOVE its result to an item in a statement before, and use the item",
            "W" => "not supported yet: the function F can change the operand W beside it; MOVE its result to an item in a statement before, and use the item",
            _ => "not supported yet: the function F can change the operand B beside it; MOVE its result to an item in a statement before, and use the item",
        }
    };
    let mut all = vec![
        // MUF-294 and 295: USING A B with B REDEFINES A.
        case("MUF-294", made("F", "", ws, ab_link, NUM, "USING A B RETURNING R", "    MOVE 1 TO R.\n", &gxy, "    MOVE F (X Y) TO Z.\n    DISPLAY Z.\n", ""), Refused(p_ab_xy)),
        case("MUF-295", made("F", "", ws, ab_link, NUM, "USING A B RETURNING R", "    MOVE 1 TO R.\n", &gxy, "    MOVE F (X Y) TO Z.\n    DISPLAY Z.\n", ""), Refused(p_ab_xy)),
        case("MUF-294", made("F", "", ws, ab_link, NUM, "USING A B RETURNING R", "    MOVE 1 TO R.\n", &gxy, "    MOVE F (X X) TO Z.\n    DISPLAY Z X.\n", ""), Runs("0001abcd")),
        case("MUF-294", made("F", "", ws, ab_link, NUM, "USING A B RETURNING R", "    MOVE 1 TO R.\n", &gxy, "    MOVE F (X) TO Z.\n    DISPLAY Z.\n", ""), Runs("0001")),
        // MUF-294 and 295: USING B C, both redefine A.
        case("MUF-294", made("F", "", ws, bc_link, NUM, "USING B C RETURNING R", "    MOVE 1 TO R.\n", &gxy, "    MOVE F (X Y) TO Z.\n    DISPLAY Z.\n", ""), Refused(p_bc_xy)),
        case("MUF-294", made("F", "", ws, bc_link, NUM, "USING B C RETURNING R", "    MOVE 1 TO R.\n", &gxy, "    MOVE F (X X) TO Z.\n    DISPLAY Z X.\n", ""), Runs("0001abcd")),
        // MUF-295 and 474: F (T (I) T (J)): equal addresses run, different ones stop at the activation as UCA067.
        case("MUF-295", made("F", "", ws, ab_link, NUM, "USING A B RETURNING R", "    MOVE 1 TO R.\n", "01 T PIC X(4) OCCURS 2.\n01 I PIC 9 VALUE 1.\n01 J PIC 9 VALUE 1.\n01 Z PIC 9(4) VALUE 0.\n", "    MOVE F (T (I) T (J)) TO Z.\n    DISPLAY Z.\n", ""), Runs("0001")),
        case("MUF-295", made("F", "", ws, ab_link, NUM, "USING A B RETURNING R", "    MOVE 1 TO R.\n", "01 T PIC X(4) OCCURS 2.\n01 I PIC 9 VALUE 1.\n01 J PIC 9 VALUE 2.\n01 Z PIC 9(4) VALUE 0.\n", "    MOVE F (T (I) T (J)) TO Z.\n    DISPLAY Z.\n", ""), Stops("", "UCA067")),
        // MUF-474: the positions after USING are the arguments' positions.
        case("MUF-474", made("F", "", ws, "01 N PIC 9.\n01 A PIC X(4).\n01 B REDEFINES A PIC X(4).\n", NUM, "USING N A B RETURNING R", "    MOVE 1 TO R.\n", "01 X PIC 9 VALUE 1.\n01 Y PIC X(4) VALUE \"abcd\".\n01 Z PIC X(4) VALUE \"efgh\".\n01 W PIC 9(4) VALUE 0.\n", "    MOVE F (X Y Z) TO W.\n    DISPLAY W.\n", ""), Refused("not supported: A and B, which have the same storage, are both after USING of F, and the reference to F gives them two storages, Y as argument 2 and Z as argument 3: no page tells which one counts (HRLHLHDPF602)")),
        // MUF-475: a parameter with the storage of the returning item.
        case("MUF-475", made("F", "", ws, "01 R PIC 9(4).\n01 P REDEFINES R PIC 9(4).\n", "", "USING P RETURNING R", "    MOVE 1 TO R.\n", "01 X PIC 9(4) VALUE 5.\n01 Z PIC 9(4) VALUE 0.\n", "    MOVE F (X) TO Z.\n    DISPLAY Z.\n", ""), Refused(p_pr_x)),
        case("MUF-475", made("F", "", ws, "01 R PIC 9(4).\n01 P REDEFINES R PIC 9(4).\n", "", "USING P RETURNING R", "    MOVE 1 TO R.\n", "01 X PIC 9(4) VALUE 5.\n01 Z PIC 9(4) VALUE 0.\n", "    MOVE F () TO Z.\n    DISPLAY Z.\n", ""), Runs("0001")),
        case("MUF-475", made("F", "", ws, "01 R PIC 9(4).\n01 P REDEFINES R PIC 9(4).\n", "", "USING P RETURNING R", "    MOVE P TO R.\n", "01 X PIC 9(4) VALUE 5.\n01 Z PIC 9(4) VALUE 0.\n", "    MOVE F () TO Z.\n    DISPLAY Z.\n", ""), Stops("", "P is used, but the program was called without it")),
        case("MUF-475", made("F", "", ws, "01 R PIC 9(4).\n01 P REDEFINES R PIC X(4).\n01 N PIC 9.\n", "", "USING P N RETURNING R", "    MOVE 1 TO R.\n", "01 G.\n   05 X PIC X(4) VALUE \"abcd\".\n   05 B PIC 9 VALUE 7.\n01 N PIC 9 VALUE 2.\n01 Z PIC 9(4) VALUE 0.\n", "    COMPUTE Z = B + F (X N).\n    DISPLAY Z X B.\n", ""), Refused(p_pr_x)),
        case("MUF-475", made("F", "", ws, "01 R PIC 9(4).\n01 P REDEFINES R PIC X(4).\n01 N PIC 9.\n", "", "USING N P RETURNING R", "    MOVE 1 TO R.\n", "01 G.\n   05 Y PIC 9 VALUE 2.\n   05 W PIC 9 VALUE 3.\n01 X PIC X(4) VALUE \"abcd\".\n01 Z PIC 9(4) VALUE 0.\n", "    MOVE F (Y X) TO Z.\n    DISPLAY Z.\n", ""), Refused(p_pr_2)),
    ];
    // MUF-474(e): USING A B RETURNING R, one storage for all three; the pair Asks come before the returning item's Asks.
    let abr_link = "01 R PIC 9(4).\n01 A REDEFINES R PIC X(4).\n01 B REDEFINES A PIC X(4).\n";
    let abr = |body: &str, statements: &str| made("F", "", ws, abr_link, "", "USING A B RETURNING R", body, &gxy, statements, "");
    all.extend([
        case("MUF-474", abr("    MOVE 1 TO R.\n", "    COMPUTE Z = W + F (X Y).\n    DISPLAY Z X Y W V.\n"), Refused(p_ab_xy)),
        case("MUF-474", abr("    MOVE 1 TO R.\n", "    MOVE F (X X) TO Z.\n    DISPLAY Z X W.\n"), Refused(p_ar_x)),
        case("MUF-474", abr("    MOVE 1 TO R.\n", "    MOVE F (X) TO Z.\n    DISPLAY Z X W.\n"), Refused(p_ar_x)),
    ]);
    // MUF-474 and 475: a parameter which leaves widens only the level 01 of its own argument (UCA067=unguaranteed).
    let ung = Some("UCA067=unguaranteed");
    let ung_case = |id: &'static str, source: String, ends: Ends| Case { level: ung, ..case(id, source, ends) };
    let g_xy_n = "01 G.\n   05 X PIC X(4) VALUE \"abcd\".\n   05 W PIC 9 VALUE 7.\n01 H.\n   05 Y PIC X(4) VALUE \"efgh\".\n   05 V PIC 9 VALUE 8.\n01 N PIC 9 VALUE 2.\n01 Z PIC 9(4) VALUE 0.\n";
    let leave_b = |body: &str, statements: &str| made("F", "", ws, "01 A PIC X(4).\n01 B REDEFINES A PIC X(4).\n01 N PIC 9.\n", NUM, "USING A B N RETURNING R", body, &g_xy_n, statements, "");
    let leave_bc = |body: &str, statements: &str| made("F", "", ws, "01 A PIC X(4).\n01 B REDEFINES A PIC X(4).\n01 C REDEFINES A PIC X(4).\n01 N PIC 9.\n", NUM, "USING B C N RETURNING R", body, &g_xy_n, statements, "");
    let v_b = |statements: &str| made("F", "", ws, "01 A PIC X(4).\n01 B REDEFINES A PIC X(4).\n01 V REDEFINES B PIC X(6).\n01 N PIC 9.\n", NUM, "USING A B N RETURNING R", "    MOVE \"zzzzzz\" TO V.\n    MOVE 1 TO R.\n", &g_xy_n, statements, "");
    all.extend([
        // USING A B with B REDEFINES A, a leave of B: its argument Y is widened, X is not.
        ung_case("MUF-474", leave_b("    MOVE \"z\" TO B (1:N).\n    MOVE 1 TO R.\n", "    COMPUTE Z = V + F (X Y N).\n    DISPLAY Z.\n"), Refused(muf("V"))),
        ung_case("MUF-474", v_b("    COMPUTE Z = V + F (X Y N).\n    DISPLAY Z.\n"), Refused(muf("V"))),
        // USING B C, a leave of B: its argument X is widened, Y is not; a leave of C widens only Y.
        ung_case("MUF-474", leave_bc("    MOVE \"z\" TO B (1:N).\n    MOVE 1 TO R.\n", "    COMPUTE Z = W + F (X Y N).\n    DISPLAY Z.\n"), Refused(muf("W"))),
        ung_case("MUF-474", leave_bc("    MOVE \"z\" TO C (1:N).\n    MOVE 1 TO R.\n", "    COMPUTE Z = V + F (X Y N).\n    DISPLAY Z.\n"), Refused(muf("V"))),
        // MUF-475: USING P N RETURNING R, a leave of P widens the level 01 of X (argument 1), and the look-alike runs.
        ung_case("MUF-475", made("F", "", ws, "01 R PIC 9(4).\n01 P REDEFINES R PIC X(4).\n01 N PIC 9.\n", "", "USING P N RETURNING R", "    MOVE \"z\" TO P (1:N).\n    MOVE 1 TO R.\n", "01 G.\n   05 X PIC X(4) VALUE \"abcd\".\n   05 B PIC 9 VALUE 7.\n01 N PIC 9 VALUE 2.\n01 Z PIC 9(4) VALUE 0.\n", "    COMPUTE Z = B + F (X N).\n    DISPLAY Z.\n", ""), Refused(muf("B"))),
        // USING N P RETURNING R: a leave of P widens the level 01 of X (argument 2), not W behind Y.
        ung_case("MUF-475", made("F", "", ws, "01 R PIC 9(4).\n01 P REDEFINES R PIC X(4).\n01 N PIC 9.\n", "", "USING N P RETURNING R", "    MOVE \"z\" TO P (1:N).\n    MOVE 1 TO R.\n", "01 G.\n   05 Y PIC 9 VALUE 2.\n   05 W PIC 9 VALUE 3.\n01 H.\n   05 X PIC X(4) VALUE \"abcd\".\n   05 B PIC 9 VALUE 7.\n01 Z PIC 9(4) VALUE 0.\n", "    COMPUTE Z = B + F (Y X).\n    DISPLAY Z.\n", ""), Refused(muf("B"))),
    ]);
    // The same cases which run under UCA067=unguaranteed with a warning, and are refused by the compiled program at emission
    // where the two storages are known.
    let items_xy = "01 X PIC X(4) VALUE \"abcd\".\n01 Y PIC X(4) VALUE \"efgh\".\n01 Z PIC 9(4) VALUE 0.\n";
    accepted_by_run("two-ab-run", "MUF-474", made("F", "", ws, ab_link, NUM, "USING A B RETURNING R", "    DISPLAY A \" \" B.\n    MOVE 1 TO R.\n", items_xy, "    MOVE F (X Y) TO Z.\n    DISPLAY Z.\n", ""), "abcd efgh\n0001", compile_words, 1);
    accepted_by_run("two-abr-run", "MUF-474", made("F", "", ws, abr_link, "", "USING A B RETURNING R", "    DISPLAY A \" \" B.\n    MOVE 1 TO R.\n", items_xy, "    MOVE F (X Y) TO Z.\n    DISPLAY Z.\n", ""), "abcd efgh\n0001", compile_words, 3);
    accepted_by_run("two-ab-neighbour", "MUF-474", leave_b("    MOVE \"z\" TO B (1:N).\n    MOVE 1 TO R.\n", "    COMPUTE Z = W + F (X Y N).\n    DISPLAY Z W.\n"), "00087", compile_words, 1);
    accepted_by_run("two-bc-neighbour", "MUF-474", leave_bc("    MOVE \"z\" TO B (1:N).\n    MOVE 1 TO R.\n", "    COMPUTE Z = V + F (X Y N).\n    DISPLAY Z.\n"), "0009", compile_words, 1);
    accepted_by_run("two-abr-lookalike", "MUF-475", made("F", "", ws, "01 R PIC 9(4).\n01 P REDEFINES R PIC X(4).\n01 N PIC 9.\n", "", "USING P N RETURNING R", "    MOVE 1 TO R.\n", "01 G.\n   05 X PIC X(4) VALUE \"abcd\".\n   05 B PIC 9 VALUE 7.\n01 N PIC 9 VALUE 2.\n01 Z PIC 9(4) VALUE 0.\n", "    COMPUTE Z = B + F (X N).\n    DISPLAY Z X B.\n", ""), "0008abcd7", compile_words, 1);
    accepted_by_run("two-pr-run", "MUF-475", made("F", "", ws, "01 R PIC 9(4).\n01 P REDEFINES R PIC 9(4).\n", "", "USING P RETURNING R", "    MOVE P TO R.\n", "01 X PIC 9(4) VALUE 5.\n01 Z PIC 9(4) VALUE 0.\n", "    MOVE F (X) TO Z.\n    DISPLAY Z.\n", ""), "0005", compile_words, 1);
    accepted_by_run("two-np-run", "MUF-475", made("F", "", ws, "01 R PIC 9(4).\n01 P REDEFINES R PIC X(4).\n01 N PIC 9.\n", "", "USING N P RETURNING R", "    DISPLAY P.\n    MOVE 1 TO R.\n", "01 G.\n   05 Y PIC 9 VALUE 2.\n   05 W PIC 9 VALUE 3.\n01 H.\n   05 X PIC X(4) VALUE \"abcd\".\n   05 B PIC 9 VALUE 7.\n01 Z PIC 9(4) VALUE 0.\n", "    MOVE F (Y X) TO Z.\n    DISPLAY Z.\n", ""), "abcd\n0001", compile_words, 1);
    accepted_by_run("two-np-w", "MUF-475", made("F", "", ws, "01 R PIC 9(4).\n01 P REDEFINES R PIC X(4).\n01 N PIC 9.\n", "", "USING N P RETURNING R", "    MOVE \"z\" TO P (1:N).\n    MOVE 1 TO R.\n", "01 G.\n   05 Y PIC 9 VALUE 2.\n   05 W PIC 9 VALUE 3.\n01 H.\n   05 X PIC X(4) VALUE \"abcd\".\n   05 B PIC 9 VALUE 7.\n01 Z PIC 9(4) VALUE 0.\n", "    COMPUTE Z = W + F (Y X).\n    DISPLAY Z W.\n", ""), "00043", compile_words, 1);
    // MUF-474: F (T (I) T (J)) with different addresses compiles, and the compiled program stops at the activation.
    let here = folder("two-dynamic");
    let dynamic = made("F", "", ws, ab_link, NUM, "USING A B RETURNING R", "    MOVE 1 TO R.\n", "01 T PIC X(4) OCCURS 2.\n01 I PIC 9 VALUE 1.\n01 J PIC 9 VALUE 2.\n01 Z PIC 9(4) VALUE 0.\n", "    MOVE F (T (I) T (J)) TO Z.\n    DISPLAY Z.\n", "");
    fs::write(here.join("m.cbl"), &dynamic).unwrap();
    let level = ["--format", "FREE", "--dialect", "MF", "--unspecified", "UCA067=unguaranteed"];
    let run = cobaltite(&here, &[&["run"][..], &level, &["m.cbl"]].concat());
    assert!(run.status.success() && shown(&run) == "0001" && errors(&run).contains("warning: UCA067 "), "MUF-474, run: {}", told(&run));
    match native::options() {
        Ok(native) => {
            let native: Vec<&str> = native.iter().map(String::as_str).collect();
            let made = cobaltite(&here, &[&["compile"][..], &level, &native, &["-o", "program", "m.cbl"]].concat());
            assert!(made.status.success(), "MUF-474, compile: {}", told(&made));
            let ran = Command::new(here.join("program")).current_dir(&here).stdin(Stdio::null()).output().unwrap();
            assert!(!ran.status.success() && shown(&ran).is_empty() && errors(&ran).contains("not supported in a compiled program yet: a reference to the function F which gives one parameter two storages: UCA067 is accepted, which compiled programs do not follow yet, as they cannot give its warning"), "MUF-474, the compiled program: {}", told(&ran));
        }
        Err(why) => eprintln!("Skipped: compiled programs: {why}."),
    }
    fs::remove_dir_all(&here).unwrap();
    all_hold("two-params", all);
}

/// F's own summary `can_leave` and its own statements' `linkage-memory` (D4): true for a longer redefinition, an unchecked
/// table and a part leaving a parameter; false for the look-alikes; the caller's remarks and linkage-memory stay for all;
/// HRLHLHEXAM04, HRLHLHDPF602, rxe1765796229471, HRCDRHCDIR1I; row 473.
#[test]
fn leaves_of_a_parameter() {
    let ws = NO_DATA;
    let free = "$SET NOBOUND NOBOUNDOPT\n";
    let ss = "$SET SSRANGE\"2\"\n";
    let source_of = |sets: &str, linkage: &str, result: &str, header: &str, body: &str, argument: &str, a_pic: &str| {
        let items = format!("01 G.\n   05 A PIC {a_pic}.\n   05 B PIC 9.\n01 N PIC 9 VALUE 2.\n01 Z PIC 9(4) VALUE 0.\n");
        let statements = format!("    MOVE 7 TO B.\n    MOVE F ({argument}) TO Z.\n    DISPLAY Z.\n");
        made("F", sets, ws, linkage, result, header, body, &items, &statements, "")
    };
    let odo = "01 P PIC X(6).\n01 V REDEFINES P.\n   05 K PIC 9.\n   05 A OCCURS 1 TO 2 DEPENDING ON K.\n      10 C PIC X.\n   05 T OCCURS 3.\n      10 D PIC X.\n";
    let tab3 = "01 P PIC X(3).\n01 V REDEFINES P.\n   05 C PIC X OCCURS 3.\n01 I PIC 9.\n";
    let nest3 = "01 P PIC X(3).\n01 V REDEFINES P.\n   05 H OCCURS 2.\n      10 G OCCURS 3.\n         15 C PIC X.\n01 N PIC 9.\n";
    let f78 = "WORKING-STORAGE SECTION.\n78 ONE VALUE 1.\n01 W PIC 9(4) VALUE 0.\n";
    let source78 = |body: &str| {
        let items = "01 G.\n   05 A PIC X(3).\n   05 B PIC 9.\n01 Z PIC 9(4) VALUE 0.\n";
        made("F", "", f78, "01 P PIC X(3).\n01 V REDEFINES P.\n   05 C PIC X OCCURS 3.\n", NUM, "USING P RETURNING R", body, items, "    MOVE 7 TO B.\n    MOVE F (A) TO Z.\n    DISPLAY Z.\n", "")
    };
    let cases: Vec<(&str, bool, String)> = vec![
        // True: each way in which a parameter is left.
        ("longer redefinition", true, source_of("", "01 P PIC X.\n01 V REDEFINES P PIC XX.\n", NUM, "USING P RETURNING R", "    MOVE \"z9\" TO V.\n    MOVE 1 TO R.\n", "A", "X")),
        ("unchecked table", true, source_of(free, tab3, NUM, "USING P I RETURNING R", "    MOVE \"z\" TO C (I).\n    MOVE 1 TO R.\n", "A N", "X(3)")),
        ("part P (1:N)", true, source_of("", "01 P PIC X.\n01 N PIC 9.\n", NUM, "USING P N RETURNING R", "    MOVE \"z9\" TO P (1:N).\n    MOVE 1 TO R.\n", "A N", "X")),
        ("part with P REDEFINES A", true, source_of("", "01 A2 PIC X.\n01 P REDEFINES A2 PIC X.\n01 N PIC 9.\n", NUM, "USING P N RETURNING R", "    MOVE \"z9\" TO P (1:N).\n    MOVE 1 TO R.\n", "A N", "X")),
        ("ODO item with part", true, source_of("", odo, NUM, "USING P RETURNING R", "    MOVE \"z\" TO D (3) (1:2).\n    MOVE 1 TO R.\n", "A", "X(6)")),
        ("table C (N) BOUND inside longer V", true, source_of("", "01 P PIC X(2).\n01 V REDEFINES P.\n   05 G OCCURS 6.\n      10 C PIC X.\n01 N PIC 9.\n", NUM, "USING P N RETURNING R", "    MOVE \"z\" TO C (N).\n    MOVE 1 TO R.\n", "A N", "X(2)")),
        ("SSRANGE V (1:5) over P X(4)", true, source_of(ss, "01 P PIC X(4).\n01 V REDEFINES P PIC X(6).\n", NUM, "USING P RETURNING R", "    MOVE \"z\" TO V (1:5).\n    MOVE 1 TO R.\n", "A", "X(4)")),
        ("nested C (1 N) (1:2) BOUND", true, source_of("", nest3, NUM, "USING P N RETURNING R", "    MOVE \"z\" TO C (1 N) (1:2).\n    MOVE 1 TO R.\n", "A N", "X(3)")),
        ("SSRANGE V (1:N) of V X(6)", true, source_of(ss, "01 P PIC X(4).\n01 V REDEFINES P PIC X(6).\n01 N PIC 9.\n", NUM, "USING P N RETURNING R", "    MOVE \"z\" TO V (1:N).\n    MOVE 1 TO R.\n", "A N", "X(4)")),
        ("SSRANGE V (2:) of V X(6)", true, source_of(ss, "01 P PIC X(4).\n01 V REDEFINES P PIC X(6).\n", NUM, "USING P RETURNING R", "    MOVE \"z\" TO V (2:).\n    MOVE 1 TO R.\n", "A", "X(4)")),
        // False: the look-alikes.
        ("same-size redefinition", false, source_of("", "01 P PIC X(4).\n01 V REDEFINES P PIC X(4).\n", NUM, "USING P RETURNING R", "    MOVE \"abcd\" TO V.\n    MOVE 1 TO R.\n", "A", "X(4)")),
        ("literal subscript C (1)", false, source_of(free, tab3, NUM, "USING P I RETURNING R", "    MOVE \"z\" TO C (1).\n    MOVE 1 TO R.\n", "A N", "X(3)")),
        ("C (I) with BOUND", false, source_of("", tab3, NUM, "USING P I RETURNING R", "    MOVE \"z\" TO C (I).\n    MOVE 1 TO R.\n", "A N", "X(3)")),
        ("part P (1:1)", false, source_of("", "01 P PIC X(3).\n", NUM, "USING P RETURNING R", "    MOVE \"z\" TO P (1:1).\n    MOVE 1 TO R.\n", "A", "X(3)")),
        ("part P (1:ONE)", false, source78("    MOVE \"z\" TO P (1:ONE).\n    MOVE 1 TO R.\n")),
        ("part P (1:(1))", false, source78("    MOVE \"z\" TO P (1:(1)).\n    MOVE 1 TO R.\n")),
        ("part P (1:+1)", false, source78("    MOVE \"z\" TO P (1:+1).\n    MOVE 1 TO R.\n")),
        ("longer redefinition never used", false, source_of("", "01 P PIC X.\n01 V REDEFINES P PIC XX.\n", NUM, "USING P RETURNING R", "    MOVE 1 TO R.\n", "A", "X")),
        ("table on the returning item", false, made("F", free, ws, "01 R.\n   05 T PIC X OCCURS 3.\n01 P PIC X(4).\n01 N PIC 9.\n", "", "USING P N RETURNING R", "    MOVE \"abc\" TO R.\n    MOVE \"z\" TO T (N).\n", "01 G.\n   05 A PIC X(4).\n   05 B PIC 9.\n01 N PIC 9 VALUE 2.\n01 Z PIC 9(4) VALUE 0.\n", "    MOVE 7 TO B.\n    MOVE F (A N) TO Z.\n    DISPLAY Z.\n", "")),
        ("part of V (1:3) within P", false, source_of("", "01 P PIC X(4).\n01 V REDEFINES P PIC X(2).\n", NUM, "USING P RETURNING R", "    MOVE \"z\" TO V (1:3).\n    MOVE 1 TO R.\n", "A", "X(4)")),
        ("part of the returning item R (1:5)", false, source_of("", "01 P PIC X(4).\n", "01 R PIC X(4).\n", "USING P RETURNING R", "    MOVE \"z\" TO R (1:5).\n", "A", "X(4)")),
        ("ODO item D (3) whole", false, source_of("", odo, NUM, "USING P RETURNING R", "    MOVE \"z\" TO D (3).\n    MOVE 1 TO R.\n", "A", "X(6)")),
        ("table C (N) on P X(6)", false, source_of("", "01 P PIC X(6).\n01 V REDEFINES P.\n   05 G OCCURS 6.\n      10 C PIC X.\n01 N PIC 9.\n", NUM, "USING P N RETURNING R", "    MOVE \"z\" TO C (N).\n    MOVE 1 TO R.\n", "A N", "X(6)")),
        ("SSRANGE V (1:2) over P X(2)", false, source_of(ss, "01 P PIC X(2).\n01 V REDEFINES P PIC X(4).\n", NUM, "USING P RETURNING R", "    MOVE \"z\" TO V (1:2).\n    MOVE 1 TO R.\n", "A", "X(2)")),
        ("C (K) with 01 K CONSTANT 1.", false, source_of(free, "01 P PIC X(3).\n01 V REDEFINES P.\n   05 C PIC X OCCURS 3.\n01 I PIC 9.\n01 K CONSTANT 1.\n", NUM, "USING P I RETURNING R", "    MOVE \"z\" TO C (K).\n    MOVE 1 TO R.\n", "A N", "X(3)")),
        ("C (ONE) with 78 ONE", false, source78("    MOVE \"z\" TO C (ONE).\n    MOVE 1 TO R.\n")),
        ("nested C (1 N) BOUND", false, source_of("", nest3, NUM, "USING P N RETURNING R", "    MOVE \"z\" TO C (1 N).\n    MOVE 1 TO R.\n", "A N", "X(3)")),
        ("SSRANGE V (1:N) of V X(4)", false, source_of(ss, "01 P PIC X(4).\n01 V REDEFINES P PIC X(4).\n01 N PIC 9.\n", NUM, "USING P N RETURNING R", "    MOVE \"z\" TO V (1:N).\n    MOVE 1 TO R.\n", "A N", "X(4)")),
        ("whole MOVE 1 TO R", false, source_of("", "01 P PIC X(4).\n", NUM, "USING P RETURNING R", "    MOVE 1 TO R.\n", "A", "X(4)")),
    ];
    for (what, leaves, source) in cases {
        let here = folder("leaves");
        let (programs, statements) = leaves_summary(&here, &source);
        let can = |name: &str| programs.iter().find(|(p, _)| p == name).map(|(_, c)| *c);
        assert_eq!(can("program:F"), Some(leaves), "MUF-473, {what}: {programs:?}\n{source}");
        assert_eq!(can("program:M"), Some(true), "MUF-473, {what}: {programs:?}");
        let f_link = statements.iter().any(|(p, _, u)| p == "F" && u.iter().any(|x| x == "linkage-memory"));
        assert_eq!(f_link, leaves, "{what}: {statements:?}\n{source}");
        // D4 changes only F's own answers: M's statement keeps `linkage-memory` for a reference to a function, look-alikes included.
        let m_link = statements.iter().any(|(p, _, u)| p == "M" && u.iter().any(|x| x == "linkage-memory"));
        assert!(m_link, "MUF-473, {what}: M's statement: {statements:?}\n{source}");
        let o = cobaltite(&here, &["lint", "--format", "FREE", "--dialect", "MF", "m.cbl"]);
        assert!(
            told(&o).contains("B is given a value, but it is never used, unless it is reached through A, which F gets"),
            "MUF-473, {what}: {}",
            told(&o)
        );
        let o = cobaltite(&here, &["check", "--format", "FREE", "--dialect", "MF", "m.cbl"]);
        assert!(told(&o).contains("B is given a value, but it is never used, unless it is reached through A, which F gets"), "MUF-473, {what}, check: {}", told(&o));
        fs::remove_dir_all(&here).unwrap();
    }
}

/// Parameters, arguments and results which are not built: HRLHLHDPF602, HRLHLHPDF620S004.
#[test]
fn parameters_and_results_not_yet() {
    let parameter = |description: &str, item: &str| with(F, &[(PARAMETER, &format!("01 P {description}.\n")), (DO, "    MOVE 1 TO R.\n"), ("01 X PIC 9(4) VALUE 5.\n", &format!("01 X {item}.\n"))]);
    let alike = |description: &str| parameter(description, description);
    let argument = |items: &str, argument: &str| with(F, &[(ITEMS, &format!("{items}01 Z PIC 9(4) VALUE 0.\n")), ("F (X)", &format!("F ({argument})"))]);
    let result = |description: &str, use_it: &str| with(F, &[(RESULT, &format!("01 R {description}.\n")), (DO, "    INITIALIZE R.\n"), (USE, &format!("    {use_it}.\n"))]);
    let linkage = format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nPROCEDURE DIVISION.\n    STOP RUN.\nEND PROGRAM M.\n{}", with(&F[F.find(PROGRAM).unwrap()..], &[(ITEMS, "01 Z PIC 9(4) VALUE 0.\nLINKAGE SECTION.\n01 X PIC 9(4).\n"), ("PROGRAM-ID. M.", "PROGRAM-ID. N."), ("PROCEDURE DIVISION.\n", "PROCEDURE DIVISION USING X.\n"), ("END PROGRAM M.", "END PROGRAM N.")]));
    let linkage = format!("{}{linkage}", &F[..F.find(PROGRAM).unwrap()]);
    let filed = with(F, &[("    FUNCTION F.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 X PIC 9(4) VALUE 5.\n", "    FUNCTION F.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n    SELECT FL ASSIGN TO \"f.dat\".\nDATA DIVISION.\nFILE SECTION.\nFD FL.\n01 X PIC 9(4).\nWORKING-STORAGE SECTION.\n")]);
    let none = |statement: &str| with(F, &[(PARAMETER, ""), (HEADER, "RETURNING R"), (DO, "    MOVE 7 TO R.\n"), (USE, &format!("    {statement}.\n"))]);
    let contained = with(F, &[("01 X PIC 9(4) VALUE 5.", "01 X PIC 9(4) GLOBAL VALUE 5."), ("01 Z PIC 9(4) VALUE 0.", "01 Z PIC 9(4) GLOBAL VALUE 0."), (USE, "    CALL \"N\".\n"), ("    STOP RUN.\n", "    STOP RUN.\nIDENTIFICATION DIVISION.\nPROGRAM-ID. N.\nPROCEDURE DIVISION.\n    MOVE F (X) TO Z.\n    GOBACK.\nEND PROGRAM N.\n")]);
    let comma = with(&alike("PIC ZZ9.99"), &[("REPOSITORY.\n    FUNCTION F.\n", "SPECIAL-NAMES.\n    DECIMAL-POINT IS COMMA.\nREPOSITORY.\n    FUNCTION F.\n"), ("01 X PIC ZZ9.99.", "01 X PIC ZZ9,99.")]);
    let mut all = vec![
        case("MUF-281", with(F, &[(HEADER, "USING BY VALUE P RETURNING R")]), Refused("not supported yet: the function F has the parameter P BY VALUE")),
        case("MUF-281", with(F, &[(PARAMETER, "01 P.\n   05 P1 PIC 9(4).\n"), (DO, "    MOVE 1 TO R.\n"), ("01 X PIC 9(4) VALUE 5.\n", "01 X.\n   05 X1 PIC 9(4).\n")]), Refused("not supported yet: the function F with the group P")),
        case("MUF-281", comma, Refused("not supported yet: the function F with P, which is edited")),
        case("MUF-281", argument("01 X PIC X(4) VALUE \"0005\".\n", "X (2:3)"), Refused("not supported yet: the function F with X (2:3) as argument")),
        case("MUF-281", linkage, Refused("not supported yet: the function F with X as argument, which is not in WORKING-STORAGE")),
        case("MUF-281", filed, Refused("not supported yet: the function F with X as argument, which is not in WORKING-STORAGE")),
        case("MUF-281", argument("01 X PIC 9(4) EXTERNAL.\n", "X"), Refused("not supported yet: the function F with X as argument, which is not in WORKING-STORAGE")),
        case("MUF-281", argument("01 X PIC 9(4) GLOBAL.\n", "X"), Refused("not supported yet: the function F with X as argument, which is not in WORKING-STORAGE")),
        case("MUF-281", argument("01 X PIC 9(4).\n", "RETURN-CODE"), Refused("not supported yet: the function F with RETURN-CODE as argument")),
        case("MUF-281", argument("01 G.\n   05 T PIC 9(4) OCCURS 3.\n", "T (ALL)"), Refused("not supported yet: the function F with ALL in an argument")),
        case("MUF-281", argument("01 G.\n   05 T PIC 9(4) OCCURS 3 INDEXED BY IX.\n", "IX"), Refused("not supported yet: the function F with IX as argument, which is no data item")),
        case("MUF-281", argument("01 X PIC 9(4).\n", "CONTENT-OF (X)"), Refused("not supported yet: the function F with CONTENT-OF")),
        case("MUF-281", argument("01 X PIC 9(4).\n", "X 1"), Refused("not supported yet: the function F has more arguments than parameters")),
        case("MUF-281", argument("01 X PIC 9(4).\n", "LENGTH OF X"), Refused("not supported yet: the function F with LENGTH OF X as argument; MOVE it to an item, and give the item")),
        case("MUF-281", argument("01 X PIC 9(4).\n", "2:3"), Refused("not supported yet: the function F with a reference modifier, and no arguments")),
        case("MUF-281", contained, Refused("not supported yet: the function F with X as argument, which is not in WORKING-STORAGE of this program; MOVE it to an item of WORKING-STORAGE")),
        case("MUF-281", none("MOVE F () TO Z"), Refused("not supported yet: the function F with a bracket, as it has no parameters; write the name alone")),
        case("MUF-281", none("COMPUTE Z = F ()"), Refused("not supported yet: the function F with a bracket, as it has no parameters; write the name alone")),
        // The grammar has no empty bracket behind the word FUNCTION and a name.
        case("MUF-281", none("COMPUTE Z = FUNCTION F ()"), Refused("Incomplete parse")),
        case("MUF-281", none("MOVE FUNCTION F () TO Z"), Refused("not understood: FUNCTION F () TO Z")),
        case("MUF-281", none("MOVE F (2:3) TO Z"), Refused("not supported yet: the function F with a bracket, as it has no parameters")),
        case("MUF-282", with(F, &[(RESULT, "01 R PIC 9(4).\n   88 IS-ONE VALUE 1.\n")]), Refused("not supported yet: the function F gives back R, which has a level 88")),
        case("MUF-282", with(F, &[(RESULT, "01 R PIC 9(4).\n01 V REDEFINES R PIC X(4).\n")]), Refused("not supported yet: the function F gives back R, which V redefines")),
        case("MUF-282", with(F, &[(USE, "    DISPLAY F (X) (1:2).\n")]), Refused("not supported yet: the function F with a reference modifier, and a numeric result")),
    ];
    for (description, told) in [
        ("PIC X(4) JUSTIFIED", "not supported yet: the function F with P, which is JUSTIFIED"),
        ("PIC S9 SIGN LEADING", "not supported yet: the function F with P, which has SIGN"),
        ("PIC ZZ9.99", "not supported yet: the function F with P, which is edited"),
        ("PIC N(4)", "not supported yet: the function F with P, which is national"),
        ("COMP-1", "not supported yet: the function F with P, which is COMP-1"),
        ("PIC A(4)", "not supported yet: the function F with P, which is alphabetic"),
        ("PIC 1(4)", "not supported yet: the function F with P, which is boolean"),
        ("PIC 9(4) BLANK WHEN ZERO", "not supported yet: the function F with P, which has BLANK WHEN ZERO"),
        ("PIC 9 OCCURS 3", "not supported yet: the function F with P, which is a table"),
    ] {
        all.push(case("MUF-281", alike(description), Refused(told)));
    }
    for (description, told) in [
        ("PIC N(4)", "not supported yet: the function F gives back R, which is national"),
        ("PIC ZZ9", "not supported yet: the function F gives back R, which is edited"),
        ("COMP-1", "not supported yet: the function F gives back R, which is COMP-1"),
        ("PIC S9(4) SIGN LEADING SEPARATE", "not supported yet: the function F gives back R, which has SIGN"),
    ] {
        all.push(case("MUF-282", result(description, "MOVE F (X) TO Z"), Refused(told)));
    }
    all_hold("parameters", all);
}

/// Where a reference stands which is not built, and what stands beside it: HRLHLHCLANU045F004, HRLHLHPDF903, HRLHLHPDFC07.
#[test]
fn places_not_yet() {
    const TABLES: &str = "01 G.\n   05 X PIC 9(4) VALUE 1.\n   05 Q PIC 9(4) VALUE 1.\n01 Y REDEFINES G PIC 9(4).\n01 TS.\n   05 T PIC 9(4) OCCURS 5 VALUE 1.\n01 I PIC 9(4) VALUE 1.\n01 J PIC 9(4) VALUE 1.\n01 A PIC X(4) VALUE \"1234\".\n01 Z PIC 9(4) VALUE 0.\n01 C PIC X(9).\n";
    let place = |statement: &str| uses(TABLES, &format!("    {statement}.\n"));
    let text = |statement: &str| with(&place(statement), &[(RESULT, "01 R PIC X(4).\n"), (DO, "    MOVE \"abcd\" TO R.\n")]);
    // G, a second function.
    let and_g = |statement: &str| {
        let f = &F[..F.find(PROGRAM).unwrap()];
        let g = with(f, &[("FUNCTION-ID. F.", "FUNCTION-ID. G."), ("END FUNCTION F.", "END FUNCTION G.")]);
        let program = place(statement).replace("01 G.\n", "01 GR.\n").replace("REDEFINES G ", "REDEFINES GR ");
        program.replace(PROGRAM, &format!("{g}{PROGRAM}")).replace(REPOSITORY, "REPOSITORY.\n    FUNCTION F\n    FUNCTION G.\n")
    };
    // One which only computes stands beside all of these (MUF-446 to 449): here F changes its parameter.
    let changing = |id: &str, source: String| match id {
        "MUF-277" | "MUF-278" | "MUF-279" if source.contains(DO) => with(&source, &[(DO, "    ADD 1 TO P.\n    COMPUTE R = P.\n")]),
        "MUF-278" => with(&source, &[("    MOVE \"abcd\" TO R.\n", "    ADD 1 TO P.\n    MOVE \"abcd\" TO R.\n")]),
        _ => source,
    };
    let mut all = Vec::new();
    for (id, statement, told) in [
        ("MUF-129", "INITIALIZE Z REPLACING NUMERIC DATA BY F (X)", "not supported yet: the function F in INITIALIZE"),
        ("MUF-251", "IF Z = 1 AND T (F (1)) = 3 DISPLAY \"A\" END-IF", "not supported yet: the function F in a subscript; MOVE its result to an item in a statement before, and use the item"),
        ("MUF-251", "IF A = 1 AND T (F (1)) = 3 DISPLAY \"A\" END-IF", "not supported yet: the function F in a subscript"),
        ("MUF-251", "IF A = 1 AND A (F (X):2) = \"x\" DISPLAY \"A\" END-IF", "not supported yet: the function F in a reference modification"),
        ("MUF-129", "MOVE CORRESPONDING F (X) TO TS", "not supported yet: the function F in MOVE CORRESPONDING"),
        ("MUF-271", "MOVE 1 TO T (F (I))", "not supported yet: the function F in the subscript of a receiver; MOVE its result to an item in a statement before"),
        ("MUF-271", "MOVE \"1\" TO A (F (I):1)", "not supported yet: the function F in the reference modification of a receiver"),
        ("MUF-271", "ADD 1 TO T (F (I))", "not supported yet: the function F in the subscript of a receiver"),
        ("MUF-271", "MOVE X TO T (F (I))", "not supported yet: the function F in the subscript of a receiver"),
        ("MUF-277", "COMPUTE Z = F (1) + F (2)", "not supported yet: the functions F and F in one statement"),
        ("MUF-277", "COMPUTE Z = F (F (1))", "not supported yet: the function F in an argument of F"),
        ("MUF-277", "COMPUTE Z = FUNCTION MAX (F (1) 3)", "not supported yet: the function F in an argument of the intrinsic function MAX"),
        ("MUF-278", "COMPUTE Z = X + F (X)", "not supported yet: the function F can change the operand X beside it; MOVE its result to an item in a statement before"),
        ("MUF-278", "COMPUTE Z = Y + F (X)", "not supported yet: the function F can change the operand Y beside it"),
        ("MUF-278", "COMPUTE Z = T (J) + F (T (I))", "not supported yet: the function F can change the operand T (J) beside it"),
        ("MUF-279", "ADD F (X) TO X", "not supported yet: the function F can change the receiver X, which is an operand too"),
        ("MUF-279", "MULTIPLY F (X) BY X", "not supported yet: the function F can change the receiver X, which is an operand too"),
        ("MUF-279", "MOVE F (I) TO T (I)", "not supported yet: the function F can change I, which tells where the receiver T (I) is"),
        ("MUF-279", "COMPUTE T (I) = F (I)", "not supported yet: the function F can change I, which tells where the receiver T (I) is"),
        ("MUF-279", "MOVE F (I) TO A (I:1)", "not supported yet: the function F can change I, which tells where the receiver A (I:1) is"),
        ("MUF-283", "INSPECT A REPLACING ALL \"1\" BY F (X)", "not supported yet: the function F in INSPECT"),
        ("MUF-283", "SET IX TO F (X)", "not supported yet: the function F in SET"),
        ("MUF-283", "CALL \"S\" USING BY CONTENT F (X)", "not supported yet: the function F in CALL USING"),
        ("MUF-283", "PERFORM F (X) TIMES ADD 1 TO Z END-PERFORM", "not supported yet: the function F in PERFORM TIMES"),
        ("MUF-283", "PERFORM VARYING I FROM F (X) BY 1 UNTIL I > 3 ADD 1 TO Z END-PERFORM", "not supported yet: the function F in PERFORM VARYING FROM"),
        ("MUF-283", "PERFORM VARYING I FROM 1 BY F (X) UNTIL I > 3 ADD 1 TO Z END-PERFORM", "not supported yet: the function F in PERFORM VARYING FROM"),
        ("MUF-283", "PERFORM VARYING F (X) FROM 1 BY 1 UNTIL I > 3 ADD 1 TO Z END-PERFORM", "not supported yet: the function F in PERFORM VARYING FROM"),
        ("MUF-283", "GOBACK RETURNING F (X)", "not supported yet: the function F in GOBACK RETURNING"),
        ("MUF-283", "STOP RUN RETURNING F (X)", "not supported yet: the function F in STOP RUN RETURNING"),
        ("MUF-283", "COMPUTE Z = F (X) ON SIZE ERROR DISPLAY \"A\" END-COMPUTE", "not supported yet: the function F in a statement with ON SIZE ERROR"),
        ("MUF-283", "MOVE T (F (X)) TO Z", "not supported yet: the function F in a subscript"),
        ("MUF-283", "MOVE A (F (X):2) TO C", "not supported yet: the function F in a reference modification"),
    ] {
        let source = place(statement);
        let source = if statement.starts_with("SET IX") { with(&source, &[("OCCURS 5 VALUE 1.", "OCCURS 5 INDEXED BY IX.")]) } else { source };
        // A reference in an argument is refused whatever the functions do.
        let source = if told.contains("in an argument of") { source } else { changing(id, source) };
        all.push(case(id, source, Refused(told)));
    }
    for (id, statement, told) in [
        ("MUF-271", "STRING \"1\" DELIMITED BY SIZE INTO T (F (I))", "not supported yet: the function F in the subscript of a receiver"),
        ("MUF-283", "STRING F (X) DELIMITED BY SIZE INTO C", "not supported yet: the function F in STRING"),
        ("MUF-283", "UNSTRING F (X) DELIMITED BY \"b\" INTO C", "not supported yet: the function F in UNSTRING"),
        ("MUF-278", "DISPLAY X F (X)", "not supported yet: the function F can change the operand X beside it"),
        ("MUF-278", "DISPLAY G F (X)", "not supported yet: the function F can change the operand G beside it"),
        ("MUF-278", "DISPLAY F (I) (I:1)", "not supported yet: the function F can change the operand I beside it"),
    ] {
        let source = text(statement);
        // An item which STRING can have is no number.
        let source = if id == "MUF-271" { source.replace("05 T PIC 9(4) OCCURS 5 VALUE 1", "05 T PIC X(4) OCCURS 5").replace("PIC X(4).\nPROCEDURE", "PIC 9(4).\nPROCEDURE").replace("MOVE \"abcd\" TO R", "MOVE 1 TO R") } else { changing(id, source) };
        all.push(case(id, source, Refused(told)));
    }
    for (statement, told) in [
        ("COMPUTE Z = F (X + G (1))", "not supported yet: the function G in an argument of F"),
        ("COMPUTE Z = F (T (G (1)))", "not supported yet: the function G in a subscript"),
    ] {
        all.push(case("MUF-277", and_g(statement), Refused(told)));
    }
    // SEARCH ALL needs an index and a key; a reference in its WHEN is refused as not yet.
    let search_all = with(&place("SEARCH ALL T WHEN T (IX) = F (X) DISPLAY \"A\" END-SEARCH"), &[("OCCURS 5 VALUE 1.", "OCCURS 5 ASCENDING KEY IS T INDEXED BY IX.")]);
    all.push(case("MUF-119", search_all, Refused("not supported yet: the function F in SEARCH ALL, as the number of its tests is not told; MOVE its result to an item in a statement before, and use the item")));
    let redefined = with(&place("MOVE F (J2) TO T (I)"), &[("01 J PIC 9(4) VALUE 1.\n", "01 J2 REDEFINES I PIC 9(4).\n")]);
    all.push(case("MUF-279", changing("MUF-279", redefined), Refused("not supported yet: the function F can change I, which tells where the receiver T (I) is")));
    let linkage = with(&place("COMPUTE Z = L + F (X)"), &[("01 C PIC X(9).\n", "01 C PIC X(9).\nLINKAGE SECTION.\n01 L PIC 9(4).\n"), ("PROCEDURE DIVISION.\nM-BEGIN", "PROCEDURE DIVISION USING L.\nM-BEGIN")]);
    all.push(case("MUF-278", changing("MUF-278", linkage), Refused("not supported yet: the function F can change the operand L beside it")));
    // WRITE, REWRITE and RELEASE FROM.
    for (verb, kind) in [("WRITE", "FD"), ("REWRITE", "FD"), ("RELEASE", "SD")] {
        let file = with(
            &place(&format!("{verb} REC FROM F (X)")),
            &[("    FUNCTION F.\nDATA DIVISION.\n", &format!("    FUNCTION F.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n    SELECT FL ASSIGN TO \"f.dat\".\nDATA DIVISION.\nFILE SECTION.\n{kind} FL.\n01 REC PIC 9(4).\n"))],
        );
        let told = match verb {
            "WRITE" => "not supported yet: the function F in WRITE FROM",
            "REWRITE" => "not supported yet: the function F in REWRITE FROM",
            _ => "not supported yet: the function F in RELEASE FROM",
        };
        all.push(case("MUF-283", file, Refused(told)));
    }
    // The unit of the reference.
    let declaratives = with(
        &place("STOP RUN"),
        &[
            ("    FUNCTION F.\nDATA DIVISION.\n", "    FUNCTION F.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n    SELECT FL ASSIGN TO \"f.dat\".\nDATA DIVISION.\nFILE SECTION.\nFD FL.\n01 REC PIC X(4).\n"),
            ("PROCEDURE DIVISION.\nM-BEGIN.\n", "PROCEDURE DIVISION.\nDECLARATIVES.\nD1 SECTION.\n    USE AFTER ERROR PROCEDURE ON FL.\nD2.\n    MOVE F (X) TO Z.\nEND DECLARATIVES.\nM1 SECTION.\nM-BEGIN.\n"),
        ],
    );
    all.push(case("MUF-284", declaratives, Refused("not supported yet: the function F in DECLARATIVES")));
    let sorted = with(
        &place("SORT FL ON ASCENDING KEY REC INPUT PROCEDURE IS IN1 GIVING FO"),
        &[
            ("    FUNCTION F.\nDATA DIVISION.\n", "    FUNCTION F.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n    SELECT FL ASSIGN TO \"s.dat\".\n    SELECT FO ASSIGN TO \"o.dat\".\nDATA DIVISION.\nFILE SECTION.\nSD FL.\n01 REC PIC 9(4).\nFD FO.\n01 RO PIC 9(4).\n"),
            ("    STOP RUN.\nEND PROGRAM M.", "    STOP RUN.\nIN1.\n    MOVE F (X) TO Z.\n    MOVE Z TO REC.\n    RELEASE REC.\nEND PROGRAM M."),
        ],
    );
    all.push(case("MUF-284", sorted, Refused("not supported yet: the function F in a program with SORT")));
    all_hold("places", all);
}

/// What can go beyond a parameter and a returning item: HRLHLHEXAM04, HRCDRHCDIR6Q, HRCDRHCDIR1H, HRCDRHCDIR1I, HRCDRHCDIR6S,
/// HRLHLHDPF602, rxe1765796229471; rows 290, 291, 292, 299, 300, 302, 466-472.
#[test]
fn beyond_a_parameter() {
    let muf278 = "not supported yet: the function F can change the operand B beside it; MOVE its result to an item in a statement before, and use the item";
    let muf279 = "not supported yet: the function F can change I, which tells where the receiver T (I) is; MOVE its result to an item in a statement before, and use the item";
    let ws = NO_DATA;
    let free = "$SET NOBOUND NOBOUNDOPT\n";
    let g = "01 G.\n   05 A PIC X VALUE \"a\".\n   05 B PIC 9 VALUE 2.\n01 N PIC 9 VALUE 1.\n01 I PIC 9 VALUE 1.\n01 TS.\n   05 T PIC 9(4) OCCURS 3 VALUE 1.\n01 Z PIC 9(4) VALUE 0.\n";
    let gi = "01 G.\n   05 A PIC X VALUE \"a\".\n   05 I PIC 9 VALUE 1.\n01 TS.\n   05 T PIC 9(4) OCCURS 3 VALUE 1.\n01 N PIC 9 VALUE 2.\n01 Z PIC 9(4) VALUE 0.\n";
    let gx = "01 G.\n   05 A PIC X VALUE \"a\".\n   05 B PIC 9 VALUE 2.\n01 Z PIC 9(4) VALUE 0.\n";
    let p = "    MOVE \"z9\" TO P (1:N).\n    MOVE 1 TO R.\n";
    let part = |body: &str, items: &str, statements: &str| made("F", "", ws, "01 P PIC X.\n01 N PIC 9.\n", NUM, "USING P N RETURNING R", body, items, statements, "");
    let mut all = vec![
        // MUF-290 and 466(a): a part of a parameter, the level 01 record it reaches, and what is left out of it.
        case("MUF-290", part(p, g, "    COMPUTE Z = B + F (A N).\n    DISPLAY Z A B.\n"), Refused(muf278)),
        case("MUF-290", part(p, gi, "    MOVE F (A N) TO T (I).\n    DISPLAY Z.\n"), Refused(muf279)),
        case("MUF-290", part(p, g, "    MOVE F (A N) TO Z.\n    DISPLAY Z A B.\n    MOVE 2 TO N.\n    MOVE F (A N) TO Z.\n    DISPLAY Z A B.\n"), Runs("0001z2\n0001z9")),
        case("MUF-290", part("    MOVE \"z\" TO P (1:2).\n    MOVE 1 TO R.\n", g, "    COMPUTE Z = B + F (A N).\n    DISPLAY Z A B.\n"), Refused(muf278)),
        case("MUF-290", part("    DISPLAY P (1:N).\n    MOVE 1 TO R.\n", g, "    COMPUTE Z = B + F (A N).\n    DISPLAY Z A B.\n"), Refused(muf278)),
        // MUF-291 and 292: the neighbour beside the part is refused before the run.
        case("MUF-291", made("F", "", ws, "01 P PIC X.\n01 N PIC 9.\n", NUM, "USING P N RETURNING R", "    MOVE \"z9\" TO P (1:N).\n    MOVE 5 TO R.\n", "01 R.\n   02 A PIC X.\n   02 B PIC 9 VALUE 1.\n01 N PIC 9 VALUE 2.\n01 Z PIC 9(4) VALUE 0.\n", "    COMPUTE Z = B + F (A N).\n    DISPLAY Z.\n", ""), Refused(muf278)),
        case("MUF-292", part(p, gi, "    MOVE F (A N) TO T (I).\n    DISPLAY Z.\n"), Refused(muf279)),
        case("MUF-290", made("F", "", ws, "01 P PIC X(3).\n", NUM, "USING P RETURNING R", "    DISPLAY P (1:1).\n    MOVE 1 TO R.\n", "01 X PIC X(3) VALUE \"abc\".\n01 Z PIC 9(4) VALUE 0.\n", "    MOVE F (X) TO Z.\n    DISPLAY Z.\n", ""), Runs("a\n0001")),
        case("MUF-290", made("F", "", ws, "01 P PIC X(3).\n", NUM, "USING P RETURNING R", "    DISPLAY P (2:).\n    MOVE 1 TO R.\n", "01 X PIC X(3) VALUE \"abc\".\n01 Z PIC 9(4) VALUE 0.\n", "    MOVE F (X) TO Z.\n    DISPLAY Z.\n", ""), Runs("bc\n0001")),
        // MUF-296: a same-size redefinition uses the storage of the argument.
        case("MUF-296", with(F, &[(PARAMETER, "01 A PIC X(4).\n01 V REDEFINES A.\n   05 V1 PIC XX.\n   05 V2 PIC XX.\n"), (HEADER, "USING A RETURNING R"), (DO, "    DISPLAY V1 \" \" V2.\n    MOVE \"yy\" TO V2.\n    MOVE 1 TO R.\n"), ("01 X PIC 9(4) VALUE 5.\n", "01 X PIC X(4) VALUE \"abcd\".\n"), ("DISPLAY Z", "DISPLAY X")]), Runs("ab cd\nabyy")),
        // MUF-297: SSRANGE"2" checks the part against the parameter, which therefore leaves nothing.
        case("MUF-297", format!("$SET SSRANGE\"2\"\n{}", part(p, g, "    PERFORM 2 TIMES\n        COMPUTE Z = B + F (A N)\n        DISPLAY Z A B\n        ADD 1 TO N\n    END-PERFORM.\n")), Stops("0003z2", "P(1:2) is not within its 1 characters")),
    ];
    // MUF-290, 466(i): numbers written as a constant, in parentheses or with +: inside P, so nothing leaves.
    let f78 = "WORKING-STORAGE SECTION.\n78 ONE VALUE 1.\n01 W PIC 9(4) VALUE 0.\n";
    let g78 = "01 G.\n   05 A PIC X(3) VALUE \"abc\".\n   05 B PIC 9 VALUE 7.\n01 Z PIC 9(4) VALUE 0.\n";
    for (n, bound) in ["1:ONE", "1:(1)", "1:+1", "ONE:1", "(1):1", "+1:1"].into_iter().enumerate() {
        let body = format!("    MOVE \"z\" TO P ({bound}).\n    MOVE 1 TO R.\n");
        let id = if n < 3 { "MUF-290" } else { "MUF-466" };
        all.push(case(id, made("F", "", f78, "01 P PIC X(3).\n", NUM, "USING P RETURNING R", &body, g78, "    COMPUTE Z = B + F (A).\n    DISPLAY Z A B.\n", ""), Runs("0008zbc7")));
    }
    // MUF-299, 300, 466(b), 472: a longer redefinition V REDEFINES P PIC XX, used and unused.
    let long = "01 P PIC X.\n01 V REDEFINES P PIC XX.\n";
    let long_body = "    MOVE \"z9\" TO V.\n    MOVE 1 TO R.\n";
    let long_f = |body: &str, items: &str, statements: &str| made("F", "", ws, long, NUM, "USING P RETURNING R", body, items, statements, "");
    all.extend([
        case("MUF-299", long_f(long_body, &g, "    COMPUTE Z = B + F (A).\n    DISPLAY Z A B.\n"), Refused(muf278)),
        case("MUF-300", long_f(long_body, &g, "    COMPUTE Z = B + F (A).\n    DISPLAY Z A B.\n"), Refused(muf278)),
        case("MUF-472", long_f(long_body, &gx, "    MOVE F (A) TO Z.\n    DISPLAY Z A B.\n"), Runs("0001z9")),
        // A redefinition which nothing uses leaves nothing: B beside runs.
        case("MUF-466", long_f("    MOVE 1 TO R.\n", &gx, "    COMPUTE Z = B + F (A).\n    DISPLAY Z A B.\n"), Runs("0003a2")),
        // A longer redefinition of a group which is no parameter (in WORKING-STORAGE), on a parameter which is not used: runs.
        case("MUF-472", made("F", "", &format!("{ws}01 A.\n   05 A1 PIC X(2).\n01 V REDEFINES A PIC X(4).\n"), "01 P PIC X(2).\n", NUM, "USING P RETURNING R", "    MOVE \"1234\" TO V.\n    MOVE 1 TO R.\n", "01 G.\n   05 A PIC X(2) VALUE \"ab\".\n   05 B PIC 9 VALUE 2.\n01 Z PIC 9(4) VALUE 0.\n", "    COMPUTE Z = B + F (A).\n    DISPLAY Z A.\n", ""), Runs("0003ab")),
    ]);
    // MUF-299, 300, 466(c), 472: a table on the parameter with free subscripts, and the look-alikes.
    let tab = "01 P PIC X(3).\n01 V REDEFINES P.\n   05 C PIC X OCCURS 3.\n01 I PIC 9.\n";
    let gt = "01 G.\n   05 A PIC X(3) VALUE \"abc\".\n   05 B PIC 9 VALUE 2.\n01 N PIC 9 VALUE 1.\n01 Z PIC 9(4) VALUE 0.\n";
    let tab_f = |sets: &str, body: &str, items: &str, statements: &str| made("F", sets, ws, tab, NUM, "USING P I RETURNING R", body, items, statements, "");
    all.extend([
        case("MUF-299", tab_f(free, "    MOVE \"z\" TO C (I).\n    MOVE 1 TO R.\n", &gt, "    COMPUTE Z = B + F (A N).\n    DISPLAY Z A B.\n"), Refused(muf278)),
        case("MUF-300", tab_f(free, "    MOVE \"z\" TO C (I).\n    MOVE 1 TO R.\n", &gt, "    COMPUTE Z = B + F (A N).\n    DISPLAY Z A B.\n"), Refused(muf278)),
        case("MUF-472", tab_f(free, "    MOVE \"z\" TO C (I).\n    MOVE 1 TO R.\n", &gt, "    MOVE F (A N) TO Z.\n    DISPLAY Z A B.\n    MOVE 2 TO N.\n    MOVE F (A N) TO Z.\n    DISPLAY Z A B.\n    MOVE 4 TO N.\n    MOVE F (A N) TO Z.\n    DISPLAY Z A B.\n"), Runs("0001zbc2\n0001zzc2\n0001zzcz")),
        // BOUND (no directive): C (I) is checked and leaves nothing; the literal and the constants are numbers.
        case("MUF-472", tab_f("", "    MOVE \"z\" TO C (I).\n    MOVE 1 TO R.\n", &gt, "    MOVE F (A N) TO Z.\n    DISPLAY Z A B.\n    MOVE 2 TO N.\n    MOVE F (A N) TO Z.\n    DISPLAY Z A B.\n"), Runs("0001zbc2\n0001zzc2")),
        case("MUF-299", tab_f(free, "    MOVE \"z\" TO C (1).\n    MOVE 1 TO R.\n", &gt, "    COMPUTE Z = B + F (A N).\n    DISPLAY Z A B.\n    MOVE 2 TO N.\n    COMPUTE Z = B + F (A N).\n    DISPLAY Z A B.\n    MOVE 4 TO N.\n    COMPUTE Z = B + F (A N).\n    DISPLAY Z A B.\n"), Runs("0003zbc2\n0003zbc2\n0003zbc2")),
        case("MUF-472", tab_f(free, "    MOVE \"z\" TO C (1).\n    MOVE 1 TO R.\n", &gt, "    MOVE F (A N) TO Z.\n    DISPLAY Z A B.\n"), Runs("0001zbc2")),
    ]);
    let k_const = "01 P PIC X(3).\n01 V REDEFINES P.\n   05 C PIC X OCCURS 3.\n01 I PIC 9.\n01 K CONSTANT 1.\n";
    let with78 = "WORKING-STORAGE SECTION.\n78 ONE VALUE 1.\n01 W PIC 9(4) VALUE 0.\n";
    all.extend([
        case("MUF-466", made("F", free, ws, k_const, NUM, "USING P I RETURNING R", "    MOVE \"z\" TO C (K).\n    MOVE 1 TO R.\n", &gt, "    COMPUTE Z = B + F (A N).\n    DISPLAY Z A B.\n    MOVE 2 TO N.\n    COMPUTE Z = B + F (A N).\n    DISPLAY Z A B.\n    MOVE 4 TO N.\n    COMPUTE Z = B + F (A N).\n    DISPLAY Z A B.\n", ""), Runs("0003zbc2\n0003zbc2\n0003zbc2")),
        case("MUF-472", made("F", free, ws, k_const, NUM, "USING P I RETURNING R", "    MOVE \"z\" TO C (K).\n    MOVE 1 TO R.\n", &gt, "    MOVE F (A N) TO Z.\n    DISPLAY Z A B.\n", ""), Runs("0001zbc2")),
        case("MUF-466", made("F", free, with78, "01 P PIC X(3).\n01 V REDEFINES P.\n   05 C PIC X OCCURS 3.\n01 I PIC 9.\n", NUM, "USING P I RETURNING R", "    MOVE \"z\" TO C (ONE).\n    MOVE 1 TO R.\n", &gt, "    COMPUTE Z = B + F (A N).\n    DISPLAY Z A B.\n", ""), Runs("0003zbc2")),
        case("MUF-472", made("F", free, with78, "01 P PIC X(3).\n01 V REDEFINES P.\n   05 C PIC X OCCURS 3.\n01 I PIC 9.\n", NUM, "USING P I RETURNING R", "    MOVE \"z\" TO C (ONE).\n    MOVE 1 TO R.\n", &gt, "    MOVE F (A N) TO Z.\n    DISPLAY Z A B.\n", ""), Runs("0001zbc2")),
    ]);
    // MUF-299: a subscript which is not checked is still refused beside a reference and as an argument.
    let beside = |statement: &str| {
        format!("{free}{}", uses("01 X PIC 9(4) VALUE 5.\n01 TS.\n   05 T PIC 9(4) OCCURS 3 VALUE 1.\n01 I PIC 9 VALUE 1.\n01 Z PIC 9(4) VALUE 0.\n", &format!("    {statement}.\n    DISPLAY Z.\n")))
    };
    let not_checked = "not supported yet: the function F beside T (I), whose subscript is not checked with NOBOUNDOPT; give BOUND";
    all.extend([
        case("MUF-299", beside("MOVE F (T (I)) TO Z"), Refused(not_checked)),
        case("MUF-299", beside("COMPUTE Z = F (X) + T (I)"), Refused(not_checked)),
        case("MUF-299", beside("COMPUTE Z = F (X) + T (1)"), Runs("0007")),
        case("MUF-299", with(&beside("COMPUTE Z = F (X) + T (I)"), &[(free, "")]), Runs("0007")),
    ]);
    // MUF-303: C (I) with BOUND runs for 1 and 2, and stops at 4 (at VC 2.3 U2 and at 12.0).
    let table = |sets: &str| {
        let source = with(
            F,
            &[
                (PARAMETER, "01 P PIC X(3).\n01 V REDEFINES P.\n   05 C PIC X OCCURS 3.\n01 I PIC 9.\n"),
                (HEADER, "USING P I RETURNING R"),
                (DO, "    MOVE \"z\" TO C (I).\n    MOVE 1 TO R.\n"),
                (ITEMS, "01 G.\n   05 A PIC X(3) VALUE \"abc\".\n   05 B PIC 9 VALUE 2.\n01 N PIC 9 VALUE 1.\n01 Z PIC 9(4) VALUE 0.\n"),
                (USE, "    COMPUTE Z = B + F (A N).\n    DISPLAY Z A B.\n    MOVE 2 TO N.\n    COMPUTE Z = B + F (A N).\n    DISPLAY Z A B.\n    MOVE 4 TO N.\n    COMPUTE Z = B + F (A N).\n    DISPLAY Z A B.\n"),
            ],
        );
        format!("{sets}{source}")
    };
    all.extend(at_both("MUF-303", table(""), || Stops("0003zbc2\n0003zzc2", "a subscript of C is 4, and has to be from 1 to 3")));
    // MUF-302: the part is taken at every release before 3.0, where SSRANGE"2" is not there.
    let early = part(p, g, "    COMPUTE Z = B + F (A N).\n    DISPLAY Z A B.\n");
    all.extend(at_both("MUF-302", early.clone(), || Refused(muf278)));
    all.push(Case { dialect: "MF:VC-2.1", ..case("MUF-302", early.clone(), Refused(muf278)) });
    // MUF-466(d): the parameter REDEFINES an item which is no parameter: the owner is the parameter, not the head.
    let d_ws = ws;
    let d_part = |linkage: &str, items: &str, statements: &str| made("F", "", d_ws, linkage, NUM, "USING P N RETURNING R", p, items, statements, "");
    all.extend([
        case("MUF-466", d_part("01 A PIC X.\n01 P REDEFINES A PIC X.\n01 N PIC 9.\n", &g, "    COMPUTE Z = B + F (A N).\n    DISPLAY Z A B.\n"), Refused(muf278)),
        case("MUF-466", d_part("01 A PIC X.\n01 P REDEFINES A PIC X.\n01 N PIC 9.\n", &g, "    MOVE F (A N) TO Z.\n    DISPLAY Z A B.\n    MOVE 2 TO N.\n    MOVE F (A N) TO Z.\n    DISPLAY Z A B.\n"), Runs("0001z2\n0001z9")),
        case("MUF-466", made("F", "", ws, "01 A PIC X.\n01 P REDEFINES A PIC X.\n01 V REDEFINES P PIC XX.\n", NUM, "USING P RETURNING R", long_body, &g, "    COMPUTE Z = B + F (A).\n    DISPLAY Z A B.\n", ""), Refused(muf278)),
        case("MUF-466", made("F", "", ws, "01 A PIC X.\n01 P REDEFINES A PIC X.\n01 V REDEFINES P PIC XX.\n", NUM, "USING P RETURNING R", long_body, &gx, "    MOVE F (A) TO Z.\n    DISPLAY Z A B.\n", ""), Runs("0001z9")),
        case("MUF-466", made("F", free, ws, "01 A PIC X(3).\n01 P REDEFINES A PIC X(3).\n01 V REDEFINES P.\n   05 C PIC X OCCURS 3.\n01 I PIC 9.\n", NUM, "USING P I RETURNING R", "    MOVE \"z\" TO C (I).\n    MOVE 1 TO R.\n", &gt, "    COMPUTE Z = B + F (A N).\n    DISPLAY Z A B.\n", ""), Refused(muf278)),
        case("MUF-466", made("F", free, ws, "01 A PIC X(3).\n01 P REDEFINES A PIC X(3).\n01 V REDEFINES P.\n   05 C PIC X OCCURS 3.\n01 I PIC 9.\n", NUM, "USING P I RETURNING R", "    MOVE \"z\" TO C (I).\n    MOVE 1 TO R.\n", &gt, "    MOVE F (A N) TO Z.\n    DISPLAY Z A B.\n    MOVE 2 TO N.\n    MOVE F (A N) TO Z.\n    DISPLAY Z A B.\n    MOVE 4 TO N.\n    MOVE F (A N) TO Z.\n    DISPLAY Z A B.\n", ""), Runs("0001zbc2\n0001zzc2\n0001zzcz")),
    ]);
    // MUF-466(d): a group around A, a REDEFINES over it, the byte of a longer 01 redefinition, another record, an outer program,
    // and only the parameter which leaves is widened.
    let g_gx = "01 G.\n   05 A PIC X VALUE \"a\".\n   05 B PIC 9 VALUE 2.\n01 GX REDEFINES G PIC X(3).\n01 H PIC 9 VALUE 5.\n01 N PIC 9 VALUE 1.\n01 Z PIC X(4) VALUE SPACES.\n";
    let text_f = made("F", "", ws, "01 P PIC X.\n01 N PIC 9.\n", "01 R PIC X(4).\n", "USING P N RETURNING R", "    MOVE \"z9\" TO P (1:N).\n    MOVE \"0001\" TO R.\n", g_gx, "    DISPLAY G F (A N).\n", "");
    let text_gx = made("F", "", ws, "01 P PIC X.\n01 N PIC 9.\n", "01 R PIC X(4).\n", "USING P N RETURNING R", "    MOVE \"z9\" TO P (1:N).\n    MOVE \"0001\" TO R.\n", g_gx, "    DISPLAY GX F (A N).\n", "");
    let text_byte = made("F", "", ws, "01 P PIC X.\n01 N PIC 9.\n", "01 R PIC X(4).\n", "USING P N RETURNING R", "    MOVE \"z9\" TO P (1:N).\n    MOVE \"0001\" TO R.\n", g_gx, "    DISPLAY GX (2:1) F (A N).\n", "");
    let text_h = made("F", "", ws, "01 P PIC X.\n01 N PIC 9.\n", "01 R PIC X(4).\n", "USING P N RETURNING R", "    MOVE \"z9\" TO P (1:N).\n    MOVE \"0001\" TO R.\n", g_gx, "    DISPLAY H F (A N).\n", "");
    let text_z = {
        let g_z = "01 G.\n   05 A PIC X VALUE \"a\".\n   05 B PIC 9 VALUE 2.\n01 H.\n   05 X2 PIC 9(4) VALUE 3.\n   05 W PIC 9(4) VALUE 4.\n01 N PIC 9 VALUE 2.\n01 Z PIC 9(4) VALUE 0.\n";
        made("F", "", ws, "01 P PIC X.\n01 Q PIC 9(4).\n01 N PIC 9.\n", NUM, "USING P Q N RETURNING R", "    MOVE \"z9\" TO P (1:N).\n    MOVE 1 TO R.\n", g_z, "    COMPUTE Z = W + F (A X2 N).\n    DISPLAY Z W.\n    DISPLAY A B.\n", "")
    };
    all.extend([
        case("MUF-466", text_f, Refused("not supported yet: the function F can change the operand G beside it; MOVE its result to an item in a statement before, and use the item")),
        case("MUF-466", text_gx, Refused("not supported yet: the function F can change the operand GX beside it; MOVE its result to an item in a statement before, and use the item")),
        case("MUF-466", text_byte, Refused("not supported yet: the function F can change the operand GX (2:1) beside it; MOVE its result to an item in a statement before, and use the item")),
        case("MUF-466", text_h, Runs("50001")),
        case("MUF-466", text_z, Runs("00050004\nz9")),
    ]);
    // MUF-466(d): an item of an outer program is not reached by the widened record of a contained program.
    let f_text = format!("IDENTIFICATION DIVISION.\nFUNCTION-ID. F.\nDATA DIVISION.\n{ws}LINKAGE SECTION.\n01 P PIC X.\n01 N PIC 9.\n01 R PIC X(4).\nPROCEDURE DIVISION USING P N RETURNING R.\nF-BEGIN.\n    MOVE \"z9\" TO P (1:N).\n    MOVE \"0001\" TO R.\n    GOBACK.\nEND FUNCTION F.\n");
    let text_ox = format!("{f_text}IDENTIFICATION DIVISION.\nPROGRAM-ID. OUTER.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 OX PIC X VALUE \"o\" GLOBAL.\n01 Z PIC X(4) VALUE SPACES.\nPROCEDURE DIVISION.\nO-BEGIN.\n    CALL \"INNER\".\n    DISPLAY OX.\n    STOP RUN.\nIDENTIFICATION DIVISION.\nPROGRAM-ID. INNER.\nENVIRONMENT DIVISION.\nCONFIGURATION SECTION.\nREPOSITORY.\n    FUNCTION F.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 G1.\n   05 A1 PIC X VALUE \"a\".\n   05 B1 PIC 9 VALUE 2.\n01 N PIC 9 VALUE 1.\nPROCEDURE DIVISION.\nI-BEGIN.\n    DISPLAY OX F (A1 N).\n    GOBACK.\nEND PROGRAM INNER.\nEND PROGRAM OUTER.\n");
    all.push(case("MUF-466", text_ox, Runs("o0001\no")));
    // MUF-466(e): SSRANGE"2" checks the part against the item itself.
    let ss = "$SET SSRANGE\"2\"\n";
    let g2 = "01 G.\n   05 A PIC X(2) VALUE \"ab\".\n   05 B PIC 9 VALUE 2.\n01 Z PIC 9(4) VALUE 0.\n";
    let g2n = "01 G.\n   05 A PIC X(2) VALUE \"ab\".\n   05 B PIC 9 VALUE 2.\n01 N PIC 9 VALUE 2.\n01 Z PIC 9(4) VALUE 0.\n";
    let x2_3 = "01 A PIC X(2) VALUE \"ab\".\n01 N PIC 9 VALUE 3.\n01 Z PIC 9(4) VALUE 0.\n";
    let x2_5 = "01 A PIC X(2) VALUE \"ab\".\n01 N PIC 9 VALUE 5.\n01 Z PIC 9(4) VALUE 0.\n";
    let ss2 = "01 P PIC X(2).\n01 V REDEFINES P PIC X(4).\n";
    let ss2n = "01 P PIC X(2).\n01 V REDEFINES P PIC X(4).\n01 N PIC 9.\n";
    all.extend([
        case("MUF-466", made("F", ss, ws, ss2, NUM, "USING P RETURNING R", "    MOVE \"z\" TO V (1:2).\n    MOVE 1 TO R.\n", &g2, "    COMPUTE Z = B + F (A).\n    DISPLAY Z A \"|\".\n", ""), Runs("0003z |")),
        case("MUF-466", made("F", ss, ws, ss2, NUM, "USING P RETURNING R", "    MOVE \"z\" TO V (1:2).\n    MOVE 1 TO R.\n", &g2, "    MOVE F (A) TO Z.\n    DISPLAY Z A \"|\".\n", ""), Runs("0001z |")),
        case("MUF-466", made("F", ss, ws, ss2n, NUM, "USING P N RETURNING R", "    MOVE \"z\" TO V (1:N).\n    MOVE 1 TO R.\n", &g2n, "    COMPUTE Z = B + F (A N).\n    DISPLAY Z A \"|\".\n", ""), Refused(muf278)),
        case("MUF-466", made("F", ss, ws, ss2n, NUM, "USING P N RETURNING R", "    MOVE \"z\" TO V (1:N).\n    MOVE 1 TO R.\n", &g2n, "    MOVE F (A N) TO Z.\n    DISPLAY Z A \"|\".\n", ""), Runs("0001z |")),
        case("MUF-466", made("F", ss, ws, ss2n, NUM, "USING P N RETURNING R", "    MOVE \"z\" TO V (1:N).\n    MOVE 1 TO R.\n", &x2_3, "    MOVE F (A N) TO Z.\n    DISPLAY Z A \"|\".\n", ""), Stops("", "V goes up to byte 3, but the program was called with something of 2 bytes")),
        case("MUF-466", made("F", ss, ws, ss2n, NUM, "USING P N RETURNING R", "    MOVE \"z\" TO V (1:N).\n    MOVE 1 TO R.\n", &x2_5, "    MOVE F (A N) TO Z.\n    DISPLAY Z A \"|\".\n", ""), Stops("", "V(1:5) is not within its 4 characters")),
    ]);
    let g4n = "01 G.\n   05 A PIC X(4) VALUE \"abcd\".\n   05 B PIC 9 VALUE 2.\n01 N PIC 9 VALUE 2.\n01 Z PIC 9(4) VALUE 0.\n";
    let ss_same = "01 P PIC X(4).\n01 V REDEFINES P PIC X(4).\n01 N PIC 9.\n";
    all.extend([
        case("MUF-466", made("F", ss, ws, ss_same, NUM, "USING P N RETURNING R", "    MOVE \"z\" TO V (1:N).\n    MOVE 1 TO R.\n", &g4n, "    COMPUTE Z = B + F (A N).\n    DISPLAY Z A.\n", ""), Runs("0003z cd")),
        case("MUF-466", made("F", ss, ws, ss_same, NUM, "USING P N RETURNING R", "    MOVE \"z\" TO V (1:N).\n    MOVE 1 TO R.\n", &g4n, "    MOVE F (A N) TO Z.\n    DISPLAY Z A.\n", ""), Runs("0001z cd")),
    ]);
    // MUF-466(f): a longer redefinition beyond P, with SSRANGE"2".
    let g4 = "01 G.\n   05 A PIC X(4) VALUE \"abcd\".\n   05 B PIC 9 VALUE 2.\n01 Z PIC 9(4) VALUE 0.\n";
    let g4n5 = "01 G.\n   05 A PIC X(4) VALUE \"abcd\".\n   05 B PIC 9 VALUE 2.\n01 N PIC 9 VALUE 5.\n01 Z PIC 9(4) VALUE 0.\n";
    let a4 = "01 A PIC X(4) VALUE \"abcd\".\n01 Z PIC 9(4) VALUE 0.\n";
    let a4n5 = "01 A PIC X(4) VALUE \"abcd\".\n01 N PIC 9 VALUE 5.\n01 Z PIC 9(4) VALUE 0.\n";
    let ss4 = "01 P PIC X(4).\n01 V REDEFINES P PIC X(6).\n";
    let ss4n = "01 P PIC X(4).\n01 V REDEFINES P PIC X(6).\n01 N PIC 9.\n";
    all.extend([
        case("MUF-466", made("F", ss, ws, ss4, NUM, "USING P RETURNING R", "    MOVE \"z\" TO V (1:5).\n    MOVE 1 TO R.\n", &g4, "    COMPUTE Z = B + F (A).\n    DISPLAY Z A.\n", ""), Refused(muf278)),
        case("MUF-466", made("F", ss, ws, ss4, NUM, "USING P RETURNING R", "    MOVE \"z\" TO V (1:5).\n    MOVE 1 TO R.\n", &a4, "    MOVE F (A) TO Z.\n    DISPLAY Z A.\n", ""), Stops("", "V goes up to byte 5, but the program was called with something of 4 bytes")),
        case("MUF-466", made("F", ss, ws, ss4n, NUM, "USING P N RETURNING R", "    MOVE \"z\" TO V (1:N).\n    MOVE 1 TO R.\n", &g4n5, "    COMPUTE Z = B + F (A N).\n    DISPLAY Z A.\n", ""), Refused(muf278)),
        case("MUF-466", made("F", ss, ws, ss4n, NUM, "USING P N RETURNING R", "    MOVE \"z\" TO V (1:N).\n    MOVE 1 TO R.\n", &a4n5, "    MOVE F (A N) TO Z.\n    DISPLAY Z A.\n", ""), Stops("", "V goes up to byte 5, but the program was called with something of 4 bytes")),
        case("MUF-466", made("F", ss, ws, ss4n, NUM, "USING P N RETURNING R", "    MOVE \"z\" TO V (1:N).\n    MOVE 1 TO R.\n", &a4n5, "    MOVE 7 TO N.\n    MOVE F (A N) TO Z.\n    DISPLAY Z A.\n", ""), Stops("", "V(1:7) is not within its 6 characters")),
        case("MUF-466", made("F", ss, ws, ss4, NUM, "USING P RETURNING R", "    MOVE \"z\" TO V (2:).\n    MOVE 1 TO R.\n", &g4, "    COMPUTE Z = B + F (A).\n    DISPLAY Z A.\n", ""), Refused(muf278)),
        case("MUF-466", made("F", ss, ws, ss4, NUM, "USING P RETURNING R", "    MOVE \"z\" TO V (2:).\n    MOVE 1 TO R.\n", &a4, "    MOVE F (A) TO Z.\n    DISPLAY Z A.\n", ""), Stops("", "V goes up to byte 6, but the program was called with something of 4 bytes")),
    ]);
    // MUF-466(g): OCCURS DEPENDING ON before the item: the base is that at the greatest counts.
    let odo = |p: &str| format!("01 P PIC X({p}).\n01 V REDEFINES P.\n   05 K PIC 9.\n   05 A OCCURS 1 TO 2 DEPENDING ON K.\n      10 C PIC X.\n   05 T OCCURS 3.\n      10 D PIC X.\n");
    let gx6 = "01 G.\n   05 A PIC X(6) VALUE \"2bcdef\".\n   05 B PIC 9 VALUE 2.\n01 Z PIC 9(4) VALUE 0.\n";
    let gx5 = "01 G.\n   05 A PIC X(5) VALUE \"2bcde\".\n   05 B PIC 9 VALUE 2.\n01 Z PIC 9(4) VALUE 0.\n";
    let a6o = "01 A PIC X(6) VALUE \"2bcdef\".\n01 Z PIC 9(4) VALUE 0.\n";
    let a5o = "01 A PIC X(5) VALUE \"2bcde\".\n01 Z PIC 9(4) VALUE 0.\n";
    all.extend([
        case("MUF-466", made("F", "", ws, &odo("6"), NUM, "USING P RETURNING R", "    MOVE \"z\" TO D (3) (1:2).\n    MOVE 1 TO R.\n", &gx6, "    COMPUTE Z = B + F (A).\n    DISPLAY Z A B.\n", ""), Refused(muf278)),
        case("MUF-466", made("F", "", ws, &odo("6"), NUM, "USING P RETURNING R", "    MOVE \"z\" TO D (3) (1:2).\n    MOVE 1 TO R.\n", &a6o, "    MOVE F (A) TO Z.\n", ""), Stops("", "D goes up to byte 7, but the program was called with something of 6 bytes")),
        case("MUF-466", made("F", "", ws, &odo("5"), NUM, "USING P RETURNING R", "    MOVE \"z\" TO D (3).\n    MOVE 1 TO R.\n", &gx5, "    COMPUTE Z = B + F (A).\n    DISPLAY Z A B.\n", ""), Refused(muf278)),
        case("MUF-466", made("F", "", ws, &odo("5"), NUM, "USING P RETURNING R", "    MOVE \"z\" TO D (3).\n    MOVE 1 TO R.\n", &a5o, "    MOVE F (A) TO Z.\n", ""), Stops("", "D goes up to byte 6, but the program was called with something of 5 bytes")),
        case("MUF-466", made("F", "", ws, &odo("6"), NUM, "USING P RETURNING R", "    MOVE \"z\" TO D (3).\n    MOVE 1 TO R.\n", &gx6, "    COMPUTE Z = B + F (A).\n    DISPLAY Z A B.\n", ""), Runs("00032bcdez2")),
        case("MUF-466", made("F", "", ws, &odo("6"), NUM, "USING P RETURNING R", "    MOVE \"z\" TO D (3).\n    MOVE 1 TO R.\n", &a6o, "    MOVE F (A) TO Z.\n    DISPLAY Z A.\n", ""), Runs("00012bcdez")),
    ]);
    // MUF-466(h): an item inside an enclosing table, nested or not, and the look-alikes.
    let tab6 = "01 P PIC X(2).\n01 V REDEFINES P.\n   05 G OCCURS 6.\n      10 C PIC X.\n01 N PIC 9.\n";
    let g2_6 = "01 G.\n   05 A PIC X(2) VALUE \"ab\".\n   05 B PIC 9 VALUE 2.\n01 N PIC 9 VALUE 6.\n01 Z PIC 9(4) VALUE 0.\n";
    let nest2 = "01 P PIC X(2).\n01 V REDEFINES P.\n   05 H OCCURS 2.\n      10 G OCCURS 3.\n         15 C PIC X.\n01 N PIC 9.\n";
    let a2_6 = "01 A PIC X(2) VALUE \"ab\".\n01 N PIC 9 VALUE 6.\n01 Z PIC 9(4) VALUE 0.\n";
    let a2_1 = "01 A PIC X(2) VALUE \"ab\".\n01 N PIC 9 VALUE 1.\n01 Z PIC 9(4) VALUE 0.\n";
    all.extend([
        case("MUF-466", made("F", "", ws, tab6, NUM, "USING P N RETURNING R", "    MOVE \"z\" TO C (N).\n    MOVE 1 TO R.\n", &g2_6, "    COMPUTE Z = B + F (A N).\n    DISPLAY Z A B.\n", ""), Refused(muf278)),
        case("MUF-466", made("F", "", ws, tab6, NUM, "USING P N RETURNING R", "    MOVE \"z\" TO C (N).\n    MOVE 1 TO R.\n", &a2_6, "    MOVE F (A N) TO Z.\n", ""), Stops("", "C goes up to byte 6, but the program was called with something of 2 bytes")),
        case("MUF-466", made("F", "", ws, tab6, NUM, "USING P N RETURNING R", "    MOVE \"z\" TO C (N) (1:2).\n    MOVE 1 TO R.\n", &a2_6, "    MOVE F (A N) TO Z.\n", ""), Stops("", "C goes up to byte 7, but the program was called with something of 2 bytes")),
        case("MUF-466", made("F", "", ws, nest2, NUM, "USING P N RETURNING R", "    MOVE \"z\" TO C (2 2).\n    MOVE 1 TO R.\n", &a2_1, "    MOVE F (A N) TO Z.\n", ""), Stops("", "C goes up to byte 5, but the program was called with something of 2 bytes")),
        case("MUF-466", made("F", "", ws, nest2, NUM, "USING P N RETURNING R", "    MOVE \"z\" TO C (2 2) (1:2).\n    MOVE 1 TO R.\n", &a2_1, "    MOVE F (A N) TO Z.\n", ""), Stops("", "C goes up to byte 6, but the program was called with something of 2 bytes")),
        case("MUF-466", made("F", "", ws, nest2, NUM, "USING P N RETURNING R", "    MOVE \"z\" TO C (2 1).\n    MOVE 1 TO R.\n", &a2_1, "    MOVE F (A N) TO Z.\n", ""), Stops("", "C goes up to byte 4, but the program was called with something of 2 bytes")),
        case("MUF-466", made("F", "", ws, nest2, NUM, "USING P N RETURNING R", "    MOVE \"z\" TO C (1 2).\n    MOVE 1 TO R.\n", &a2_1, "    MOVE F (A N) TO Z.\n    DISPLAY Z A.\n", ""), Runs("0001az")),
    ]);
    let nest3 = "01 P PIC X(3).\n01 V REDEFINES P.\n   05 H OCCURS 2.\n      10 G OCCURS 3.\n         15 C PIC X.\n01 N PIC 9.\n";
    let g3_2 = "01 G.\n   05 A PIC X(3) VALUE \"abc\".\n   05 B PIC 9 VALUE 2.\n01 N PIC 9 VALUE 2.\n01 Z PIC 9(4) VALUE 0.\n";
    let g3_3 = "01 G.\n   05 A PIC X(3) VALUE \"abc\".\n   05 B PIC 9 VALUE 2.\n01 N PIC 9 VALUE 3.\n01 Z PIC 9(4) VALUE 0.\n";
    let a3_2 = "01 A PIC X(3) VALUE \"abc\".\n01 N PIC 9 VALUE 2.\n01 Z PIC 9(4) VALUE 0.\n";
    let a3_3 = "01 A PIC X(3) VALUE \"abc\".\n01 N PIC 9 VALUE 3.\n01 Z PIC 9(4) VALUE 0.\n";
    all.extend([
        case("MUF-466", made("F", "", ws, nest3, NUM, "USING P N RETURNING R", "    MOVE \"z\" TO C (1 N).\n    MOVE 1 TO R.\n", &g3_2, "    COMPUTE Z = B + F (A N).\n    DISPLAY Z A B.\n", ""), Runs("0003azc2")),
        case("MUF-466", made("F", "", ws, nest3, NUM, "USING P N RETURNING R", "    MOVE \"z\" TO C (1 N).\n    MOVE 1 TO R.\n", &a3_2, "    MOVE F (A N) TO Z.\n    DISPLAY Z A.\n", ""), Runs("0001azc")),
        case("MUF-466", made("F", free, ws, nest3, NUM, "USING P N RETURNING R", "    MOVE \"z\" TO C (1 N).\n    MOVE 1 TO R.\n", &g3_2, "    COMPUTE Z = B + F (A N).\n    DISPLAY Z A B.\n", ""), Refused(muf278)),
        case("MUF-466", made("F", "", ws, nest3, NUM, "USING P N RETURNING R", "    MOVE \"z\" TO C (1 N) (1:2).\n    MOVE 1 TO R.\n", &g3_3, "    COMPUTE Z = B + F (A N).\n    DISPLAY Z A B.\n", ""), Refused(muf278)),
        case("MUF-466", made("F", "", ws, nest3, NUM, "USING P N RETURNING R", "    MOVE \"z\" TO C (1 N) (1:2).\n    MOVE 1 TO R.\n", &a3_3, "    MOVE F (A N) TO Z.\n", ""), Stops("", "C goes up to byte 4, but the program was called with something of 3 bytes")),
    ]);
    let tab6fits = "01 P PIC X(6).\n01 V REDEFINES P.\n   05 G OCCURS 6.\n      10 C PIC X.\n01 N PIC 9.\n";
    let g6_6 = "01 G.\n   05 A PIC X(6) VALUE \"abcdef\".\n   05 B PIC 9 VALUE 2.\n01 N PIC 9 VALUE 6.\n01 Z PIC 9(4) VALUE 0.\n";
    let a6_6 = "01 A PIC X(6) VALUE \"abcdef\".\n01 N PIC 9 VALUE 6.\n01 Z PIC 9(4) VALUE 0.\n";
    all.extend([
        case("MUF-466", made("F", "", ws, tab6fits, NUM, "USING P N RETURNING R", "    MOVE \"z\" TO C (N).\n    MOVE 1 TO R.\n", &g6_6, "    COMPUTE Z = B + F (A N).\n    DISPLAY Z A B.\n", ""), Runs("0003abcdez2")),
        case("MUF-466", made("F", "", ws, tab6fits, NUM, "USING P N RETURNING R", "    MOVE \"z\" TO C (N).\n    MOVE 1 TO R.\n", &a6_6, "    MOVE F (A N) TO Z.\n    DISPLAY Z A.\n", ""), Runs("0001abcdez")),
    ]);
    // MUF-467: through a function which receives the parameter (the gate of arguments in LINKAGE), and through a CALL.
    let through_g = "IDENTIFICATION DIVISION.\nFUNCTION-ID. G.\nDATA DIVISION.\nLINKAGE SECTION.\n01 Q PIC X(4).\n01 R PIC 9(4).\nPROCEDURE DIVISION USING Q RETURNING R.\nG-BEGIN.\n    MOVE Q (1:2) TO Q.\n    MOVE 1 TO R.\n    GOBACK.\nEND FUNCTION G.\nIDENTIFICATION DIVISION.\nFUNCTION-ID. F.\nENVIRONMENT DIVISION.\nCONFIGURATION SECTION.\nREPOSITORY.\n    FUNCTION G.\nDATA DIVISION.\nLINKAGE SECTION.\n01 P PIC X(4).\n01 R PIC 9(4).\nPROCEDURE DIVISION USING P RETURNING R.\nF-BEGIN.\n    COMPUTE R = G (P).\n    GOBACK.\nEND FUNCTION F.\nIDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nENVIRONMENT DIVISION.\nCONFIGURATION SECTION.\nREPOSITORY.\n    FUNCTION F.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 G.\n   05 A PIC X(4) VALUE \"abcd\".\n   05 B PIC 9 VALUE 7.\n01 Z PIC 9(4) VALUE 0.\nPROCEDURE DIVISION.\nM-BEGIN.\n    COMPUTE Z = F (A).\n    DISPLAY Z A B.\n    STOP RUN.\nEND PROGRAM M.\n";
    let through_call = made("F", "", ws, "01 P PIC X(4).\n", NUM, "USING P RETURNING R", "    CALL \"S\" USING P.\n    MOVE 1 TO R.\n", "01 G.\n   05 A PIC X(4) VALUE \"abcd\".\n   05 B PIC 9 VALUE 7.\n01 Z PIC 9(4) VALUE 0.\n", "    COMPUTE Z = B + F (A).\n    DISPLAY Z A B.\n", "IDENTIFICATION DIVISION.\nPROGRAM-ID. S.\nDATA DIVISION.\nLINKAGE SECTION.\n01 Q PIC X(4).\nPROCEDURE DIVISION USING Q.\n    MOVE \"1234\" TO Q.\n    GOBACK.\nEND PROGRAM S.\n");
    all.extend([
        case("MUF-467", through_g.to_string(), Refused("not supported yet: the function G with P as argument, which is not in WORKING-STORAGE but in LINKAGE; MOVE it to an item of WORKING-STORAGE, and give that")),
        case("MUF-467", through_call, Refused(muf278)),
    ]);
    // MUF-468: STICKY-LINKAGE"2": a parameter left out is the argument of a reference before.
    let sticky = "$SET STICKY-LINKAGE\"2\"\n";
    let fq_link = "01 P PIC X.\n01 Q PIC X.\n";
    let sticky_f = |body: &str, statements: &str| {
        made("F", sticky, ws, fq_link, NUM, "USING P Q RETURNING R", body, "01 G.\n   05 A PIC X VALUE \"a\".\n   05 Y PIC X VALUE \"y\".\n01 H.\n   05 K PIC X VALUE \"k\".\n   05 B2 PIC 9 VALUE 7.\n01 Z PIC 9(4) VALUE 0.\n01 W PIC 9(4) VALUE 0.\n", statements, "")
    };
    let fq = "    MOVE \"z9\" TO Q (1:2).\n    MOVE 1 TO R.\n";
    let fq3 = "    MOVE 1 TO R.\n";
    all.extend([
        case("MUF-468", sticky_f(fq, "    MOVE F (A K) TO Z.\n    MOVE F (Y) TO Z.\n    DISPLAY Z K B2.\n"), Runs("0001z9")),
        case("MUF-468", sticky_f(fq, "    MOVE F (A K) TO Z.\n    COMPUTE W = B2 + F (Y).\n    DISPLAY W.\n"), Refused("not supported yet: the function F beside B2, as the argument for Q of F is left out there and is that of a reference before with STICKY-LINKAGE\"2\"; give the argument, or MOVE its result to an item in a statement before, and use the item")),
        case("MUF-468", sticky_f(fq, "    MOVE F (A K) TO Z.\n    COMPUTE W = B2 + F (Y K).\n    DISPLAY W.\n"), Refused("not supported yet: the function F can change the operand B2 beside it; MOVE its result to an item in a statement before, and use the item")),
        case("MUF-468", sticky_f(fq, "    MOVE F (A K) TO Z.\n    COMPUTE W = B2 + F (A K).\n    DISPLAY W.\n"), Refused("not supported yet: the function F can change the operand B2 beside it; MOVE its result to an item in a statement before, and use the item")),
        // A function which only computes does not read the link and reaches nothing: the reference runs.
        case("MUF-468", sticky_f(fq3, "    MOVE F (A K) TO Z.\n    COMPUTE W = B2 + F (Y).\n    DISPLAY W B2.\n"), Runs("00087")),
    ]);
    // MUF-469: CALL "S" USING P (1:W) in a function is taken; the part reaches the level 01 of the argument.
    let s4 = "IDENTIFICATION DIVISION.\nPROGRAM-ID. S.\nDATA DIVISION.\nLINKAGE SECTION.\n01 Q PIC X(4).\nPROCEDURE DIVISION USING Q.\n    MOVE \"1234\" TO Q.\n    GOBACK.\nEND PROGRAM S.\n";
    let call_part = made("F", "", ws, "01 P PIC X(4).\n", NUM, "USING P RETURNING R", "    MOVE 2 TO W.\n    CALL \"S\" USING P (1:W).\n    MOVE 1 TO R.\n", "01 X PIC X(4) VALUE \"abcd\".\n01 Z PIC 9(4) VALUE 0.\n", "    MOVE F (X) TO Z.\n    DISPLAY Z.\n", s4);
    let s2 = |more: &str| format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. S2.\nDATA DIVISION.\nLINKAGE SECTION.\n01 Q2 PIC X.\nPROCEDURE DIVISION USING Q2.\n    MOVE \"{more}\" TO Q2 (1:{}).\n    GOBACK.\nEND PROGRAM S2.\n", more.len());
    let g_ab = "01 G.\n   05 A PIC X VALUE \"a\".\n   05 B PIC 9 VALUE 2.\n01 Z PIC 9(4) VALUE 0.\n";
    let call_part2 = made("F", "", ws, "01 P PIC X.\n", NUM, "USING P RETURNING R", "    CALL \"S2\" USING P (1:2).\n    MOVE 1 TO R.\n", &g_ab, "    MOVE F (A) TO Z.\n    DISPLAY A B.\n", &s2("z9"));
    let call_part3 = made("F", "", ws, "01 P PIC X.\n", NUM, "USING P RETURNING R", "    CALL \"S2\" USING P (1:2).\n    MOVE 1 TO R.\n", &g_ab, "    MOVE F (A) TO Z.\n    DISPLAY A B.\n", &s2("z9x"));
    let beside_b = made("F", "", ws, "01 P PIC X.\n", NUM, "USING P RETURNING R", "    MOVE 2 TO W.\n    CALL \"S\" USING P (1:W).\n    MOVE 1 TO R.\n", "01 G.\n   05 A PIC X VALUE \"a\".\n   05 B PIC 9 VALUE 2.\n01 Z PIC 9(4) VALUE 0.\n", "    COMPUTE Z = B + F (A).\n    DISPLAY Z A B.\n", s4);
    all.extend([
        case("MUF-469", call_part, Runs("0001")),
        case("MUF-469", call_part2, Runs("z9")),
        case("MUF-469", call_part3, Stops("", "Q2 goes up to byte 3, but the program was called with something of 2 bytes")),
        case("MUF-469", beside_b, Refused(muf278)),
    ]);
    // MUF-470: a part of the returning item R: beyond R stops at its end, inside leaves nothing, and the caller's neighbours are not reached.
    let rnum_part = |sets: &str, value: &str, display: &str| {
        made("F", sets, ws, "01 P PIC 9(4).\n", "01 R PIC X(4).\n", "USING P RETURNING R", "    MOVE \"z\" TO R (1:P).\n", &format!("01 X PIC 9(4) VALUE {value}.\n01 Z PIC X(4) VALUE SPACES.\n"), display, "")
    };
    all.extend([
        case("MUF-470", rnum_part("", "5", "    DISPLAY \"[\" F (X) \"]\".\n"), Stops("", "R goes up to byte 5, but the program was called with something of 4 bytes")),
        case("MUF-470", rnum_part("", "4", "    DISPLAY \"[\" F (X) \"]\".\n"), Runs("[z   ]")),
        case("MUF-470", rnum_part("$SET SSRANGE\"2\"\n", "5", "    DISPLAY \"[\" F (X) \"]\".\n"), Stops("", "R(1:5) is not within its 4 characters")),
    ]);
    let rcaller = made("F", "", ws, "01 P PIC X(4).\n01 N PIC 9.\n", "01 R PIC X(4).\n", "USING P N RETURNING R", "    MOVE \"z\" TO R (1:N).\n", "01 G.\n   05 A PIC X(4) VALUE \"abcd\".\n   05 B PIC 9 VALUE 2.\n01 N PIC 9 VALUE 4.\n01 Z PIC X(4) VALUE SPACES.\n", "    MOVE F (A N) TO Z.\n    DISPLAY \"[\" Z \"]\" A B.\n", "");
    all.push(case("MUF-470", rcaller, Runs("[z   ]abcd2")));
    let change = "IDENTIFICATION DIVISION.\nFUNCTION-ID. CHANGE.\nDATA DIVISION.\nLINKAGE SECTION.\n01 B PIC X(4).\n01 R PIC X(4).\nPROCEDURE DIVISION USING B RETURNING R.\nCHANGE-BEGIN.\n    MOVE \"wxyz\" TO B.\n    MOVE \"abcd\" TO R.\n    GOBACK.\nEND FUNCTION CHANGE.\n";
    let main_change = |second: &str, statements: &str| {
        format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nENVIRONMENT DIVISION.\nCONFIGURATION SECTION.\nREPOSITORY.\n    FUNCTION {second}.\n    FUNCTION CHANGE.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 A PIC X(4) VALUE \"abcd\".\n01 B PIC X(4) VALUE \"efgh\".\n01 Z PIC X(4) VALUE SPACES.\nPROCEDURE DIVISION.\nM-BEGIN.\n{statements}    STOP RUN.\nEND PROGRAM M.\n"
        )
    };
    let rdb_head = "IDENTIFICATION DIVISION.\nFUNCTION-ID. RDB.\nDATA DIVISION.\nLINKAGE SECTION.\n01 A PIC X(4).\n01 R PIC X(4).\nPROCEDURE DIVISION USING A RETURNING R.\nRDB-BEGIN.\n    MOVE \"z\" TO R (1:5).\n    GOBACK.\nEND FUNCTION RDB.\n";
    let rdf_head = "IDENTIFICATION DIVISION.\nFUNCTION-ID. RDF.\nDATA DIVISION.\nLINKAGE SECTION.\n01 A PIC X(4).\n01 R PIC X(4).\nPROCEDURE DIVISION USING A RETURNING R.\nRDF-BEGIN.\n    MOVE \"z\" TO R (1:4).\n    GOBACK.\nEND FUNCTION RDF.\n";
    let rdf_disp = format!("{rdf_head}{change}{}", main_change("RDF", "    DISPLAY \"[\" RDF (A) CHANGE (B) \"]\".\n    DISPLAY B.\n"));
    let rdb_disp = format!("{rdb_head}{change}{}", main_change("RDB", "    DISPLAY \"[\" RDB (A) CHANGE (B) \"]\".\n    DISPLAY B.\n"));
    let rdb_alone = format!("{rdb_head}{change}{}", main_change("RDB", "    MOVE RDB (A) TO Z.\n    DISPLAY \"[\" Z \"]\".\n"));
    all.extend([
        case("MUF-470", rdf_disp, Runs("[z   abcd]\nwxyz")),
        case("MUF-470", rdb_disp, Refused("not supported yet: the functions RDB and CHANGE in one statement; MOVE the result of the first to an item in a statement before, and use the item")),
        case("MUF-470", rdb_alone, Stops("", "R goes up to byte 5, but the program was called with something of 4 bytes")),
    ]);
    // MUF-471 (D5): a table on the returning item's group, and a part of a non-parameter redefinition of a parameter.
    let ret_group = "01 R.\n   05 T PIC X OCCURS 3.\n01 P PIC X(4).\n01 N PIC 9.\n";
    let gtab = "01 G.\n   05 A PIC X(4) VALUE \"abcd\".\n   05 B PIC 9 VALUE 2.\n01 N PIC 9 VALUE 1.\n01 Z PIC 9(4) VALUE 0.\n";
    let ret_f = |sets: &str, body: &str, items: &str, statements: &str| made("F", sets, ws, ret_group, "", "USING P N RETURNING R", body, items, statements, "");
    all.extend([
        case("MUF-471", ret_f(free, "    MOVE \"abc\" TO R.\n    MOVE \"z\" TO T (N).\n", &gtab, "    MOVE 1 TO N.\n    DISPLAY F (A N) B.\n"), Runs("zbc2")),
        case("MUF-471", ret_f(free, "    MOVE \"abc\" TO R.\n    MOVE \"z\" TO T (N).\n", &gtab, "    MOVE 4 TO N.\n    DISPLAY F (A N) B.\n"), Stops("", "T goes up to byte 4, but the program was called with something of 3 bytes")),
    ]);
    let v_redef = "01 P PIC X(4).\n01 V REDEFINES P PIC X(2).\n";
    let gv = "01 G.\n   05 A PIC X(4) VALUE \"abcd\".\n   05 B PIC 9 VALUE 2.\n01 Z PIC 9(4) VALUE 0.\n";
    all.extend([
        case("MUF-471", made("F", "", ws, v_redef, NUM, "USING P RETURNING R", "    MOVE \"z\" TO V (1:3).\n    MOVE 1 TO R.\n", &gv, "    COMPUTE Z = B + F (A).\n    DISPLAY Z A B.\n", ""), Runs("0003z  d2")),
        case("MUF-471", made("F", "", ws, v_redef, NUM, "USING P RETURNING R", "    MOVE \"z\" TO V (1:5).\n    MOVE 1 TO R.\n", &gv, "    COMPUTE Z = B + F (A).\n    DISPLAY Z A B.\n", ""), Refused(muf278)),
    ]);
    all_hold("beyond", all);
}

/// A source with a function and a called program: what slice 1 refuses of the parameters of a function is not refused of the program, and the item
/// which redefines a parameter has its storage in both (HRLHLHPDFC03, HRLHLHDPF602).
#[test]
fn a_program_with_redefined_parameters_beside_a_function() {
    let source = "\
IDENTIFICATION DIVISION.
FUNCTION-ID. F.
DATA DIVISION.
LINKAGE SECTION.
01 P PIC 9(4).
01 V REDEFINES P PIC 9(4).
01 R PIC 9(4).
PROCEDURE DIVISION USING P RETURNING R.
    COMPUTE R = V + 1.
    MOVE 7 TO V.
    GOBACK.
END FUNCTION F.
IDENTIFICATION DIVISION.
PROGRAM-ID. M.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 X9 PIC 9(4) VALUE 9999.
01 Y9 PIC 9(4) VALUE 8888.
PROCEDURE DIVISION.
    CALL \"S\" USING X9 Y9.
    DISPLAY X9.
    STOP RUN.
END PROGRAM M.
IDENTIFICATION DIVISION.
PROGRAM-ID. S.
ENVIRONMENT DIVISION.
CONFIGURATION SECTION.
REPOSITORY.
    FUNCTION F.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 W PIC 9(4) VALUE 1234.
01 X PIC 9(4) VALUE 0.
01 Z PIC 9(4) VALUE 0.
LINKAGE SECTION.
01 A PIC 9(4).
01 B REDEFINES A PIC 9(4).
01 C PIC 9(4).
PROCEDURE DIVISION USING B C.
    SET ADDRESS OF A TO ADDRESS OF W.
    MOVE B TO X.
    COMPUTE Z = F (X).
    DISPLAY X Z.
    GOBACK.
END PROGRAM S.
";
    all_hold("beside-a-program", vec![case("MUF-320", source.to_string(), Runs("00071235\n9999"))]);
}

/// A packed parameter gets a copy which COMPUTE makes of X + 1, and the bytes of X itself, whose half byte no page tells (HRLHLHCLANU942): the
/// function stops where it reads it, at its own line.
#[test]
fn a_packed_parameter_with_a_digit_in_its_half_byte_hrlhlhclanu942_hrlhlhdpf60ru033() {
    let source = || with(F, &[
        (PARAMETER, "01 P PIC 9(4) COMP-3.\n"),
        (DO, "    DISPLAY P.\n    MOVE 1 TO R.\n"),
        (ITEMS, "01 G.\n   05 X PIC 9(4) COMP-3 VALUE 2345.\n01 Z PIC 9(4) VALUE 0.\n"),
        (USE, "    MOVE F (X + 1) TO Z.\n    MOVE X\"12345F\" TO G.\n    MOVE F (X) TO Z.\n    DISPLAY Z.\n"),
    ]);
    let line = 1 + source().lines().position(|l| l == "    DISPLAY P.").unwrap();
    assert_eq!(line, 11);
    all_hold("half-byte", vec![case("MUF-321", source(), Stops("2346", "(UAR020 ")), case("MUF-321", source(), Stops("2346", "m.cbl:11:"))]);
}

/// The bytes of an argument whose contents are not known keep the marks in the function (design/unknown-contents.md).
#[test]
fn unknown_bytes_of_an_argument() {
    let source = |shows: &str| {
        with(
            F,
            &[
                ("01 W PIC 9(4) VALUE 0.", "01 W PIC X(4)."),
                (PARAMETER, "01 P PIC X(4).\n"),
                (RESULT, "01 R PIC X(2).\n"),
                (DO, &format!("    MOVE P TO W.\n    DISPLAY {shows}.\n    MOVE W (1:2) TO R.\n")),
                (ITEMS, "01 PT POINTER.\n01 X PIC X(4).\n01 Z PIC X(2).\nLINKAGE SECTION.\n01 L PIC X(4).\n"),
                (USE, "    CALL \"CBL_ALLOC_MEM\" USING PT BY VALUE 4 SIZE 4 0 SIZE 4.\n    SET ADDRESS OF L TO PT.\n    MOVE \"ab\" TO L (1:2).\n    MOVE L TO X.\n    MOVE F (X) TO Z.\n    DISPLAY Z.\n"),
            ],
        )
    };
    all_hold("unknown-bytes", vec![case("MUF-298", source("W (1:2)"), Runs("ab\nab")), case("MUF-298", source("W"), Stops("", "UCA072"))]);
}

/// Other dialects have no FUNCTION-ID which is executed, and Micro Focus has it from Net Express 3.1 on (lrpdfx), DIALECT"ENTCOBOL" from 9.0 on.
#[test]
fn dialects_and_releases() {
    let here = folder("dialects");
    let new_form = with(ADDUP, &[("COMPUTE Z = addup (X Y).\n", "IF A = 1 AND addup (X Y) = 42 DISPLAY \"YES\" END-IF.\n"), ("01 X PIC 9(4) VALUE 12.\n", "01 A PIC 9 VALUE 1.\n01 X PIC 9(4) VALUE 12.\n")]);
    for source in [ADDUP.to_string(), new_form] {
        fs::write(here.join("m.cbl"), &source).unwrap();
        for (dialect, told_there) in [
            ("IBM", "not supported: ADDUP is not a program"),
            ("GC", "not supported: ADDUP is not a program"),
            ("ISO:1985", "not supported: ADDUP is not a program"),
            ("FUJITSU", "it is not known how FUJITSU executes programs"),
            ("ISO", "The storage rules of ISO standard COBOL 2023 are not known"),
        ] {
            for command in [&["run"][..], &["java", "-o", "j"], &["compile", "-o", "program"]] {
                // Without clang nothing is compiled, but the refusal comes first.
                let o = cobaltite(&here, &[command, &["--format", "FREE", "--dialect", dialect, "m.cbl"]].concat());
                assert!(!o.status.success() && o.stdout.is_empty() && errors(&o).contains(told_there), "MUF-095, {dialect}, {command:?}: {}", told(&o));
            }
        }
    }
    fs::write(here.join("m.cbl"), ADDUP).unwrap();
    for (release, is_there) in [("MF:NE-3.1", true), ("MF:SX-2.0", true), ("MF:NE-3.0", false), ("MF:OC-4.1", false)] {
        let o = cobaltite(&here, &["check", "--strict", "--format", "FREE", "--dialect", release, "m.cbl"]);
        let text = told(&o);
        let is_told = text.contains("does not have this function definition, which came with Net Express 3.1");
        assert_eq!(is_told, !is_there, "MUF-093, {release}: {text}");
        let o = cobaltite(&here, &["run", "--format", "FREE", "--dialect", release, "m.cbl"]);
        assert!(!o.status.success() && errors(&o).contains("are not known"), "MUF-093, {release}: {}", told(&o));
    }
    // The storage rules of these releases are given, so that what is told is the release of the word.
    let early = |release: &str, source: String, words: &str| {
        fs::write(here.join("m.cbl"), source).unwrap();
        let o = cobaltite(&here, &["run", "--format", "FREE", "--dialect", release, "--rules", "MF", "m.cbl"]);
        assert!(!o.status.success() && o.stdout.is_empty() && errors(&o).contains(words), "MUF-094, {release}: {}", told(&o));
    };
    early("MF:VC-8.0", format!("{ENTCOBOL}{F}"), "with DIALECT\"ENTCOBOL\", which takes functions of the user from 9.0 on");
    for (word, value) in [("ENTRY-NAME", "COMPAT"), ("ENTRY-INTERFACE", "STATIC")] {
        early("MF:VC-9.0", with(F, &[("FUNCTION-ID. F.", &format!("FUNCTION-ID. F {word} IS {value}."))]), word);
    }
    fs::remove_dir_all(&here).unwrap();
}

/// Java: refused before anything is written, at the line of FUNCTION-ID, whether something refers to the function or not.
#[test]
fn java_refuses_functions() {
    let here = folder("java");
    let unused = with(ADDUP, &[("    COMPUTE Z = addup (X Y).\n", "    ADD X Y TO Z.\n")]);
    for (id, source) in [("MUF-089", ADDUP.to_string()), ("MUF-148", unused)] {
        fs::write(here.join("m.cbl"), &source).unwrap();
        let o = cobaltite(&here, &["java", "--format", "FREE", "--dialect", "MF", "-o", "j", "m.cbl"]);
        assert!(!o.status.success() && errors(&o).contains("m.cbl:2:") && errors(&o).contains("not supported yet: the user function ADDUP in Java"), "{id}: {}", told(&o));
        assert!(!here.join("j").exists() || fs::read_dir(here.join("j")).unwrap().count() == 0, "{id}: something is written");
        let asked = |by: &str| {
            let o = cobaltite(&here, &["check", "--json", "--format", "FREE", "--dialect", "MF", "--for", by, "m.cbl"]);
            let document: Value = serde_json::from_slice(&o.stdout).unwrap();
            document["diagnostics"].as_array().unwrap().iter().filter(|d| !d["refused_by"].is_null()).cloned().collect::<Vec<_>>()
        };
        let refused = asked("java");
        assert_eq!(refused.len(), 1, "MUF-147: {refused:?}");
        assert!(has_text(&refused, "not supported yet: the user function ADDUP in Java") && refused[0]["position"]["line"] == 2, "MUF-147: {refused:?}");
        assert!(asked("run,compile").is_empty(), "MUF-147");
        let o = cobaltite(&here, &["run", "--format", "FREE", "--dialect", "MF", "m.cbl"]);
        assert_eq!((shown(&o).as_str(), o.status.code()), ("00042", Some(0)), "{id}: {}", told(&o));
    }
    // A form which the gate takes now is still refused by Java at the line of FUNCTION-ID.
    let new_form = uses(ITEMS, "    IF A = 1 AND F (X) = 6 DISPLAY \"Y\" END-IF.\n").replace(ITEMS, "01 A PIC 9 VALUE 1.\n01 X PIC 9(4) VALUE 5.\n01 Z PIC 9(4) VALUE 0.\n");
    fs::write(here.join("m.cbl"), &new_form).unwrap();
    let o = cobaltite(&here, &["java", "--format", "FREE", "--dialect", "MF", "-o", "j", "m.cbl"]);
    assert!(!o.status.success() && errors(&o).contains("m.cbl:2:") && errors(&o).contains("not supported yet: the user function F in Java"), "MUF-147: {}", told(&o));
    let o = cobaltite(&here, &["check", "--json", "--format", "FREE", "--dialect", "MF", "--for", "java", "m.cbl"]);
    let document: Value = serde_json::from_slice(&o.stdout).unwrap();
    let refused: Vec<Value> = document["diagnostics"].as_array().unwrap().iter().filter(|d| !d["refused_by"].is_null()).cloned().collect();
    assert_eq!(refused.len(), 1, "MUF-147: {refused:?}");
    assert!(has_text(&refused, "not supported yet: the user function F in Java") && refused[0]["position"]["line"] == 2, "MUF-147: {refused:?}");
    let o = cobaltite(&here, &["check", "--json", "--format", "FREE", "--dialect", "MF", "--for", "run,compile", "m.cbl"]);
    let document: Value = serde_json::from_slice(&o.stdout).unwrap();
    assert!(document["diagnostics"].as_array().unwrap().iter().all(|d| d["refused_by"].is_null()), "MUF-147: {document}");
    let o = cobaltite(&here, &["run", "--format", "FREE", "--dialect", "MF", "m.cbl"]);
    assert_eq!((shown(&o).as_str(), o.status.code()), ("Y", Some(0)), "MUF-147: {}", told(&o));
    fs::remove_dir_all(&here).unwrap();
}

/// `check` alone: the errors of a page are told by their ids, and a source with a function has no false finding.
#[test]
fn check_tells_errors_of_the_source() {
    let here = folder("check");
    let ids = |source: &str| -> BTreeSet<String> {
        fs::write(here.join("m.cbl"), source).unwrap();
        let o = cobaltite(&here, &["check", "--json", "--format", "FREE", "--dialect", "MF", "m.cbl"]);
        let document: Value = serde_json::from_slice(&o.stdout).unwrap_or_else(|e| panic!("{e}: {}", told(&o)));
        document["diagnostics"].as_array().unwrap().iter().map(|d| d["id"].as_str().unwrap_or_default().to_string()).collect()
    };
    for (id, source, wanted) in [
        ("MUF-004", with(ADDUP, &[("REPOSITORY.\n    FUNCTION addup.\n", "")]), "check.functions.name"),
        ("MUF-020", with(F, &[(HEADER, "USING P"), (DO, "    ADD 1 TO P.\n")]), "check.functions.header"),
        ("MUF-026", with(F, &[("    STOP RUN.\n", "    EXIT FUNCTION.\n")]), "check.functions.place"),
        ("MUF-040", with(F, &[("F (X)", "F (\"AB\")")]), "check.functions.argument"),
        ("MUF-041", with(F, &[("01 X PIC 9(4)", "01 X PIC 9(5)")]), "check.functions.argument"),
        ("MUF-069", with(ADDUP, &[("COMPUTE Z = addup (X Y)", "MOVE 1 TO addup (X Y)")]), "check.functions.place"),
        ("MUF-301", with(F, &[(HEADER, "USING P RETURNING P"), (DO, "    ADD 1 TO P.\n")]), "check.functions.header"),
    ] {
        let found = ids(&source);
        assert!(found.contains(wanted), "{id}: {found:?}");
    }
    // A parameter which is never used, and an item to which only the function gives a value.
    let quiet = with(F, &[(DO, "    MOVE 1 TO P.\n    MOVE 2 TO R.\n"), ("01 X PIC 9(4) VALUE 5.", "01 X PIC 9(4)."), ("    DISPLAY Z.\n", "    DISPLAY Z X.\n"), ("01 W PIC 9(4) VALUE 0.\n", "")]);
    assert_eq!(ids(&quiet), BTreeSet::new(), "MUF-096");
    let unused = with(&quiet, &[(PARAMETER, "01 P PIC 9(4).\n01 Q PIC 9(4).\n"), (HEADER, "USING P Q RETURNING R"), ("F (X)", "F (X 1)")]);
    assert_eq!(ids(&unused), BTreeSet::new(), "MUF-096: a parameter which is never used");
    fs::remove_dir_all(&here).unwrap();
}

/// The definition from a COPY file, with REPLACING of its name: an error in it names the file and its line.
#[test]
fn definition_in_a_copy_file() {
    let here = folder("copy");
    let (function, program) = ADDUP.split_at(ADDUP.find("IDENTIFICATION DIVISION.\nPROGRAM-ID").unwrap());
    fs::write(here.join("fn.cpy"), function.replace("addup", "NAMED")).unwrap();
    fs::write(here.join("m.cbl"), format!("COPY \"fn.cpy\" REPLACING ==NAMED== BY ==addup==.\n{program}")).unwrap();
    let run = || cobaltite(&here, &["run", "--format", "FREE", "--dialect", "MF", "--preprocess", "-I", ".", "m.cbl"]);
    let o = run();
    assert_eq!(shown(&o), "00042", "MUF-241: {}", told(&o));
    fs::write(here.join("fn.cpy"), with(&function.replace("addup", "NAMED"), &[(" RETURNING r", "")])).unwrap();
    let o = run();
    assert!(!o.status.success() && errors(&o).contains("fn.cpy:2:") && errors(&o).contains("the function ADDUP has no RETURNING"), "MUF-241: {}", told(&o));
    fs::remove_dir_all(&here).unwrap();
}

/// `cobaltite test` and coverage do not take a reference yet.
#[test]
fn unit_test_and_coverage() {
    let here = folder("unit-test");
    fs::write(here.join("m.cbl"), F).unwrap();
    let o = cobaltite(&here, &["run", "--format", "FREE", "--dialect", "MF", "--coverage=cov.json", "m.cbl"]);
    assert!(!o.status.success() && o.stdout.is_empty() && errors(&o).contains("not supported yet: the function F with coverage; run it without coverage"), "MUF-284: {}", told(&o));
    let condition = uses(ITEMS, "    IF Z = 1 AND F (X) = 2 DISPLAY \"A\" END-IF.\n");
    fs::write(here.join("m.cbl"), &condition).unwrap();
    let o = cobaltite(&here, &["run", "--format", "FREE", "--dialect", "MF", "--coverage=cov.json", "m.cbl"]);
    assert!(!o.status.success() && o.stdout.is_empty() && errors(&o).contains("not supported yet: the function F with coverage; run it without coverage"), "MUF-248: {}", told(&o));
    let evaluate = uses(ITEMS, "    EVALUATE TRUE WHEN Z = 1 WHEN F (X) = 2 DISPLAY \"A\" END-EVALUATE.\n");
    fs::write(here.join("m.cbl"), &evaluate).unwrap();
    let o = cobaltite(&here, &["run", "--format", "FREE", "--dialect", "MF", "--coverage=cov.json", "m.cbl"]);
    assert!(!o.status.success() && o.stdout.is_empty() && errors(&o).contains("not supported yet: the function F with coverage; run it without coverage"), "MUF-248: {}", told(&o));
    fs::write(here.join("m.cbl"), F).unwrap();
    let (function, program) = F.split_at(F.find(PROGRAM).unwrap());
    let suite = with(program, &[("M-BEGIN.\n", "    GOBACK.\n    ENTRY \"MFUT_One\".\n"), ("    STOP RUN.\n", "    GOBACK.\n")]);
    fs::write(here.join("suite.cbl"), format!("{function}{suite}")).unwrap();
    for more in [vec![], vec!["--java"]] {
        let o = cobaltite(&here, &[&["test", "--format", "FREE", "--dialect", "MF"][..], &more, &["suite.cbl"]].concat());
        assert!(!o.status.success() && !shown(&o).contains("0006") && errors(&o).contains("not supported yet: the function F in a unit test; test a program without a reference to it"), "MUF-284, {more:?}: {}", told(&o));
    }
    fs::remove_dir_all(&here).unwrap();
}

/// The graph says that it does not follow the function, and lint has no finding about it.
#[test]
fn graph_and_lint() {
    let here = folder("graph");
    fs::create_dir_all(here.join("src")).unwrap();
    fs::write(here.join("src/m.cbl"), ADDUP).unwrap();
    fs::write(here.join("cobaltite.toml"), "[project]\nname = \"p\"\nsources = [\"src\"]\n\n[source]\nformat = \"free\"\ndialect = \"mf\"\n").unwrap();
    let o = cobaltite(&here, &["analyze", "--compress", "none", "--project", ".", "-o", "out"]);
    assert!(o.status.success(), "MUF-285: {}", told(&o));
    let lines: Vec<Value> = fs::read_to_string(here.join("out/graph.ndjson")).unwrap().lines().map(|l| serde_json::from_str(l).unwrap()).collect();
    let marked: Vec<&Value> = lines.iter().filter(|l| l["properties"]["unknown"].to_string().contains("user-function")).collect();
    assert_eq!(marked.len(), 1, "MUF-285: {marked:?}");
    assert_eq!(marked[0]["properties"]["unknown"], serde_json::json!(["user-function"]), "MUF-285");
    let statement = marked[0]["id"].as_str().unwrap();
    let edges: Vec<&Value> = lines.iter().filter(|l| l["from"] == *statement || l["start"]["id"] == *statement).collect();
    assert!(!edges.iter().any(|e| e["label"] == "CALLS"), "MUF-285: {edges:?}");
    let used = |item: &str| edges.iter().any(|e| e["label"] == "USES" && e.to_string().contains(&format!("/{item}\"")) && e["properties"]["access"] == "update");
    assert!(used("X") && used("Y"), "MUF-285: {edges:?}");
    let o = cobaltite(&here, &["lint", "--format", "FREE", "--dialect", "MF", "src/m.cbl"]);
    assert!(!told(&o).to_uppercase().contains("ADDUP"), "MUF-285: {}", told(&o));
    // MUF-425: each statement with a reference in a condition has the reason and no other, no edge CALLS, and nothing is found.
    let conditions = with(ADDUP, &[
        ("01 Z PIC 9(5) VALUE 0.\n", "01 Z PIC 9(5) VALUE 0.\n01 A PIC 9 VALUE 1.\n01 TS.\n   05 T PIC 9(5) OCCURS 3 INDEXED BY IX VALUE 42.\n"),
        ("    COMPUTE Z = addup (X Y).\n    DISPLAY Z.\n", "    IF A = 1 AND addup (X Y) = 10 DISPLAY \"A\" END-IF.\n    EVALUATE TRUE WHEN A = 1 DISPLAY \"B\" WHEN addup (X Y) = 2 DISPLAY \"C\" END-EVALUATE.\n    SET IX TO 1.\n    SEARCH T WHEN T (IX) = addup (X Y) DISPLAY \"D\" END-SEARCH.\n    PERFORM UNTIL addup (X Y) = 42\n        CONTINUE\n    END-PERFORM.\n"),
    ]);
    fs::write(here.join("src/m.cbl"), &conditions).unwrap();
    let o = cobaltite(&here, &["analyze", "--compress", "none", "--project", ".", "-o", "out2"]);
    assert!(o.status.success(), "MUF-425: {}", told(&o));
    let lines: Vec<Value> = fs::read_to_string(here.join("out2/graph.ndjson")).unwrap().lines().map(|l| serde_json::from_str(l).unwrap()).collect();
    let unknown: Vec<&Value> = lines.iter().map(|l| &l["properties"]["unknown"]).filter(|u| !u.is_null()).collect();
    assert_eq!(unknown.len(), 4, "MUF-425: {unknown:?}");
    assert!(unknown.iter().all(|u| **u == serde_json::json!(["user-function"])), "MUF-425: {unknown:?}");
    assert!(!lines.iter().any(|l| l["label"] == "CALLS" && l["properties"]["via"] == "function"), "MUF-425");
    let o = cobaltite(&here, &["lint", "--format", "FREE", "--dialect", "MF", "src/m.cbl"]);
    assert!(!told(&o).to_uppercase().contains("ADDUP"), "MUF-425: {}", told(&o));
    let o = cobaltite(&here, &["check", "--json", "--format", "FREE", "--dialect", "MF", "--for", "run,compile", "src/m.cbl"]);
    let document: Value = serde_json::from_slice(&o.stdout).unwrap();
    assert!(document["diagnostics"].as_array().unwrap().iter().all(|d| d["refused_by"].is_null()), "MUF-425: {document}");
    // MUF-455: the same of functions beside operands and each other; Java refuses the source.
    let beside = with(ADDUP, &[("    DISPLAY Z.\n", "    COMPUTE Z = X + addup (X Y) + addup (X Y).\n    ADD addup (X Y) TO X.\n    IF X = addup (X Y) DISPLAY \"A\" END-IF.\n"), ("    COMPUTE Z = addup (X Y).\n", "")]);
    fs::write(here.join("src/m.cbl"), &beside).unwrap();
    let o = cobaltite(&here, &["analyze", "--compress", "none", "--project", ".", "-o", "out3"]);
    assert!(o.status.success(), "MUF-455: {}", told(&o));
    let lines: Vec<Value> = fs::read_to_string(here.join("out3/graph.ndjson")).unwrap().lines().map(|l| serde_json::from_str(l).unwrap()).collect();
    let unknown: Vec<&Value> = lines.iter().map(|l| &l["properties"]["unknown"]).filter(|u| !u.is_null()).collect();
    assert_eq!(unknown.len(), 3, "MUF-455: {unknown:?}");
    assert!(unknown.iter().all(|u| **u == serde_json::json!(["user-function"])), "MUF-455: {unknown:?}");
    assert!(!lines.iter().any(|l| l["label"] == "CALLS"), "MUF-455");
    let o = cobaltite(&here, &["lint", "--format", "FREE", "--dialect", "MF", "src/m.cbl"]);
    assert!(!told(&o).to_uppercase().contains("ADDUP"), "MUF-455: {}", told(&o));
    for (ways, is_refused) in [("run,compile", false), ("java", true)] {
        let o = cobaltite(&here, &["check", "--json", "--format", "FREE", "--dialect", "MF", "--for", ways, "src/m.cbl"]);
        let document: Value = serde_json::from_slice(&o.stdout).unwrap();
        let refused: Vec<&Value> = document["diagnostics"].as_array().unwrap().iter().filter(|d| !d["refused_by"].is_null()).collect();
        assert_eq!(refused.iter().any(|d| d["text"].as_str().unwrap().contains("not supported yet: the user function ")), is_refused, "MUF-455, {ways}: {document}");
        assert!(is_refused || refused.is_empty(), "MUF-455, {ways}: {document}");
    }
    fs::remove_dir_all(&here).unwrap();
}

/// Every statement of the grammar is in the list of the gate or here, so that a new one is thought of (MUF-129, MUF-274).
#[test]
fn every_statement_is_decided() {
    let grammar = include_str!("../../../crates/cobaltite-grammars/kg/Cobol.kg");
    let all: BTreeSet<&str> = grammar.lines().filter_map(|l| l.trim().strip_prefix("def ")).filter_map(|l| l.split(|c: char| !c.is_ascii_alphanumeric()).next()).filter(|n| n.ends_with("Statement")).collect();
    let refused: BTreeSet<&str> = "acceptStatement acquireStatement allocateStatement attachStatement cancelStatement chainStatement checkpointStatement closeStatement commitStatement \
        compilerDisplayStatement compilerIfStatement compilerStatement continuationOfStatement createStatement databaseStatement declareStatement definedStatement deleteFileStatement \
        deleteStatement detachStatement disableStatement dliStatement dropStatement enableStatement enterStatement entryStatement examineStatement execCICSStatement execDLIStatement \
        execHTMLStatement execSQLStatement execTextDataStatement exhibitStatement freeStatement generateStatement identifiedByStatement initiateStatement invokeStatement \
        jsonGenerateStatement jsonParseStatement lockFileStatement lockThreadStatement mergeStatement nextSentenceStatement noteStatement onStatement openStatement purgeStatement \
        raiseStatement readStatement readyTraceStatement receiveStatement releaseStatement replyStatement resetCollectionStatement resetTraceStatement resumeStatement returnStatement \
        rewriteStatement rollbackStatement selectStatement sendStatement serviceStatement sortStatement specialNameStatement startBackupStatement startStatement suppressStatement \
        syncStatement terminateStatement transceiveStatement transformStatement tryStatement unlockFileStatement unlockRecordStatement unlockStatement useStatement validateStatement \
        waitStatement windowEraseStatement writeStatement xmlGenerateStatement xmlParseStatement"
        .split_whitespace()
        .collect();
    let taken: BTreeSet<&str> = TAKEN_IN_FUNCTION.into_iter().collect();
    assert!(taken.is_disjoint(&refused), "both: {:?}", taken.intersection(&refused));
    let decided: BTreeSet<&str> = taken.union(&refused).copied().collect();
    assert_eq!(all.symmetric_difference(&decided).collect::<Vec<_>>(), Vec::<&&str>::new());
    assert!(TAKEN_WITH_REFERENCE.iter().all(|s| taken.contains(s)));
}

/// The programs and messages of docs/using/functions.md, the same in the three languages (MUF-149).
#[test]
fn guide_on_functions() {
    let pages = [
        include_str!("../../../docs/using/functions.md"),
        include_str!("../../../docs/zh/using/functions.md"),
        include_str!("../../../docs/ja/using/functions.md"),
    ];
    // Each block with what stands behind the three signs in front of it: `cobol`, `text`.
    let of = |page: &str| -> Vec<(String, String)> { page.replace('\r', "").split("```").skip(1).step_by(2).map(|b| b.split_once('\n').map(|(kind, text)| (kind.to_string(), text.to_string())).unwrap()).collect() };
    let [english, chinese, japanese] = pages.map(of);
    assert!(english == chinese && english == japanese);
    let here = folder("guide");
    let mut programs = 0;
    // A program, and behind it what it shows, or the message with which it is refused or ends, whose end can be cut with `…`.
    for pair in english.chunks(2) {
        let [(kind, source), (_, wanted)] = pair else { panic!("a program without its result: {pair:?}") };
        assert_eq!(kind, "cobol", "{source}");
        fs::write(here.join("m.cbl"), source).unwrap();
        let o = cobaltite(&here, &["run", "--format", "FREE", "--dialect", "MF", "m.cbl"]);
        let all = format!("{}\n{}", shown(&o), errors(&o));
        for line in wanted.lines().filter(|l| !l.is_empty()) {
            let line = line.split(" (UCA").next().unwrap().trim_end_matches('…').trim_end();
            assert!(all.contains(line), "{line}\nis not in\n{all}\nof\n{source}");
        }
        programs += 1;
    }
    assert_eq!(programs, 24);
    // The function which calls a program runs at the oldest release and at the newest one, also as a compiled program (MUF-355).
    let priced = english.iter().find(|(kind, source)| kind == "cobol" && source.contains("CALL \"TARIFF\" USING KIND R")).unwrap().1.clone();
    all_hold("priced", at_both("MUF-355", priced, || Runs("0100\n0250")).into());
    // What the page says of the points and of Java.
    for page in pages {
        for word in ["UCA079", "UCA080", "UCA081=unguaranteed", "SSRANGE\"2\"", "not supported yet: the function", "in Java", "Incomplete parse", "not understood", "FUNCTION SEVEN ()", "the function F can change the operand E beside it", "can change the receiver E, which is an operand too", "can change E, which tells where the receiver T (E) is", "not supported yet: the function F is activated again by S before it came back; write it as a loop", "the function PUT9 can change the operand B beside it", "not supported: A and B, which have the same storage, are both after USING of DIFF", "has ADDRESS OF", "uses RETURN-CODE", "PIC S9(18) COMP-5", "not supported yet: the function COUNT in SEARCH ALL, as the number of its tests is not told", "not supported yet: the function COUNT in EVALUATE; MOVE its result to an item in a statement before, and use the item", "not supported yet: the function NEXT in the subscript of a receiver", "not supported yet: the function CHANGE can change the operand X beside it", "not supported yet: the functions COUNT and COUNT in one statement", "in the reference modification of a receiver", "not supported yet: the function PUREF beside PUREF (Y K2), as the argument for Q of PUREF is left out there and is that of a reference before with STICKY-LINKAGE\"2\"; give the argument, or MOVE its result to an item in a statement before, and use the item", "the function CALLER beside Y, as it calls a program, which can use the argument of a reference before with STICKY-LINKAGE\"2\"", "not supported yet: the functions PUREF and PUREF in one statement", "not supported yet: the function PUREF in EVALUATE"] {
            assert!(page.contains(word), "{word}");
        }
    }
    fs::remove_dir_all(&here).unwrap();
}

/// A function of the user with one RETURNING item R, for the conditions and `EVALUATE` cases.
fn fn_def(name: &str, data: &str, linkage: &str, using: &str, body: &str) -> String {
    let header = if using.is_empty() { "RETURNING R".to_string() } else { format!("USING {using} RETURNING R") };
    format!("IDENTIFICATION DIVISION.\nFUNCTION-ID. {name}.\nDATA DIVISION.\n{data}LINKAGE SECTION.\n{linkage}PROCEDURE DIVISION {header}.\n{body}    GOBACK.\nEND FUNCTION {name}.\n")
}

fn numeric_fn(name: &str, result: &str, body: &str) -> String {
    fn_def(name, "", &format!("01 P PIC 9(4).\n01 R {result}.\n"), "P", body)
}

fn two_numeric_fn(name: &str, result: &str, data: &str, body: &str) -> String {
    fn_def(name, data, &format!("01 P1 PIC 9(4).\n01 P2 PIC 9(4).\n01 R {result}.\n"), "P1 P2", body)
}

/// The functions of the conditions and `EVALUATE` cases.
fn cond_functions() -> String {
    let mut out = String::new();
    out += &two_numeric_fn("ADDUP", "PIC 9(5)", "", "    COMPUTE R = P1 + P2.\n");
    out += &numeric_fn("SHOW", "PIC 9(4)", "    DISPLAY \"ACTIVATED \" P.\n    MOVE P TO R.\n");
    out += &numeric_fn("SAME", "PIC 9(4)", "    MOVE P TO R.\n");
    out += &numeric_fn("CHANGE", "PIC 9(4)", "    MOVE 3 TO P.\n    MOVE 7 TO R.\n");
    out += &numeric_fn("CHG", "PIC 9(4)", "    ADD 1 TO P.\n    MOVE P TO R.\n");
    out += &numeric_fn("ONE_R", "PIC 9(4)", "    MOVE 1 TO R.\n");
    out += &numeric_fn("PLUS1", "PIC 9(4)", "    COMPUTE R = P + 1.\n");
    out += &numeric_fn("PURE2", "PIC 9(4)", "    INITIALIZE R.\n    COMPUTE R = P + 1.\n");
    out += &fn_def("PURE3", "", "01 P PIC 9(4).\n01 R PIC 9(4).\n", "P", "    PERFORM CALC.\n    GOBACK.\nCALC.\n    COMPUTE R = P + 1.\n");
    out += &fn_def("NARROW", "WORKING-STORAGE SECTION.\n01 W PIC 9(4) VALUE 0.\n", "01 P PIC 9(4).\n01 R PIC 9(4).\n", "P", "    MOVE P TO W.\n    COMPUTE R = W + 1.\n");
    out += &fn_def("COUNT", "WORKING-STORAGE SECTION.\n01 W PIC 9(4) VALUE 0.\n", "01 R PIC 9(4).\n", "", "    ADD 1 TO W.\n    MOVE W TO R.\n");
    out += &fn_def("G", "", "01 P PIC 9(4).\n01 R PIC 9(4).\n", "P", "    DISPLAY \"G-ACTIVATED \" P.\n    MOVE 1 TO R.\n");
    out += &fn_def("TXTB", "", "01 R PIC X(4).\n", "", "    MOVE \"0005\" TO R.\n");
    out += &fn_def("TXTF", "", "01 P PIC 9(4).\n01 R PIC X(4).\n", "P", "    MOVE P TO R.\n");
    out += &fn_def("TXT12", "", "01 R PIC X(4).\n", "", "    MOVE \"12\" TO R.\n");
    out += &fn_def("GRP", "", "01 P PIC 9(4).\n01 R.\n   05 RA PIC X(2).\n   05 RB PIC X(2).\n", "P", "    MOVE \"ABCD\" TO R.\n");
    out
}

/// A main program of the conditions and `EVALUATE` cases, with the functions in front of it.
fn cond_program(functions: &str, repo: &[&str], items: &str, statements: &str) -> String {
    let repo: String = repo.iter().map(|r| format!("    FUNCTION {r}.\n")).collect();
    format!(
        "{functions}IDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nENVIRONMENT DIVISION.\nCONFIGURATION SECTION.\nREPOSITORY.\n{repo}DATA DIVISION.\nWORKING-STORAGE SECTION.\n{items}PROCEDURE DIVISION.\nM-BEGIN.\n{statements}    STOP RUN.\nEND PROGRAM M.\n"
    )
}

/// After PUREF (X K) and BUMP (X K) with STICKY-LINKAGE"2", which keep K for Q (HRCDRHCDIR6S); K is 5 then. `statement`, then K.
fn kept_program(statement: &str) -> String {
    let two = "01 P PIC 9(4).\n01 Q PIC 9(4).\n01 R PIC 9(5).\n";
    let functions = fn_def("PUREF", "", two, "P Q", "    COMPUTE R = P + Q.\n") + &fn_def("BUMP", "", two, "P Q", "    ADD 1 TO Q.\n    MOVE P TO R.\n") + &numeric_fn("CHANGE", "PIC 9(4)", "    MOVE 3 TO P.\n    MOVE 7 TO R.\n");
    let items = "01 X PIC 9(4) VALUE 5.\n01 Y PIC 9(4) VALUE 6.\n01 K PIC 9(4) VALUE 4.\n01 Z PIC 9(5) VALUE 0.\n";
    let program = cond_program(&functions, &["PUREF", "BUMP", "CHANGE"], items, &format!("    MOVE PUREF (X K) TO Z.\n    MOVE BUMP (X K) TO Z.\n    {statement}.\n    DISPLAY K.\n"));
    format!("$SET STICKY-LINKAGE\"2\"\n{program}")
}

/// The refusal of a reference to `name` which leaves out the argument for Q of `of`, itself or inside, beside `beside`.
fn left_out_beside(name: &str, of: &str, beside: &str) -> String {
    format!("not supported yet: the function {name} beside {beside}, as the argument for Q of {of} is left out there and is that of a reference before with STICKY-LINKAGE\"2\"; give the argument, or MOVE its result to an item in a statement before, and use the item")
}

/// The refusal of `kept_program`: PUREF, which leaves out Q, beside `beside`.
fn kept_refused(beside: &str) -> Ends {
    Refused(leaked(left_out_beside("PUREF", "PUREF", beside)))
}

#[test]
fn conditions_and_order() {
    let functions = cond_functions();
    let all = || vec!["ADDUP", "SHOW", "SAME", "CHANGE", "CHG", "ONE_R", "PLUS1", "PURE2", "PURE3", "NARROW", "COUNT", "G", "TXTB", "TXTF", "TXT12", "GRP"];
    let program = |repo: &[&str], items: &str, statements: &str| cond_program(&functions, repo, items, statements);
    let items = "01 A PIC 9 VALUE 0.\n01 B PIC 9 VALUE 0.\n01 X PIC 9(4) VALUE 5.\n01 Y PIC 9(4) VALUE 5.\n01 Z PIC 9(5) VALUE 0.\n";
    let mut cases = Vec::new();
    // MUF-080 (vir1742952952903, pbj1742953047391, HHPFCHPERF0H): a condition which decides before the function does not activate it.
    cases.push(case("MUF-080", program(&all(), items, "    IF A = 1 AND SHOW (X) = 5 DISPLAY \"NO\" END-IF.\n    DISPLAY \"END\".\n"), Runs("END")));
    cases.push(case("MUF-080", program(&all(), items, "    IF A = 0 OR SHOW (X) = 5 DISPLAY \"YES\" END-IF.\n"), Runs("YES")));
    let unchanged = program(&all(), items, "    IF A = 1 AND CHANGE (X) = 7 DISPLAY \"NO\" END-IF.\n    DISPLAY X.\n");
    cases.push(case("MUF-080", unchanged, Runs("0005")));
    cases.push(case("MUF-080", program(&all(), items, "    IF A = 1 AND COUNT = 2 DISPLAY \"NO\" END-IF.\n    COMPUTE Z = COUNT.\n    DISPLAY Z.\n"), Runs("00001")));
    cases.push(case("MUF-080", program(&all(), items, "    IF A = 0 OR COUNT = 2 DISPLAY \"YES\" END-IF.\n    COMPUTE Z = COUNT.\n    DISPLAY Z.\n"), Runs("YES\n00001")));
    // MUF-080: a file written in the branch which the condition does not take.
    let file_program = format!(
        "{functions}IDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nENVIRONMENT DIVISION.\nCONFIGURATION SECTION.\nREPOSITORY.\n    FUNCTION SHOW.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n    SELECT FL ASSIGN TO \"f.dat\".\nDATA DIVISION.\nFILE SECTION.\nFD FL.\n01 REC PIC X(4).\nWORKING-STORAGE SECTION.\n01 A PIC 9 VALUE 0.\n01 X PIC 9(4) VALUE 5.\nPROCEDURE DIVISION.\n    IF A = 1 AND SHOW (X) = 5\n        OPEN OUTPUT FL\n        MOVE \"ABC\" TO REC\n        WRITE REC\n        CLOSE FL\n    END-IF.\n    DISPLAY \"END\".\n    STOP RUN.\nEND PROGRAM M.\n"
    );
    // MUF-110 (vir1742952952903): OR is decided by A, AND by B; the look-alike activates it once.
    cases.push(case("MUF-110", program(&all(), items, "    MOVE 1 TO A.\n    IF A = 1 OR B = 1 AND SHOW (X) = 5 DISPLAY \"YES\" ELSE DISPLAY \"NO\" END-IF.\n"), Runs("YES")));
    cases.push(case("MUF-110", program(&all(), items, "    IF A = 1 OR B = 1 AND SHOW (X) = 5 DISPLAY \"YES\" ELSE DISPLAY \"NO\" END-IF.\n"), Runs("NO")));
    cases.push(case("MUF-110", program(&all(), items, "    MOVE 1 TO B.\n    IF A = 1 OR B = 1 AND SHOW (X) = 5 DISPLAY \"YES\" ELSE DISPLAY \"NO\" END-IF.\n"), Runs("ACTIVATED 0005\nYES")));
    // MUF-111 (pbj1742953047391, fti1742953047321): NOT and an abbreviated condition.
    cases.push(case("MUF-111", program(&all(), items, "    IF NOT (A = 1 AND SHOW (X) = 5) DISPLAY \"YES\" ELSE DISPLAY \"NO\" END-IF.\n"), Runs("YES")));
    cases.push(case("MUF-111", program(&all(), items, "    MOVE 1 TO A.\n    IF NOT (A = 1 AND SHOW (X) = 5) DISPLAY \"YES\" ELSE DISPLAY \"NO\" END-IF.\n"), Runs("ACTIVATED 0005\nNO")));
    cases.push(case("MUF-111", program(&all(), items, "    MOVE 1 TO X.\n    IF X = 1 OR SHOW (Y) DISPLAY \"YES\" ELSE DISPLAY \"NO\" END-IF.\n"), Runs("YES")));
    cases.push(case("MUF-111", program(&all(), items, "    MOVE 5 TO X.\n    IF X = 1 OR SHOW (Y) DISPLAY \"YES\" ELSE DISPLAY \"NO\" END-IF.\n"), Runs("ACTIVATED 0005\nYES")));
    // MUF-234 (vir1742952952903): an item of another simple condition is evaluated before the function; within one simple condition it is refused.
    let both = program(&all(), items, "    MOVE 1 TO X.\n    IF X = 1 AND CHANGE (X) = 7 DISPLAY \"YES\" ELSE DISPLAY \"NO\" END-IF.\n    IF CHANGE (X) = 7 AND X = 1 DISPLAY \"YES\" ELSE DISPLAY \"NO\" END-IF.\n");
    cases.extend(at_both("MUF-234", both, || Runs("YES\nNO")));
    cases.push(case("MUF-234", program(&all(), items, "    MOVE 1 TO X.\n    IF CHANGE (X) + X = 1 DISPLAY \"YES\" END-IF.\n"), Refused("not supported yet: the function CHANGE can change the operand X beside it; MOVE its result to an item in a statement before, and use the item")));
    cases.push(case("MUF-234", program(&all(), items, "    MOVE 1 TO X.\n    IF X = 1 OR CHANGE (X) DISPLAY \"YES\" END-IF.\n"), Refused("not supported yet: the function CHANGE can change the operand X beside it")));
    // MUF-235 (vir1742952952903, compatibility-guide-97): a condition-name, a class and a sign condition in front.
    let name_false = format!("{items}01 F PIC 9 VALUE 0.\n   88 F-ON VALUE 1.\n");
    let name_true = format!("{items}01 F PIC 9 VALUE 1.\n   88 F-ON VALUE 1.\n");
    cases.push(case("MUF-235", program(&all(), &name_false, "    IF F-ON AND SHOW (X) = 5 DISPLAY \"YES\" ELSE DISPLAY \"NO\" END-IF.\n"), Runs("NO")));
    cases.push(case("MUF-235", program(&all(), &name_true, "    IF F-ON AND SHOW (X) = 5 DISPLAY \"YES\" ELSE DISPLAY \"NO\" END-IF.\n"), Runs("ACTIVATED 0005\nYES")));
    let text_items = format!("{items}01 S PIC X(4) VALUE \"abcd\".\n");
    cases.push(case("MUF-235", program(&all(), &text_items, "    IF S IS NUMERIC AND SHOW (X) = 5 DISPLAY \"YES\" ELSE DISPLAY \"NO\" END-IF.\n"), Runs("NO")));
    let signed_items = format!("{items}01 N PIC S9(4) VALUE 5.\n");
    cases.push(case("MUF-235", program(&all(), &signed_items, "    IF N IS NEGATIVE AND SHOW (X) = 5 DISPLAY \"YES\" ELSE DISPLAY \"NO\" END-IF.\n"), Runs("NO")));
    cases.push(case("MUF-235", program(&all(), &signed_items, "    IF N IS POSITIVE AND SHOW (X) = 5 DISPLAY \"YES\" ELSE DISPLAY \"NO\" END-IF.\n"), Runs("ACTIVATED 0005\nYES")));
    // MUF-071 (pbj1742953047391): PERFORM UNTIL and PERFORM VARYING ... UNTIL, TEST BEFORE and WITH TEST AFTER, short-circuit in each test.
    let loop_items = format!("{items}01 I PIC 9(4) VALUE 1.\n");
    cases.push(case("MUF-071", program(&all(), &loop_items, "    PERFORM UNTIL SHOW (I) = 3\n        DISPLAY I\n        ADD 1 TO I\n    END-PERFORM.\n"), Runs("ACTIVATED 0001\n0001\nACTIVATED 0002\n0002\nACTIVATED 0003")));
    cases.push(case("MUF-071", program(&all(), &loop_items, "    PERFORM UNTIL I > 2 OR SHOW (I) = 5\n        DISPLAY I\n        ADD 1 TO I\n    END-PERFORM.\n"), Runs("ACTIVATED 0001\n0001\nACTIVATED 0002\n0002")));
    cases.push(case("MUF-071", program(&all(), &loop_items, "    PERFORM UNTIL NOT (I = 1 AND SHOW (I) = 5)\n        DISPLAY \"IN\"\n        ADD 1 TO I\n    END-PERFORM.\n"), Runs("ACTIVATED 0001")));
    cases.push(case("MUF-071", program(&all(), &loop_items, "    PERFORM VARYING I FROM 1 BY 1 UNTIL I > 2 OR SHOW (I) = 5\n        DISPLAY I\n    END-PERFORM.\n"), Runs("ACTIVATED 0001\n0001\nACTIVATED 0002\n0002")));
    cases.push(case("MUF-071", program(&all(), &loop_items, "    PERFORM WITH TEST AFTER VARYING I FROM 1 BY 1 UNTIL I > 2 OR SHOW (I) = 5\n        DISPLAY I\n    END-PERFORM.\n"), Runs("0001\nACTIVATED 0001\n0002\nACTIVATED 0002\n0003")));
    // MUF-108/109 (vir1742952952903): a condition without a reference.
    let table_items = format!("{items}01 N PIC 9 VALUE 2.\n01 I PIC 9(4) VALUE 1.\n01 TS.\n   05 T PIC 9(4) OCCURS 5 VALUE 1.\n");
    cases.push(case("MUF-108", program(&all(), &table_items, "    IF N = 1 AND T (N + 9) = 1 DISPLAY \"A\" ELSE DISPLAY \"B\" END-IF.\n"), Runs("B")));
    cases.push(case("MUF-108", program(&all(), &table_items, "    PERFORM VARYING I FROM 1 BY 1 UNTIL I > 5 OR T (I) = 9\n        CONTINUE\n    END-PERFORM.\n    DISPLAY I.\n"), Runs("0006")));
    cases.push(case("MUF-109", program(&all(), &table_items, "    IF T (N + 9) = 1 AND N = 1 DISPLAY \"A\" ELSE DISPLAY \"B\" END-IF.\n"), Stops("", "a subscript of T is 11, and has to be from 1 to 5")));
    // MUF-119 (qte1742953054580): SEARCH tests each WHEN; SEARCH ALL AT END with a function runs.
    let search_items = format!("{items}01 TS.\n   05 T PIC 9(4) OCCURS 5 INDEXED BY IX.\n");
    let search_program = program(&all(), &search_items, "    MOVE 1 TO T (1).\n    MOVE 2 TO T (2).\n    MOVE 5 TO T (3).\n    MOVE 4 TO T (4).\n    MOVE 5 TO T (5).\n    SET IX TO 1.\n    SEARCH T WHEN T (IX) = 5 OR SHOW (X) = 99\n        DISPLAY \"FOUND\"\n        DISPLAY T (IX)\n    END-SEARCH.\n");
    cases.push(case("MUF-119", search_program, Runs("ACTIVATED 0005\nACTIVATED 0005\nFOUND\n0005")));
    let search_neg = program(&all(), &search_items, "    MOVE 5 TO T (1).\n    MOVE 0 TO T (2).\n    SET IX TO 1.\n    SEARCH T WHEN NOT (T (IX) = 5) AND SHOW (X) = 5\n        DISPLAY \"FOUND\"\n    END-SEARCH.\n");
    cases.push(case("MUF-119", search_neg, Runs("ACTIVATED 0005\nFOUND")));
    let search_all_items = format!("{items}01 W PIC 9(4) VALUE 0.\n01 TS.\n   05 T PIC 9(4) OCCURS 5 ASCENDING KEY IS T INDEXED BY IX.\n");
    let search_all = program(&all(), &search_all_items, "    MOVE 1 TO T (1).\n    MOVE 2 TO T (2).\n    MOVE 3 TO T (3).\n    MOVE 4 TO T (4).\n    MOVE 5 TO T (5).\n    SEARCH ALL T AT END\n        MOVE SHOW (X) TO W\n        DISPLAY W\n    WHEN T (IX) = 9\n        DISPLAY \"FOUND\"\n    END-SEARCH.\n");
    cases.push(case("MUF-119", search_all, Runs("ACTIVATED 0005\n0005")));
    // MUF-251 (HRLHLHCLANU045F004): a reference in a subscript or a reference modification of a condition.
    cases.push(case("MUF-251", program(&all(), &table_items, "    IF Z = 1 AND T (SAME (1)) = 3 DISPLAY \"A\" END-IF.\n"), Refused("not supported yet: the function SAME in a subscript; MOVE its result to an item in a statement before, and use the item")));
    let char_items = format!("{items}01 C PIC X(4) VALUE \"1234\".\n");
    cases.push(case("MUF-251", program(&all(), &char_items, "    IF C = \"1234\" AND C (SAME (2):2) = \"xx\" DISPLAY \"A\" END-IF.\n"), Refused("not supported yet: the function SAME in a reference modification")));
    // MUF-277 (ifj1742953045882): two functions in one simple condition are refused; in separate simple conditions they run.
    cases.push(case("MUF-277", program(&all(), items, "    IF SHOW (X) + SHOW (Y) = 42 DISPLAY \"YES\" END-IF.\n"), Refused("not supported yet: the functions SHOW and SHOW in one statement; MOVE the result of the first to an item in a statement before, and use the item")));
    cases.push(case("MUF-277", program(&all(), items, "    IF SHOW (X) = 5 AND SHOW (X) = 5 DISPLAY \"YES\" END-IF.\n"), Runs("ACTIVATED 0005\nACTIVATED 0005\nYES")));
    // MUF-283 (HRLHLHCLANU045F004): PERFORM VARYING target, FROM and BY are still refused; its UNTIL runs.
    cases.push(case("MUF-283", program(&all(), &loop_items, "    PERFORM VARYING I FROM 1 BY 1 UNTIL SHOW (I) = 3\n        DISPLAY I\n    END-PERFORM.\n"), Runs("ACTIVATED 0001\n0001\nACTIVATED 0002\n0002\nACTIVATED 0003")));
    cases.push(case("MUF-283", program(&all(), &loop_items, "    PERFORM VARYING I FROM SAME (1) BY 1 UNTIL I > 3\n        DISPLAY I\n    END-PERFORM.\n"), Refused("not supported yet: the function SAME in PERFORM VARYING FROM; MOVE its result to an item in a statement before, and use the item")));
    cases.push(case("MUF-283", program(&all(), &loop_items, "    PERFORM VARYING I FROM 1 BY SAME (1) UNTIL I > 3\n        DISPLAY I\n    END-PERFORM.\n"), Refused("not supported yet: the function SAME in PERFORM VARYING FROM")));
    cases.push(case("MUF-283", program(&all(), &loop_items, "    PERFORM VARYING SAME (1) FROM 1 BY 1 UNTIL I > 3\n        DISPLAY I\n    END-PERFORM.\n"), Refused("not supported yet: the function SAME in PERFORM VARYING FROM")));
    // MUF-251 (HRLHLHCLANU045F004): a function alone is a value and no condition, also behind the combinators of a condition.
    let alone = "not supported yet: the function SHOW as the name of a condition; MOVE its result to an item in a statement before, and use the item";
    cases.push(case("MUF-251", program(&all(), items, "    IF SHOW (X) DISPLAY \"A\" END-IF.\n"), Refused(alone)));
    cases.push(case("MUF-251", program(&all(), items, "    PERFORM UNTIL SHOW (X) OR A = 1\n        ADD 1 TO A\n    END-PERFORM.\n"), Refused(alone)));
    cases.push(case("MUF-251", program(&all(), items, "    EVALUATE SHOW (X) AND A = 0 WHEN TRUE DISPLAY \"A\" END-EVALUATE.\n"), Refused(alone)));
    // The way out of the two refusals (qte1742953054580, ifj1742953045882): the results go to items first.
    cases.push(case("MUF-119", program(&all(), &search_all_items, "    MOVE 1 TO T (1).\n    MOVE 2 TO T (2).\n    MOVE 3 TO T (3).\n    MOVE 4 TO T (4).\n    MOVE 5 TO T (5).\n    MOVE SAME (X) TO W.\n    SET IX TO 1.\n    SEARCH ALL T WHEN T (IX) = W\n        DISPLAY \"FOUND\"\n    END-SEARCH.\n"), Runs("FOUND")));
    cases.push(case("MUF-277", program(&all(), items, "    MOVE ADDUP (1 2) TO Z.\n    IF Z + ADDUP (3 4) = 10 DISPLAY \"YES\" END-IF.\n"), Runs("YES")));
    // MUF-410 (fti1742953047321, pbj1742953047391): the subject which is left out is inserted, and activated again.
    let twice = "ACTIVATED 0005\nACTIVATED 0005\nYES";
    let yes = |id, statement: &str, ends| case(id, program(&all(), items, &format!("    {statement}.\n")), ends);
    let if_yes = |condition: &str| format!("IF {condition} DISPLAY \"YES\" ELSE DISPLAY \"NO\" END-IF");
    cases.push(yes("MUF-410", &if_yes("SHOW (X) = 1 OR 5"), Runs(twice)));
    cases.push(yes("MUF-410", &if_yes("SHOW (X) = 5 OR 1"), Runs("ACTIVATED 0005\nYES")));
    cases.push(yes("MUF-410", &if_yes("NOT SHOW (X) = 5 OR 5"), Runs(twice)));
    // MUF-411 (pbj1742953047391): behind a part which is left out, the last part activates the function by itself; and the loop.
    cases.push(yes("MUF-411", &if_yes("A = 1 AND SHOW (X) = 1 OR 5"), Runs("ACTIVATED 0005\nYES")));
    cases.push(yes("MUF-411", &format!("MOVE 1 TO A.\n    {}", if_yes("A = 1 AND SHOW (X) = 1 OR 5")), Runs(twice)));
    cases.push(case("MUF-411", program(&all(), &format!("{items}01 I PIC 9(4) VALUE 1.\n"), "    PERFORM UNTIL SHOW (I) = 2 OR 3\n        ADD 1 TO I\n    END-PERFORM.\n"), Runs("ACTIVATED 0001\nACTIVATED 0001\nACTIVATED 0002")));
    cases.push(yes("MUF-411", &format!("MOVE SHOW (X) TO Z.\n    {}", if_yes("A = 1 AND Z = 1 OR 5")), Runs("ACTIVATED 0005\nYES")));
    // MUF-412 (fti1742953047321): a function which only computes cannot change the inserted subject.
    cases.push(yes("MUF-412", &if_yes("ADDUP (X Y) = 1 OR 10"), Runs("YES")));
    cases.push(yes("MUF-412", &if_yes("X = 1 OR ADDUP (X Y)"), Runs("NO")));
    // MUF-413 (fti1742953047321): parentheses change nothing at the insertion.
    cases.push(yes("MUF-413", &if_yes("SHOW (X) (= 1 OR > 4)"), Runs(twice)));
    cases.push(yes("MUF-413", &if_yes("SHOW (X) = (1 OR 5)"), Runs(twice)));
    // MUF-414 (pbj1742953047391): within one relation no page tells the order.
    let beside = |name: &str| leaked(format!("not supported yet: the function {name} can change the operand X beside it; MOVE its result to an item in a statement before, and use the item"));
    let two = |a: &str, b: &str| leaked(format!("not supported yet: the functions {a} and {b} in one statement; MOVE the result of the first to an item in a statement before, and use the item"));
    cases.push(yes("MUF-414", &if_yes("SHOW (X) = 1 OR SHOW (Y)"), Refused(two("SHOW", "SHOW"))));
    cases.push(yes("MUF-414", &if_yes("SHOW (X) = 1 OR X"), Refused(beside("SHOW"))));
    cases.push(yes("MUF-414", &if_yes("X = 1 OR CHANGE (X)"), Refused(beside("CHANGE"))));
    cases.push(yes("MUF-414", &if_yes("ADDUP (X X) = 1 OR SHOW (Y)"), Runs("ACTIVATED 0005\nNO")));
    cases.push(yes("MUF-414", &format!("MOVE SHOW (X) TO Z.\n    {}", if_yes("Z = 1 OR SHOW (Y)")), Runs(twice)));
    // MUF-431 (HRCDRHCDIR6S): a function in the inserted subject which has an argument of a reference before, beside another one.
    let kept = |condition: &str, ends| case("MUF-431", kept_program(&if_yes(condition)), ends);
    cases.push(kept("PUREF (X) = 1 OR CHANGE (K)", kept_refused("CHANGE (K)")));
    cases.push(kept("CHANGE (K) = 1 OR PUREF (X)", kept_refused("CHANGE (K)")));
    cases.push(kept("PUREF (X) = 1 OR BUMP (Y)", kept_refused("BUMP (Y)")));
    cases.push(kept("PUREF (X K) = 1 OR CHANGE (K)", Refused("the function CHANGE can change the operand K beside it")));
    cases.push(kept("PUREF (X) = 1 OR CHANGE (Y)", kept_refused("CHANGE (Y)")));
    cases.push(kept("PUREF (X) = 1 OR PUREF (Y)", kept_refused("PUREF (Y)")));
    cases.push(kept("PUREF (X) = 1 OR CHANGE (K) = 7", Runs("YES\n0003")));
    cases.push(case("MUF-431", kept_program(&format!("MOVE CHANGE (K) TO Z.\n    {}", if_yes("PUREF (X) = 8 OR Z"))), Runs("YES\n0003")));
    let unkept = kept_program(&if_yes("PUREF (X) = 1 OR CHANGE (K)")).replace("$SET STICKY-LINKAGE\"2\"\n", "").replace("COMPUTE R = P + Q", "MOVE P TO R");
    cases.push(case("MUF-431", unkept, Runs("NO\n0003")));
    // MUF-415 (fti1742953047321): a complete simple condition has no subject which is left out.
    let complete = format!("{items}01 F PIC 9 VALUE 1.\n   88 F-ON VALUE 1.\n");
    for condition in ["X = 5 AND CHANGE (X) IS POSITIVE", "A = 2 AND SHOW (X) = 1 OR B IS NUMERIC", "A = 2 AND SHOW (X) = 1 OR F-ON"] {
        cases.push(case("MUF-415", program(&all(), &complete, &format!("    {}.\n", if_yes(condition))), Runs("YES")));
    }
    // MUF-424 (fti1742953047321): the same in a WHEN and in SEARCH.
    cases.push(yes("MUF-424", "EVALUATE TRUE WHEN SHOW (X) = 1 OR 5 DISPLAY \"YES\" END-EVALUATE", Runs(twice)));
    cases.push(case("MUF-424", program(&all(), &format!("{items}01 TS.\n   05 T PIC 9(4) OCCURS 5 INDEXED BY IX.\n"), "    MOVE 9 TO T (1).\n    MOVE 5 TO T (2).\n    SET IX TO 1.\n    SEARCH T WHEN SHOW (X) = 1 OR T (IX)\n        DISPLAY \"FOUND\"\n    END-SEARCH.\n"), Runs("ACTIVATED 0005\nACTIVATED 0005\nACTIVATED 0005\nACTIVATED 0005\nFOUND")));
    // MUF-426 (qte1742953054580): each WHEN of SEARCH activates its own function for each element which is tested.
    let table = "01 X PIC 9(4) VALUE 9.\n01 Y PIC 9(4) VALUE 2.\n01 TS.\n   05 T PIC 9(4) OCCURS 3 INDEXED BY IX.\n";
    let fill = "    MOVE 1 TO T (1).\n    MOVE 2 TO T (2).\n    MOVE 3 TO T (3).\n    SET IX TO 1.\n";
    cases.push(case("MUF-426", program(&all(), table, &format!("{fill}    SEARCH T\n        WHEN T (IX) = SHOW (X) DISPLAY \"X\"\n        WHEN T (IX) = SHOW (Y) DISPLAY \"Y\"\n    END-SEARCH.\n")), Runs("ACTIVATED 0009\nACTIVATED 0002\nACTIVATED 0009\nACTIVATED 0002\nY")));
    // MUF-427 (pbj1742953047391): VARYING with AFTER, a function in each UNTIL.
    let counters = "01 I PIC 9(4).\n01 J PIC 9(4).\n";
    let nested = "    PERFORM VARYING I FROM 1 BY 1 UNTIL SHOW (I) = 3\n            AFTER J FROM 1 BY 1 UNTIL SHOW (J) = 2\n        DISPLAY I J\n    END-PERFORM.\n";
    cases.push(case("MUF-427", program(&all(), counters, nested), Runs("ACTIVATED 0001\nACTIVATED 0001\n00010001\nACTIVATED 0002\nACTIVATED 0002\nACTIVATED 0001\n00020001\nACTIVATED 0002\nACTIVATED 0003")));
    // MUF-429 (fti1742953047321): the first object in parentheses has the subject which is left out.
    cases.push(yes("MUF-429", &if_yes("SHOW (X) (= SHOW (Y) OR 5)"), Refused(two("SHOW", "SHOW"))));
    cases.push(yes("MUF-429", &if_yes("ADDUP (X X) (= SHOW (Y) OR 10)"), Runs("ACTIVATED 0005\nYES")));
    // MUF-430 (HRLHLHPDF903, general rule 4; HRLHLHPDF60H): a class-name alone is a partial expression, so each WHEN activates the subject.
    let lettered = fn_def("SHOWX", "", "01 P PIC 9(4).\n01 R PIC X(4).\n", "P", "    DISPLAY \"ACTIVATED \" P.\n    MOVE P TO R.\n");
    let classes = cond_program(&lettered, &["SHOWX"], items, "    EVALUATE SHOWX (X) WHEN LETTERS DISPLAY \"NO\" WHEN DIGITS DISPLAY \"YES\" END-EVALUATE.\n")
        .replace("REPOSITORY.\n", "SPECIAL-NAMES.\n    CLASS LETTERS IS \"A\" THRU \"Z\"\n    CLASS DIGITS IS \"0\" THRU \"9\".\nREPOSITORY.\n");
    cases.push(case("MUF-430", classes, Runs("ACTIVATED 0005\nACTIVATED 0005\nYES")));
    all_hold("conditions", cases);
    // MUF-080: the file of the branch which is not taken is not written.
    // MUF-428 (vir1742952952903): with USE FOR DEBUGGING of an item of the condition, a split UNTIL runs the section after each test.
    let debugged = format!(
        "{}IDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nENVIRONMENT DIVISION.\nCONFIGURATION SECTION.\nSOURCE-COMPUTER. PC WITH DEBUGGING MODE.\nREPOSITORY.\n    FUNCTION SHOW.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 I PIC 9(4) VALUE 1.\nPROCEDURE DIVISION.\nDECLARATIVES.\nDBG SECTION.\n    USE FOR DEBUGGING ON ALL REFERENCES OF I.\nDBG-P.\n    DISPLAY \"DEBUG\".\nEND DECLARATIVES.\nM SECTION.\nM-P.\n    PERFORM UNTIL I = 3 OR SHOW (I) = 9\n        ADD 1 TO I\n    END-PERFORM.\n    STOP RUN.\nEND PROGRAM M.\n",
        numeric_fn("SHOW", "PIC 9(4)", "    DISPLAY \"ACTIVATED \" P.\n    MOVE P TO R.\n")
    );
    run_and_compiled("conditions-debugging", "MUF-428", &debugged, &["--debugging"], "ACTIVATED 0001\nDEBUG\nDEBUG\nACTIVATED 0002\nDEBUG\nDEBUG\nDEBUG", "f.dat");
    run_and_compiled("conditions-file", "MUF-080", &file_program, &[], "END", "f.dat");
}

#[test]
fn evaluate_without_points() {
    let functions = cond_functions();
    let all = ["ADDUP", "SHOW", "SAME", "CHANGE", "CHG", "ONE_R", "PLUS1", "PURE2", "PURE3", "NARROW", "COUNT", "G", "TXTB", "TXTF", "TXT12", "GRP"];
    let program = |items: &str, statements: &str| cond_program(&functions, &all, items, statements);
    let items = "01 A PIC 9 VALUE 1.\n01 X PIC 9(4) VALUE 5.\n01 Y PIC 9(4) VALUE 5.\n01 Z PIC 9(5) VALUE 0.\n";
    let fail = |name: &str| leaked(format!("not supported yet: the function {name} in EVALUATE; MOVE its result to an item in a statement before, and use the item"));
    let mut cases = Vec::new();
    // MUF-249 (HRLHLHPDF903, vir1742952952903): a WHEN condition behind a matching WHEN is not activated.
    cases.push(case("MUF-249", program(items, "    EVALUATE TRUE WHEN A = 1 DISPLAY \"ONE\" WHEN SHOW (X) = 5 DISPLAY \"NO\" END-EVALUATE.\n"), Runs("ONE")));
    cases.push(case("MUF-249", program(items, "    MOVE 2 TO A.\n    EVALUATE TRUE WHEN A = 1 DISPLAY \"ONE\" WHEN SHOW (X) = 5 DISPLAY \"TWO\" END-EVALUATE.\n"), Runs("ACTIVATED 0005\nTWO")));
    cases.push(case("MUF-249", program(items, "    EVALUATE TRUE WHEN FALSE DISPLAY \"NO\" WHEN TRUE DISPLAY \"YES\" WHEN SHOW (X) = 5 DISPLAY \"NO\" END-EVALUATE.\n"), Runs("YES")));
    cases.push(case("MUF-249", program(items, "    EVALUATE FALSE WHEN TRUE DISPLAY \"NO\" WHEN FALSE DISPLAY \"YES\" WHEN SHOW (X) = 5 DISPLAY \"NO\" END-EVALUATE.\n"), Runs("YES")));
    cases.push(case("MUF-249", program(items, "    EVALUATE TRUE WHEN ANY DISPLAY \"YES\" WHEN SHOW (X) = 5 DISPLAY \"NO\" END-EVALUATE.\n"), Runs("YES")));
    cases.push(case("MUF-249", program(items, "    EVALUATE FALSE WHEN ANY DISPLAY \"YES\" WHEN SHOW (X) = 5 DISPLAY \"NO\" END-EVALUATE.\n"), Runs("YES")));
    cases.push(case("MUF-249", program(items, "    EVALUATE (A = 1) WHEN ANY DISPLAY \"YES\" WHEN SHOW (X) = 5 DISPLAY \"NO\" END-EVALUATE.\n"), Runs("YES")));
    cases.push(case("MUF-249", program(items, "    EVALUATE FALSE WHEN SHOW (X) = 99 DISPLAY \"NO\" WHEN TRUE DISPLAY \"YES\" END-EVALUATE.\n"), Runs("ACTIVATED 0005\nNO")));
    cases.push(case("MUF-249", program(items, "    EVALUATE FALSE WHEN SHOW (X) = 5 DISPLAY \"YES\" WHEN OTHER DISPLAY \"OTHER\" END-EVALUATE.\n"), Runs("ACTIVATED 0005\nOTHER")));
    cases.push(case("MUF-249", program(items, "    EVALUATE TRUE WHEN = 1 DISPLAY \"A\" END-EVALUATE.\n"), Refused("a value cannot be compared with a condition")));
    cases.push(case("MUF-249", program(items, "    EVALUATE FALSE WHEN = 1 DISPLAY \"A\" END-EVALUATE.\n"), Refused("a value cannot be compared with a condition")));
    cases.push(case("MUF-249", program(items, "    EVALUATE (A = 1) WHEN = SHOW (X) DISPLAY \"A\" END-EVALUATE.\n"), Refused("a value cannot be compared with a condition")));
    cases.push(case("MUF-249", program(items, "    EVALUATE TRUE WHEN NUMERIC DISPLAY \"A\" END-EVALUATE.\n"), Refused("a value cannot be compared with a condition")));
    cases.push(case("MUF-249", program(items, "    MOVE 2 TO A.\n    EVALUATE TRUE WHEN SHOW (X) = 1 WHEN A = 2 WHEN SHOW (X) = 5 DISPLAY \"HIT\" WHEN OTHER DISPLAY \"OTHER\" END-EVALUATE.\n"), Runs("ACTIVATED 0005\nHIT")));
    cases.push(case("MUF-249", program(items, "    MOVE 0 TO A.\n    EVALUATE TRUE WHEN A = 1 WHEN SHOW (X) = 5 WHEN OTHER DISPLAY \"OTHER\" END-EVALUATE.\n"), Runs("ACTIVATED 0005\nOTHER")));
    cases.push(case("MUF-249", program(items, "    MOVE 1 TO A.\n    EVALUATE TRUE WHEN A = 1 WHEN SHOW (X) = 5 WHEN OTHER DISPLAY \"OTHER\" END-EVALUATE.\n"), Runs("OTHER")));
    cases.push(case("MUF-249", program(items, "    EVALUATE TRUE WHEN SHOW (X) = 5 WHEN A = 1 END-EVALUATE.\n"), Refused("the last WHEN has no statements")));
    cases.push(case("MUF-249", program(items, "    EVALUATE TRUE WHEN SHOW (X) = 5 WHEN OTHER END-EVALUATE.\n"), Runs("ACTIVATED 0005")));
    cases.push(case("MUF-249", program(items, "    MOVE 12 TO X.\n    EVALUATE A = 1 AND SHOW (X) = 12 WHEN TRUE DISPLAY \"YES\" WHEN OTHER DISPLAY \"NO\" END-EVALUATE.\n"), Runs("ACTIVATED 0012\nYES")));
    cases.push(case("MUF-083", program(items, "    MOVE 12 TO X.\n    EVALUATE A = 1 AND SHOW (X) = 12 WHEN FALSE DISPLAY \"NO\" WHEN TRUE DISPLAY \"YES\" END-EVALUATE.\n"), Stops("ACTIVATED 0012", fail("SHOW"))));
    cases.push(case("MUF-269", program(items, "    EVALUATE SHOW (X) = 5 AND COUNT = 1 WHEN TRUE DISPLAY \"YES\" WHEN OTHER DISPLAY \"NO\" END-EVALUATE.\n"), Runs("ACTIVATED 0005\nYES")));
    cases.push(case("MUF-277", program(items, "    EVALUATE SHOW (X) + SHOW (X) = 10 WHEN TRUE DISPLAY \"YES\" END-EVALUATE.\n"), Refused("not supported yet: the functions SHOW and SHOW in one statement; MOVE the result of the first to an item in a statement before, and use the item")));
    // MUF-249/MUF-250 (HRLHLHPDF903): partial-expression objects of a value subject are split at AND/OR/NOT.
    cases.push(case("MUF-249", program(items, "    EVALUATE A WHEN = 1 OR SHOW (X) DISPLAY \"ONE\" WHEN OTHER DISPLAY \"OTHER\" END-EVALUATE.\n"), Runs("ONE")));
    cases.push(case("MUF-250", program(items, "    MOVE 0 TO A.\n    EVALUATE A WHEN = 1 OR SHOW (X) DISPLAY \"ONE\" WHEN OTHER DISPLAY \"OTHER\" END-EVALUATE.\n"), Runs("ACTIVATED 0005\nOTHER")));
    let text_items = format!("{items}01 T PIC X(2) VALUE \"AB\".\n");
    cases.push(case("MUF-249", program(&text_items, "    EVALUATE T WHEN IS NUMERIC DISPLAY \"NUM\" WHEN TXTF (X) DISPLAY \"NO\" WHEN OTHER DISPLAY \"ALPHA\" END-EVALUATE.\n"), Runs("ALPHA")));
    let sign_items = format!("{items}01 N PIC S9(4) VALUE -5.\n");
    cases.push(case("MUF-249", program(&sign_items, "    EVALUATE N WHEN POSITIVE DISPLAY \"POS\" WHEN PLUS1 (X) DISPLAY \"NO\" WHEN OTHER DISPLAY \"OTHER\" END-EVALUATE.\n"), Runs("OTHER")));
    cases.push(case("MUF-249", program(&text_items, "    EVALUATE T WHEN NOT NUMERIC DISPLAY \"NOTNUM\" WHEN TXTF (X) DISPLAY \"NO\" END-EVALUATE.\n"), Runs("NOTNUM")));
    // MUF-250 (HRLHLHPDF903, vir1742952952903): pure functions; every subject held once; text and group results.
    let sum_items = "01 A PIC 9 VALUE 1.\n01 X PIC 9(4) VALUE 12.\n01 Y PIC 9(4) VALUE 30.\n01 Z PIC 9(5) VALUE 0.\n";
    cases.extend(at_both("MUF-250", program(sum_items, "    EVALUATE ADDUP (X Y) WHEN 41 DISPLAY \"NO\" WHEN 42 DISPLAY \"YES\" END-EVALUATE.\n"), || Runs("YES")));
    cases.extend(at_both("MUF-250", program(sum_items, "    EVALUATE 42 WHEN 41 DISPLAY \"NO\" WHEN ADDUP (X Y) DISPLAY \"YES\" END-EVALUATE.\n"), || Runs("YES")));
    cases.push(case("MUF-250", program(sum_items, "    EVALUATE ADDUP (X Y) WHEN 41 DISPLAY \"NO\" WHEN ANY DISPLAY \"YES\" END-EVALUATE.\n"), Runs("YES")));
    cases.push(case("MUF-250", program(items, "    EVALUATE PURE2 (X) WHEN 6 DISPLAY \"YES\" WHEN 7 DISPLAY \"NO\" END-EVALUATE.\n"), Runs("YES")));
    cases.push(case("MUF-250", program(items, "    EVALUATE 6 WHEN PURE3 (X) DISPLAY \"YES\" WHEN OTHER DISPLAY \"NO\" END-EVALUATE.\n"), Runs("YES")));
    cases.push(case("MUF-250", program(sum_items, "    EVALUATE Y + ADDUP (X X) WHEN 54 DISPLAY \"YES\" WHEN OTHER DISPLAY \"NO\" END-EVALUATE.\n"), Runs("YES")));
    let part_items = format!("{items}01 C PIC X(4) VALUE \"1234\".\n");
    cases.push(case("MUF-250", program(&part_items, "    EVALUATE C (1:2) WHEN TXT12 DISPLAY \"YES\" WHEN OTHER DISPLAY \"NO\" END-EVALUATE.\n"), Runs("YES")));
    cases.push(case("MUF-250", program(items, "    EVALUATE TXTF (X) WHEN \"0005\" DISPLAY \"YES\" WHEN OTHER DISPLAY \"NO\" END-EVALUATE.\n"), Runs("YES")));
    cases.push(case("MUF-250", program(items, "    EVALUATE \"0005\" WHEN TXTF (X) DISPLAY \"YES\" WHEN OTHER DISPLAY \"NO\" END-EVALUATE.\n"), Runs("YES")));
    cases.push(case("MUF-250", program(items, "    EVALUATE GRP (X) WHEN \"ABCD\" DISPLAY \"YES\" WHEN OTHER DISPLAY \"NO\" END-EVALUATE.\n"), Runs("YES")));
    cases.push(case("MUF-250", program(items, "    EVALUATE \"ABCD\" WHEN GRP (X) DISPLAY \"YES\" WHEN OTHER DISPLAY \"NO\" END-EVALUATE.\n"), Runs("YES")));
    // MUF-269 (HRLHLHPDF903): ALSO objects evaluated left to right; an object behind one which does not match is not activated.
    let also_items = "01 A PIC 9 VALUE 0.\n01 X PIC 9(4) VALUE 5.\n01 Y PIC 9(4) VALUE 5.\n01 Z PIC 9(5) VALUE 0.\n";
    let also = "    EVALUATE A ALSO TRUE WHEN 1 THRU SHOW (X) ALSO G (X) = 1 DISPLAY \"ONE\" WHEN 2 ALSO TRUE DISPLAY \"TWO\" WHEN 3 ALSO ANY DISPLAY \"THREE\" END-EVALUATE.\n";
    cases.push(case("MUF-269", program(also_items, also), Runs("ACTIVATED 0005")));
    cases.push(case("MUF-269", program(&format!("{also_items}"), &format!("    MOVE 2 TO A.\n{also}")), Runs("ACTIVATED 0005\nG-ACTIVATED 0005\nONE")));
    // MUF-270 (vir1742952952903): one activation when the first WHEN matches or there is one WHEN only.
    cases.push(case("MUF-270", program(items, "    EVALUATE COUNT WHEN 1 DISPLAY \"ONE\" WHEN 2 DISPLAY \"TWO\" END-EVALUATE.\n"), Runs("ONE")));
    cases.push(case("MUF-270", program(items, "    EVALUATE COUNT WHEN 1 DISPLAY \"ONE\" END-EVALUATE.\n"), Runs("ONE")));
    cases.push(case("MUF-270", program(items, "    EVALUATE COUNT WHEN 1 COMPUTE Z = COUNT DISPLAY Z END-EVALUATE.\n"), Runs("00002")));
    cases.push(case("MUF-270", program(items, "    EVALUATE SHOW (X) WHEN 5 DISPLAY \"ONE\" END-EVALUATE.\n"), Runs("ACTIVATED 0005\nONE")));
    // MUF-083 (HRLHLHPDF903, vir1742952952903): the pages differ when the second WHEN is reached.
    cases.push(case("MUF-083", program(items, "    EVALUATE COUNT WHEN 5 DISPLAY \"NO\" WHEN 2 DISPLAY \"YES\" END-EVALUATE.\n"), Stops("", &fail("COUNT"))));
    cases.push(case("MUF-083", program(items, "    EVALUATE NARROW (X) WHEN 5 DISPLAY \"NO\" WHEN 6 DISPLAY \"YES\" END-EVALUATE.\n"), Stops("", &fail("NARROW"))));
    cases.push(case("MUF-083", program(items, "    MOVE COUNT TO Z.\n    EVALUATE Z WHEN 5 DISPLAY \"NO\" WHEN 1 DISPLAY \"YES\" END-EVALUATE.\n"), Runs("YES")));
    // MUF-287 (HRLHLHPDF903, vir1742952952903): an object behind a matching WHEN; pure functions run, one which stores a temporary stops.
    cases.push(case("MUF-287", program(items, "    EVALUATE A WHEN 1 DISPLAY \"ONE\" WHEN SHOW (X) DISPLAY \"NO\" END-EVALUATE.\n"), Stops("", &fail("SHOW"))));
    cases.push(case("MUF-287", program(items, "    EVALUATE A WHEN 1 DISPLAY \"ONE\" WHEN ADDUP (X Y) DISPLAY \"NO\" END-EVALUATE.\n"), Runs("ONE")));
    cases.push(case("MUF-287", program(items, "    EVALUATE A WHEN 1 DISPLAY \"ONE\" WHEN PURE2 (X) DISPLAY \"NO\" END-EVALUATE.\n"), Runs("ONE")));
    cases.push(case("MUF-287", program(items, "    EVALUATE A WHEN 1 DISPLAY \"ONE\" WHEN PURE3 (X) DISPLAY \"NO\" END-EVALUATE.\n"), Runs("ONE")));
    cases.push(case("MUF-287", program(items, "    EVALUATE A WHEN 1 DISPLAY \"ONE\" WHEN NARROW (X) DISPLAY \"NO\" END-EVALUATE.\n"), Stops("", &fail("NARROW"))));
    // MUF-293 (HRLHLHPDF903): a function which changes its argument behind a matching WHEN stops; EXTERNAL and RETURN-CODE are refused in the function.
    let xt = fn_def("XT", "WORKING-STORAGE SECTION.\n01 E PIC 9(4) EXTERNAL.\n", "01 P PIC 9(4).\n01 R PIC 9(4).\n", "P", "    MOVE P TO R.\n");
    cases.push(case("MUF-293", cond_program(&xt, &["XT"], items, "    EVALUATE XT (X) WHEN 1 DISPLAY \"YES\" END-EVALUATE.\n"), Refused("not supported yet: the function XT has the EXTERNAL item E; pass it as an argument")));
    let rt = fn_def("RT", "", "01 P PIC 9(4).\n01 R PIC 9(4).\n", "P", "    MOVE 1 TO RETURN-CODE.\n    MOVE P TO R.\n");
    cases.push(case("MUF-293", cond_program(&rt, &["RT"], items, "    EVALUATE RT (X) WHEN 1 DISPLAY \"YES\" END-EVALUATE.\n"), Refused("not supported yet: the function RT uses RETURN-CODE")));
    // MUF-083 (vir1742952952903): a function which reads a volatile name does more than compute.
    let random = fn_def("RND", "", "01 P PIC 9(4).\n01 R PIC 9(8).\n", "P", "    MOVE FUNCTION CURRENT-DATE (1:8) TO R.\n");
    cases.push(case("MUF-287", cond_program(&random, &["RND"], items, "    EVALUATE A WHEN 1 DISPLAY \"ONE\" WHEN RND (X) DISPLAY \"NO\" END-EVALUATE.\n"), Stops("", fail("RND"))));
    // MUF-287 (HRLHLHPDF903): a PERFORM VARYING writes its control item.
    let varying = fn_def("VAR", "WORKING-STORAGE SECTION.\n01 I PIC 9.\n", "01 P PIC 9(4).\n01 R PIC 9(4).\n", "P", "    PERFORM VARYING I FROM 1 BY 1 UNTIL I > 2\n        MOVE P TO R\n    END-PERFORM.\n");
    cases.push(case("MUF-083", cond_program(&varying, &["VAR"], items, "    EVALUATE A WHEN 1 DISPLAY \"ONE\" WHEN VAR (X) DISPLAY \"NO\" END-EVALUATE.\n"), Stops("", fail("VAR"))));
    cases.push(case("MUF-083", program(items, "    MOVE 0 TO A.\n    MOVE 12 TO X.\n    EVALUATE A = 1 AND SHOW (X) = 12 WHEN TRUE DISPLAY \"NO\" WHEN FALSE DISPLAY \"YES\" END-EVALUATE.\n"), Stops("", fail("SHOW"))));
    cases.push(case("MUF-293", program(items, "    EVALUATE A WHEN 1 DISPLAY \"ONE\" WHEN CHANGE (X) DISPLAY \"NO\" END-EVALUATE.\n"), Stops("", fail("CHANGE"))));
    let on = |id, items: &str, statements: &str, ends| case(id, program(items, &format!("    {statements}.\n")), ends);
    let evaluate = |parts: &str| format!("EVALUATE {parts} END-EVALUATE");
    // MUF-416 (HRLHLHPDF903, general rule 1): nothing is copied, so a subject is compared as without a function.
    let wide = format!("{items}01 N PIC 9(12) VALUE 2.\n01 C PIC X(4) VALUE \"abcd\".\n01 K PIC 9 VALUE 2.\n01 GV.\n   05 E PIC X OCCURS 1 TO 4 DEPENDING ON K VALUE \"a\".\n01 PT USAGE POINTER VALUE NULL.\n");
    for (parts, shows) in [
        ("X / 2 WHEN 2 DISPLAY \"TWO\" WHEN SHOW (Y) DISPLAY \"NO\" WHEN 2.5 DISPLAY \"HALF\"", "ACTIVATED 0005\nHALF"),
        ("X / 2 WHEN 2.5 DISPLAY \"HALF\" WHEN ADDUP (X Y) DISPLAY \"NO\"", "HALF"),
        ("X ** 2 WHEN 25 DISPLAY \"YES\" WHEN ADDUP (X Y) DISPLAY \"NO\"", "YES"),
        ("N * N * N WHEN 8 DISPLAY \"EIGHT\" WHEN ADDUP (X Y) DISPLAY \"NO\"", "EIGHT"),
        ("FUNCTION UPPER-CASE (C) WHEN TXTF (X) DISPLAY \"NO\" WHEN \"ABCD\" DISPLAY \"UP\"", "UP"),
        ("GV WHEN TXTF (X) DISPLAY \"NO\" WHEN \"aa\" DISPLAY \"GROUP\"", "GROUP"),
        ("PT ALSO SHOW (X) WHEN NULL ALSO 5 DISPLAY \"YES\"", "ACTIVATED 0005\nYES"),
    ] {
        cases.push(on("MUF-416", &wide, &evaluate(parts), Runs(shows)));
    }
    let beside = |name: &str, operand: &str| leaked(format!("not supported yet: the function {name} can change the operand {operand} beside it; MOVE its result to an item in a statement before, and use the item"));
    let two = |a: &str, b: &str| leaked(format!("not supported yet: the functions {a} and {b} in one statement; MOVE the result of the first to an item in a statement before, and use the item"));
    let moved = |function: &str, parts: &str| format!("MOVE {function} TO Z.\n    {}", evaluate(parts));
    // MUF-417 (HRLHLHPDF903, vir1742952952903): an item which a subject reads and an object's function changes (the pages differ).
    let named = format!("{items}01 G4 PIC 9(4) VALUE 5.\n   88 G-ON VALUE 5.\n");
    for (parts, operand) in [
        ("X WHEN CHANGE (X) DISPLAY \"A\" WHEN 3 DISPLAY \"B\" WHEN 5 DISPLAY \"C\"", "X"),
        ("X + 1 WHEN CHANGE (X) DISPLAY \"A\"", "X"),
        ("ADDUP (X Y) WHEN CHANGE (X) DISPLAY \"A\" WHEN 8 DISPLAY \"B\" WHEN 10 DISPLAY \"C\"", "X"),
        ("X = 5 WHEN CHANGE (X) = 1 DISPLAY \"A\" WHEN TRUE DISPLAY \"B\"", "X"),
        ("TRUE ALSO X WHEN CHANGE (X) = 7 ALSO 5 DISPLAY \"A\"", "X"),
    ] {
        cases.push(on("MUF-417", items, &evaluate(parts), Refused(beside("CHANGE", operand))));
    }
    cases.push(on("MUF-417", &named, &evaluate("G-ON WHEN CHANGE (G4) = 1 DISPLAY \"A\" WHEN TRUE DISPLAY \"B\""), Refused(beside("CHANGE", "G-ON"))));
    cases.push(on("MUF-417", items, &evaluate("X ALSO TRUE WHEN 5 ALSO CHANGE (X) = 7 DISPLAY \"YES\""), Runs("YES")));
    cases.push(on("MUF-417", items, &evaluate("X WHEN ADDUP (X Y) DISPLAY \"A\" WHEN 5 DISPLAY \"FIVE\""), Runs("FIVE")));
    cases.push(on("MUF-417", items, &moved("CHANGE (X)", "X WHEN Z DISPLAY \"A\" WHEN 3 DISPLAY \"THREE\""), Runs("THREE")));
    // MUF-418 (HRLHLHPDF903, vir1742952952903).
    cases.push(on("MUF-418", items, &evaluate("X ALSO CHANGE (X) WHEN 5 ALSO 7 DISPLAY \"A\""), Refused(beside("CHANGE", "X"))));
    cases.push(on("MUF-418", items, &evaluate("CHANGE (X) WHEN X + 2 DISPLAY \"A\""), Refused(beside("CHANGE", "X"))));
    cases.push(on("MUF-418", items, &evaluate("CHANGE (X) ALSO X WHEN 7 ALSO 3 DISPLAY \"YES\""), Runs("YES")));
    cases.push(on("MUF-418", items, &moved("CHANGE (X)", "X ALSO Z WHEN 3 ALSO 7 DISPLAY \"YES\""), Runs("YES")));
    cases.push(on("MUF-418", items, &moved("CHANGE (X)", "Z WHEN X + 4 DISPLAY \"YES\""), Runs("YES")));
    // MUF-419 (HRLHLHPDF903, vir1742952952903): two functions of a subject and an object which no page orders.
    cases.push(on("MUF-419", items, &evaluate("COUNT WHEN COUNT - 1 DISPLAY \"A\""), Refused(two("COUNT", "COUNT"))));
    cases.push(on("MUF-419", items, &evaluate("A ALSO SHOW (X) WHEN COUNT ALSO 5 DISPLAY \"A\""), Refused(two("SHOW", "COUNT"))));
    cases.push(on("MUF-419", items, &evaluate("SHOW (X) ALSO 5 WHEN 5 ALSO SHOW (Y) DISPLAY \"YES\""), Runs("ACTIVATED 0005\nACTIVATED 0005\nYES")));
    cases.push(on("MUF-419", items, &evaluate("ADDUP (X X) WHEN SHOW (Y) DISPLAY \"A\" WHEN OTHER DISPLAY \"OTHER\""), Runs("ACTIVATED 0005\nOTHER")));
    cases.push(on("MUF-419", items, &moved("COUNT", "Z WHEN COUNT - 1 DISPLAY \"YES\""), Runs("YES")));
    // MUF-420 (HRLHLHPDF903, vir1742952952903): behind an object which does not match, one page has evaluated it and the other has not.
    let zero = "01 A PIC 9 VALUE 0.\n01 B PIC 9 VALUE 0.\n01 X PIC 9(4) VALUE 5.\n01 Y PIC 9(4) VALUE 5.\n01 Z PIC 9(5) VALUE 0.\n";
    cases.push(on("MUF-420", zero, &evaluate("A ALSO B WHEN 1 ALSO SHOW (X) DISPLAY \"A\" WHEN OTHER DISPLAY \"OTHER\""), Stops("", fail("SHOW"))));
    cases.push(on("MUF-420", zero, &evaluate("A ALSO SHOW (X) WHEN 1 ALSO 5 DISPLAY \"A\" WHEN OTHER DISPLAY \"OTHER\""), Stops("ACTIVATED 0005", fail("SHOW"))));
    cases.push(on("MUF-420", zero, &evaluate("A ALSO B WHEN 1 ALSO ADDUP (X Y) DISPLAY \"A\" WHEN OTHER DISPLAY \"OTHER\""), Runs("OTHER")));
    cases.push(on("MUF-420", zero, &evaluate("A ALSO ADDUP (X Y) WHEN 1 ALSO 5 DISPLAY \"A\" WHEN OTHER DISPLAY \"OTHER\""), Runs("OTHER")));
    cases.push(on("MUF-420", zero, &evaluate("A ALSO SHOW (X) WHEN 0 ALSO 5 DISPLAY \"YES\""), Runs("ACTIVATED 0005\nYES")));
    cases.push(on("MUF-420", zero, &moved("SHOW (X)", "A ALSO B WHEN 1 ALSO Z DISPLAY \"A\" WHEN OTHER DISPLAY \"OTHER\""), Runs("ACTIVATED 0005\nOTHER")));
    // MUF-421 (HRLHLHPDF903, general rule 4): each partial expression is a condition of the subject and itself.
    cases.push(on("MUF-421", items, &evaluate("SHOW (X) WHEN = 1 OR = 5 DISPLAY \"YES\""), Runs("ACTIVATED 0005\nACTIVATED 0005\nYES")));
    cases.push(on("MUF-421", items, &evaluate("SHOW (X) WHEN = 1 DISPLAY \"A\" WHEN = 5 DISPLAY \"YES\""), Runs("ACTIVATED 0005\nACTIVATED 0005\nYES")));
    cases.push(on("MUF-421", items, &evaluate("SHOW (X) WHEN POSITIVE DISPLAY \"YES\""), Runs("ACTIVATED 0005\nYES")));
    cases.push(on("MUF-421", items, &evaluate("SHOW (X) WHEN = 1 DISPLAY \"A\" WHEN 5 DISPLAY \"B\""), Refused(fail("SHOW"))));
    cases.push(on("MUF-421", items, &evaluate("SHOW (X) WHEN 5 DISPLAY \"YES\" WHEN = 1 DISPLAY \"A\""), Runs("ACTIVATED 0005\nYES")));
    cases.push(on("MUF-421", items, &moved("SHOW (X)", "Z WHEN = 1 DISPLAY \"A\" WHEN 5 DISPLAY \"YES\""), Runs("ACTIVATED 0005\nYES")));
    // MUF-422 (pbj1742953047391): a partial expression which is left out is a condition which is left out, also in parentheses; two of them are two units.
    for object in ["= SHOW (X)", "= 0 OR SHOW (X)", "(= 0 OR SHOW (X))", "((= 0 OR SHOW (X)))"] {
        let parts = match object {
            "= SHOW (X)" => format!("A WHEN 0 DISPLAY \"YES\" WHEN {object} DISPLAY \"A\""),
            _ => format!("A WHEN {object} DISPLAY \"YES\""),
        };
        cases.push(on("MUF-422", zero, &evaluate(&parts), Runs("YES")));
    }
    cases.push(on("MUF-422", zero, &evaluate("A WHEN = SHOW (X) DISPLAY \"A\" WHEN = SHOW (Y) DISPLAY \"B\" WHEN OTHER DISPLAY \"OTHER\""), Runs("ACTIVATED 0005\nACTIVATED 0005\nOTHER")));
    // MUF-423 (HRLHLHPDF903): a function which fills its group through the items below it only computes.
    let pair = fn_def("PAIR", "", "01 P PIC 9(4).\n01 R.\n   05 RA PIC 99.\n   05 RB PIC 99.\n", "P", "    MOVE P TO RA.\n    MOVE 7 TO RB.\n");
    cases.push(case("MUF-423", cond_program(&pair, &["PAIR"], zero, "    EVALUATE A WHEN 0 DISPLAY \"YES\" WHEN PAIR (X) DISPLAY \"A\" END-EVALUATE.\n"), Runs("YES")));
    cases.push(case("MUF-423", cond_program(&pair, &["PAIR"], zero, "    EVALUATE PAIR (X) WHEN \"1111\" DISPLAY \"A\" WHEN \"0507\" DISPLAY \"YES\" END-EVALUATE.\n"), Runs("YES")));
    // MUF-421 (HRLHLHPDF903): ANY is no partial expression, so a subject beside it is not evaluated by each condition.
    cases.push(on("MUF-421", items, &evaluate("SHOW (X) WHEN = 1 DISPLAY \"A\" WHEN ANY DISPLAY \"B\""), Refused(fail("SHOW"))));
    // MUF-432 (HRCDRHCDIR6S): the same of the subject and an object.
    let kept = |parts: &str, ends| case("MUF-432", kept_program(&format!("EVALUATE {parts} END-EVALUATE")), ends);
    let numbers = "WHEN 10 DISPLAY \"TEN\" WHEN 8 DISPLAY \"EIGHT\" WHEN OTHER DISPLAY \"OTHER\"";
    cases.push(kept(&format!("PUREF (X) WHEN CHANGE (K) DISPLAY \"A\" {numbers}"), kept_refused("CHANGE (K)")));
    cases.push(kept("CHANGE (K) WHEN PUREF (X) DISPLAY \"A\"", kept_refused("CHANGE (K)")));
    cases.push(kept("PUREF (X) ALSO TRUE WHEN 10 ALSO CHANGE (K) = 7 DISPLAY \"A\" WHEN 8 ALSO TRUE DISPLAY \"B\"", kept_refused("CHANGE (K)")));
    cases.push(kept(&format!("PUREF (X) WHEN CHANGE (Y) DISPLAY \"A\" {numbers}"), kept_refused("CHANGE (Y)")));
    cases.push(kept("PUREF (X) ALSO TRUE WHEN 10 ALSO CHANGE (K) = 7 DISPLAY \"A\"", Runs("A\n0003")));
    cases.push(case("MUF-432", kept_program(&format!("MOVE CHANGE (K) TO Z.\n    EVALUATE PUREF (X) WHEN Z DISPLAY \"A\" {numbers} END-EVALUATE")), Runs("EIGHT\n0003")));
    // MUF-417 (vir1742952952903): a switch is what a program which the function calls can set.
    let caller = fn_def("CALLER", "", "01 P PIC 9(4).\n01 R PIC 9(4).\n", "P", "    CALL \"S\".\n    MOVE P TO R.\n");
    let switched = cond_program(&caller, &["CALLER"], items, "    EVALUATE SW1-ON WHEN CALLER (X) = 5 DISPLAY \"A\" WHEN TRUE DISPLAY \"B\" END-EVALUATE.\n")
        .replace("REPOSITORY.\n", "SPECIAL-NAMES.\n    SWITCH-1 IS SW1 ON STATUS IS SW1-ON.\nREPOSITORY.\n");
    cases.push(case("MUF-417", format!("{switched}{}", called("S", "", "    CONTINUE.\n")), Refused(beside("CALLER", "SW1-ON"))));
    all_hold("evaluate", cases);
}

/// The functions of the rows MUF-446 to 455, 656 and 657.
fn beside_function(name: &str) -> String {
    let one = |result: &str, body: &str| fn_def(name, "", &format!("01 P PIC 9(4).\n01 R {result}.\n"), "P", body);
    let two = |body: &str| fn_def(name, "", "01 P PIC 9(4).\n01 Q PIC 9(4).\n01 R PIC 9(5).\n", "P Q", body);
    let kept = |data: &str, body: &str| fn_def(name, &format!("WORKING-STORAGE SECTION.\n01 W {data}.\n"), "01 P PIC 9(4).\n01 R PIC 9(5).\n", "P", body);
    let refers = |to: &str, source: String| with(&source, &[("DATA DIVISION.\n", &format!("ENVIRONMENT DIVISION.\nCONFIGURATION SECTION.\nREPOSITORY.\n    FUNCTION {to}.\nDATA DIVISION.\n"))]);
    match name {
        "ADDUP" | "PUREF" => two("    COMPUTE R = P + Q.\n"),
        "BUMP" => two("    ADD 1 TO Q.\n    MOVE P TO R.\n"),
        "BUMPX" => with(&two("    ADD 1 TO Q.\n    MOVE \"ABCD\" TO R.\n"), &[("01 R PIC 9(5).\n", "01 R PIC X(4).\n")]),
        "IDLE" => two("    COMPUTE R = P + 1.\n"),
        "COND" => with(&two("    MOVE P TO R.\n    IF QBIG ADD 100 TO R.\n"), &[("01 Q PIC 9(4).\n", "01 Q PIC 9(4).\n   88 QBIG VALUE 20 THRU 9999.\n")]),
        "ONE" => one("PIC 9(4)", "    COMPUTE R = P + 1.\n"),
        "OVER" => one("PIC 9(4)", "    COMPUTE R = 100 / P.\n"),
        "TXT" => fn_def(name, "", "01 P PIC X(4).\n01 R PIC X(4).\n", "P", "    MOVE P TO R.\n"),
        "NTXT" => one("PIC X(4)", "    MOVE \"ABCD\" TO R.\n"),
        "CTXT" => one("PIC X(4)", "    ADD 1 TO P.\n    MOVE \"ABCD\" TO R.\n"),
        "SHOW" => one("PIC 9(4)", "    DISPLAY \"ACTIVATED \" P.\n    MOVE P TO R.\n"),
        "CHANGE" => one("PIC 9(4)", "    MOVE 3 TO P.\n    MOVE 7 TO R.\n"),
        "TEMP" => kept("PIC 9(4) VALUE 0", "    MOVE P TO W.\n    COMPUTE R = W + 1.\n"),
        "LOOP" => kept("PIC 9(4) VALUE 0", "    MOVE 0 TO R.\n    PERFORM VARYING W FROM 1 BY 1 UNTIL W > P\n        ADD W TO R\n    END-PERFORM.\n"),
        "TWICE" => refers("ONE", one("PIC 9(4)", "    MOVE ONE (P + 0) TO R.\n    ADD ONE (P + 0) TO R.\n")),
        "TWICE1" => refers("ONE", one("PIC 9(4)", "    COMPUTE R = ONE (P + 0) + ONE (P + 0).\n")),
        "VIA" => refers("PUREF", kept("PIC 9(4) VALUE 100", "    MOVE PUREF (W) TO R.\n")),
        "VIAB" => refers("BUMP", kept("PIC 9(4) VALUE 100", "    MOVE BUMP (W) TO R.\n")),
        "GIVER" => refers("PUREF", kept("PIC 9(4) VALUE 100", "    MOVE PUREF (W W) TO R.\n")),
        "CALLER" => one("PIC 9(4)", "    CALL \"S\".\n    MOVE 1 TO R.\n"),
        "CITEM" => kept("PIC X(8) VALUE \"S\"", "    CALL W.\n    MOVE 1 TO R.\n"),
        _ => panic!("{name}"),
    }
}

/// X 12, Y 30, K 4, K2 50, I 1, J 2, T (1) to T (5) 1 to 5, A "WXYZ", C the constant 5, F-ON true.
const BESIDE_ITEMS: &str = "01 G.\n   05 X PIC 9(4) VALUE 12.\n01 V REDEFINES G PIC 9(4).\n01 Y PIC 9(4) VALUE 30.\n01 K PIC 9(4) VALUE 4.\n01 K2 PIC 9(4) VALUE 50.\n01 I PIC 9(4) VALUE 1.\n01 I2 REDEFINES I PIC 9(4).\n\
    01 J PIC 9(4) VALUE 2.\n01 TS.\n   05 T PIC 9(4) OCCURS 5 INDEXED BY IX.\n01 A PIC X(4) VALUE \"WXYZ\".\n01 Z PIC 9(5) VALUE 0.\n78 C VALUE 5.\n01 FL PIC 9 VALUE 1.\n   88 F-ON VALUE 1.\n";

/// A program with these statements, behind the functions which they and `behind` name: a program S, of which none is one of the source itself.
fn beside_program(statements: &str, behind: &str) -> String {
    // A function which another one refers to stands in front of it.
    let all = ["ADDUP", "PUREF", "BUMP", "BUMPX", "IDLE", "COND", "ONE", "OVER", "TXT", "NTXT", "CTXT", "SHOW", "CHANGE", "TEMP", "LOOP", "TWICE", "TWICE1", "VIA", "VIAB", "GIVER", "CALLER", "CITEM"];
    let names = |text: &str| -> BTreeSet<&str> {
        let words: BTreeSet<&str> = text.split(|c: char| !c.is_ascii_alphanumeric()).collect();
        all.into_iter().filter(|n| words.contains(n) && text.contains(&format!("{n} ("))).collect()
    };
    let own = names(statements);
    let inside: BTreeSet<&str> = own.iter().flat_map(|n| names(&beside_function(n))).chain(names(behind)).chain(own.iter().copied()).collect();
    let functions: String = all.iter().filter(|n| inside.contains(*n)).map(|n| beside_function(n)).collect();
    let table = "    MOVE 1 TO T (1). MOVE 2 TO T (2). MOVE 3 TO T (3). MOVE 4 TO T (4). MOVE 5 TO T (5).\n";
    format!("{}{behind}", cond_program(&functions, &own.into_iter().collect::<Vec<_>>(), BESIDE_ITEMS, &format!("{table}{statements}")))
}

/// A program S with one statement and an item W of its own, 100.
fn beside_s(repository: &str, statement: &str) -> String {
    let named = if repository.is_empty() { String::new() } else { format!("ENVIRONMENT DIVISION.\nCONFIGURATION SECTION.\nREPOSITORY.\n    {repository}.\n") };
    format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. S.\n{named}DATA DIVISION.\nWORKING-STORAGE SECTION.\n01 W PIC 9(4) VALUE 100.\n01 V PIC 9(4) VALUE 1.\n01 Z PIC 9(5).\nPROCEDURE DIVISION.\nS-BEGIN.\n    {statement}.\n    GOBACK.\nEND PROGRAM S.\n")
}

fn yes_or_no(condition: &str) -> String {
    format!("IF {condition} DISPLAY \"YES\" ELSE DISPLAY \"NO\" END-IF")
}

/// Functions beside operands, receivers and each other: ifj1742953045882, vka1742953022502, zov1742953022595, aik1742952402134, HRLHLHPDFA02,
/// and STICKY-LINKAGE"2" of HRCDRHCDIR6S.
#[test]
fn beside_each_other() {
    let beside = |name: &str, item: &str| Refused(leaked(format!("not supported yet: the function {name} can change the operand {item} beside it; MOVE its result to an item in a statement before, and use the item")));
    let two = |a: &str, b: &str| Refused(leaked(format!("not supported yet: the functions {a} and {b} in one statement; MOVE the result of the first to an item in a statement before, and use the item")));
    let in_evaluate = |name: &str| leaked(format!("not supported yet: the function {name} in EVALUATE; MOVE its result to an item in a statement before, and use the item"));
    let mut cases = Vec::new();
    // What `shows` is displayed behind the statement; nothing if it is empty.
    let shown = |statement: &str, shows: &str| format!("    {statement}.\n{}", if shows.is_empty() { String::new() } else { format!("    DISPLAY {shows}.\n") });
    let on = |id: &'static str, statement: &str, shows: &str, ends: Ends| case(id, beside_program(&shown(statement, shows), ""), ends);
    // MUF-446: operands beside a function which only computes; the modifier behind a reference is found after the function.
    for (statement, result) in [
        ("COMPUTE Z = X + ADDUP (X Y)", "00054"),
        ("COMPUTE Z = ADDUP (X Y) + X", "00054"),
        ("COMPUTE Z = V + ADDUP (X Y)", "00054"),
        ("COMPUTE Z = T (J) + ADDUP (T (I) Y)", "00033"),
        ("COMPUTE Z = X + TWICE (X)", "00038"),
        ("ADD X Y ADDUP (X Y) GIVING Z", "00084"),
        ("SUBTRACT X FROM ADDUP (X Y) GIVING Z", "00030"),
        ("MULTIPLY X BY ADDUP (X Y) GIVING Z", "00504"),
        ("DIVIDE ADDUP (X Y) BY X GIVING Z", "00003"),
    ] {
        cases.push(on("MUF-446", statement, "Z", Runs(result)));
    }
    cases.push(on("MUF-446", "DISPLAY G NTXT (X)", "", Runs("0012ABCD")));
    cases.push(on("MUF-446", "DISPLAY A TXT (A)", "", Runs("WXYZWXYZ")));
    cases.push(on("MUF-446", "DISPLAY NTXT (J) (J:1)", "", Runs("B")));
    cases.push(on("MUF-446", "DISPLAY CTXT (J) (J:1)", "", beside("CTXT", "J")));
    // MUF-447: receivers, and what tells where they are; one activation for all receivers.
    for (statement, shows, result) in [
        ("ADD ADDUP (X Y) TO X", "X", "0054"),
        ("SUBTRACT ONE (I) FROM X", "X", "0010"),
        ("ADD ONE (X) TO X Y", "X \" \" Y", "0025 0043"),
        ("MULTIPLY ONE (I) BY I", "I", "0002"),
        ("DIVIDE ONE (J) INTO X J", "X \" \" J", "0004 0000"),
        ("COMPUTE X Y = X + ONE (X)", "X \" \" Y", "0025 0025"),
        ("MOVE ONE (I) TO T (I)", "TS", "00020002000300040005"),
        ("COMPUTE T (I) = ONE (I)", "TS", "00020002000300040005"),
        ("MOVE ONE (I2) TO T (I)", "TS", "00020002000300040005"),
        ("MOVE NTXT (J) TO A (J:1)", "A", "WAYZ"),
        ("MOVE 9 TO T (2).\n    MOVE ONE (I) TO I T (I)", "I \" \" TS", "0002 00010002000300040005"),
        ("DIVIDE 100 BY ONE (I) GIVING Z REMAINDER T (I)", "Z \" \" TS", "00050 00000002000300040005"),
    ] {
        cases.push(on("MUF-447", statement, shows, Runs(result)));
    }
    // MUF-448: items of LINKAGE, also where both are one storage, and one whose address was set.
    let sub = |statement: &str, shows: &str, arguments: &str, ends: Ends| {
        let source = beside_program(&shown(statement, shows), "");
        let m = format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 T1 PIC 9(4) VALUE 12.\n01 T2 PIC 9(4) VALUE 30.\nPROCEDURE DIVISION.\n    CALL \"SUB\" USING {arguments}.\n    STOP RUN.\nEND PROGRAM M.\n");
        let source = with(
            &source,
            &[
                ("END PROGRAM M.\n", "END PROGRAM SUB.\n"),
                ("    STOP RUN.\n", "    GOBACK.\n"),
                ("PROCEDURE DIVISION.\nM-BEGIN.\n", "LINKAGE SECTION.\n01 LA PIC 9(4).\n01 LB PIC 9(4).\nPROCEDURE DIVISION USING LA LB.\nM-BEGIN.\n"),
                (PROGRAM, &format!("{m}IDENTIFICATION DIVISION.\nPROGRAM-ID. SUB.\n")),
            ],
        );
        case("MUF-448", source, ends)
    };
    let both = "LA \" \" LB";
    cases.push(sub("COMPUTE Z = LA + ONE (Y)", "Z", "T1 T2", Runs("00043")));
    cases.push(sub("COMPUTE Z = LA + ONE (5)", "Z", "T1 T2", Runs("00018")));
    cases.push(sub("ADD ONE (Y) TO LB", both, "T1 T2", Runs("0012 0061")));
    cases.push(sub("COMPUTE LA LB = LB + ONE (LA + 0)", both, "T1 T2", Runs("0043 0043")));
    cases.push(sub("ADD ADDUP (LA + 0 LB + 0) TO LA LB", both, "T1 T1", Runs("0060 0060")));
    cases.push(sub("COMPUTE Z = LA + ONE (Y) + ONE (LB + 0)", "Z", "T1 T1", Runs("00056")));
    cases.push(sub("COMPUTE Z = LA + CHANGE (Y)", "Z", "T1 T2", beside("CHANGE", "LA")));
    for (function, ends) in [("ONE", Runs("00025")), ("CHANGE", beside("CHANGE", "LC"))] {
        let source = beside_program(&shown(&format!("SET ADDRESS OF LC TO ADDRESS OF X.\n    COMPUTE Z = LC + {function} (X)"), "Z"), "");
        cases.push(case("MUF-448", with(&source, &[("PROCEDURE DIVISION.\nM-BEGIN.\n", "LINKAGE SECTION.\n01 LC PIC 9(4).\nPROCEDURE DIVISION.\nM-BEGIN.\n")]), ends));
    }
    // MUF-449: several functions which only compute.
    for (statement, shows, result) in [
        ("COMPUTE Z = ONE (1) + ONE (2)", "Z", "00005"),
        ("COMPUTE Z = ONE (X) - ONE (Y - 25) + ONE (X)", "Z", "00020"),
        ("COMPUTE Z = X * ONE (X) + ADDUP (X Y)", "Z", "00198"),
        ("COMPUTE Z = TWICE1 (X)", "Z", "00026"),
        ("DISPLAY TXT (A) NTXT (X) TXT (A)", "", "WXYZABCDWXYZ"),
        ("ADD ONE (X) ONE (Y) TO X Y", "X \" \" Y", "0056 0074"),
        ("MOVE 9 TO T (1).\n    DIVIDE ONE (Y) BY ONE (I) GIVING Z REMAINDER T (I)", "Z \" \" TS", "00015 00010002000300040005"),
    ] {
        cases.push(on("MUF-449", statement, shows, Runs(result)));
    }
    // MUF-450: at most one which does more than compute, in every place of the three.
    for (statement, ends) in [
        ("COMPUTE Z = ONE (Y) + SHOW (X)", Runs("ACTIVATED 0012\n00043")),
        ("COMPUTE Z = ONE (Y) + SHOW (X) + ONE (Y)", Runs("ACTIVATED 0012\n00074")),
        ("COMPUTE Z = SHOW (X) + ONE (Y) + ONE (Y)", Runs("ACTIVATED 0012\n00074")),
        ("COMPUTE Z = ONE (Y) + TEMP (X)", Runs("00044")),
        ("COMPUTE Z = X + TEMP (X + 0)", Runs("00025")),
        ("COMPUTE Z = ONE (Y) + SHOW (X) + ONE (X)", beside("SHOW", "X")),
        ("COMPUTE Z = ONE (X) + CHANGE (X)", beside("CHANGE", "X")),
        ("COMPUTE Z = X + LOOP (X)", beside("LOOP", "X")),
        ("COMPUTE Z = ONE (X) + TEMP (X)", beside("TEMP", "X")),
        ("COMPUTE Z = SHOW (X) + SHOW (Y) + ONE (K)", two("SHOW", "SHOW")),
        ("COMPUTE Z = SHOW (X) + ONE (K) + SHOW (Y)", two("SHOW", "SHOW")),
        ("COMPUTE Z = ONE (K) + SHOW (X) + SHOW (Y)", two("SHOW", "SHOW")),
        ("COMPUTE Z = TEMP (X) + TEMP (Y)", two("TEMP", "TEMP")),
        ("MOVE SHOW (X) TO K.\n    COMPUTE Z = K + SHOW (Y)", Runs("ACTIVATED 0012\nACTIVATED 0030\n00042")),
    ] {
        cases.push(on("MUF-450", statement, "Z", ends));
    }
    // MUF-451 (fti1742953047321, pbj1742953047391): conditions, with every function of a subject which is left out.
    for (condition, ends) in [
        ("X = ADDUP (X Y)", Runs("NO")),
        ("ONE (X) + ONE (I) = 1 OR 15", Runs("YES")),
        ("3 = ONE (X) OR ONE (I) + ONE (I)", Runs("NO")),
        ("4 = ONE (X) OR ONE (I) + ONE (I)", Runs("YES")),
        ("ONE (I) + ONE (I) = ONE (X) OR ONE (J) + ONE (I) OR X - 8", Runs("YES")),
        ("ONE (Y) + SHOW (X) = 1 OR ONE (Y) + 12", Runs("ACTIVATED 0012\nACTIVATED 0012\nYES")),
        ("ONE (X) NOT = X AND ONE (X) > X", Runs("YES")),
        ("ONE (X) + ONE (Y) > 40 AND < 45", Runs("YES")),
        ("TXT (A) = A AND TXT (A) = TXT (A)", Runs("YES")),
        ("ADDUP (1 2) + ADDUP (3 4) = 10", Runs("YES")),
        ("SHOW (X) + SHOW (Y) = 42", two("SHOW", "SHOW")),
        ("ONE (I) + SHOW (X) = 1 OR ONE (I) + SHOW (Y)", two("SHOW", "SHOW")),
        ("ONE (X) + ONE (I) = 1 OR CHANGE (X)", beside("CHANGE", "X")),
    ] {
        cases.push(on("MUF-451", &yes_or_no(condition), "", ends));
    }
    cases.push(on("MUF-451", "PERFORM UNTIL ONE (I) + ONE (I) > I + 5 ADD 1 TO I END-PERFORM", "I", Runs("0004")));
    cases.push(on("MUF-451", "SET IX TO 1.\n    SEARCH T WHEN T (IX) = ONE (I) + ONE (I) DISPLAY \"FOUND\" END-SEARCH.\n    SET J TO IX", "J", Runs("FOUND\n0004")));
    // MUF-452 (HRLHLHPDF903, vir1742952952903): EVALUATE.
    for (parts, ends) in [
        ("X + ADDUP (X Y) WHEN 1 DISPLAY \"A\" WHEN 54 DISPLAY \"B\"", Runs("B")),
        ("ONE (X) + ONE (Y) WHEN X + ONE (Y) DISPLAY \"A\" WHEN ONE (X) + 31 DISPLAY \"B\"", Runs("B")),
        ("X WHEN ONE (I) THRU ONE (Y) DISPLAY \"A\" WHEN OTHER DISPLAY \"B\"", Runs("A")),
        ("ONE (X) ALSO ONE (X) WHEN 13 ALSO X DISPLAY \"A\" WHEN X + 1 ALSO ONE (X) DISPLAY \"B\"", Runs("B")),
        ("ONE (X) + ONE (I) WHEN = 1 OR ONE (X) + 2 DISPLAY \"A\" WHEN > ONE (X) DISPLAY \"B\"", Runs("A")),
        ("TRUE WHEN ONE (X) + ONE (I) = X + 3 DISPLAY \"A\"", Runs("A")),
        ("X WHEN ONE (Y) + SHOW (K) DISPLAY \"A\" WHEN 12 DISPLAY \"B\"", Runs("ACTIVATED 0004\nB")),
        ("ONE (Y) + SHOW (K) WHEN 35 DISPLAY \"A\" WHEN 12 DISPLAY \"B\"", Runs("ACTIVATED 0004\nA")),
        ("ONE (Y) + SHOW (K) WHEN 1 DISPLAY \"A\" WHEN 35 DISPLAY \"B\"", Stops("ACTIVATED 0004", in_evaluate("SHOW"))),
        ("X WHEN SHOW (Y) + SHOW (K) DISPLAY \"A\"", two("SHOW", "SHOW")),
        ("ONE (Y) + ONE (X) WHEN CHANGE (X) DISPLAY \"A\"", beside("CHANGE", "X")),
    ] {
        cases.push(on("MUF-452", &format!("EVALUATE {parts} END-EVALUATE"), "", ends));
    }
    // MUF-656 (HRCDRHCDIR1I): a subscript which is not checked is asked before everything else.
    let not_checked = |name: &str| Refused(leaked(format!("not supported yet: the function {name} beside T (J), whose subscript is not checked with NOBOUNDOPT; give BOUND")));
    for (first, statement, shows, ends) in [
        ("$SET NOBOUND NOBOUNDOPT\n", "COMPUTE Z = T (J) + ADDUP (X Y)".to_string(), "Z", not_checked("ADDUP")),
        ("$SET NOBOUND NOBOUNDOPT\n", "MOVE ONE (X) TO T (J)".to_string(), "TS", not_checked("ONE")),
        ("$SET NOBOUND NOBOUNDOPT\n", "COMPUTE Z = T (2) + ADDUP (X Y)".to_string(), "Z", Runs("00044")),
        ("$SET NOBOUND NOBOUNDOPT\n", yes_or_no("T (J) = 1 OR ADDUP (X Y)"), "", Runs("NO")),
        ("$SET BOUND\n", "COMPUTE Z = T (J) + ADDUP (X Y)".to_string(), "Z", Runs("00044")),
    ] {
        cases.push(case("MUF-656", format!("{first}{}", beside_program(&shown(&statement, shows), "")), ends));
    }
    // MUF-657: the order of the source, where an error ends the run.
    cases.push(on("MUF-657", "COMPUTE Z = SHOW (X) + OVER (0)", "Z", Stops("ACTIVATED 0012", "division by zero")));
    all_hold("beside", cases);
}

/// STICKY-LINKAGE"2" of HRCDRHCDIR6S: a reference which can read the argument of one before stands alone in its unit.
#[test]
fn beside_a_link() {
    let sticky = |id: &'static str, before: &str, statement: &str, shows: &str, behind: &str, ends: Ends| {
        let shows = if shows.is_empty() { String::new() } else { format!("    DISPLAY {shows}.\n") };
        case(id, format!("$SET STICKY-LINKAGE\"2\"\n{}", beside_program(&format!("    {before}.\n    {statement}.\n{shows}"), behind)), ends)
    };
    let left_out = |name: &str, of: &str, beside: &str| Refused(leaked(left_out_beside(name, of, beside)));
    let calls = |name: &str, beside: &str| {
        Refused(leaked(format!("not supported yet: the function {name} beside {beside}, as it calls a program, which can use the argument of a reference before with STICKY-LINKAGE\"2\"; MOVE its result to an item in a statement before, and use the item")))
    };
    let two = || Refused("not supported yet: the functions PUREF and PUREF in one statement; MOVE the result of the first to an item in a statement before, and use the item");
    let in_evaluate = "not supported yet: the function PUREF in EVALUATE; MOVE its result to an item in a statement before, and use the item";
    let evaluate = |parts: &str| format!("EVALUATE {parts} END-EVALUATE");
    let mut cases = Vec::new();
    let (given, given_y) = ("MOVE PUREF (X K) TO Z", "MOVE COND (X Y) TO Z");
    // MUF-453: it stands beside literals, and beside items if its function only computes.
    for (before, statement, shows, ends) in [
        (given, "MOVE 0 TO Z.\n    COMPUTE Z = PUREF (X)".to_string(), "Z", Runs("00016")),
        (given, "COMPUTE Z = PUREF (X) * 2 + 1".to_string(), "Z", Runs("00033")),
        (given, "COMPUTE K = PUREF (X)".to_string(), "K", Runs("0016")),
        (given, "MOVE PUREF (X) TO T (2)".to_string(), "TS", Runs("00010016000300040005")),
        (given, yes_or_no("PUREF (X) = 1 OR 16"), "", Runs("YES")),
        (given, yes_or_no("PUREF (X) = 1 OR PUREF (Y K2) = 80"), "", Runs("YES")),
        (given, yes_or_no("PUREF (X) = 1 OR CHANGE (K) = 7"), "K", Runs("YES\n0003")),
        (given, yes_or_no("PUREF (X) = 16 AND Y = 30"), "", Runs("YES")),
        (given, evaluate("PUREF (X) WHEN 1 DISPLAY \"A\" WHEN 16 DISPLAY \"B\""), "", Runs("B")),
        (given_y, "COMPUTE Z = K + COND (X)".to_string(), "Z", Runs("00116")),
        (given, "COMPUTE Z = PUREF (X K) + PUREF (Y K2)".to_string(), "Z", Runs("00096")),
        (given, "COMPUTE Z = K + PUREF (X)".to_string(), "Z", Runs("00020")),
        (given, "COMPUTE Z = Y + PUREF (X)".to_string(), "Z", Runs("00046")),
        (given, "MOVE PUREF (X) TO T (J)".to_string(), "TS", Runs("00010016000300040005")),
        (given, yes_or_no("PUREF (X) = Y"), "", Runs("NO")),
        (given, yes_or_no("PUREF (X) = 1 OR Y"), "", Runs("NO")),
        (given, evaluate("Y WHEN PUREF (X) DISPLAY \"A\" WHEN OTHER DISPLAY \"B\""), "", Runs("B")),
        (given, evaluate("PUREF (X) WHEN Y DISPLAY \"A\" WHEN 16 DISPLAY \"B\""), "", Runs("B")),
        // Beside another reference it is refused, whatever that one does.
        (given_y, "COMPUTE Z = COND (X) + CHANGE (Y)".to_string(), "Z", left_out("COND", "COND", "CHANGE (Y)")),
        (given_y, yes_or_no("COND (X) = 1 OR CHANGE (Y)"), "", left_out("COND", "COND", "CHANGE (Y)")),
        (given, "COMPUTE Z = PUREF (X) + CHANGE (Y)".to_string(), "Z", left_out("PUREF", "PUREF", "CHANGE (Y)")),
        (given, "COMPUTE Z = PUREF (X) + PUREF (Y)".to_string(), "Z", left_out("PUREF", "PUREF", "PUREF (Y)")),
        (given, "COMPUTE Z = PUREF (X) + PUREF (Y K2)".to_string(), "Z", left_out("PUREF", "PUREF", "PUREF (Y K2)")),
        (given, "COMPUTE Z = PUREF (Y K2) + PUREF (X)".to_string(), "Z", left_out("PUREF", "PUREF", "PUREF (Y K2)")),
        (given, yes_or_no("PUREF (X) = 1 OR PUREF (Y)"), "", left_out("PUREF", "PUREF", "PUREF (Y)")),
        (given, yes_or_no("PUREF (X) = 1 OR PUREF (Y K)"), "", left_out("PUREF", "PUREF", "PUREF (Y K)")),
        (given, yes_or_no("PUREF (X) = 1 OR CHANGE (Y)"), "", left_out("PUREF", "PUREF", "CHANGE (Y)")),
        (given, yes_or_no("IDLE (X) = 1 OR CHANGE (Y)"), "", left_out("IDLE", "IDLE", "CHANGE (Y)")),
        (given, evaluate("PUREF (X) WHEN CHANGE (Y) DISPLAY \"A\" WHEN 16 DISPLAY \"B\""), "", left_out("PUREF", "PUREF", "CHANGE (Y)")),
        (given, evaluate("PUREF (X) WHEN PUREF (Y K2) DISPLAY \"A\" WHEN 16 DISPLAY \"B\""), "", left_out("PUREF", "PUREF", "PUREF (Y K2)")),
        // The ways out, as the messages say them.
        (given_y, "MOVE COND (X) TO J.\n    COMPUTE Z = J + CHANGE (Y)".to_string(), "Z", Runs("00119")),
        (given, "COMPUTE Z = Y + PUREF (X K)".to_string(), "Z", Runs("00046")),
        (given, "MOVE PUREF (X) TO J.\n    COMPUTE Z = Y + J".to_string(), "Z", Runs("00046")),
        (given, "MOVE PUREF (X K) TO T (J)".to_string(), "TS", Runs("00010016000300040005")),
        (given, yes_or_no("PUREF (X K) = 1 OR CHANGE (Y)"), "", Runs("NO")),
        (given, format!("MOVE PUREF (X) TO J.\n    {}", yes_or_no("J = 1 OR PUREF (Y K)")), "J", Runs("NO\n0016")),
        (given, yes_or_no("IDLE (X K) = 1 OR CHANGE (Y)"), "", Runs("NO")),
        (given, format!("MOVE IDLE (X) TO J.\n    {}", yes_or_no("J = 1 OR CHANGE (Y)")), "J", Runs("NO\n0013")),
        (given, evaluate("Y WHEN PUREF (X K) DISPLAY \"A\" WHEN OTHER DISPLAY \"B\""), "", Runs("B")),
        (given, evaluate("PUREF (X K) WHEN CHANGE (Y) DISPLAY \"A\" WHEN 16 DISPLAY \"B\""), "", Runs("B")),
    ] {
        cases.push(sticky("MUF-453", before, &statement, shows, "", ends));
    }
    // MUF-453: which of two gives the argument that a later reference leaves out, and whether EVALUATE comes to one which gives it.
    for (statement, ends) in [
        ("COMPUTE Z = PUREF (X K) + PUREF (Y K2)".to_string(), two()),
        (yes_or_no("PUREF (X K) = 1 OR PUREF (Y K)"), two()),
        (evaluate("PUREF (X K) WHEN 1 DISPLAY \"A\" WHEN PUREF (Y K2) DISPLAY \"B\" WHEN 16 DISPLAY \"C\""), two()),
        (evaluate("16 WHEN 16 DISPLAY \"A\" WHEN PUREF (Y K2) DISPLAY \"B\""), Stops("", in_evaluate)),
        (evaluate("X ALSO 80 WHEN 1 ALSO PUREF (Y K2) DISPLAY \"A\" WHEN OTHER DISPLAY \"B\""), Stops("", in_evaluate)),
        // The words have the order of the source, though it is GIVER which is found beside PUREF.
        (evaluate("PUREF (X K) WHEN 1 DISPLAY \"A\" WHEN GIVER (X) DISPLAY \"B\" WHEN 16 DISPLAY \"C\""), Refused("not supported yet: the functions PUREF and GIVER in one statement")),
        // The same with the way out, and in two simple conditions.
        ("MOVE PUREF (X K) TO J.\n    COMPUTE Z = J + PUREF (Y K2).\n    DISPLAY Z".to_string(), Runs("00096\n00062")),
        (format!("MOVE PUREF (X K) TO J.\n    {}.\n    DISPLAY J", yes_or_no("J = 1 OR PUREF (Y K2)")), Runs("NO\n0016\n00062")),
        (format!("MOVE PUREF (Y K2) TO J.\n    {}", evaluate("16 WHEN 16 DISPLAY \"A\" WHEN J DISPLAY \"B\"")), Runs("A\n00062")),
        (yes_or_no("PUREF (X K) = 1 OR PUREF (Y K2) = 80"), Runs("YES\n00062")),
    ] {
        cases.push(sticky("MUF-453", given, &format!("{statement}.\n    MOVE PUREF (X) TO Z"), "Z", "", ends));
    }
    // MUF-454: a link which a function inside the function reads, or a program which is called.
    let none = &beside_s("", "CONTINUE");
    let gives = &beside_s("FUNCTION PUREF", "MOVE PUREF (W W) TO Z");
    let bumps = &beside_s("FUNCTION BUMP", "MOVE BUMP (W) TO Z");
    let bumped = "MOVE BUMP (X K) TO Z";
    for (before, statement, shows, behind, ends) in [
        (given, "COMPUTE Z = CALLER (X) + 1".to_string(), "Z", none, Runs("00002")),
        (given, "COMPUTE K = CALLER (X)".to_string(), "K", none, Runs("0001")),
        (given, yes_or_no("CALLER (X) = 1 OR 2"), "", none, Runs("YES")),
        (given, "COMPUTE Z = Y + CALLER (X)".to_string(), "Z", none, calls("CALLER", "Y")),
        (given, "COMPUTE Z = Y + CITEM (X)".to_string(), "Z", none, calls("CITEM", "Y")),
        (given, yes_or_no("CALLER (X) = Y"), "", none, calls("CALLER", "Y")),
        (given, "MOVE CALLER (X) TO T (J)".to_string(), "TS", none, calls("CALLER", "J")),
        (given, "ADD CALLER (X) TO Y".to_string(), "Y", none, calls("CALLER", "Y")),
        (given, yes_or_no("ONE (X) = 1 OR CALLER (Y)"), "", none, calls("CALLER", "ONE (X)")),
        (given, "COMPUTE Z = VIA (X) + CHANGE (K)".to_string(), "Z", &String::new(), left_out("VIA", "PUREF", "CHANGE (K)")),
        (given, yes_or_no("VIA (X) = 1 OR CHANGE (K)"), "", &String::new(), left_out("VIA", "PUREF", "CHANGE (K)")),
        (given, yes_or_no("GIVER (X) = 1 OR PUREF (Y)"), "", &String::new(), left_out("PUREF", "PUREF", "GIVER (X)")),
        (given, yes_or_no("PUREF (X) = 1 OR CALLER (Y)"), "", gives, left_out("PUREF", "PUREF", "CALLER (Y)")),
        (bumped, "COMPUTE Z = K + VIAB (X)".to_string(), "Z", &String::new(), left_out("VIAB", "BUMP", "K")),
        (bumped, "COMPUTE Z = Y + VIAB (X)".to_string(), "Z", &String::new(), left_out("VIAB", "BUMP", "Y")),
        (bumped, "COMPUTE Z = Y + BUMP (X)".to_string(), "Z", &String::new(), left_out("BUMP", "BUMP", "Y")),
        (bumped, "COMPUTE Z = K + CALLER (X)".to_string(), "Z", bumps, calls("CALLER", "K")),
        // The ways out.
        (given, format!("MOVE VIA (X) TO J.\n    {}", yes_or_no("J = 1 OR CHANGE (K)")), "J", &String::new(), Runs("NO\n0104")),
        (given, format!("MOVE GIVER (X) TO J.\n    {}", yes_or_no("J = 1 OR PUREF (Y)")), "J", &String::new(), Runs("NO\n0200")),
        // The first MOVE alone leaves J beside CALLER, which the next message says.
        (given, format!("MOVE PUREF (X) TO J.\n    {}", yes_or_no("J = 1 OR CALLER (Y)")), "", gives, calls("CALLER", "J")),
        (given, format!("MOVE PUREF (X) TO J.\n    MOVE CALLER (Y) TO K2.\n    {}", yes_or_no("J = 1 OR K2")), "J \" \" K2", gives, Runs("NO\n0016 0001")),
        (given, format!("MOVE CALLER (Y) TO J.\n    {}", yes_or_no("ONE (X) = 1 OR J")), "J", none, Runs("NO\n0001")),
        (given, "MOVE CALLER (X) TO J.\n    COMPUTE Z = Y + J".to_string(), "Z", none, Runs("00031")),
        (bumped, "COMPUTE Z = Y + BUMP (X K)".to_string(), "Z", &String::new(), Runs("00042")),
        (bumped, "MOVE VIAB (X) TO J.\n    COMPUTE Z = K + J".to_string(), "Z", &String::new(), Runs("00106")),
        (bumped, "MOVE CALLER (X) TO J.\n    COMPUTE Z = K + J".to_string(), "Z", bumps, Runs("00007")),
    ] {
        cases.push(sticky("MUF-454", before, &statement, shows, behind, ends));
    }
    // What is no item beside it, and what is one.
    for (statement, shows, ends) in [
        ("COMPUTE Z = C + BUMP (X)".to_string(), "Z", Runs("00017")),
        ("COMPUTE Z = BUMP (X) + FUNCTION MAX (1 2)".to_string(), "Z", Runs("00014")),
        ("MOVE BUMP (X) TO T (2)".to_string(), "TS", Runs("00010012000300040005")),
        ("MOVE 9 TO J.\n    DIVIDE BUMP (X) BY 5 GIVING Z REMAINDER J".to_string(), "Z \" \" J", Runs("00002 0002")),
        (evaluate("BUMP (X) ALSO Y WHEN 12 ALSO 30 DISPLAY \"A\""), "", Runs("A")),
        (evaluate("F-ON WHEN BUMP (X) = 12 DISPLAY \"A\""), "", Runs("A")),
        ("COMPUTE Z = BUMP (X) + FUNCTION MAX (Y 2)".to_string(), "Z", left_out("BUMP", "BUMP", "Y")),
        ("COMPUTE Z = BUMP (X) + RETURN-CODE".to_string(), "Z", left_out("BUMP", "BUMP", "RETURN-CODE")),
        ("MOVE BUMP (X) TO T (IX)".to_string(), "TS", left_out("BUMP", "BUMP", "IX")),
        ("ADD BUMP (X) TO Y".to_string(), "Y", left_out("BUMP", "BUMP", "Y")),
        (evaluate("Y ALSO BUMP (X) WHEN 30 ALSO 12 DISPLAY \"A\""), "", left_out("BUMP", "BUMP", "Y")),
        (evaluate("F-ON WHEN BUMP (X) = 1 DISPLAY \"A\" WHEN TRUE DISPLAY \"B\""), "", left_out("BUMP", "BUMP", "F-ON")),
    ] {
        cases.push(sticky("MUF-454", &format!("{bumped}.\n    SET IX TO 2"), &statement, shows, "", ends));
    }
    // The modifier behind the function itself is no argument: K tells which character, and the function changes it.
    let bumpx = "MOVE 1 TO K.\n    MOVE BUMPX (X K) TO A";
    cases.push(sticky("MUF-454", bumpx, "DISPLAY BUMPX (X) (K:1)", "", "", left_out("BUMPX", "BUMPX", "K")));
    cases.push(sticky("MUF-454", bumpx, "MOVE BUMPX (X) TO A.\n    DISPLAY A (K:1)", "", "", Runs("C")));
    // A method which the program enters by INVOKE.
    let invokes = "IDENTIFICATION DIVISION.\nPROGRAM-ID. S.\nENVIRONMENT DIVISION.\nOBJECT SECTION.\nCLASS-CONTROL.\n    Acc IS CLASS \"acc\".\nPROCEDURE DIVISION.\n    INVOKE Acc \"go\".\n    EXIT PROGRAM.\nEND PROGRAM S.\n\
        CLASS-ID. Acc INHERITS FROM Base.\nENVIRONMENT DIVISION.\nCONFIGURATION SECTION.\nREPOSITORY.\n    FUNCTION BUMP.\nOBJECT SECTION.\nCLASS-CONTROL.\n    Acc IS CLASS \"acc\"\n    Base IS CLASS \"base\".\nCLASS-OBJECT.\nMETHOD-ID. \"go\".\n\
        WORKING-STORAGE SECTION.\n01 W PIC 9(4) VALUE 1.\n01 V PIC 9(5).\nPROCEDURE DIVISION.\n    MOVE BUMP (W) TO V.\n    EXIT METHOD.\nEND METHOD \"go\".\nEND CLASS-OBJECT.\nEND CLASS Acc.\n";
    for (statement, ends) in [("COMPUTE Z = K + CALLER (X)", calls("CALLER", "K")), ("MOVE CALLER (X) TO J.\n    COMPUTE Z = K + J", Runs("00007"))] {
        let of_methods = sticky("MUF-454", bumped, statement, "Z", invokes, ends);
        cases.push(Case { source: format!("$SET OOCTRL(-W)\n{}", of_methods.source), ..of_methods });
    }
    // The item is of a third unit, which gave it to both functions.
    let owner = &beside_s("FUNCTION PUREF FUNCTION BUMP", "MOVE PUREF (V W) TO Z.\n    MOVE BUMP (V W) TO Z");
    for (statement, ends) in [
        ("COMPUTE Z = PUREF (X) + BUMP (Y)", left_out("PUREF", "PUREF", "BUMP (Y)")),
        ("MOVE PUREF (X) TO J.\n    MOVE BUMP (Y) TO K.\n    COMPUTE Z = J + K", Runs("00143")),
        ("MOVE BUMP (Y) TO K.\n    MOVE PUREF (X) TO J.\n    COMPUTE Z = J + K", Runs("00144")),
    ] {
        cases.push(sticky("MUF-454", "CALL \"S\"", statement, "Z", owner, ends));
    }
    // Nothing of this is asked without the directive, and with "1".
    for first in ["", "$SET STICKY-LINKAGE\"1\"\n"] {
        for (statement, result) in [("COMPUTE Z = Y + CALLER (X)", "00031"), ("COMPUTE Z = ONE (X) + CALLER (Y)", "00014")] {
            cases.push(case("MUF-454", format!("{first}{}", beside_program(&format!("    {statement}.\n    DISPLAY Z.\n"), none)), Runs(result)));
        }
    }
    all_hold("links", cases);
}

/// Each row whose test is in this file is named here, and each id here has such a row.
#[test]
fn rows_and_tests() {
    let own = include_str!("user_function_cases.rs");
    let table = fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../design/cases/mf-user-functions.tsv")).unwrap();
    let rows: BTreeSet<String> = table.lines().skip(1).map(|l| l.split('\t').collect::<Vec<_>>()).filter(|c| c[7].contains("user_function_cases.rs::")).map(|c| c[0].to_string()).collect();
    assert!(rows.len() > 80, "{}", rows.len());
    let missing: Vec<&String> = rows.iter().filter(|id| !own.contains(&format!("\"{id}\"")) && !own.contains(&format!("({id})")) && !own.contains(&format!("{id}:")) && !own.contains(&format!("{id},"))).collect();
    assert!(missing.is_empty(), "rows without a program: {missing:?}");
}
