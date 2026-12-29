//! A COPY or REPLACE which was left in the text: the rows of `design/cases/copy-left.tsv`. Compiling a text with COPY is "logically
//! equivalent to the processing of all COPY statements before the processing of the resultant compilation group" (HRLHLHCOMP02 of
//! Visual COBOL 7.0; Enterprise COBOL 6.5 Language Reference, p. 704), so without the text of a copybook it is another program: `run`,
//! `compile` and `java` refuse it before anything runs, and `check`, `lint` and `analyze` tell once what they do not know.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

use serde_json::Value;

mod native;
mod parallel;
mod selection;

/// What a program does, in `run`, compiled and in Java.
enum Does {
    Shows(&'static str),
    /// Nothing is shown, and each of these is told, in this order.
    Refused(Vec<String>),
}

/// What `check`, `lint` and `analyze` tell of the statements which were not done.
#[derive(Clone, Copy, PartialEq)]
enum Told {
    Nothing,
    /// The one message for a file which is read without preprocessing.
    NotRead,
    /// With preprocessing, the reason of one statement.
    Why(&'static str),
    /// The file cannot be parsed, which is told.
    NoParse,
}

struct Case {
    id: &'static str,
    name: String,
    source: String,
    books: Vec<(&'static str, &'static str)>,
    dialect: &'static str,
    directives: &'static str,
    sql: bool,
    preprocess: bool,
    does: Does,
    told: Told,
    /// The exit status of `check`: 1 where it finds something which is certain.
    status: i32,
}

/// Lines in area B, but for those which begin with `<`, which go to area A, and with `$` or `*`, to column 7.
fn text(lines: &str) -> String {
    let placed = |l: &str| match l.as_bytes().first() {
        Some(b'<') => format!("       {}\n", &l[1..]),
        Some(b'$' | b'*') => format!("      {l}\n"),
        _ => format!("           {l}\n"),
    };
    lines.lines().map(placed).collect()
}

/// A program T: what stands before its procedure division, and this.
fn program(before: &str, procedure: &str) -> String {
    text(&format!("<IDENTIFICATION DIVISION.\n<PROGRAM-ID. T.\n{before}\n<PROCEDURE DIVISION.\n{procedure}"))
}

fn working(data: &str) -> String {
    program(&format!("<DATA DIVISION.\n<WORKING-STORAGE SECTION.\n{data}"), RAN)
}

const RAN: &str = "DISPLAY \"RAN\".\nGOBACK.";
const VAL: (&str, &str) = ("VAL.cpy", "           VALUE \"GOOD\".\n");
const NOT_READ: &str = "its text is not in the program: copybooks are read with --preprocess, or in a project without expand = false; where they are read, another message tells why this one was not taken";
const NOT_DONE: &str = "it was not done: that needs --preprocess, or a project without expand = false";
const MISSING: Told = Told::Why("Missing copybook NOTHERE");

fn missing(statement: &str) -> String {
    let how = if statement.starts_with("REPLACE") { NOT_DONE } else { NOT_READ };
    format!("something is missing here: {statement} ({how})")
}

fn case(id: &'static str, name: &str, source: String, does: Does, told: Told) -> Case {
    let preprocess = matches!(told, Told::Why(_));
    Case { id, name: name.to_string(), source, books: Vec::new(), dialect: "mf", directives: "", sql: false, preprocess, does, told, status: 0 }
}

/// The program is refused for `COPY NOTHERE.` alone, without preprocessing and with it.
fn both(id: &'static str, name: &str, source: &str) -> [Case; 2] {
    [("not read", Told::NotRead), ("missing", MISSING)].map(|(way, told)| case(id, &format!("{name}, {way}"), source.to_string(), Does::Refused(vec![missing("COPY NOTHERE.")]), told))
}

#[allow(clippy::too_many_lines)]
fn cases() -> Vec<Case> {
    let refused = |parts: &[&str]| Does::Refused(parts.iter().map(|p| p.to_string()).collect());
    let not_there = || Does::Refused(vec![missing("COPY NOTHERE.")]);
    let mut all = Vec::new();

    let shows_x = |data: &str| program(&format!("<DATA DIVISION.\n<WORKING-STORAGE SECTION.\n{data}"), "DISPLAY X.\nGOBACK.");
    let value = || shows_x("<01 X PIC X(4) COPY VAL.");
    all.push(Case { books: vec![VAL], ..case("CPL-001", "VALUE in the copybook", value(), Does::Refused(vec![missing("COPY VAL.")]), Told::NotRead) });
    all.push(Case { books: vec![VAL], preprocess: true, ..case("CPL-002", "VALUE in the copybook", value(), Does::Shows("GOOD"), Told::Nothing) });
    all.push(case("CPL-003", "PIC", working("<01 X PIC X(4) COPY NOTHERE."), not_there(), MISSING));
    for dialect in ["ibm", "gc", "rm"] {
        for c in both("CPL-004", dialect, &working("<01 X PIC X(4) COPY NOTHERE.")) {
            all.push(Case { dialect, ..c });
        }
    }
    for (name, data) in [
        ("VALUE", "<01 X PIC X(4) VALUE \"AAAA\" COPY NOTHERE."),
        ("USAGE", "<01 X USAGE COMP-1 COPY NOTHERE."),
        ("OCCURS", "<01 G.\n05 X PIC X OCCURS 3 COPY NOTHERE."),
        ("REDEFINES", "<01 Y PIC X(4).\n<01 X REDEFINES Y PIC X(4) COPY NOTHERE."),
        ("level 77", "<77 X PIC X COPY NOTHERE."),
    ] {
        all.extend(both("CPL-005", name, &working(data)));
    }
    let file = |entry: &str, records: &str| {
        program(&format!("<ENVIRONMENT DIVISION.\n<INPUT-OUTPUT SECTION.\n<FILE-CONTROL.\n{entry}\n<DATA DIVISION.\n<FILE SECTION.\n{records}"), RAN)
    };
    const SELECT: &str = "SELECT F ASSIGN \"f.dat\".";
    all.extend(both("CPL-006", "LOCAL-STORAGE", &program("<DATA DIVISION.\n<LOCAL-STORAGE SECTION.\n<01 L PIC X(4) COPY NOTHERE.", RAN)));
    all.extend(both("CPL-006", "LINKAGE", &program("<DATA DIVISION.\n<LINKAGE SECTION.\n<01 L PIC X(4) COPY NOTHERE.", RAN)));
    all.extend(both("CPL-006", "FD", &file(SELECT, "<FD F.\n<01 L PIC X(4) COPY NOTHERE.")));
    let nested = program("", RAN) + &text("<IDENTIFICATION DIVISION.\n<PROGRAM-ID. N.\n<DATA DIVISION.\n<WORKING-STORAGE SECTION.\n<01 X PIC X COPY NOTHERE.\n<PROCEDURE DIVISION.\nGOBACK.\n<END PROGRAM N.\n<END PROGRAM T.");
    let second = program("", RAN) + &text("<END PROGRAM T.\n<IDENTIFICATION DIVISION.\n<PROGRAM-ID. S.\n<DATA DIVISION.\n<LINKAGE SECTION.\n<01 X PIC X COPY NOTHERE.\n<PROCEDURE DIVISION.\nGOBACK.\n<END PROGRAM S.");
    all.extend(both("CPL-007", "nested", &nested));
    all.extend(both("CPL-007", "second program", &second));
    let prototype = text("<PROGRAM-ID. S IS EXTERNAL.\n<DATA DIVISION.\n<LINKAGE SECTION.\n<01 X PIC X COPY NOTHERE.\n<PROCEDURE DIVISION USING X.\n<END PROGRAM S.") + &program("", RAN);
    all.extend(both("CPL-007", "call prototype", &prototype));
    all.extend(both("CPL-008", "no clause", &working("<01 X COPY NOTHERE.")));
    all.push(Case {
        books: vec![("REC.cpy", "           VALUE \"GOOD\" COPY REC.\n")],
        ..case("CPL-009", "recursion", working("<01 X PIC X(4) COPY REC."), Does::Refused(vec![missing("COPY REC.")]), Told::Why("Recursive inclusion of copybook"))
    });
    all.push(Case {
        books: vec![("VAL.CPY", VAL.1)],
        ..case("CPL-010", "operand", working("<01 X PIC X(4) COPY \"VAL.CPY\" REPLACING ==== BY ==A==."), refused(&["something is missing here: COPY \"VAL.CPY\" REPLACING"]), Told::Why("not supported: COPY \"VAL.CPY\" REPLACING"))
    });
    all.push(Case { books: vec![VAL], ..case("CPL-010", "library", working("<01 X PIC X(4) COPY VAL OF NOLIB."), Does::Refused(vec![missing("COPY VAL OF NOLIB.")]), Told::Why("Missing copybook VAL")) });
    all.push(case("CPL-011", "from REPLACE", working("REPLACE ==XX== BY ==PIC X(4) COPY NOTHERE.==.\n<01 X XX."), not_there(), MISSING));

    all.extend(both("CPL-012", "WORKING-STORAGE", &working("COPY NOTHERE.")));
    all.extend(both("CPL-012", "behind 01 X.", &working("<01 X.\nCOPY NOTHERE.")));
    all.extend(both("CPL-012", "behind FD F.", &file(SELECT, "<FD F.\nCOPY NOTHERE.")));
    all.extend(both("CPL-012", "behind SELECT", &file(&format!("{SELECT}\nCOPY NOTHERE."), "<FD F.\n<01 R PIC X.")));
    all.extend(both("CPL-012", "SPECIAL-NAMES", &program("<ENVIRONMENT DIVISION.\n<CONFIGURATION SECTION.\n<SPECIAL-NAMES.\nCOPY NOTHERE.", RAN)));
    all.extend(both("CPL-012", "I-O-CONTROL", &file(&format!("{SELECT}\n<I-O-CONTROL.\nCOPY NOTHERE."), "<FD F.\n<01 R PIC X.")));
    all.extend(both("CPL-013", "FD", &file(SELECT, "<FD F COPY NOTHERE.\n<01 R PIC X(4).")));
    all.extend(both("CPL-013", "SD", &file(SELECT, "<SD F COPY NOTHERE.\n<01 R PIC X(4).")));
    all.extend(both("CPL-013", "RECORD CONTAINS", &file(SELECT, "<FD F RECORD CONTAINS 4 CHARACTERS COPY NOTHERE.\n<01 R PIC X(4).")));
    for preprocess in [false, true] {
        let way = if preprocess { "missing" } else { "not read" };
        let one = |name: &str, source: String, why: &str, told: Told, status: i32| Case { preprocess, status, ..case("CPL-014", &format!("{name}, {way}"), source, refused(&[why]), told) };
        all.push(one("SELECT", file("SELECT F ASSIGN \"f.dat\" COPY NOTHERE.", "<FD F.\n<01 R PIC X."), "not understood: ", if preprocess { MISSING } else { Told::Nothing }, 1));
        all.push(one("88 without VALUE", working("<01 X PIC X.\n88 T1 COPY NOTHERE."), "not understood: ", if preprocess { MISSING } else { Told::NotRead }, 0));
        all.push(one("88", working("<01 X PIC X.\n88 T1 VALUE \"A\" COPY NOTHERE."), "Incomplete parse", Told::NoParse, 1));
    }
    let procedure = |lines: &str| program("", lines);
    all.extend(both("CPL-015", "alone", &procedure(&format!("COPY NOTHERE.\n{RAN}"))));
    all.extend(both("CPL-015", "in a sentence", &procedure("DISPLAY \"RAN\"\nCOPY NOTHERE.\nGOBACK.")));
    all.extend(both("CPL-015", "IF", &procedure("DISPLAY \"RAN\"\nIF 1 = 1\nCOPY NOTHERE.\nEND-IF.\nGOBACK.")));
    all.extend(both("CPL-015", "section", &procedure(&format!("<S SECTION.\nCOPY NOTHERE.\n<P.\n{RAN}"))));
    let declaratives = file(SELECT, "<FD F.\n<01 R PIC X.").replace(&text(RAN), &text(&format!(
        "<DECLARATIVES.\n<D SECTION.\nUSE AFTER ERROR PROCEDURE ON F.\nCOPY NOTHERE.\n<END DECLARATIVES.\n<M SECTION.\n<P.\n{RAN}"
    )));
    all.extend(both("CPL-015", "DECLARATIVES", &declaratives));
    all.extend(both("CPL-015", "behind GOBACK", &procedure(&format!("{RAN}\nCOPY NOTHERE."))));

    let other = |between: &str| program("", RAN) + &text(&format!("<END PROGRAM T.\n{between}")) + &program("", RAN).replace("PROGRAM-ID. T.", "PROGRAM-ID. U.");
    const REPLACE: &str = "REPLACE ==XX== BY ==YY==.";
    const NO_PROGRAM: &str = "not supported: what starts here is not a program, as it has no PROGRAM-ID";
    all.extend(both("CPL-016", "before the program", &(text("COPY NOTHERE.") + &program("", RAN))));
    for c in both("CPL-016", "between two programs", &other("COPY NOTHERE.")) {
        all.push(Case { does: Does::Refused(vec![missing("COPY NOTHERE."), NO_PROGRAM.to_string()]), ..c });
    }
    all.push(case("CPL-016", "REPLACE between two programs", other(REPLACE), Does::Refused(vec![missing(REPLACE), NO_PROGRAM.to_string()]), Told::NotRead));
    all.push(case("CPL-017", "WORKING-STORAGE", working(&format!("{REPLACE}\n<01 X PIC X.")), Does::Refused(vec![missing(REPLACE)]), Told::NotRead));
    all.push(case("CPL-017", "before the program", text(REPLACE) + &program("", RAN), Does::Refused(vec![missing(REPLACE)]), Told::NotRead));
    all.push(case("CPL-018", "REPLACE OFF", working("REPLACE OFF.\n<01 X PIC X."), Does::Shows("RAN"), Told::Nothing));
    let controls = "<IDENTIFICATION DIVISION.\n<PROGRAM-ID. T.\n<AUTHOR. COPY NOTHERE.\n<DATA DIVISION.\n<WORKING-STORAGE SECTION.\n* COPY NOTHERE.\n\
                    <01 COPY-X PIC X(6) VALUE \" COPY \". *> COPY NOTHERE.\n<01 X-COPY PIC X VALUE \"N\".\n$IF NOWHERE DEFINED\nCOPY NOTHERE.\n$END\n\
                    <PROCEDURE DIVISION.\nMOVE \" COPY NOTHERE. \" TO COPY-X.\nIF COPY-X = X-COPY DISPLAY COPY-X.\nDISPLAY \"RAN\".\nGOBACK.";
    all.push(case("CPL-019", "words which are no statements", text(controls), Does::Shows("RAN"), Told::Nothing));
    let include = |first: &str| text(first) + &working("*++INCLUDE NOTHERE\n<01 X PIC X.");
    const INCLUDE: &str = "not supported: ++INCLUDE NOTHERE, as its file was not included";
    all.push(Case { directives: "PANVALET\"2\"", ..case("CPL-020", "--directives", include(""), refused(&[INCLUDE]), Told::Nothing) });
    all.push(case("CPL-020", "$SET", include("$SET PANVALET\"2\""), refused(&[INCLUDE]), Told::Nothing));
    all.push(case("CPL-020", "without PANVALET", include(""), Does::Shows("RAN"), Told::Nothing));
    all.push(Case { directives: "PANVALET\"2\" NOPANVALET-INCLUDES-IN-COMMENTS", ..case("CPL-020", "NOPANVALET-INCLUDES-IN-COMMENTS", include(""), Does::Shows("RAN"), Told::Nothing) });
    const SQL: &str = "EXEC SQL INCLUDE NOTHERE END-EXEC.";
    for (name, source, why) in [
        ("entry", working(SQL), "something is missing here: EXEC SQL INCLUDE NOTHERE END-EXEC"),
        ("in an entry", working(&format!("<01 X PIC X(4) {SQL}")), "not understood: "),
        ("FD", file(SELECT, &format!("<FD F {SQL}\n<01 R PIC X(4).")), "not understood: "),
        ("statement", procedure(&format!("{SQL}\n{RAN}")), "INCLUDE NOTHERE"),
    ] {
        for preprocess in [false, true] {
            let is_known = matches!(name, "entry" | "statement");
            let told = if preprocess { Told::Why("Missing SQL include file NOTHERE") } else if is_known { Told::NotRead } else { Told::Nothing };
            all.push(Case { preprocess, sql: true, status: i32::from(name == "FD"), ..case("CPL-021", &format!("{name}, {}", if preprocess { "missing" } else { "not read" }), source.clone(), refused(&[why]), told) });
        }
    }
    // The procedure division is in the copybook.
    let end = text("<IDENTIFICATION DIVISION.\n<PROGRAM-ID. T.\n<DATA DIVISION.\n<WORKING-STORAGE SECTION.\n<01 X PIC X.\nCOPY PROCDIV.");
    all.push(Case { dialect: "ibm", ..case("CPL-030", "PROCEDURE DIVISION", end, Does::Refused(vec![missing("COPY PROCDIV."), "T has no PROCEDURE DIVISION".to_string()]), Told::NotRead) });
    // USE FOR DEBUGGING without WITH DEBUGGING MODE: its section is a comment for the statements, but not for COPY and REPLACE.
    let debugging = |statement: &str| program("", &format!("<DECLARATIVES.\n<D SECTION.\nUSE FOR DEBUGGING ON ALL PROCEDURES.\n<E.\n{statement}\n<END DECLARATIVES.\n<M SECTION.\n<P.\n{RAN}"));
    for dialect in ["mf", "ibm", "gc"] {
        for c in both("CPL-033", &format!("COPY, {dialect}"), &debugging("COPY NOTHERE.")) {
            all.push(Case { dialect, ..c });
        }
        all.push(Case { dialect, ..case("CPL-033", &format!("REPLACE, {dialect}"), debugging(REPLACE), Does::Refused(vec![missing(REPLACE)]), Told::NotRead) });
    }
    all
}

struct Folder(PathBuf);

impl Folder {
    fn new(name: &str) -> Folder {
        let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("copy-left-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(&folder).unwrap();
        Folder(folder)
    }

    /// `cobaltite` in this folder: its exit status, what it shows, and its messages.
    fn runs(&self, arguments: &[&str]) -> (Option<i32>, String, String) {
        ended(cobaltite(&self.0).args(arguments).output().unwrap())
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        if !std::thread::panicking() {
            let _ = fs::remove_dir_all(&self.0);
        }
    }
}

fn cobaltite(folder: &Path) -> Command {
    let mut c = Command::new(env!("CARGO_BIN_EXE_cobaltite"));
    c.env_remove("ORACLE_HOME").env_remove("COBCPY").current_dir(folder).stdin(Stdio::null());
    c
}

fn ended(o: Output) -> (Option<i32>, String, String) {
    let text = |b: Vec<u8>| String::from_utf8(b).unwrap().replace("\r\n", "\n");
    (o.status.code(), text(o.stdout), text(o.stderr))
}

/// The messages, without that of the rules which are only assumed.
fn messages(text: &str) -> Vec<&str> {
    text.lines().filter(|l| !l.starts_with("What the program does may depend on rules")).collect()
}

/// What differs from the case in one way of running it.
fn differs(case: &Case, way: &str, (code, out, told): &(Option<i32>, String, String)) -> Option<String> {
    let fits = match &case.does {
        Does::Shows(text) => *code == Some(0) && out.trim_end() == *text,
        Does::Refused(parts) => {
            let mut rest = told.as_str();
            let in_order = parts.iter().all(|p| rest.split_once(p.as_str()).map(|(_, after)| rest = after).is_some());
            // One message for the statement, and with preprocessing the reason before it.
            let of_missing = parts.iter().filter(|p| p.starts_with("something is missing here")).count();
            let once = ["COPY ", "REPLACE ", "EXEC "].iter().map(|s| told.matches(&format!("something is missing here: {s}")).count()).sum::<usize>() == of_missing;
            let has_reason = match case.told {
                Told::Why(why) => told.contains(&format!("preprocessing: {why}")),
                // What cannot be parsed can have the reason, too.
                Told::NoParse => true,
                _ => !told.contains("preprocessing: "),
            };
            code.is_some_and(|c| c != 0) && out.is_empty() && in_order && once && has_reason && !told.contains("not supported: COPY NOTHERE") && (of_missing == 0 || case.id == "CPL-012" || !told.contains("the length of "))
        }
    };
    (!fits).then(|| format!("{way}: {code:?}\n{out}{told}"))
}

fn options_of(case: &Case) -> Vec<&'static str> {
    let mut options = vec!["--dialect", case.dialect];
    if !case.directives.is_empty() {
        options.extend(["--directives", case.directives]);
    }
    if case.sql {
        options.extend(["--sql", "oracle"]);
    }
    if case.preprocess {
        options.push("--preprocess");
    }
    options.push("a.cbl");
    options
}

const NOT_KNOWN: &str = "not known here: give --preprocess, or in a project remove expand = false";

/// Each program is refused by `run`, `compile` and `java`, or runs in all three; and `check`, `lint` and `analyze` tell once of the
/// statements which were not done (HRLHLHCOMP02, HRLHLHCOMP03).
#[test]
fn programs_with_a_copy_left() {
    let folder = Folder::new("programs");
    let cases = selection::selected(cases(), |c| c.id);
    let native = native::options();
    if let Err(why) = native {
        eprintln!("Skipped: compiled programs which run: {why}.");
    }
    let numbered: Vec<(usize, &Case)> = cases.iter().enumerate().collect();
    let wrong = parallel::each(&numbered, || (), |_, (n, case)| {
        let work = folder.0.join(n.to_string());
        let project = work.join("p");
        fs::create_dir_all(&project).unwrap();
        fs::write(project.join("a.cbl"), &case.source).unwrap();
        case.books.iter().for_each(|(name, text)| fs::write(project.join(name), text).unwrap());
        fs::write(project.join("in.toml"), "format = 1\nname = \"x\"\n").unwrap();
        let options = options_of(case);
        let runs = |c: &mut Command| ended(c.output().unwrap());
        let mut wrong = Vec::new();

        let input: &[&str] = if case.sql { &["--input", "in.toml"] } else { &[] };
        wrong.extend(differs(case, "run", &runs(cobaltite(&project).arg("run").args(input).args(&options))));

        let is_run = matches!(case.does, Does::Shows(_));
        let made = work.join("made");
        if !is_run || native.is_ok() {
            let clang: &[String] = native.unwrap_or_default();
            let mut ran = runs(cobaltite(&project).arg("compile").args(clang).args(&options).arg("-o").arg(&made));
            if is_run && ran.0 == Some(0) {
                ran = runs(Command::new(&made).current_dir(&project).stdin(Stdio::null()));
            }
            wrong.extend(differs(case, "compiled", &ran));
            wrong.extend((!is_run && made.exists()).then(|| "a program was made".to_string()));
        }

        let java = work.join("java");
        fs::create_dir_all(&java).unwrap();
        let mut ran = runs(cobaltite(&project).arg("java").args(&options).arg("-o").arg(&java));
        let files: Vec<PathBuf> = fs::read_dir(&java).unwrap().map(|e| e.unwrap().path()).collect();
        if is_run && ran.0 == Some(0) {
            ran = runs(Command::new("javac").args(["-J-XX:TieredStopAtLevel=1", "-J-XX:-UsePerfData", "-encoding", "UTF-8", "-nowarn", "-d", "."]).args(&files).current_dir(&java));
            if ran.0 == Some(0) {
                ran = runs(Command::new("java").args(["-XX:TieredStopAtLevel=1", "-XX:-UsePerfData", "-cp", ".", "T"]).current_dir(&java).stdin(Stdio::null()));
            }
        }
        wrong.extend(differs(case, "java", &ran));
        wrong.extend((!is_run && !files.is_empty()).then(|| format!("classes were made: {files:?}")));

        for command in ["check", "lint"] {
            let (code, out, errors) = runs(cobaltite(&project).arg(command).args(&options));
            let told = out + &errors;
            let of_preprocessing: Vec<&str> = told.lines().filter(|l| l.contains(": preprocessing: ")).collect();
            let fits = match case.told {
                Told::Nothing => of_preprocessing.is_empty(),
                Told::NotRead => matches!(of_preprocessing[..], [one] if one.contains(NOT_KNOWN)),
                Told::Why(why) => matches!(of_preprocessing[..], [one] if one.contains(why)) && !told.contains(NOT_KNOWN),
                Told::NoParse => told.contains("Incomplete parse") && !told.contains(NOT_KNOWN),
            };
            // Where nothing is told of a statement as not read, what refuses it is told of its place.
            let is_told = case.told != Told::Nothing || matches!(case.does, Does::Shows(_)) || ["NOTHERE", "was not understood"].iter().any(|t| told.contains(t));
            // lint has rules for other things in some of these programs.
            if !fits || !is_told || command == "check" && code != Some(case.status) {
                wrong.push(format!("{command}: {code:?}\n{told}"));
            }
        }

        // The same in the graph, at the statement.
        let sql = if case.sql { "sql = \"oracle\"\n" } else { "" };
        fs::write(project.join("cobaltite.toml"), format!(
            "[project]\nname = \"p\"\nsources = [\".\"]\n\n[source]\nformat = \"fixed\"\ndialect = \"{}\"\n{sql}directives = ['{}']\n\n[copybooks]\nexpand = {}\n",
            case.dialect, case.directives, case.preprocess
        ).replace("directives = ['']\n", "")).unwrap();
        let graph = work.join("graph");
        let (code, _, told) = runs(cobaltite(&project).args(["analyze", "--project", ".", "--compress", "none", "-o"]).arg(&graph));
        let manifest: Value = fs::read_to_string(graph.join("manifest.json")).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
        let warnings: Vec<&Value> = manifest["units"]["a.cbl"]["warnings"].as_array().into_iter().flatten().filter(|w| w["id"] == "check.preprocessing.problem").collect();
        let fits = match case.told {
            Told::Nothing => warnings.is_empty(),
            Told::NotRead => matches!(warnings[..], [one] if one["text"].as_str().unwrap().contains(NOT_KNOWN) && one["position"]["line"].as_u64() == Some(first_line(&case.source))),
            Told::Why(why) => matches!(warnings[..], [one] if one["text"].as_str().unwrap().contains(why)),
            Told::NoParse => told.contains("Incomplete parse"),
        };
        if !fits || code.is_none() {
            wrong.push(format!("analyze: {code:?} {warnings:?}\n{told}"));
        }
        (!wrong.is_empty()).then(|| format!("{} {}:\n{}\n{}", case.id, case.name, case.source, wrong.join("\n")))
    });
    let wrong: Vec<String> = wrong.into_iter().flatten().collect();
    assert!(wrong.is_empty(), "{} of {} programs:\n{}", wrong.len(), cases.len(), wrong.join("\n"));
}

/// The line of the first statement which was not done.
fn first_line(source: &str) -> u64 {
    let is_statement = |l: &str| ["COPY NOTHERE.", "COPY VAL.", "COPY PROCDIV.", "REPLACE ==", "EXEC SQL INCLUDE"].iter().any(|s| l.contains(s));
    source.lines().position(is_statement).unwrap() as u64 + 1
}

/// Each row which `run` is about has its programs here.
#[test]
fn every_row_has_its_programs() {
    let table = fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../design/cases/copy-left.tsv")).unwrap();
    let rows: Vec<&str> = table.lines().skip(1).map(|l| l.split('\t').collect::<Vec<_>>()).filter(|r| r[4] != "n/a" && r[8] != "defect").map(|r| r[0]).collect();
    let mut programs: Vec<&str> = cases().iter().map(|c| c.id).collect();
    programs.dedup();
    assert_eq!(programs, rows);
}

/// `cobaltite test` reads copybooks: a suite with one which is missing in an entry is refused, and no test case runs (HRLHLHCOMP02).
#[test]
fn a_suite_with_a_copy_left_hrlhlhcomp02() {
    let folder = Folder::new("suite");
    let suite = |entry: &str| text(&format!(
        "$SET CASE\n<PROGRAM-ID. TestCases.\n<DATA DIVISION.\n<WORKING-STORAGE SECTION.\nCOPY \"mfunit.cpy\".\n{entry}\n<PROCEDURE DIVISION.\nGOBACK.\n\
         ENTRY MFU-TC-PREFIX & \"One\".\nDISPLAY \"one\"\nGOBACK RETURNING MFU-PASS-RETURN-CODE.\n<END PROGRAM TestCases."
    ));
    fs::write(folder.0.join("a.cbl"), suite("<01 X PIC X(4).")).unwrap();
    let (code, out, told) = folder.runs(&["test", "--dialect", "MF", "a.cbl"]);
    assert!(code == Some(0) && out.contains("one"), "{code:?} {out}{told}");
    fs::write(folder.0.join("a.cbl"), suite("<01 X PIC X(4) COPY NOTHERE.")).unwrap();
    let (code, out, told) = folder.runs(&["test", "--dialect", "MF", "a.cbl"]);
    assert!(code != Some(0) && !out.contains("one"), "{code:?} {out}{told}");
    assert!((out.clone() + &told).contains(&missing("COPY NOTHERE.")), "{code:?} {out}{told}");
}

/// The lines which `check` or `lint` gives for a program, without the name of its file.
fn told(folder: &Folder, command: &str, more: &[&str], source: &str) -> (Option<i32>, Vec<String>) {
    fs::write(folder.0.join("a.cbl"), source).unwrap();
    let (code, out, errors) = folder.runs(&[&[command, "--dialect", "MF"], more, &["a.cbl"]].concat());
    (code, messages(&(out + &errors)).into_iter().map(String::from).collect())
}

fn has(lines: &[String], text: &str) -> bool {
    lines.iter().any(|l| l.contains(text))
}

/// CPL-022: one message for all statements of a file, also those in sentences, with the first of them and its line. An item is not said
/// to be never used, as a copybook can use it. Ours: nothing is lost without a word.
#[test]
fn several_statements_have_one_message() {
    let folder = Folder::new("several");
    let source = program("<DATA DIVISION.\n<WORKING-STORAGE SECTION.\nCOPY A.\nCOPY B.\n<01 X PIC X.", "DISPLAY \"RAN\"\nCOPY C.\nGOBACK.");
    let message = format!("COPY A. in line 5 and 2 more statements of COPY, REPLACE or EXEC SQL INCLUDE were not read, so what they bring in is {NOT_KNOWN}");
    for command in ["check", "lint"] {
        let (code, lines) = told(&folder, command, &[], &source);
        assert!(code == Some(0) && lines.iter().filter(|l| l.contains("were not read")).count() == 1 && has(&lines, &message), "{command}: {code:?} {lines:#?}");
        assert!(!has(&lines, "DAT010"), "{lines:#?}");
    }
    let (code, out, _) = folder.runs(&["check", "--json", "--dialect", "MF", "a.cbl"]);
    let document: Value = serde_json::from_str(&out).unwrap();
    let found: Vec<&Value> = document["diagnostics"].as_array().unwrap().iter().filter(|d| d["id"] == "check.preprocessing.problem").collect();
    assert!(code == Some(0) && matches!(found[..], [one] if one["text"] == message.as_str() && one["severity"] == "warning"), "{document:#}");
    // Without the statements DAT010 is told; two and one of them have their own words.
    let (_, lines) = told(&folder, "lint", &[], &source.replace("COPY A.", "").replace("COPY B.", "").replace("COPY C.", "."));
    assert!(has(&lines, "DAT010"), "{lines:#?}");
    let (_, lines) = told(&folder, "check", &[], &source.replace("COPY B.", ""));
    assert!(has(&lines, "COPY A. in line 5 and 1 more statement of COPY, REPLACE or EXEC SQL INCLUDE were not read"), "{lines:#?}");
    let (_, lines) = told(&folder, "check", &[], &source.replace("COPY A.", "").replace("COPY B.", ""));
    assert!(has(&lines, &format!("COPY C. in line 10 was not read, so what it brings in is {NOT_KNOWN}")), "{lines:#?}");
}

/// CPL-008 and CPL-023: of an item with a COPY in its entry nothing is told but that the copybook is missing, and its length is `?`, also
/// where another item has its type.
#[test]
fn an_item_with_a_copy_has_no_length() {
    let folder = Folder::new("length");
    for (entry, is_read) in [("<01 X COPY NOTHERE.", false), ("<01 X COPY NOTHERE.", true), ("<01 X PIC X(4) COPY NOTHERE.", true)] {
        let options: &[&str] = if is_read { &["--preprocess"] } else { &[] };
        for command in ["check", "lint"] {
            let (code, lines) = told(&folder, command, options, &working(entry));
            assert!(code == Some(0) && matches!(&lines[..], [one] if one.contains(if is_read { "Missing copybook NOTHERE" } else { NOT_KNOWN })), "{command} {entry}: {code:?} {lines:#?}");
        }
    }
    let data = "<01 G.\n05 A PIC X(3).\n05 X PIC X(4) COPY NOTHERE.\n05 B PIC X(2).\n<01 T TYPEDEF PIC X(4) COPY NOTHERE.\n<01 U USAGE T.\n<01 V PIC X(5).";
    let (_, lines) = told(&folder, "layout", &["--preprocess"], &working(data));
    let row = |name: &str| lines.iter().find(|l| l.split_whitespace().any(|w| w == name)).unwrap_or_else(|| panic!("{name}: {lines:#?}"));
    for (name, is_known) in [("A", true), ("G", false), ("X", false), ("U", false), ("V", true)] {
        assert_eq!(row(name).contains('?'), !is_known, "{name}: {lines:#?}");
    }
    assert!(row("B").contains('?'), "{lines:#?}");
}

/// CPL-024: `check --json --for` refuses the program at the COPY, for each way to run it (HRLHLHCOMP02).
#[test]
fn check_for_refuses_at_the_copy_hrlhlhcomp02() {
    let folder = Folder::new("for");
    fs::write(folder.0.join("a.cbl"), working("<01 X PIC X(4) COPY NOTHERE.")).unwrap();
    for more in [&[][..], &["--preprocess"]] {
        let (code, out, errors) = folder.runs(&[&["check", "--json", "--for", "run,compile,java", "--dialect", "MF"], more, &["a.cbl"]].concat());
        let document: Value = serde_json::from_str(&out).unwrap_or_else(|e| panic!("{e}: {out}{errors}"));
        let refused: Vec<&Value> = document["diagnostics"].as_array().unwrap().iter().filter(|d| d["id"] == "run.program.not-executable").collect();
        let [one] = refused[..] else { panic!("{document:#}") };
        assert_eq!((code, &one["refused_by"]), (Some(1), &serde_json::json!(["run", "compile", "java"])), "{document:#}");
        assert_eq!((&one["position"]["line"], &one["position"]["column"]), (&serde_json::json!(5), &serde_json::json!(22)), "{document:#}");
        assert!(one["text"].as_str().unwrap().contains(&missing("COPY NOTHERE.")), "{document:#}");
    }
}

/// CPL-025: the graph has the warning of `check` at the statement, and the copybook which is not there; the data flow is that of the
/// statements which are there, as for every other missing copybook.
#[test]
fn the_graph_tells_of_the_copy() {
    let folder = Folder::new("graph");
    let source = |entry: &str| program(&format!("<DATA DIVISION.\n<WORKING-STORAGE SECTION.\n{entry}\n<01 Y PIC X(4)."), "MOVE \"A\" TO X.\nMOVE X TO Y.\nDISPLAY Y.\nGOBACK.");
    let project = folder.0.join("p");
    fs::create_dir_all(&project).unwrap();
    fs::write(project.join("cobaltite.toml"), "[project]\nname = \"p\"\nsources = [\".\"]\n\n[source]\nformat = \"fixed\"\ndialect = \"mf\"\n\n[copybooks]\nexpand = false\n").unwrap();
    let analyzed = |entry: &str, out: &str| {
        fs::write(project.join("a.cbl"), source(entry)).unwrap();
        let out = folder.0.join(out);
        let (code, _, told) = ended(cobaltite(&project).args(["analyze", "--project", ".", "--compress", "none", "-o"]).arg(&out).output().unwrap());
        assert_eq!(code, Some(0), "{told}");
        let graph = fs::read_to_string(out.join("graph.ndjson")).unwrap();
        (told, graph.lines().map(|l| serde_json::from_str(l).unwrap()).collect::<Vec<Value>>())
    };
    let flows = |graph: &[Value]| graph.iter().filter(|v| v["label"] == "REACHES").count();
    let (told, graph) = analyzed("<01 X PIC X(4) COPY NOTHERE.", "left");
    assert!(told.contains(&format!("a.cbl:5:22: warning: COPY NOTHERE. in line 5 was not read, so what it brings in is {NOT_KNOWN}")), "{told}");
    assert!(graph.iter().any(|v| v["id"] == "copybook:?NOTHERE" && v["properties"]["found"] == false), "{graph:#?}");
    let of_the_rest = flows(&graph);
    let (told, graph) = analyzed("<01 X PIC X(4).", "control");
    assert!(!told.contains("not read") && flows(&graph) == of_the_rest && of_the_rest > 0, "{told}{of_the_rest}");
}

/// CPL-027 to CPL-029, CPL-031, CPL-032, CPL-034 and CPL-035: what is certain without the text of the copybook stays certain, and nothing else is.
#[test]
fn what_stays_certain() {
    let folder = Folder::new("certain");
    const LEVEL: &str = "level 05 item without a level 01 item";
    const PICTURE: &str = "G cannot have a PICTURE clause";
    const LENGTH: &str = "the length of X is not known: no PICTURE";
    const LEFT: &str = "<01 Y PIC X COPY NOTHERE.";
    const WRONG: &str = "05 X PIC X.";
    const GROUP: &str = "<01 G PIC X(2).\n05 X PIC X.";
    const EMPTY: &str = "<01 X.";
    // The data, what is told, and whether it is certain.
    let rows = [
        ("CPL-027", format!("{WRONG}\nCOPY NOTHERE."), LEVEL, true),
        ("CPL-027", format!("{WRONG}\n{LEFT}"), LEVEL, true),
        ("CPL-028", format!("COPY NOTHERE.\n{WRONG}"), LEVEL, false),
        ("CPL-028", format!("<77 Y PIC X COPY NOTHERE.\n{WRONG}"), LEVEL, false),
        ("CPL-031", format!("{GROUP}\n{LEFT}"), PICTURE, false),
        ("CPL-031", format!("{LEFT}\n{GROUP}"), PICTURE, false),
        ("CPL-031", GROUP.to_string(), PICTURE, true),
        ("CPL-032", format!("{EMPTY}\n{LEFT}"), LENGTH, false),
        ("CPL-032", format!("{LEFT}\n{EMPTY}"), LENGTH, false),
        ("CPL-032", EMPTY.to_string(), LENGTH, true),
    ];
    let expect_with = |id: &str, dialect: &'static str, source: &str, text: &str, is_certain: bool| {
        for command in ["check", "lint"] {
            fs::write(folder.0.join("a.cbl"), source).unwrap();
            let (code, out, errors) = folder.runs(&[command, "--dialect", dialect, "a.cbl"]);
            let lines: Vec<String> = messages(&(out + &errors)).into_iter().map(String::from).collect();
            let line = lines.iter().find(|l| l.contains(text)).unwrap_or_else(|| panic!("{id} {command}: {text}\n{source}{lines:#?}"));
            let word = if is_certain { ": problem: " } else { ": uncertain: " };
            // A REPLACE between two programs makes a unit without END PROGRAM, which lint tells as a finding of its own (SCP002).
            let is_status = code == Some(i32::from(is_certain)) || command == "lint" && !is_certain && has(&lines, "[SCP002]") && !has(&lines, ": problem: ");
            assert!(line.contains(word) && is_status, "{id} {command}: {code:?}\n{source}{lines:#?}");
        }
    };
    let expect = |id: &str, source: &str, text: &str, is_certain: bool| expect_with(id, "MF", source, text, is_certain);
    for (id, data, text, is_certain) in rows {
        expect(id, &working(&data), text, is_certain);
    }
    let undefined = |data: &str| program(&format!("<DATA DIVISION.\n<WORKING-STORAGE SECTION.\n{data}"), "DISPLAY NOPE.\nGOBACK.");
    const NOPE: &str = "NOPE is not defined";
    expect("CPL-029", &undefined("<01 X PIC X COPY NOTHERE."), NOPE, false);
    expect("CPL-029", &undefined("REPLACE ==A== BY ==B==.\n<01 X PIC X."), NOPE, false);
    expect("CPL-029", &undefined("<01 X PIC X."), NOPE, true);

