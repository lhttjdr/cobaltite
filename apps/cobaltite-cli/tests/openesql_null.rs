//! A NULL for a host variable without an indicator in a FETCH of OpenESQL: the rows of `design/cases/openesql-null.tsv` (design/openesql-null.md).
//! Their programs are in `openesql_null_cases.txt`, in the form of `library/mod.rs`. Pages: wyi1742952484157, cck1742952470485, dbb1742952517615,
//! rzl1742952189757 and ahi1742952516498 of Visual COBOL 12.0, BKDBDBESQLS015 of 11.0, dbdata.htm of Server Express 2.0 and 4.0 SP2, HRLHLHPDF804
//! of Enterprise Developer 2.1, and the Pro*COBOL Programmer's Guide 10.2, 5-4.
//!
//! Each program gives its items a value before the statement which the result does not have, and displays all bytes of an item, between brackets
//! where it can end with spaces. What it displays is compared byte by byte, and its status as well.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
use std::process::{Command, Output, Stdio};

mod library;
mod native;
mod parallel;
mod selection;

use library::translated::{runtime, translated};
use library::{cases, cobaltite, folder, shown, work, Case, Java};

const FILES: &[&str] = &["openesql_null_cases.txt"];
const TEST: &str = "apps/cobaltite-cli/tests/openesql_null.rs::null_without_an_indicator_wyi1742952484157";
/// Why an item is not known, in the messages.
const WHY: &str = "is used, but what is in it is not known, as it comes from a NULL without an indicator, after which the page of FETCH of OpenESQL does not tell what the host variable has (wyi1742952484157)";

/// The word which names a case: `oni-038-goback-ret`.
fn id(case: &Case) -> &str {
    case.title.split(' ').next().unwrap()
}

/// Whether a run displayed this and ended so: with 0, or with 3 and this message.
fn is_right(o: &Output, out: &str, told: Option<&str>) -> bool {
    let shown = String::from_utf8_lossy(&o.stdout).replace("\r\n", "\n");
    let expected = if out.is_empty() { String::new() } else { format!("{out}\n") };
    shown == expected && o.status.code() == Some(if told.is_some() { 3 } else { 0 }) && told.is_none_or(|t| String::from_utf8_lossy(&o.stderr).contains(t))
}

/// `run`, and the compiled program if programs can be compiled here.
fn run_and_compiled(case: &Case, here: &Path, options: Result<&[String], &str>) -> Vec<(&'static str, Output)> {
    let mut all = vec![("run", cobaltite("run", case, here).args(["--input", "in.toml"]).output().unwrap())];
    if let Ok(options) = options {
        let made = cobaltite("compile", case, here).args(options).args(["-o", "program"]).output().unwrap();
        assert!(made.status.success(), "{}: compile: {}", case.title, shown(&made));
        all.push(("compiled", Command::new(here.join("program")).current_dir(here).stdin(Stdio::null()).env("COBALTITE_INPUT", here.join("in.toml")).output().unwrap()));
    }
    all
}

fn options() -> Result<&'static [String], &'static str> {
    native::options().inspect_err(|why| eprintln!("Skipped: compiled programs: {why}."))
}

/// What is wrong with a case in Java. It ends there at another place, or names the host variable, where the case has words for Java.
fn in_java(case: &Case, here: &Path, runtime: &Path) -> Option<String> {
    let words = case.told_by_java.as_deref();
    match (case.java, translated(case, here, runtime)) {
        (Java::NeedsAnswers, _) => unreachable!("left out"),
        (Java::Refused, Err(made)) => (!shown(&made).contains(words.unwrap())).then(|| format!("java: {}", shown(&made))),
        (_, Err(o)) => Some(format!("java: not translated: {}", shown(&o))),
        (Java::Refused, Ok(o)) => Some(format!("java: translated: {}", shown(&o))),
        (Java::Runs, Ok(o)) => (!is_right(&o, &case.out, words)).then(|| format!("java: {}", shown(&o))),
        (Java::Stops, Ok(o)) => (!is_right(&o, case.out_of_java.as_deref().unwrap(), words)).then(|| format!("java: {}", shown(&o))),
    }
}

