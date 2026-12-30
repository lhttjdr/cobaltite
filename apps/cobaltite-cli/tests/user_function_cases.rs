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

enum Ends {
    /// Shows this, and ends with this status.
    Runs(&'static str),
    /// Shows this, and ends at a statement with a message which has the text.
    Stops(&'static str, &'static str),
    /// Refused before the run, with this text in the message.
    Refused(&'static str),
}

use Ends::{Refused, Runs, Stops};

struct Case {
    id: &'static str,
    dialect: &'static str,
    /// `--unspecified`.
    level: Option<&'static str>,
    source: String,
    ends: Ends,
}

const NOW: &str = "MF";
const EARLY: &str = "MF:VC-2.3-U2";
const LATE: &str = "MF:VC-12.0";

fn case(id: &'static str, source: String, ends: Ends) -> Case {
    Case { id, dialect: NOW, level: None, source, ends }
}

/// The same program at the oldest release whose storage rules were read, and at the newest one.
fn at_both(id: &'static str, source: String, ends: impl Fn() -> Ends) -> [Case; 2] {
    [EARLY, LATE].map(|dialect| Case { id, dialect, level: None, source: source.clone(), ends: ends() })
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
        Runs(shows) | Stops(shows, _) => {
            let why = if let Stops(_, why) = case.ends { Some(why) } else { None };
            let is_right = |o: &Output| shown(o) == shows && o.status.success() == why.is_none() && why.is_none_or(|w| errors(o).contains(w));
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
    let missing = "the returning item R of the function F is used, but nothing has given it a value in this activation (UCA081 ";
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
    let missing = "the returning item R of the function F is used, but nothing has given it a value in this activation (UCA081 ";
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
        ("CALL \"S\"", "not supported yet: the function F has CALL"),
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
        case("MUF-294", two("01 B REDEFINES A PIC X(4).\n", "USING A B RETURNING R", "X Y"), Refused("not supported yet: the function F has the parameters A and B, which have the same storage")),
        case("MUF-294", two("01 B REDEFINES A PIC X(4).\n", "USING A B RETURNING R", "X X"), Refused("not supported yet: the function F has the parameters A and B, which have the same storage")),
        case("MUF-294", two("01 B REDEFINES A PIC X(4).\n01 C REDEFINES A PIC X(4).\n", "USING B C RETURNING R", "X Y"), Refused("not supported yet: the function F has the parameters B and C, which have the same storage")),
        case("MUF-294", two("01 B REDEFINES A PIC X(4).\n01 C REDEFINES A PIC X(4).\n", "USING B C RETURNING R", "X X"), Refused("not supported yet: the function F has the parameters B and C, which have the same storage")),
        case("MUF-294", with(F, &[("01 P PIC 9(4).\n01 R PIC 9(4).\n", "01 R PIC 9(4).\n01 P REDEFINES R PIC 9(4).\n")]), Refused("not supported yet: the function F has the parameter P, which has the storage of the returning item R")),
        case("MUF-301", with(F, &[(RESULT, "01 R REDEFINES P PIC 9(4).\n")]), Refused("the returning item R has REDEFINES, which its description must not have (HRLHLHDPF602)")),
        case("MUF-301", with(F, &[(HEADER, "USING P RETURNING P"), (DO, "    ADD 1 TO P.\n")]), Refused("P is the returning item and a parameter, which has to be another item (HRLHLHDPF602)")),
    ];
    all_hold("definitions", all);
}

/// A function with the item A and `more` behind it in LINKAGE, and the arguments X and Y.
fn two(more: &str, header: &str, arguments: &str) -> String {
    with(
        F,
        &[
            (PARAMETER, &format!("01 A PIC X(4).\n{more}")),
            (HEADER, header),
            (DO, "    MOVE 1 TO R.\n"),
            (ITEMS, "01 X PIC X(4) VALUE \"abcd\".\n01 Y PIC X(4) VALUE \"efgh\".\n01 Z PIC 9(4) VALUE 0.\n"),
            ("F (X)", &format!("F ({arguments})")),
        ],
    )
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
        case("MUF-282", with(F, &[(RESULT, "01 R.\n   05 R1 PIC X.\n"), (DO, "    MOVE \"A\" TO R1.\n"), (USE, "    DISPLAY F (X).\n")]), Refused("not supported yet: the function F gives back R, which is a group")),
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
        ("PIC 9(4) COMP-3", "not supported yet: the function F gives back R, which is COMP-3"),
        ("PIC 9(4) COMP-5", "not supported yet: the function F gives back R, which is COMP-5"),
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
    let mut all = Vec::new();
    for (id, statement, told) in [
        ("MUF-129", "INITIALIZE Z REPLACING NUMERIC DATA BY F (X)", "not supported yet: the function F in INITIALIZE"),
        ("MUF-251", "IF F (X) = 2 AND Z = 0 DISPLAY \"A\" END-IF", "not supported yet: the function F in a condition of more than one part; MOVE its result to an item in a statement before"),
        ("MUF-251", "IF F (X) = 2 OR Z = 0 DISPLAY \"A\" END-IF", "not supported yet: the function F in a condition of more than one part"),
        ("MUF-251", "IF NOT F (X) = 2 DISPLAY \"A\" END-IF", "not supported yet: the function F in a condition of more than one part"),
        ("MUF-251", "IF Z = 1 AND T (F (1)) = 3 DISPLAY \"A\" END-IF", "not supported yet: the function F in a condition of more than one part"),
        ("MUF-251", "PERFORM UNTIL F (X) = 2 ADD 1 TO Z END-PERFORM", "not supported yet: the function F in UNTIL"),
        ("MUF-251", "EVALUATE F (X) WHEN 2 DISPLAY \"A\" END-EVALUATE", "not supported yet: the function F in EVALUATE"),
        ("MUF-251", "EVALUATE Z WHEN F (X) DISPLAY \"A\" END-EVALUATE", "not supported yet: the function F in EVALUATE"),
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
        ("MUF-283", "GOBACK RETURNING F (X)", "not supported yet: the function F in GOBACK RETURNING"),
        ("MUF-283", "STOP RUN RETURNING F (X)", "not supported yet: the function F in STOP RUN RETURNING"),
        ("MUF-283", "COMPUTE Z = F (X) ON SIZE ERROR DISPLAY \"A\" END-COMPUTE", "not supported yet: the function F in a statement with ON SIZE ERROR"),
        ("MUF-283", "MOVE T (F (X)) TO Z", "not supported yet: the function F in a subscript"),
        ("MUF-283", "MOVE A (F (X):2) TO C", "not supported yet: the function F in a reference modification"),
    ] {
        let source = place(statement);
        let source = if statement.starts_with("SET IX") { with(&source, &[("OCCURS 5 VALUE 1.", "OCCURS 5 INDEXED BY IX.")]) } else { source };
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
        let source = if id == "MUF-271" { source.replace("05 T PIC 9(4) OCCURS 5 VALUE 1", "05 T PIC X(4) OCCURS 5").replace("PIC X(4).\nPROCEDURE", "PIC 9(4).\nPROCEDURE").replace("MOVE \"abcd\" TO R", "MOVE 1 TO R") } else { source };
        all.push(case(id, source, Refused(told)));
    }
    for (statement, told) in [
        ("COMPUTE Z = F (X + G (1))", "not supported yet: the function G in an argument of F"),
        ("COMPUTE Z = F (T (G (1)))", "not supported yet: the function G in a subscript"),
    ] {
        all.push(case("MUF-277", and_g(statement), Refused(told)));
    }
    // SEARCH needs an index.
    let search = with(&place("SEARCH T WHEN T (IX) = F (X) DISPLAY \"A\" END-SEARCH"), &[("OCCURS 5 VALUE 1.", "OCCURS 5 INDEXED BY IX.")]);
    all.push(case("MUF-251", search, Refused("not supported yet: the function F in SEARCH")));
    let redefined = with(&place("MOVE F (J2) TO T (I)"), &[("01 J PIC 9(4) VALUE 1.\n", "01 J2 REDEFINES I PIC 9(4).\n")]);
    all.push(case("MUF-279", redefined, Refused("not supported yet: the function F can change I, which tells where the receiver T (I) is")));
    let linkage = with(&place("COMPUTE Z = L + F (X)"), &[("01 C PIC X(9).\n", "01 C PIC X(9).\nLINKAGE SECTION.\n01 L PIC 9(4).\n"), ("PROCEDURE DIVISION.\nM-BEGIN", "PROCEDURE DIVISION USING L.\nM-BEGIN")]);
    all.push(case("MUF-278", linkage, Refused("not supported yet: the function F can change the operand L beside it")));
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

/// What can go beyond a parameter: HRLHLHEXAM04, HRCDRHCDIR6Q, HRCDRHCDIR1H, HRCDRHCDIR1I, and the point UDI073.
#[test]
fn beyond_a_parameter() {
    let part = |statement: &str| {
        with(
            F,
            &[
                (PARAMETER, "01 P PIC X.\n01 N PIC 9.\n"),
                (HEADER, "USING P N RETURNING R"),
                (DO, &format!("    {statement}.\n    MOVE 1 TO R.\n")),
                (ITEMS, "01 G.\n   05 A PIC X VALUE \"a\".\n   05 B PIC 9 VALUE 2.\n01 N PIC 9 VALUE 1.\n01 I PIC 9 VALUE 1.\n01 TS.\n   05 T PIC 9(4) OCCURS 3 VALUE 1.\n01 Z PIC 9(4) VALUE 0.\n"),
                (USE, "    PERFORM 2 TIMES\n        COMPUTE Z = B + F (A N)\n        DISPLAY Z A B\n        ADD 1 TO N\n    END-PERFORM.\n"),
            ],
        )
    };
    let long = |statement: &str| with(F, &[(PARAMETER, "01 P PIC X(3).\n"), (DO, &format!("    {statement}.\n    MOVE 1 TO R.\n")), ("01 X PIC 9(4) VALUE 5.\n", "01 X PIC X(3) VALUE \"abc\".\n")]);
    let result = with(F, &[(RESULT, "01 R PIC X(4).\n"), (DO, "    MOVE \"abcd\" TO R.\n    MOVE \"z\" TO R (1:P).\n"), ("MOVE F (X) TO Z.\n    DISPLAY Z", "DISPLAY F (X)")]);
    let ways = "with SSRANGE\"2\" in the function its end is checked";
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
    let free = "$SET NOBOUND NOBOUNDOPT\n";
    let beside = |statement: &str| {
        format!("{free}{}", uses("01 X PIC 9(4) VALUE 5.\n01 TS.\n   05 T PIC 9(4) OCCURS 3 VALUE 1.\n01 I PIC 9 VALUE 1.\n01 Z PIC 9(4) VALUE 0.\n", &format!("    {statement}.\n    DISPLAY Z.\n")))
    };
    let not_checked = "not supported yet: the function F beside T (I), whose subscript is not checked with NOBOUNDOPT; give BOUND";
    let mut all = vec![
        case("MUF-290", part("MOVE \"z9\" TO P (1:N)"), Refused("not supported yet: the function F has P (1:N), which can go beyond P; with SSRANGE\"2\" in the function its end is checked")),
        case("MUF-290", with(&part("MOVE \"z9\" TO P (1:N)"), &[("COMPUTE Z = B + F (A N)", "MOVE F (A N) TO T (I)")]), Refused(ways)),
        case("MUF-290", part("MOVE \"z9\" TO P (1:2)"), Refused("not supported yet: the function F has P (1:2), which can go beyond P")),
        case("MUF-290", part("DISPLAY P (1:N)"), Refused("not supported yet: the function F has P (1:N), which can go beyond P")),
        case("MUF-290", result, Refused("not supported yet: the function F has R (1:P), which can go beyond R")),
        case("MUF-290", long("DISPLAY P (1:1)"), Runs("a\n0001")),
        case("MUF-290", long("DISPLAY P (2:)"), Runs("bc\n0001")),
        case("MUF-296", with(F, &[(PARAMETER, "01 A PIC X(4).\n01 V REDEFINES A.\n   05 V1 PIC XX.\n   05 V2 PIC XX.\n"), (HEADER, "USING A RETURNING R"), (DO, "    DISPLAY V1 \" \" V2.\n    MOVE \"yy\" TO V2.\n    MOVE 1 TO R.\n"), ("01 X PIC 9(4) VALUE 5.\n", "01 X PIC X(4) VALUE \"abcd\".\n"), ("DISPLAY Z", "DISPLAY X")]), Runs("ab cd\nabyy")),
        case("MUF-297", format!("$SET SSRANGE\"2\"\n{}", part("MOVE \"z\" TO P (1:N)")), Stops("0003z2", "P(1:2) is not within its 1 characters")),
        case("MUF-299", with(F, &[(PARAMETER, "01 P PIC X.\n01 V REDEFINES P PIC XX.\n"), (DO, "    MOVE 1 TO R.\n"), ("01 X PIC 9(4) VALUE 5.\n", "01 X PIC X.\n")]), Refused("not supported yet: the function F has V, which is longer than the parameter P; describe it no longer than P")),
        case("MUF-299", table(free), Refused("not supported yet: the function F has C (I), whose subscript is not checked with NOBOUNDOPT; give BOUND")),
        case("MUF-299", with(&table(free), &[("C (I)", "C (1)")]), Runs("0003zbc2\n0003zbc2\n0003zbc2")),
        case("MUF-299", beside("MOVE F (T (I)) TO Z"), Refused(not_checked)),
        case("MUF-299", beside("COMPUTE Z = F (X) + T (I)"), Refused(not_checked)),
        case("MUF-299", beside("COMPUTE Z = F (X) + T (1)"), Runs("0007")),
        // The same statement with BOUND, which holds without a directive.
        case("MUF-299", with(&beside("COMPUTE Z = F (X) + T (I)"), &[(free, "")]), Runs("0007")),
        Case { dialect: EARLY, ..case("MUF-302", part("MOVE \"z9\" TO P (1:N)"), Refused("not supported yet: the function F has P (1:N), which can go beyond P; a table which redefines P, 01 V REDEFINES P with 05 C PIC X OCCURS, has the characters as C (I)")) },
    ];
    all.extend(at_both("MUF-303", table(""), || Stops("0003zbc2\n0003zzc2", "a subscript of C is 4, and has to be from 1 to 3")));
    all_hold("beyond", all);
    // "SSRANGE is not named", as it is refused there.
    let here = folder("before-parts");
    fs::write(here.join("m.cbl"), part("MOVE \"z9\" TO P (1:N)")).unwrap();
    for release in [EARLY, "MF:VC-2.1"] {
        let o = cobaltite(&here, &["run", "--format", "FREE", "--dialect", release, "m.cbl"]);
        assert!(errors(&o).contains("01 V REDEFINES P with 05 C PIC X OCCURS") && !errors(&o).contains("SSRANGE"), "MUF-302, {release}: {}", told(&o));
    }
    fs::remove_dir_all(&here).unwrap();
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
    fs::write(here.join("m.cbl"), ADDUP).unwrap();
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
    let statement = marked[0]["id"].as_str().unwrap();
    let edges: Vec<&Value> = lines.iter().filter(|l| l["from"] == *statement || l["start"]["id"] == *statement).collect();
    assert!(!edges.iter().any(|e| e["label"] == "CALLS"), "MUF-285: {edges:?}");
    let used = |item: &str| edges.iter().any(|e| e["label"] == "USES" && e.to_string().contains(&format!("/{item}\"")) && e["properties"]["access"] == "update");
    assert!(used("X") && used("Y"), "MUF-285: {edges:?}");
    let o = cobaltite(&here, &["lint", "--format", "FREE", "--dialect", "MF", "src/m.cbl"]);
    assert!(!told(&o).to_uppercase().contains("ADDUP"), "MUF-285: {}", told(&o));
    fs::remove_dir_all(&here).unwrap();
}

/// Every statement of the grammar is in the list of the gate or here, so that a new one is thought of (MUF-129, MUF-274).
#[test]
fn every_statement_is_decided() {
    let grammar = include_str!("../../../crates/cobaltite-grammars/kg/Cobol.kg");
    let all: BTreeSet<&str> = grammar.lines().filter_map(|l| l.trim().strip_prefix("def ")).filter_map(|l| l.split(|c: char| !c.is_ascii_alphanumeric()).next()).filter(|n| n.ends_with("Statement")).collect();
    let refused: BTreeSet<&str> = "acceptStatement acquireStatement allocateStatement attachStatement callStatement cancelStatement chainStatement checkpointStatement closeStatement commitStatement \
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
    assert_eq!(programs, 5);
    // What the page says of the points and of Java.
    for page in pages {
        for word in ["UCA079", "UCA080", "UCA081=unguaranteed", "SSRANGE\"2\"", "not supported yet: the function", "in Java", "Incomplete parse", "not understood", "FUNCTION SEVEN ()"] {
            assert!(page.contains(word), "{word}");
        }
    }
    fs::remove_dir_all(&here).unwrap();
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