    // In a sentence: a REPLACE changes what comes behind it, and a copybook can have an END PROGRAM or a REPLACE.
    let in_sentence = |statement: &str| program("", &format!("<P.\n{statement}\nDISPLAY NOPE.\nGOBACK."));
    for dialect in ["MF", "IBM", "GC"] {
        for statement in ["REPLACE ==NOPE== BY ==\"x\"==.", "COPY NOTHERE."] {
            expect_with("CPL-034", dialect, &in_sentence(statement), NOPE, false);
        }
        expect_with("CPL-034", dialect, &in_sentence("CONTINUE."), NOPE, true);
    }
    // REPLACE holds for the program behind it and one nested in that, up to the end of the separately compiled program (HRLHLHCOMP03).
    let named = |name: &str, shown: &str| text(&format!("<IDENTIFICATION DIVISION.\n<PROGRAM-ID. {name}.\n<PROCEDURE DIVISION.\nDISPLAY {shown}.\nGOBACK."));
    let end = |name: &str| text(&format!("<END PROGRAM {name}."));
    let replace = text("REPLACE ==NOPE== BY ==\"x\"==.");
    let ran = "\"x\"";
    for dialect in ["MF", "IBM", "GC"] {
        expect_with("CPL-035", dialect, &(named("T", ran) + &end("T") + &replace + &named("U", "NOPE") + &end("U")), NOPE, false);
        expect_with("CPL-035", dialect, &(named("T", ran) + &end("T") + &replace + &named("U", ran) + &named("N", "NOPE") + &end("N") + &end("U")), NOPE, false);
        expect_with("CPL-035", dialect, &(named("T", "NOPE") + &end("T") + &replace + &named("U", ran) + &end("U")), NOPE, true);
        expect_with("CPL-035", dialect, &(replace.clone() + &named("T", ran) + &end("T") + &named("U", "NOPE") + &end("U")), NOPE, true);
    }
}

/// CPL-036: with IGNOREEXEC an EXEC SQL INCLUDE of the procedure division is a comment (GUID-BD48A3B0), of which nothing is told. One of
/// the data division stays, and so does each without the directive.
#[test]
fn an_include_which_is_a_comment_guid_bd48a3b0() {
    let folder = Folder::new("ignoreexec");
    let of_procedure = |set: &str| text(set) + &program("", "EXEC SQL INCLUDE NOTHERE END-EXEC.\nDISPLAY \"RAN\".\nGOBACK.");
    let of_data = |set: &str| text(set) + &working("EXEC SQL INCLUDE NOTHERE END-EXEC.");
    for (source, is_told) in [(of_procedure("$SET IGNOREEXEC"), false), (of_procedure(""), true), (of_data("$SET IGNOREEXEC"), true)] {
        for command in ["check", "lint"] {
            let (_, lines) = told(&folder, command, &[], &source);
            assert_eq!(has(&lines, NOT_KNOWN), is_told, "{command}\n{source}{lines:#?}");
        }
    }
}

/// CPL-037: COPY as a word of a statement of SQL, CICS or DL/I which the grammar does not know is no COPY statement. Ours: only what is
/// so is told.
#[test]
fn the_word_copy_in_an_exec_block() {
    let folder = Folder::new("exec");
    let block = |text: &str| program("", &format!("{text}\nGOBACK."));
    for (dialect, statement) in [("MF", "EXEC SQL COPY T1 FROM T2 END-EXEC."), ("IBM", "EXEC CICS FROB COPY T2 END-EXEC."), ("IBM", "EXEC DLI FROB COPY T2 END-EXEC.")] {
        for command in ["check", "lint"] {
            fs::write(folder.0.join("a.cbl"), block(statement)).unwrap();
            let (_, out, errors) = folder.runs(&[command, "--dialect", dialect, "a.cbl"]);
            assert!(!(out.clone() + &errors).contains("not read"), "{command} {statement}: {out}{errors}");
            // A COPY statement behind it is told, with its own line.
            fs::write(folder.0.join("a.cbl"), block(&format!("{statement}\nCOPY NOTHERE."))).unwrap();
            let (_, out, errors) = folder.runs(&[command, "--dialect", dialect, "a.cbl"]);
            assert!(errors.contains("COPY NOTHERE. in line 6 was not read"), "{command} {statement}: {out}{errors}");
        }
    }
}