/// Each program with `run`, compiled and in Java: what it displays, its status, and the message.
#[test]
fn null_without_an_indicator_wyi1742952484157() {
    let work = work("openesql-null");
    let options = options();
    let all = cases(FILES);
    let runtime = runtime(&work, &all[0]);
    let cases = selection::selected(all, id);
    let wrong: Vec<String> = parallel::each(&cases, || (), |_, case| {
        let here = folder(&work, case);
        let ran = run_and_compiled(case, &here, options);
        let mut wrong: Vec<String> = ran.iter().filter(|(_, o)| !is_right(o, &case.out, case.told.as_deref())).map(|(way, o)| format!("{way}: {}", shown(o))).collect();
        // An answer of [[calls]], which a program in Java does not take.
        if case.java != Java::NeedsAnswers {
            wrong.extend(in_java(case, &here, &runtime));
        }
        fs::remove_dir_all(&here).unwrap();
        (!wrong.is_empty()).then(|| format!("{}\n{}", case.title, wrong.join("\n")))
    })
    .into_iter()
    .flatten()
    .collect();
    assert!(wrong.is_empty(), "{} of {} cases differ:\n{}", wrong.len(), cases.len(), wrong.join("\n\n"));
    fs::remove_dir_all(&work).unwrap();
}

/// The table and the programs have the same rows, and a row says of each way what its programs say. `java` is `no` where one of them ends earlier
/// or is refused there.
#[test]
fn rows_and_programs() {
    let selection = selection::Selection::given();
    let table = fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../design/cases/openesql-null.tsv")).unwrap().replace("\r\n", "\n");
    let mut programs: BTreeMap<String, Vec<Case>> = BTreeMap::new();
    for case in cases(FILES) {
        assert!(case.compiled && case.ends_well == case.told.is_none(), "{}", case.title);
        programs.entry(id(&case)[..7].to_uppercase()).or_default().push(case);
    }
    let mut ids: Vec<&str> = programs.values().flatten().map(id).collect();
    let all = ids.len();
    ids.sort_unstable();
    ids.dedup();
    assert_eq!(ids.len(), all, "an id twice");
    for line in table.lines().skip(1) {
        let row: Vec<&str> = line.split('\t').collect();
        let Some(of) = programs.remove(row[0]) else {
            assert!(!row[7].contains(TEST), "{} has no program", row[0]);
            continue;
        };
        if !selection.has(row[0]) {
            continue;
        }
        let java = if of.iter().all(|c| c.java == Java::Runs) { "yes" } else { "no" };
        assert_eq!(row[4..7], ["yes", "yes", java], "{}", row[0]);
        assert!(row[7].split("; ").any(|t| t == TEST), "{}", row[0]);
        assert_eq!(row[8] == "refused", of.iter().all(|c| c.told.is_some()), "{}", row[0]);
    }
    assert!(programs.is_empty(), "programs without a row: {:?}", programs.keys());
}

/// A case with this program behind the FETCH, and what the first program has before its PROCEDURE DIVISION. N got the NULL, or D.
fn case(more: &str, null: &str, top: &str, behind: &str, statements: &str) -> Case {
    let mut case = cases(FILES).into_iter().find(|c| id(c) == "oni-001-default").unwrap();
    let rows = if null == "D" { "[[{ null = true }, 5]]" } else { "[[\"new\", { null = true }]]" };
    case.source = format!(
        "$SET SQL\nidentification division.\nprogram-id. M.\ndata division.\nworking-storage section.\n01 SQLCODE pic s9(9) comp-5 value 3.\n\
         01 D pic x(5) value \"old\".\n01 N pic s9(9) comp-5 value 7.\n{more}procedure division.\n\
         exec sql declare C1 cursor for select D, N from T end-exec\nexec sql open C1 end-exec\nexec sql fetch C1 into :D, :N end-exec\n\
         display \"BEFORE\"\n{statements}\ndisplay \"AFTER\".\nstop run.\n"
    );
    case.input = Some(format!("format = 1\n{top}\n[[sql]]\nstatement = \"SELECT D, N FROM T\"\nrows = {rows}\n{behind}"));
    case
}

/// ONI-050: the text of a dynamic statement which is not known. `run` and Java send it as not known and go on, and what it did is not known
/// (docs/using/input/sql.md); a compiled program ends there.
#[test]
fn text_of_a_dynamic_statement_which_is_not_known() {
    let work = work("openesql-null-dynamic");
    let options = options();
    let runtime = runtime(&work, &cases(FILES)[0]);
    for (statement, top, behind) in [
        ("exec sql prepare S1 from :D end-exec", "other-sql = { sqlcode = 0 }", ""),
        ("exec sql execute immediate :D end-exec", "", "[[sql]]\nstatement = \"INSERT INTO T ...\"\nsqlcode = 0\n"),
    ] {
        let case = case("", "D", top, behind, statement);
        let here = folder(&work, &case);
        for (way, o) in run_and_compiled(&case, &here, options) {
            let right = if way == "run" { is_right(&o, "BEFORE\nAFTER", None) } else { is_right(&o, "BEFORE", Some(&format!("D {WHY}"))) };
            assert!(right, "{statement}, {way}: {}", shown(&o));
        }
        let java = translated(&case, &here, &runtime).unwrap_or_else(|o| panic!("{statement}: {}", shown(&o)));
        assert!(is_right(&java, "BEFORE\nAFTER", None), "{statement}, java: {}", shown(&java));
    }
    fs::remove_dir_all(&work).unwrap();
}

/// ONI-053: ACCEPT of a field TO E1(N): the run ends where what was typed is stored; without a key nothing is, and it goes on.
#[test]
fn accept_to_an_element_whose_number_is_not_known() {
    let work = work("openesql-null-accept");
    let options = options();
    let more = "01 TT.\n  05 E1 pic x(3) occurs 9 value \"t\".\nscreen section.\n01 S1.\n  02 line 2 column 1 pic x(3) to E1(N).\n";
    let screen = "BEFORE\n--- screen for ACCEPT 1, cursor at 2,1 ---\n---";
    // Where DISPLAY goes on the screen after an ACCEPT is another subject: its lines without the blanks around them.
    let lines = |o: &Output| String::from_utf8_lossy(&o.stdout).lines().map(str::trim).filter(|l| !l.is_empty()).collect::<Vec<_>>().join("\n");
    for (keys, out, told) in [
        ("keys = [\"a{Enter}\"]", screen.to_string(), Some(format!("N {WHY}"))),
        ("keys = [\"{Enter}\", \"{Enter}\"]", format!("{screen}\n--- screen at the end, cursor at 4,1 ---\nTT [{}]\nAFTER\n---", "t  ".repeat(9)), None),
    ] {
        let case = case(more, "N", keys, "", "accept S1\ndisplay \"TT [\" TT \"]\"");
        let here = folder(&work, &case);
        for (way, o) in run_and_compiled(&case, &here, options) {
            let is_told = told.as_ref().is_none_or(|t| String::from_utf8_lossy(&o.stderr).contains(t));
            assert_eq!((lines(&o), o.status.code(), is_told), (out.clone(), Some(if told.is_some() { 3 } else { 0 }), true), "{keys}, {way}: {}", shown(&o));
        }
    }
    fs::remove_dir_all(&work).unwrap();
}

/// ONI-032: `check`, `lint` and the graph tell nothing of the NULL, as only the run knows that one comes.
#[test]
fn check_lint_and_graph_tell_nothing_of_the_null() {
    let work = work("openesql-null-check");
    for wanted in ["oni-002-default", "oni-017-default-looked"] {
        let case = cases(FILES).into_iter().find(|c| id(c) == wanted).unwrap();
        let here = folder(&work, &case);
        let o = cobaltite("check", &case, &here).args(["--json", "--for", "run,compile,java"]).output().unwrap();
        let document: serde_json::Value = serde_json::from_slice(&o.stdout).unwrap_or_else(|e| panic!("{e}: {}", shown(&o)));
        for way in ["run", "compile", "java"] {
            assert_eq!(document["for"][way], serde_json::json!({ "complete": true, "refused": 0, "withheld": 0 }), "{wanted}: {document:#}");
        }
        // The size of an address, for the pointers of the SQLDA, is another subject.
        let ids: Vec<&serde_json::Value> = document["diagnostics"].as_array().unwrap().iter().map(|d| &d["id"]).filter(|i| *i != "check.layout.length").collect();
        assert!(o.status.success() && ids.is_empty(), "{wanted}: {document:#}");
        let o = cobaltite("lint", &case, &here).output().unwrap();
        let told = shown(&o);
        assert!(o.status.code().is_some_and(|c| c < 2) && !told.contains("NULL") && !told.contains("not known, as it comes"), "{wanted}: {told}");
        let sql = case.sql.as_ref().unwrap();
        fs::write(here.join("cobaltite.toml"), format!("[project]\nname = \"t\"\nsources = [\".\"]\n\n[source]\nformat = \"free\"\ndialect = \"mf\"\nsql = \"{sql}\"\n")).unwrap();
        let o = Command::new(env!("CARGO_BIN_EXE_cobaltite")).args(["analyze", "--compress", "none", "-o", "graph"]).current_dir(&here).stdin(Stdio::null()).output().unwrap();
        let told = shown(&o);
        assert!(o.status.success() && !told.contains("NULL") && !told.contains("not known, as it comes"), "{wanted}: {told}");
    }
    fs::remove_dir_all(&work).unwrap();
}

/// ONI-033, ONI-067: the code of a compiled program looks for what is not known where such a NULL can come (a FETCH of OpenESQL with an item
/// without an indicator, or with a descriptor), and in every program of the run when any statement or use of it can leave something not known,
/// as a look at SQLSTATE; a run with none of these has no look, and nothing which ends a mark.
#[test]
fn code_without_such_a_fetch_has_no_look() {
    let work = work("openesql-null-code");
    let sqlca = "01 SQLCODE pic s9(9) comp-5.\n";
    let sqlda = "01 SQLDA.\n  05 SQLDAID pic x(8).\n  05 SQLDABC pic s9(9) comp-5.\n  05 SQLN pic s9(4) comp-5.\n  05 SQLD pic s9(4) comp-5.\n  05 SQLVAR occurs 3.\n\
                 \x20   10 SQLTYPE pic s9(4) comp-5.\n    10 SQLLEN pic s9(4) comp-5.\n    10 SQLDATA pointer.\n    10 SQLIND pointer.\n    10 SQLNAME.\n\
                 \x20     49 SQLNAMEL pic s9(4) comp-5.\n      49 SQLNAMEC pic x(30).\n";
    let included = "exec sql include sqlca end-exec.\n";
    let cursor = |fetch: &str| format!("exec sql declare C1 cursor for select D, N from T end-exec\nexec sql open C1 end-exec\n{fetch}");
    let into = |items: &str| cursor(&format!("exec sql fetch C1 into {items} end-exec\n"));
    let openesql: &[&str] = &["--dialect", "MF", "--sql", "openesql"];
    let pro: &[&str] = &["--dialect", "MF", "--sql", "oracle", "--preprocess"];
    let db2: &[&str] = &["--dialect", "IBM", "--sql", "db2"];
    let unsafe_null: &[&str] = &["--dialect", "MF", "--sql", "oracle", "--preprocess", "--precompiler-option", "UNSAFE_NULL=YES"];
    let sqlca_state = "01 SQLCODE pic s9(9) comp-5.\n01 SQLSTATE pic x(5).\n";
    let programs: [(&str, &str, String, &[&str], bool); 14] = [
        ("no indicator", sqlca, into(":D, :N"), openesql, true),
        ("no indicator, and no SQLCODE", "", into(":D, :N"), openesql, true),
        ("one without an indicator", sqlca, into(":D:I, :N"), openesql, true),
        ("a descriptor", &format!("{sqlca}{sqlda}"), cursor("exec sql fetch C1 using descriptor :SQLDA end-exec\n"), openesql, true),
        ("an indicator on each", sqlca, into(":D:I, :N:J"), openesql, false),
        ("an indicator on each, and SQLSTATE looked at", sqlca_state, format!("{}if SQLSTATE = \"22002\" display \"NULL\" end-if\n", into(":D:I, :N:J")), openesql, true),
        ("no FETCH", sqlca, cursor(""), openesql, false),
        ("SELECT INTO", sqlca, "exec sql select D into :D from T end-exec\n".into(), openesql, false),
        ("CALL", sqlca, "exec sql call P(:D out) end-exec\n".into(), openesql, false),
        ("no SQL", "", String::new(), openesql, false),
        ("Pro*COBOL", included, into(":D, :N"), pro, false),
        ("Pro*COBOL with UNSAFE_NULL=YES", included, into(":D, :N"), unsafe_null, true),
        ("Db2", sqlca, into(":D, :N"), db2, false),
        ("Db2, an indicator on each", sqlca, into(":D:I, :N:J"), db2, false),
    ];
    for (number, (what, items, sql, arguments, looks)) in programs.into_iter().enumerate() {
        let name = format!("p{number}");
        // A RETURN-CODE which is copied behind the CALL, in the code itself.
        let size = if arguments.contains(&"MF") { "$SET NOP64\n" } else { "" };
        let source = format!(
            "{size}identification division.\nprogram-id. M.\ndata division.\nworking-storage section.\n{items}01 D pic x(5).\n01 N pic s9(9) comp-5.\n\
             01 I pic s9(4) comp-5.\n01 J pic s9(4) comp-5.\nprocedure division.\n{sql}add 1 to N display D N.\ncall \"SUB\" using RETURN-CODE\ngoback.\n\
             end program M.\nidentification division.\nprogram-id. SUB.\ndata division.\nlinkage section.\n01 P pic x.\nprocedure division using P.\ngoback.\nend program SUB.\n"
        );
        // Pro*COBOL reads the format FIXED (2-8): headers and level 01 in area A.
        let is_pro = arguments.contains(&"oracle");
        let fixed = |line: &str| match line.split(' ').next().unwrap() {
            "$SET" => format!("      {line}\n"),
            "identification" | "program-id." | "data" | "working-storage" | "linkage" | "01" | "procedure" | "end" => format!("       {line}\n"),
            _ => format!("           {line}\n"),
        };
        let source = if is_pro { source.lines().map(fixed).collect() } else { source };
        fs::write(work.join(format!("{name}.cbl")), source).unwrap();
        let mut c = Command::new(env!("CARGO_BIN_EXE_cobaltite"));
        let o = c.args(["compile", "--format", if is_pro { "FIXED" } else { "FREE" }, "--emit-llvm"]).args(arguments).args(["-o", &name]).arg(format!("{name}.cbl")).current_dir(&work).output().unwrap();
        assert!(o.status.success(), "{what}: {}", shown(&o));
        let code = fs::read_to_string(work.join(format!("{name}.ll"))).unwrap();
        let calls = |function: &str| code.lines().filter(|l| l.contains("call ") && l.contains(&format!("@{function}("))).count();
        assert_eq!(calls("cbl_some_not_known") > 0, looks, "{what}");
        assert!(looks || calls("cbl_knows") == 0, "{what}");
    }
    fs::remove_dir_all(&work).unwrap();
}

/// ONI-034: the example of docs/using/input/openesql.md, "Errors of cursors, NULL and EXECUTE IMMEDIATE", in each language and each way: the price
/// is used only after SQLSTATE was looked at (wyi1742952484157). Without the look the run ends with the message which the page quotes.
#[test]
fn example_of_the_guide() {
    let docs = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs");
    let work = work("openesql-null-guide");
    let options = options();
    let mut before: Option<Vec<String>> = None;
    for page in ["using/input/openesql.md", "zh/using/input/openesql.md", "ja/using/input/openesql.md"] {
        let text = fs::read_to_string(docs.join(page)).unwrap().replace('\r', "");
        let part = text.split("<a id=\"null-without-an-indicator\"></a>").nth(1).unwrap_or_else(|| panic!("{page} has no example"));
        let blocks: Vec<String> = part.split("```").skip(1).step_by(2).take(4).map(|b| b.split_once('\n').unwrap().1.to_string()).collect();
        assert!(before.as_ref().is_none_or(|b| *b == blocks), "{page}: not the same in each language");
        let [program, answers, command, output] = &blocks[..] else { panic!("{page}: {} blocks", blocks.len()) };
        let quoted = "D is used, but what is in it is not known, as it comes from a NULL without an indicator";
        assert!(text.contains(&format!("`{quoted}`")) && format!("D {WHY}").starts_with(quoted), "{page}");
        assert_eq!(command.trim(), "cobaltite run --dialect MF --input answers.toml PRICE.cbl", "{page}");
        let here = work.join("command");
        fs::create_dir_all(&here).unwrap();
        fs::write(here.join("PRICE.cbl"), program).unwrap();
        fs::write(here.join("answers.toml"), answers).unwrap();
        let o = Command::new(env!("CARGO_BIN_EXE_cobaltite")).args(command.split_whitespace().skip(1)).current_dir(&here).stdin(Stdio::null()).env_remove("COBALTITE_INPUT").output().unwrap();
        assert!(is_right(&o, output.trim_end_matches('\n'), None), "{page}: {}", shown(&o));
        let mut case = cases(FILES).remove(0);
        case.format = "FIXED".into();
        case.sql = None;
        case.input = Some(answers.clone());
        case.source = program.replace("PROGRAM-ID. PRICE.", "PROGRAM-ID. M.");
        let runtime = runtime(&work, &case);
        for (source, out, told) in [
            (case.source.clone(), output.trim_end_matches('\n'), None),
            (case.source.replace("IF SQLSTATE = \"22002\"", "IF SQLSTATE = \"99999\""), "PENCIL        1.50", Some(format!("ITEM-PRICE {WHY}"))),
        ] {
            assert!(told.is_none() || source != case.source, "{page}: the program does not look at SQLSTATE");
            let mut case = case.clone();
            case.source = source;
            let here = folder(&work, &case);
            for (way, o) in run_and_compiled(&case, &here, options).into_iter().chain([("java", translated(&case, &here, &runtime).unwrap_or_else(|o| o))]) {
                assert!(is_right(&o, out, told.as_deref()), "{page}, {way}: {}", shown(&o));
            }
        }
        before = Some(blocks);
    }
    fs::remove_dir_all(&work).unwrap();
}

/// ONI-063: `GOBACK GIVING` or `STOP RUN GIVING` of an item in a part of a parameter which the description of the input leaves not known, with
/// `run` and compiled. Compiled programs refuse the description before the program starts, with status 3 (`described.rs`, `fill_parameters`);
/// Java: crates/cobaltite-java/tests/sql.rs::an_exit_status_which_is_not_known.
#[test]
fn exit_status_of_a_rest_which_is_not_known() {
    let work = work("openesql-null-rest");
    let options = options();
    let why = "N is used, but what is in it is not known, as it comes from the parameter P, of which the description of the input does not tell all";
    let input = "format = 1\n[[parameters]]\nname = 'P'\nrest = 'unknown'\n[parameters.values]\nK = 'k'\n";
    let refused = "not supported in compiled programs: `rest = \"unknown\"` for the parameter P";
    for (number, (end, told)) in [("GOBACK GIVING N", Some(why)), ("STOP RUN GIVING N", Some(why)), ("MOVE 0 TO N GOBACK GIVING N", None)].into_iter().enumerate() {
        let source = format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nDATA DIVISION.\nLINKAGE SECTION.\n01 P.\n  05 K PIC X.\n  05 N PIC S9(9) COMP-5.\n\
             PROCEDURE DIVISION USING P.\nDISPLAY \"BEFORE\".\n{end}.\n"
        );
        let here = work.join(format!("p{number}"));
        fs::create_dir_all(&here).unwrap();
        fs::write(here.join("M.cbl"), &source).unwrap();
        fs::write(here.join("in.toml"), input).unwrap();
        let o = Command::new(env!("CARGO_BIN_EXE_cobaltite")).args(["run", "--format", "FREE", "--dialect", "MF", "M.cbl", "--input", "in.toml"]).current_dir(&here).stdin(Stdio::null()).env_remove("COBALTITE_INPUT").output().unwrap();
        assert!(is_right(&o, "BEFORE", told), "run {end}: {}", shown(&o));
        if let Ok(options) = options {
            let made = Command::new(env!("CARGO_BIN_EXE_cobaltite")).args(["compile", "--dialect", "MF", "--format", "FREE"]).args(options).args(["-o", "program", "M.cbl"]).current_dir(&here).output().unwrap();
            assert!(made.status.success(), "compile {end}: {}", shown(&made));
            let o = Command::new(here.join("program")).current_dir(&here).stdin(Stdio::null()).env("COBALTITE_INPUT", here.join("in.toml")).output().unwrap();
            assert!(o.status.code() == Some(3) && String::from_utf8_lossy(&o.stdout).is_empty() && String::from_utf8_lossy(&o.stderr).contains(refused), "compiled {end}: {}", shown(&o));
        }
    }
    fs::remove_dir_all(&work).unwrap();
}
