// EXEC SQL, with the answers from a description of the input. These are the tests of the
// interpreter (`tests/sql.rs` here) and of the translation to Java
// (`crates/cobaltite-java/tests/sql.rs`): each includes this file, with its own `ran`, which
// every program here is run by.

use std::path::Path;

use cobaltite_interp::description::Description;
use cobaltite_interp::Described;
use cobaltite_parser::{CobolParser, ParserConfig, SourceFormat};
use cobaltite_rules::oracle::OracleOptions;

fn lowered(source: &str) -> Result<Vec<cobaltite_ir::Program>, Vec<String>> {
    lowered_for(source, false)
}

/// `pro_cobol`: the SQL is for Pro*COBOL.
fn lowered_for(source: &str, pro_cobol: bool) -> Result<Vec<cobaltite_ir::Program>, Vec<String>> {
    lowered_with(source, pro_cobol.then(OracleOptions::default))
}

/// For Pro*COBOL with these options, if any.
fn lowered_with(source: &str, oracle: Option<OracleOptions>) -> Result<Vec<cobaltite_ir::Program>, Vec<String>> {
    let options = cobaltite_ir::Options { utf8: !SHIFT_JIS.with(|s| s.get()), coverage: false };
    cobaltite_ir::lower(&model_with(source, oracle), options).map_err(|e| e.into_iter().map(|e| e.text).collect())
}

/// The text of the description of the input of the tests, which has `toml` after its format.
fn description(toml: &str) -> String {
    format!("format = 1\n{toml}")
}

/// Runs the programs of `models` together with the interpreter, with the description of the
/// input whose text is `description` if there is one, as `cobaltite run` does: what they display,
/// and why the run ended early, with what the description recorded of the statements.
fn interpreted(models: &[cobaltite_semantics::Model], utf8: bool, description: Option<&str>) -> (String, Result<i32, String>, Option<Described>) {
    use cobaltite_interp::{run_in, Failure, World};
    let lowered = models.iter().map(|m| cobaltite_ir::lower(m, cobaltite_ir::Options { utf8, coverage: false }).unwrap_or_else(|e| panic!("{:?}", e.iter().map(|e| &e.text).collect::<Vec<_>>())));
    let programs = cobaltite_ir::join(lowered.collect());
    let mut d = description.map(|text| Described::recording(Description::parse(text, "in.toml", Path::new("")).unwrap()));
    let mut out = Vec::new();
    let now = || panic!("the time of the computer is not asked for");
    let world = World { input: &mut &b""[..], out: &mut out, errors: &mut Vec::new(), now: &now, switches: Vec::new(), arguments: Vec::new(), debugging: false, mcs: None, described: d.as_mut(), terminal: None };
    let result = run_in(&programs, world).map_err(|e| match e {
        Failure::Program { text, .. } | Failure::Input(text) => text,
        e => panic!("{e}"),
    });
    (String::from_utf8(out).unwrap(), result, d)
}

/// The model of a source, as [`lowered_with`] lowers it.
fn model_with(source: &str, oracle: Option<OracleOptions>) -> cobaltite_semantics::Model {
    thread_local! {
        static PARSER: CobolParser =
            CobolParser::new(ParserConfig { format: SourceFormat::FREE, ..Default::default() }).unwrap();
    }
    let results = PARSER.with(|p| p.parse_string(source));
    assert!(results.valid, "{:?}\n{source}", results.errors);
    // DISPLAY shows numbers so that they can be read.
    let dialect = if MICRO_FOCUS.with(|m| m.get()) {
        cobaltite_semantics::Dialect::MicroFocus
    } else if GNUCOBOL.with(|g| g.get()) {
        cobaltite_semantics::Dialect::GnuCobol
    } else {
        Default::default()
    };
    let mut rules = (*cobaltite_semantics::Rules::of(dialect)).clone();
    rules.run.shown = Some(cobaltite_rules::Shown::Readable);
    if NO_BYTE_ORDER.with(|n| n.get()) {
        rules.run.is_little_endian = None;
    }
    rules.unspecified = UNSPECIFIED.with(|u| u.borrow().clone());
    let rules: std::sync::Arc<cobaltite_semantics::Rules> = rules.into();
    cobaltite_semantics::analyze(&results.tree.unwrap(), cobaltite_semantics::Options { rules: rules.clone(), pro_cobol: oracle.is_some(), open_esql: OPEN_ESQL.with(|o| o.get()), oracle: oracle.unwrap_or_default(), ..Default::default() })
}

/// `f` with the source in Shift_JIS, as `--encoding Shift_JIS` has it.
fn shift_jis<T>(f: impl FnOnce() -> T) -> T {
    encoded("Shift_JIS", f)
}

/// `f` with the source in `encoding`, which is not UTF-8, as `--encoding` has it.
fn encoded<T>(encoding: &str, f: impl FnOnce() -> T) -> T {
    cobaltite_core::util::set_thread_source_encoding(Some(encoding)).unwrap();
    SHIFT_JIS.with(|s| s.set(true));
    let out = f();
    SHIFT_JIS.with(|s| s.set(false));
    cobaltite_core::util::set_thread_source_encoding(None).unwrap();
    out
}

thread_local! {
    /// The source is not in UTF-8, see [`encoded`].
    static SHIFT_JIS: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    /// The SQL is for OpenESQL, see [`open_esql`].
    static OPEN_ESQL: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    /// The rules are those of Micro Focus, so that its directives are read.
    static MICRO_FOCUS: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    /// The rules are those of GnuCOBOL.
    static GNUCOBOL: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    /// The rules do not tell the order of the bytes of the machine (run.byte-order).
    static NO_BYTE_ORDER: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    /// The policy for behaviour no manual settles, see [`with_unspecified`].
    static UNSPECIFIED: std::cell::RefCell<cobaltite_rules::unspecified::Policy> = std::cell::RefCell::new(Default::default());
}

/// `f` with `--unspecified argument`, which the rules of the programs then carry, and the
/// statements of EXEC SQL to run time (`Sql::unspecified`).
fn with_unspecified<T>(argument: &str, f: impl FnOnce() -> T) -> T {
    UNSPECIFIED.with(|u| u.borrow_mut().take(argument).unwrap());
    let out = f();
    UNSPECIFIED.with(|u| *u.borrow_mut() = Default::default());
    out
}

/// What the registry of behaviour no manual settles adds to the text of a place which refuses the
/// point `code` (docs/unspecified-behaviour.md), at the level of `--unspecified argument`, if any.
fn unspecified_text(code: &str, argument: Option<&str>) -> String {
    let mut policy = cobaltite_rules::unspecified::Policy::default();
    if let Some(a) = argument {
        policy.take(a).unwrap();
    }
    match cobaltite_rules::unspecified::registry().decide(code, &policy) {
        cobaltite_rules::unspecified::Decision::Refuse(r) => format!(" ({})", r.text),
        d => panic!("{code} is accepted: {d:?}"),
    }
}

/// `f` with the SQL for OpenESQL of Micro Focus.
fn open_esql<T>(f: impl FnOnce() -> T) -> T {
    OPEN_ESQL.with(|o| o.set(true));
    let out = f();
    OPEN_ESQL.with(|o| o.set(false));
    out
}

/// As Db2 has it.
const SQLCA: &str = "01 SQLCA. 05 SQLCODE PIC S9(9) COMP-5. 05 SQLERRM. 49 SQLERRML PIC S9(4) COMP-5. 49 SQLERRMC PIC X(70).
    05 SQLERRD OCCURS 6 TIMES PIC S9(9) COMP-5. 05 SQLWARN. 10 SQLWARN0 PIC X. 05 SQLEXT. 10 SQLSTATE PIC X(5).";

const DATA: &str = "01 C PIC -(4)9.
01 N PIC S9(4) COMP. 01 NAME PIC X(5). 01 PRICE PIC S9(5)V99 COMP-3. 01 I PIC S9(4) COMP. 01 Q PIC X(80).
01 V. 49 V-L PIC S9(4) COMP. 49 V-T PIC X(20).
01 R. 05 R-N PIC 9(3). 05 R-V. 49 R-L PIC S9(4) COMP. 49 R-T PIC X(4).
01 IND. 05 INDS PIC S9(4) COMP OCCURS 2.
01 TAB. 05 T PIC X OCCURS 2.
01 HOSTS. 05 NAMES PIC X(3) OCCURS 3. 05 NUMS PIC S9(4) COMP OCCURS 3. 05 NUM-INDS PIC S9(4) COMP OCCURS 3. 05 FEW PIC X OCCURS 2.
01 GROUPS. 05 G OCCURS 3. 10 G-N PIC 9. 10 G-V. 49 G-L PIC S9(4) COMP. 49 G-T PIC X(3).
01 G-INDS. 05 GI OCCURS 3. 10 GI-N PIC S9(4) COMP. 10 GI-V PIC S9(4) COMP.
01 DEEP. 05 DEEPER. 10 D PIC X.
01 VAR-N PIC 9. 01 VARS. 05 VS PIC X OCCURS 1 TO 3 DEPENDING ON VAR-N.
01 SQLDA. 05 SQLDAID PIC X(8). 05 SQLDABC PIC S9(9) BINARY. 05 SQLN PIC S9(4) BINARY. 05 SQLD PIC S9(4) BINARY.
   05 SQLVAR OCCURS 0 TO 750 DEPENDING ON SQLN. 10 SQLTYPE PIC S9(4) BINARY. 10 SQLLEN PIC S9(4) BINARY. 10 SQLDATA POINTER. 10 SQLIND POINTER.
      10 SQLNAME. 49 SQLNAMEL PIC S9(4) BINARY. 49 SQLNAMEC PIC X(30).
01 SV. 05 SV-TYPE PIC S9(4) BINARY. 05 SV-LEN PIC S9(4) BINARY. 05 SV-DATA PIC S9(9) BINARY.
01 F2 COMP-2. 01 LV. 49 LV-L PIC S9(4) COMP. 49 LV-T PIC X(300).
01 DT PIC X(30). 01 TM PIC X(30). 01 TS PIC X(30).";

fn source(procedure: &str) -> String {
    let procedure = procedure.replace("SQL{", "EXEC SQL ").replace('}', " END-EXEC");
    format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{SQLCA}\n{DATA}\nPROCEDURE DIVISION.\n{procedure}\n")
}

/// What is displayed, or also why it ended early. `SQL{...}` is an SQL statement.
fn outcome(toml: &str, source: &str) -> (String, Result<i32, String>, Described) {
    outcome_for(toml, source, false)
}

fn outcome_for(toml: &str, source: &str, pro_cobol: bool) -> (String, Result<i32, String>, Described) {
    outcome_with(toml, source, pro_cobol.then(OracleOptions::default))
}

fn outcome_with(toml: &str, source: &str, oracle: Option<OracleOptions>) -> (String, Result<i32, String>, Described) {
    let (out, result, d) = ran(&[model_with(source, oracle)], !SHIFT_JIS.with(|s| s.get()), Some(&description(toml)));
    (out, result, d.expect("it has a description"))
}

#[track_caller]
fn check(toml: &str, procedure: &str, expected: &str) -> Described {
    let (out, result, d) = outcome(toml, &source(procedure));
    assert_eq!((out.as_str(), result), (expected, Ok(0)), "{procedure}");
    d
}

#[track_caller]
fn fails(toml: &str, procedure: &str, expected: &str) {
    assert_eq!(outcome(toml, &source(procedure)).1.unwrap_err(), expected, "{procedure}");
}

#[track_caller]
fn refused(procedure: &str, expected: &str) {
    let errors = lowered(&source(procedure)).map(|p| p[0].to_string()).unwrap_err();
    assert!(errors.iter().any(|e| e.contains(expected)), "{errors:?}");
}

fn answer(statement: &str, rest: &str) -> String {
    format!("[[sql]]\nstatement = \"{statement}\"\n{rest}\n")
}

/// Pro*COBOL takes a host variable without its colon in the INTO clause of SELECT and
/// FETCH, as an extension of Oracle which the FIPS flagger lists; the indicator keeps
/// its colon.
#[test]
fn host_variables_without_a_colon() {
    let pro_cobol = |toml: &str, procedure: &str| {
        let (out, result, _) = outcome_for(toml, &source(procedure), true);
        (out, result)
    };
    let get = "SQL{SELECT NAME, PRICE INTO NAME, PRICE:I FROM CUST WHERE N = :N}. DISPLAY NAME PRICE I.";
    let select = answer("select name, price ... from cust where ...", "rows = [['ABC', { null = true }]]");
    let before = format!("MOVE 1 TO PRICE. {get}");
    assert_eq!(pro_cobol(&select, &before), ("ABC  +00001.00-0001\n".to_string(), Ok(0)));
    let fetch = "SQL{DECLARE C1 CURSOR FOR SELECT NAME FROM CUST}. SQL{OPEN C1}. SQL{FETCH C1 INTO NAME}. DISPLAY NAME.";
    assert_eq!(pro_cobol(&answer("OPEN C1", "rows = [['A']]"), fetch), ("A    \n".to_string(), Ok(0)));
    // Not a word which is not an item; for another precompiler see `not_supported`.
    let errors = lowered_for(&source("SQL{SELECT NAME INTO NOPE FROM CUST}."), true).map(|p| p[0].to_string()).unwrap_err();
    assert!(errors.iter().any(|e| e.contains("NOPE")), "{errors:?}");
}

/// Without the colon, the names of the feedback from programs in use: one with digits, and an
/// elementary item qualified by its group, `group_item.elementary_item`, which "is allowed only
/// in SQL statements" (4.3.2.1 "Group Items as Host Variables" of the Pro*COBOL guide, 12.2 and 23; also 10.2),
/// in SELECT and in FETCH.
#[test]
fn qualified_host_variables_without_a_colon() {
    let program = |procedure: &str| {
        let procedure = procedure.replace("SQL{", "EXEC SQL ").replace('}', " END-EXEC");
        format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{SQLCA}\n01 CNT-01 PIC 9(3).\n01 TBL1. 05 APL-KOYU-AREA PIC X(4) VALUE SPACES.\n01 TBL2. 05 APL-KOYU-AREA PIC X(4) VALUE SPACES.\nPROCEDURE DIVISION.\n{procedure}\n")
    };
    let select = answer("SELECT COUNT(*), A INTO ... FROM T", "rows = [[3, 'ab']]");
    let get = "SQL{SELECT COUNT(*), A INTO CNT-01, TBL1.APL-KOYU-AREA FROM T}. DISPLAY CNT-01 '/' APL-KOYU-AREA OF TBL1 '/' APL-KOYU-AREA OF TBL2 '/'.";
    let (out, result, d) = outcome_for(&select, &program(get), true);
    assert_eq!((out.as_str(), result), ("003/ab  /    /\n", Ok(0)));
    assert_eq!(d.statements()[0].text, "SELECT COUNT(*), A INTO CNT-01, TBL1.APL-KOYU-AREA FROM T");
    let fetch = "SQL{DECLARE C1 CURSOR FOR SELECT N, A FROM T}. SQL{OPEN C1}. SQL{FETCH C1 INTO CNT-01, TBL2.APL-KOYU-AREA}.
        DISPLAY CNT-01 '/' APL-KOYU-AREA OF TBL1 '/' APL-KOYU-AREA OF TBL2 '/'.";
    let (out, result, _) = outcome_for(&answer("OPEN C1", "rows = [[7, 'cd']]"), &program(fetch), true);
    assert_eq!((out.as_str(), result), ("007/    /cd  /\n", Ok(0)));
}

#[test]
fn one_row() {
    let get = "SQL{SELECT NAME, PRICE INTO :NAME, :PRICE:I FROM CUST WHERE N = :N}. DISPLAY NAME PRICE I SQLCODE.";
    let select = |rest: &str| answer("select name, price ... from cust where ...", rest);
    check(&select("rows = [['ABC', -12.50]]"), get, "ABC  -00012.50+0000+0000000000\n");
    let before = format!("MOVE 'old' TO NAME MOVE 1 TO PRICE. {get}");
    check(&select("rows = [['ABC', { null = true }]]"), &before, "ABC  +00001.00-0001+0000000000\n");
    check(&select("rows = []"), &before, "old  +00001.00+0000+0000000100\n");
    check(&format!("not-found = 1403\n{}", select("rows = []")), &before, "old  +00001.00+0000+0000001403\n");
    let d = check(&select("sqlcode = -911\nsqlstate = '40001'\nmessage = 'lock'"), "MOVE 7 TO N. SQL{SELECT NAME, PRICE INTO :NAME, :PRICE:I FROM CUST WHERE N = :N}.
        DISPLAY SQLCODE SQLSTATE SQLERRML SQLERRMC(1:6).", "-000000091140001+00004lock  \n");
    let [s] = d.statements() else { panic!("{:?}", d.statements()) };
    assert_eq!((s.text.as_str(), s.code), ("SELECT NAME, PRICE INTO :NAME, :PRICE:I FROM CUST WHERE N = :N", Some(-911)));
    assert_eq!(s.values, [(":N".to_string(), Some("7".to_string()))]);

    let of = |text: &str| format!("in the description of the input, {text}");
    fails(&select("rows = [['ABCDEF', 1]]"), get, &of("\"ABCDEF\" is too long for :NAME, which has 5 bytes"));
    fails(&select("rows = [['A', '1']]"), get, &of(":PRICE needs a number, not a text"));
    fails(&select("rows = [['A', 1.234]]"), get, &of("1.234 does not fit into :PRICE"));
    fails(&select("rows = [[{ null = true }, 1]]"), get, "the description of the input has NULL for :NAME, which has no indicator");
    fails(&select("rows = [['A']]"), get, "a row in the description of the input has 1 values, but there are 2 host variables: \
        SELECT NAME, PRICE INTO :NAME, :PRICE:I FROM CUST WHERE N = :N");
    fails(&select("rows = [['A', 1], ['B', 2]]"), get, "the answer in line 2 of the description of the input has 2 rows, but this statement gets one: \
        SELECT NAME, PRICE INTO :NAME, :PRICE:I FROM CUST WHERE N = :N");
    fails(&select("sqlcode = 0"), get, "the answer in line 2 of the description of the input needs `rows`, as this statement gets a row");
}

#[test]
fn other_ways_to_get_values() {
    let (set, values) = (answer("SET :NAME = ...", "rows = [['x']]"), answer("VALUES ...", "rows = [[5]]"));
    let d = check(&set, "MOVE 'a' TO V-T MOVE 1 TO V-L. SQL{SET :NAME = :V}. DISPLAY NAME.", "x    \n");
    assert_eq!(d.statements()[0].values, [(":V".to_string(), Some("a".to_string()))]);
    check(&values, "SQL{VALUES (CURRENT TIMESTAMP) INTO :N}. DISPLAY N.", "+0005\n");
    // A VARCHAR, a structure with one in it, and a table of indicators.
    check(&answer("SELECT ...", "rows = [['a b ']]"), "SQL{SELECT A INTO :V FROM T}. DISPLAY V-L '[' V-T(1:V-L) ']'.", "+0004[a b ]\n");
    check(&answer("SELECT ...", "rows = [[12, 'xy']]"), "SQL{SELECT A, B INTO :R FROM T}. DISPLAY R-N R-L R-T '|'.", "012+0002xy  |\n");
    check(&answer("SELECT ...", "rows = [[12, { null = true }]]"), "SQL{SELECT A, B INTO :R:INDS FROM T}. DISPLAY R-N INDS(1) INDS(2).", "012+0000-0001\n");
    let call = answer("CALL P1 ...", "sqlcode = 0\n[sql.sets]\nNAME = 'out'");
    check(&call, "MOVE 3 TO N. SQL{CALL P1 (:N, :NAME)}. DISPLAY N NAME.", "+0003out  \n");
    fails(&call, "SQL{CALL P1 (:N)}.", "this cannot set NAME, as it is not one of its host variables: CALL P1 (:N)");
    fails(&call.replace("CALL P1 ...", "COMMIT"), "SQL{COMMIT}.",
        "the answer in line 2 of the description of the input has `sets`, which is only for CALL: COMMIT");
    fails("other-sql = { sqlcode = 0 }", "SQL{CALL P1 (:N)}.", "the description of the input has no answer for CALL P1 (:N)");
}

#[test]
fn cursors() {
    let toml = answer("SELECT NAME FROM CUST ...", "rows = [['A'], ['B']]");
    let declare = "SQL{DECLARE C1 CURSOR FOR SELECT NAME FROM CUST WHERE N = :N}.";
    let round = "PERFORM UNTIL SQLCODE NOT = 0 SQL{FETCH C1 INTO :NAME} IF SQLCODE = 0 DISPLAY NAME END-IF END-PERFORM.";
    let all = format!("{declare} MOVE 4 TO N. SQL{{OPEN C1}}. {round} MOVE SQLCODE TO C. DISPLAY C SQLSTATE. SQL{{CLOSE C1}}. DISPLAY SQLCODE SQLSTATE.");
    let d = check(&toml, &all, "A    \nB    \n  10002000\n+000000000000000\n");
    let texts: Vec<_> = d.statements().iter().map(|s| (s.text.as_str(), s.code.unwrap(), s.values.len())).collect();
    let fetch = "FETCH C1 INTO :NAME";
    assert_eq!(texts, [("OPEN C1", 0, 1), (fetch, 0, 0), (fetch, 0, 0), (fetch, 100, 0), ("CLOSE C1", 0, 0)]);
    // It can be found by its name as well.
    check(&answer("OPEN C1", "rows = [['A']]"), &format!("{declare} SQL{{OPEN C1}}. SQL{{FETCH C1 INTO :NAME}}. DISPLAY NAME."), "A    \n");
    // Each time it is opened needs an answer.
    let twice = format!("{declare} PERFORM 2 TIMES SQL{{OPEN C1}} SQL{{FETCH C1 INTO :NAME}} DISPLAY NAME SQL{{CLOSE C1}} END-PERFORM.");
    let wrong = "the description of the input has an answer for this 1 times, but not once more: OPEN C1, which is SELECT NAME FROM CUST WHERE N = :N";
    fails(&toml, &twice, wrong);
    check(&format!("{toml}repeat = true"), &twice, "A    \nA    \n");
    check(&format!("{toml}{}", toml.replace("'A'", "'C'")), &twice, "A    \nC    \n");
    fails(&toml, &format!("{declare} SQL{{OPEN C1}}. SQL{{OPEN C1}}."), "the cursor C1 is open already, and what happens then is not supported");
    fails(&toml, &format!("{declare} SQL{{FETCH C1 INTO :NAME}}."), "the cursor C1 is not open, and the description of the input has no answer for FETCH C1 INTO :NAME");
    check(&answer("FETCH C1 ...", "sqlcode = -501\nsqlstate = '24501'"), &format!("{declare} SQL{{FETCH C1 INTO :NAME}}. DISPLAY SQLCODE."), "-0000000501\n");
    refused("SQL{OPEN C9}.", "there is no DECLARE for the cursor C9 in this source");
    refused(&format!("{declare} SQL{{FETCH PRIOR C1 INTO :NAME}}."), "not supported: FETCH PRIOR C1 INTO :NAME, as the cursor C1 is not declared with SCROLL");
    refused(&format!("{declare} {declare}"), "the cursor C1 is declared twice");
}

#[test]
fn cursors_after_commit() {
    let toml = format!("other-sql = {{ sqlcode = 0 }}\n{}", answer("SELECT ...", "rows = [['A'], ['B']]"));
    let with = |how: &str, end: &str| {
        format!("SQL{{DECLARE C1 CURSOR {how} FOR SELECT NAME FROM CUST}}. SQL{{OPEN C1}}. SQL{{{end}}}. SQL{{FETCH C1 INTO :NAME}}. DISPLAY NAME.")
    };
    let unknown = |by: &str| format!("whether the cursor C1 is still open after {by} depends on the database: the description of the input needs an answer for FETCH C1 INTO :NAME");
    fails(&toml, &with("", "COMMIT"), &unknown("COMMIT"));
    check(&toml, &with("WITH HOLD", "COMMIT WORK"), "A    \n");
    fails(&toml, &with("WITH HOLD", "ROLLBACK"), &unknown("ROLLBACK"));
    check(&toml, &with("", "ROLLBACK TO SAVEPOINT S"), "A    \n");
}

/// CWH_SQL99 of Pro*COBOL: from 11.2 on, "By default, CWH_SQL99, is set to YES and held cursors are
/// closed after ROLLBACK. Set CWH_SQL99 to NO for backward compatible behavior where held cursors remain
/// open after ROLLBACK" (Programmer's Guide 11.2, What's New xxvii; E-18; 26, Table 14-2, E.14). Before
/// 11.2 a held cursor stays open after ROLLBACK, as CLOSE_ON_COMMIT=NO closes only those FOR UPDATE or
/// of CURRENT OF (26, 14.8.6; 10.2, 14-11). COMMIT keeps it open either way.
#[test]
fn cwh_sql99_rollback_closes_held_cursor() {
    let toml = format!("other-sql = {{ sqlcode = 0 }}\n{}", answer("SELECT ...", "rows = [['A'], ['B']]"));
    let with = |end: &str| format!("SQL{{DECLARE C1 CURSOR WITH HOLD FOR SELECT NAME FROM CUST}}. SQL{{OPEN C1}}. SQL{{{end}}}. SQL{{FETCH C1 INTO :NAME}}. DISPLAY NAME.");
    let options = |given: &[&str], release: u16| {
        let given: Vec<String> = given.iter().map(|s| s.to_string()).collect();
        Some(OracleOptions::of(&[&given]).and_then(|o| o.for_release(&[&given], release)).unwrap())
    };
    let run = |given: &[&str], release: u16, end: &str| {
        let (out, result, _) = outcome_with(&toml, &source(&with(end)), options(given, release));
        (out, result)
    };
    // A cursor which ROLLBACK closed: its FETCH is the point USQ077 (`statements_on_a_closed_cursor_usq077_5_11_e_10`).
    let closed = Err(format!(
        "not supported: FETCH C1 INTO :NAME, as ROLLBACK closed the cursor C1 as the options of the precompiler have it (3-11, 3-12, 14-11): a program cannot fetch from a closed cursor (Pro*COBOL Programmer's Guide 10.2, 5-11, E-10), and no page says what such a statement gives{}",
        unspecified_text("USQ077", None)
    ));
    assert_eq!(run(&[], 2600, "ROLLBACK").1, closed);
    assert_eq!(run(&[], 1102, "ROLLBACK WORK").1, closed);
    assert_eq!(run(&["CWH_SQL99=YES"], 2600, "ROLLBACK").1, closed);
    assert_eq!(run(&["CWH_SQL99=NO"], 2600, "ROLLBACK"), ("A    \n".to_string(), Ok(0)));
    assert_eq!(run(&[], 1101, "ROLLBACK"), ("A    \n".to_string(), Ok(0)));
    assert_eq!(run(&[], 2600, "COMMIT"), ("A    \n".to_string(), Ok(0)));
    assert_eq!(run(&[], 2600, "ROLLBACK TO SAVEPOINT S"), ("A    \n".to_string(), Ok(0)));
}

#[test]
fn changing_rows() {
    let insert = "MOVE 3 TO N. SQL{INSERT INTO T1 (A) VALUES (:N)}. DISPLAY SQLCODE.";
    fails("", insert, "the description of the input has no answer for INSERT INTO T1 (A) VALUES (:N)");
    check("other-sql = { sqlcode = 0 }", insert, "+0000000000\n");
    check(&format!("other-sql = {{ sqlcode = 0 }}\n{}", answer("INSERT INTO T1 ...", "sqlcode = -803")), insert, "-0000000803\n");
    fails(&answer("INSERT ...", "rows = []"), insert,
        "the answer in line 2 of the description of the input has rows, but this statement does not get any: INSERT INTO T1 (A) VALUES (:N)");
    // What the program looks at has to be known.
    let count = "SQL{DELETE FROM T1}. DISPLAY SQLERRD(3).";
    fails("other-sql = { sqlcode = 0 }", count, "the program uses SQLERRD, so the description of the input needs `row-count` for DELETE FROM T1");
    check("other-sql = { sqlcode = 0, row-count = 1 }", count, "+0000000001\n");
    check(&answer("DELETE ...", "sqlcode = 100"), count, "+0000000000\n");
    fails(&answer("DELETE ...", "sqlcode = -904"), "SQL{DELETE FROM T1}. DISPLAY SQLSTATE.",
        "the program uses SQLSTATE, so the description of the input needs `sqlstate` with the SQLCODE -904 for DELETE FROM T1");
    // It gives rows, so no answer for others is taken.
    fails("other-sql = { sqlcode = 0 }", "SQL{SELECT A INTO :N FROM T1}.", "the description of the input has no answer for SELECT A INTO :N FROM T1");
}

#[test]
fn dynamic_statements() {
    let other = "other-sql = { sqlcode = 0 }\n";
    // The name of the table is in another table.
    let toml = format!("{other}{}{}", answer("SELECT TAB ... FROM CONFIG", "rows = [['T24']]"), answer("SELECT NAME FROM T24 ...", "rows = [['A']]"));
    let text = "SQL{DECLARE C2 CURSOR FOR S1}. SQL{SELECT TAB INTO :NAME FROM CONFIG}.
        MOVE SPACES TO Q. STRING 'SELECT NAME FROM ' DELIMITED BY SIZE NAME DELIMITED BY SPACE ' WHERE N = ?' DELIMITED BY SIZE INTO Q. ";
    let d = check(&toml, &format!("{text} SQL{{PREPARE S1 FROM :Q}}. SQL{{OPEN C2 USING :N}}. SQL{{FETCH C2 INTO :NAME}}. DISPLAY NAME."), "A    \n");
    let dynamic: Vec<_> = d.statements().iter().filter_map(|s| s.dynamic.as_deref()).collect();
    // Without the spaces at the end of the item.
    assert_eq!(dynamic, ["SELECT NAME FROM T24 WHERE N = ?"]);
    let executes: Vec<_> = d.statements().iter().filter_map(|s| Some((s.text.as_str(), s.executes.as_deref()?))).collect();
    assert_eq!(executes, [("FETCH C2 INTO :NAME", "SELECT NAME FROM T24 WHERE N = ?")]);
    assert_eq!(d.unused(), Vec::<String>::new());

    let immediate = "MOVE 'DELETE FROM T1' TO V-T MOVE 14 TO V-L. SQL{EXECUTE IMMEDIATE :V}. DISPLAY SQLCODE.";
    let d = check(&answer("DELETE FROM T1", "sqlcode = 100"), immediate, "+0000000100\n");
    assert_eq!(d.statements()[0].dynamic.as_deref(), Some("DELETE FROM T1"));
    let execute = "SQL{PREPARE S1 FROM 'INSERT INTO T1 VALUES (?)'}. SQL{EXECUTE S1 USING :N}. DISPLAY SQLCODE.";
    let d = check(&format!("{other}{}", answer("insert into t1 values(?)", "sqlcode = -530")), execute, "-0000000530\n");
    assert_eq!(d.statements()[1].executes.as_deref(), Some("INSERT INTO T1 VALUES (?)"));
    check(&format!("{other}{}", answer("EXECUTE S1 ...", "sqlcode = -530")), execute, "-0000000530\n");
    fails(other, "SQL{EXECUTE S1}.", "the statement S1 is not prepared");
    // It is not, as it was wrong.
    let wrong = format!("{other}{}", answer("PREPARE ...", "sqlcode = -104"));
    fails(&wrong, execute, "the statement S1 is not prepared");
    // What has no answer is there as well.
    let (_, result, d) = outcome("", &source(immediate));
    assert_eq!(result.unwrap_err(), "the description of the input has no answer for EXECUTE IMMEDIATE :V, which is DELETE FROM T1");
    assert_eq!((d.statements()[0].dynamic.as_deref(), d.statements()[0].code), (Some("DELETE FROM T1"), None));
    fails("", "MOVE 21 TO V-L. SQL{EXECUTE IMMEDIATE :V}.", "the length of V is not from 0 to 20");
    refused("SQL{EXECUTE IMMEDIATE :N}.", "N cannot have the text of a statement");
    refused("SQL{EXECUTE IMMEDIATE 'DELETE ' || :Q}.", "not supported: 'DELETE ' || :Q");
}

#[test]
fn whenever() {
    let text = "SQL{DELETE FROM T0}. SQL{WHENEVER NOT FOUND GO TO NONE}. SQL{WHENEVER SQLERROR GOTO WRONG}. SQL{WHENEVER SQLWARNING GO TO :WARNED}.
        SQL{DELETE FROM T1}. DISPLAY 'FINE'.
        SQL{WHENEVER SQLERROR CONTINUE}. SQL{DELETE FROM T2}. DISPLAY 'GOES ON'. STOP RUN.
        NONE. DISPLAY 'NONE'. STOP RUN. WRONG. DISPLAY 'WRONG'. STOP RUN. WARNED. DISPLAY 'WARNED'. STOP RUN.";
    let with = |first: i32, second: i32| {
        let one = |table: &str, code: i32| answer(&format!("DELETE FROM {table}"), &format!("sqlcode = {code}"));
        format!("{}{}{}", one("T0", -1), one("T1", first), one("T2", second))
    };
    check(&with(0, -1), text, "FINE\nGOES ON\n");
    check(&with(0, 0), text, "FINE\nGOES ON\n");
    check(&with(0, 100), text, "FINE\nNONE\n");
    for (code, expected) in [(100, "NONE\n"), (-1, "WRONG\n"), (231, "WARNED\n")] {
        let (out, _, _) = outcome(&with(code, 0), &source(text));
        assert_eq!(out, expected);
    }
}

/// Pro*COBOL: after WHENEVER ... DO PERFORM and DO CALL control goes on after the statement,
/// STOP stops the run, and NOTFOUND is NOT FOUND (G E-68, 8-11 to 8-13).
///
/// A paragraph of DO PERFORM or GOTO which the program does not have is refused before the run, with why:
/// "the usual rules for PERFORMing a paragraph or section apply" (Pro*COBOL Programmer's Guide 26,
/// GUID-CA276F71; GOTO "branches to the specified paragraph or section", GUID-3BA38460), and the COBOL compiler
/// refuses an undeclared procedure name as COBCH0348, a serious error for which it generates no code (Visual
/// COBOL 12.0 Messages, ovb1742952362934), which CHANGE-MESSAGE cannot lower unless a directive raised it (Object
/// COBOL Developer Suite 4.2 and SE 4.0 SP2, cyadir.htm, CHANGE-MESSAGE). An option to
/// defer it to the run was rejected (user, 2026-12-22): no compiler accepts such a program.
#[test]
fn whenever_of_pro_cobol() {
    let nested = "IDENTIFICATION DIVISION. PROGRAM-ID. SHOW. DATA DIVISION. LINKAGE SECTION. 01 L PIC X(5).
        PROCEDURE DIVISION USING L. DISPLAY 'SHOW ' L. MOVE 'y' TO L. END PROGRAM SHOW. END PROGRAM P.";
    let text = format!(
        "SQL{{WHENEVER SQLERROR DO PERFORM FIX}}. SQL{{WHENEVER NOTFOUND DO CALL \"SHOW\" USING NAME}}. MOVE 'x' TO NAME.
        SQL{{DELETE FROM T1}}. DISPLAY 'AFTER 1'. SQL{{DELETE FROM T2}}. DISPLAY 'AFTER 2 ' NAME.
        SQL{{WHENEVER SQLERROR STOP}}. SQL{{DELETE FROM T3}}. DISPLAY 'NOT HERE'. STOP RUN.
        FIX. DISPLAY 'FIX ' SQLCODE. {nested}"
    );
    let one = |table: &str, code: i32| answer(&format!("DELETE FROM {table}"), &format!("sqlcode = {code}"));
    let toml = format!("{}{}{}", one("T1", -1), one("T2", 1403), one("T3", -1));
    let (out, result, _) = outcome_for(&toml, &source(&text), true);
    assert_eq!((out.as_str(), result), ("FIX -0000000001\nAFTER 1\nSHOW x    \nAFTER 2 y    \n", Ok(0)));
    refused("SQL{WHENEVER SQLERROR STOP}.", "not supported: WHENEVER SQLERROR STOP, as NOTFOUND, STOP and DO are of Pro*COBOL");
    let unquoted = source("SQL{WHENEVER SQLERROR DO CALL SHOW}. SQL{COMMIT}.");
    let errors = lowered_for(&unquoted, true).map(|p| p[0].to_string()).unwrap_err();
    assert!(errors.iter().any(|e| e.contains("not supported: DO CALL SHOW, as the manual tells only")), "{errors:?}");
    let missing = |action: &str| {
        let text = source(&format!("SQL{{WHENEVER SQLERROR {action} SEC-X}}. SQL{{DELETE FROM T1}}. STOP RUN. FIX. DISPLAY 'FIX'."));
        lowered_for(&text, true).map(|p| p[0].to_string()).unwrap_err()
    };
    let because = ", and the COBOL compiler refuses a procedure name which is not declared (COBCH0348, Visual COBOL 12.0 \
        Messages, ovb1742952362934) as a serious error, for which it generates no code; define the section or paragraph SEC-X in \
        this program";
    let performs = "SEC-X is not defined: WHENEVER ... DO PERFORM is a PERFORM of a section or paragraph of this program, to which \
        \"the usual rules for PERFORMing a paragraph or section apply\" (Pro*COBOL Programmer's Guide 26, GUID-CA276F71)";
    let has = |action: &str, expected: String| assert!(missing(action).contains(&expected), "{action}: {:?}", missing(action));
    has("DO PERFORM", format!("{performs}{because}"));
    let goes = "SEC-X is not defined: WHENEVER ... GOTO \"branches to the specified paragraph or section\" of this program \
        (Pro*COBOL Programmer's Guide 26, GUID-3BA38460)";
    has("GOTO", format!("{goes}{because}"));
    has("GO TO", format!("{goes}{because}"));
    // A WHENEVER acts only after the statements which are executed: not after BEGIN and END DECLARE
    // SECTION in the data division, nor after DECLARE CURSOR, which only tell the precompiler something.
    // So a nested program with them and without ERR-X runs (check reports nothing either).
    let nested = "IDENTIFICATION DIVISION. PROGRAM-ID. B. DATA DIVISION. WORKING-STORAGE SECTION.
        SQL{BEGIN DECLARE SECTION}. 01 H PIC X(5). SQL{END DECLARE SECTION}.
        PROCEDURE DIVISION. SQL{DECLARE C9 CURSOR FOR SELECT X FROM T}. DISPLAY 'B'. END PROGRAM B. END PROGRAM P.";
    let text = format!("SQL{{WHENEVER SQLERROR DO PERFORM ERR-X}}. SQL{{DELETE FROM T1}}. DISPLAY 'DONE'. CALL 'B'. STOP RUN.
        ERR-X. DISPLAY 'ERR'. {nested}");
    let (out, result, _) = outcome_for(&one("T1", -1), &source(&text), true);
    assert_eq!((out.as_str(), result), ("ERR\nDONE\nB\n", Ok(0)));
}

/// Pro*COBOL: WHENEVER ... DO PERFORM puts a PERFORM of the paragraph after each SQL statement in its
/// scope (Pro*COBOL Programmer's Guide 12.2, 8-14), for which "the usual rules for PERFORMing a
/// paragraph or section apply" (8-15); an action which names what is not in the program unit is an
/// error "at compile or run time" (8-17). So a name which is not defined is refused before the run,
/// where a statement in its scope uses it; with no such statement there is no PERFORM.
#[test]
fn whenever_with_a_name_not_defined() {
    let used = source("SQL{WHENEVER SQLERROR DO PERFORM SEC-X}. SQL{DELETE FROM T1}. STOP RUN.");
    let errors = lowered_for(&used, true).map(|p| p[0].to_string()).unwrap_err();
    assert!(errors.iter().any(|e| e.contains("SEC-X is not defined")), "{errors:?}");
    let unused = source("SQL{WHENEVER SQLERROR DO PERFORM SEC-X}. DISPLAY 'ON'. STOP RUN.");
    assert!(lowered_for(&unused, true).is_ok(), "{:?}", lowered_for(&unused, true).err());
}

#[test]
fn several_programs() {
    let text = "IDENTIFICATION DIVISION. PROGRAM-ID. M. DATA DIVISION. WORKING-STORAGE SECTION. 01 SQLCODE PIC S9(9) COMP GLOBAL. 01 A PIC X(2) GLOBAL.
        PROCEDURE DIVISION. CALL 'I'. DISPLAY SQLCODE A. STOP RUN.
        IDENTIFICATION DIVISION. PROGRAM-ID. I. PROCEDURE DIVISION.
        EXEC SQL SELECT X INTO :A FROM T END-EXEC. GOBACK.
        END PROGRAM I. END PROGRAM M.";
    let (out, result, d) = outcome(&answer("SELECT ...", "rows = [['x']]\nsqlcode = 5"), text);
    assert_eq!((out.as_str(), result, d.statements()[0].program), ("+000000005x \n", Ok(0), 1));
}

/// FETCH of one row, which is not only the next one.
#[test]
fn scrolling() {
    let toml = answer("SELECT NAME FROM CUST", "rows = [['A'], ['B'], ['C'], ['D']]");
    // Each is the rest of a FETCH, and what it gets.
    let scrolled = |fetches: &[(&str, &str)]| {
        let all: Vec<_> = fetches.iter().map(|(f, _)| {
            let into = if f.contains("BEFORE") || f.contains("AFTER") { "" } else { "INTO :NAME" };
            format!("MOVE '-' TO NAME SQL{{FETCH {f} C1 {into}}} MOVE SQLCODE TO C DISPLAY NAME(1:1) C.")
        }).collect();
        format!("SQL{{DECLARE C1 INSENSITIVE SCROLL CURSOR FOR SELECT NAME FROM CUST}}. MOVE -2 TO N. SQL{{OPEN C1}}. {}", all.join(" "))
    };
    let checked = |fetches: &[(&str, &str)]| {
        let expected: String = fetches.iter().map(|(_, e)| format!("{e}\n")).collect();
        check(&toml, &scrolled(fetches), &expected);
    };
    checked(&[
        ("LAST", "D    0"), ("PRIOR", "C    0"), ("CURRENT", "C    0"), ("FIRST", "A    0"), ("NEXT FROM", "B    0"), ("ABSOLUTE 3", "C    0"),
        ("RELATIVE :N", "A    0"), ("ABSOLUTE -1", "D    0"), ("RELATIVE -3", "A    0"), ("RELATIVE +2", "C    0"), ("RELATIVE 0", "C    0"),
    ]);
    // Beyond the ends.
    checked(&[
        ("CURRENT", "-  100"), ("AFTER", "-    0"), ("NEXT", "-  100"), ("ABSOLUTE 9", "-  100"), ("PRIOR", "D    0"), ("BEFORE", "-    0"), ("PRIOR", "-  100"),
        ("NEXT", "A    0"), ("RELATIVE -9", "-  100"), ("RELATIVE -1", "-  100"), ("RELATIVE 2", "B    0"), ("ABSOLUTE 0", "-  100"), ("ABSOLUTE -5", "-  100"), ("NEXT", "A    0"),
    ]);
    // The SQL Reference tells two things about where it is after this.
    let uncertain = "where the cursor C1 is after a FETCH beyond its rows is not certain: the description of the input needs an answer for ";
    fails(&toml, &scrolled(&[("LAST", ""), ("NEXT", ""), ("NEXT", ""), ("PRIOR", "")]), &format!("{uncertain}FETCH PRIOR C1 INTO :NAME"));
    checked(&[("LAST", "D    0"), ("", "-  100"), ("", "-  100"), ("FIRST", "A    0")]);
    let declare = "SQL{DECLARE C1 SCROLL CURSOR FOR SELECT NAME FROM CUST}.";
    refused(&format!("{declare} SQL{{FETCH RELATIVE 1.5 C1 INTO :NAME}}."), "not supported: RELATIVE 1.5");
    refused(&format!("{declare} SQL{{FETCH ABSOLUTE :NAME C1 INTO :NAME}}."), ":NAME must be an integer");
    refused(&format!("{declare} SQL{{FETCH BEFORE C1 INTO :NAME}}."), "as there is no row there");
}

/// Scrollable cursors of Pro*COBOL (Programmer's Guide 23, 5.6.1.3), by OCI, to which the guide
/// points: rows are numbered from 1, CURRENT is RELATIVE 0, and a FETCH which does not get its row
/// is NOT FOUND (OCI Programmer's Guide 19c, "About Using Scrollable Cursors in OCI",
/// OCIStmtFetch2); SQLERRD(3) is the largest number of a row which was processed (Pro*C/C++
/// Programmer's Guide 19c, 8.4.4). Each case is also in tests/oracle/scroll.cbl of the CLI,
/// checked against Oracle Database Free: there ABSOLUTE 0 and -1 are NOT FOUND too.
#[test]
fn scrolling_of_pro_cobol() {
    let toml = answer("SELECT NAME FROM CUST", "rows = [['A'], ['B'], ['C'], ['D']]\nrepeat = true");
    let scrolled = |fetches: &[(&str, &str)]| {
        let all: Vec<_> = fetches.iter().map(|(f, _)| format!("MOVE '-' TO NAME SQL{{FETCH {f} C1 INTO :NAME}} MOVE SQLCODE TO C DISPLAY NAME(1:1) C ' ' SQLERRD(3).")).collect();
        source(&format!("SQL{{DECLARE C1 SCROLL CURSOR FOR SELECT NAME FROM CUST}}. MOVE -1 TO N. SQL{{OPEN C1}}. {}", all.join(" ")))
    };
    let checked = |fetches: &[(&str, &str)]| {
        let expected: String = fetches.iter().map(|(_, e)| format!("{e}\n")).collect();
        let (out, result, _) = outcome_for(&toml, &scrolled(fetches), true);
        assert_eq!((out.as_str(), result), (expected.as_str(), Ok(0)));
    };
    checked(&[
        ("FIRST", "A    0 +0000000001"), ("NEXT", "B    0 +0000000002"), ("LAST", "D    0 +0000000004"), ("PRIOR", "C    0 +0000000004"),
        ("CURRENT", "C    0 +0000000004"), ("ABSOLUTE 2", "B    0 +0000000004"), ("RELATIVE :N", "A    0 +0000000004"), ("RELATIVE +2", "C    0 +0000000004"),
        ("RELATIVE 0", "C    0 +0000000004"),
    ]);
    // Beyond the ends, NOT FOUND, 1403; those which do not depend on where it is still go.
    checked(&[
        ("ABSOLUTE 3", "C    0 +0000000003"), ("RELATIVE 2", "- 1403 +0000000003"), ("ABSOLUTE 0", "- 1403 +0000000003"), ("ABSOLUTE -1", "- 1403 +0000000003"),
        ("ABSOLUTE 5", "- 1403 +0000000003"), ("FIRST", "A    0 +0000000003"), ("PRIOR", "- 1403 +0000000003"), ("LAST", "D    0 +0000000004"),
    ]);
    // Where it is after that no guide tells, nor does Oracle Free through ODPI-C (`beyond_rows`).
    let beyond = "not supported: where the cursor C1 is after a FETCH beyond its rows, which no guide tells (OCI Programmer's Guide 19c, OCIStmtFetch2; Pro*C/C++ Programmer's Guide 19c, 6.6.1.3; Pro*COBOL Programmer's Guide 23, 5.6.1.3): the description of the input needs an answer for ";
    for f in ["NEXT", "PRIOR", "CURRENT", "RELATIVE -1"] {
        let (_, result, _) = outcome_for(&toml, &scrolled(&[("LAST", ""), ("NEXT", ""), (f, "")]), true);
        assert_eq!(result.unwrap_err(), format!("{beyond}FETCH {f} C1 INTO :NAME"));
    }
    // Opened again, it is before the first row, and SQLERRD(3) starts again.
    let reopened = source(
        "SQL{DECLARE C1 SCROLL CURSOR FOR SELECT NAME FROM CUST}. SQL{OPEN C1}. SQL{FETCH LAST C1 INTO :NAME}. SQL{FETCH NEXT C1 INTO :NAME}.
        SQL{OPEN C1}. SQL{FETCH NEXT C1 INTO :NAME}. DISPLAY NAME(1:1) SQLERRD(3).",
    );
    let (out, result, _) = outcome_for(&toml, &reopened, true);
    assert_eq!((out.as_str(), result), ("A+0000000001\n", Ok(0)));
    // BEFORE and AFTER are of Db2: Pro*COBOL has FIRST, PRIOR, NEXT, LAST, CURRENT, RELATIVE and
    // ABSOLUTE (5.6.1.3).
    let (_, result, _) = outcome_for(&toml, &source("SQL{DECLARE C1 SCROLL CURSOR FOR SELECT NAME FROM CUST}. SQL{OPEN C1}. SQL{FETCH AFTER C1}."), true);
    assert!(result.as_ref().is_err_and(|e| e.contains("BEFORE and AFTER")), "{result:?}");
}

/// After the last row and after FETCH LAST, the description of FETCH in the SQL Reference of
/// Db2 for z/OS has the rows of the result table in SQLERRD1 and SQLERRD2, for INSENSITIVE and
/// SENSITIVE STATIC cursors.
#[test]
fn rows_of_scrollable_cursors() {
    let toml = answer("SELECT NAME FROM CUST", "rows = [['A'], ['B'], ['C']]");
    let with = |sensitivity: &str, fetches: &str| format!("SQL{{DECLARE C1 {sensitivity} SCROLL CURSOR FOR SELECT NAME FROM CUST}}. SQL{{OPEN C1}}. {fetches}");
    let after = "SQL{FETCH AFTER C1}. DISPLAY SQLCODE SQLERRD(2). MOVE 0 TO SQLERRD(2). SQL{FETCH LAST C1 INTO :NAME}. DISPLAY NAME SQLERRD(2).";
    let expected = "+0000000000+0000000003
C    +0000000003
";
    check(&toml, &with("INSENSITIVE", after), expected);
    check(&toml, &with("SENSITIVE STATIC", after), expected);
    // Beyond the last row, and on it without another FETCH after it.
    check(&toml, &with("INSENSITIVE", "SQL{FETCH ABSOLUTE 9 C1 INTO :NAME}. DISPLAY SQLCODE SQLERRD(2)."), "+0000000100+0000000003
");
    let unclear = "the program looks at SQLERRD(1) or SQLERRD(2), and whether Db2 tells the rows of the cursor C1 in SQLERRD(1) and SQLERRD(2)";
    fails(&toml, &with("INSENSITIVE", "SQL{FETCH ABSOLUTE 2 C1 INTO :NAME}. SQL{FETCH NEXT C1 INTO :NAME}. DISPLAY SQLERRD(2)."),
        &format!("{unclear} when a FETCH other than LAST ends on the last row is not clear: FETCH NEXT C1 INTO :NAME"));
    fails(&toml, &with("", "SQL{FETCH AFTER C1}. DISPLAY SQLERRD(2)."), &format!("{unclear} is not known, as it is neither INSENSITIVE nor SENSITIVE STATIC: FETCH AFTER C1{}", unspecified_text("USQ029", None)));
    let first = "the program looks at SQLERRD(1), and whether it has the rows of the result table or the high-order part of their number is not clear: FETCH AFTER C1";
    fails(&toml, &with("INSENSITIVE", "SQL{FETCH AFTER C1}. DISPLAY SQLERRD(1)."), first);
    // Not for SENSITIVE DYNAMIC, and it does not matter if the program only looks at SQLERRD(3).
    check(&toml, &with("SENSITIVE DYNAMIC", "MOVE 7 TO SQLERRD(2). SQL{FETCH AFTER C1}. DISPLAY SQLERRD(2)."), "+0000000007
");
    check(&toml, &with("", "SQL{FETCH AFTER C1}. MOVE SQLERRD(3) TO N. DISPLAY 'X'."), "X
");
}

/// FETCH of several rows, as Db2 has it.
#[test]
fn rowsets() {
    let toml = answer("SELECT A, B FROM CUST", "rows = [['A', 1], ['B', { null = true }], ['C', 3], ['D', 4], ['E', 5]]");
    let declare = "SQL{DECLARE C1 SCROLL CURSOR WITH ROWSET POSITIONING FOR SELECT A, B FROM CUST}. SQL{OPEN C1}.";
    let into = "INTO :NAMES, :NUMS:NUM-INDS";
    let show = "DISPLAY NAMES(1)(1:1) NAMES(2)(1:1) NAMES(3)(1:1) SQLCODE SQLERRD(3) SQLSTATE.";
    let with = |fetches: &[&str]| {
        let all: String = fetches.iter().map(|f| format!(" MOVE ALL '-' TO HOSTS(1:9). SQL{{FETCH {f} {into}}}. {show}")).collect();
        format!("{declare}{all}")
    };
    let shown = |rows: &str, code: i32, count: usize, state: &str| format!("{rows}+{code:010}+{count:010}{state}\n");
    let checked = |all: &[(&str, &str, i32, usize, &str)]| {
        let expected: String = all.iter().map(|&(_, rows, code, count, state)| shown(rows, code, count, state)).collect();
        check(&toml, &with(&all.iter().map(|a| a.0).collect::<Vec<_>>()), &expected);
    };
    checked(&[
        ("NEXT ROWSET FROM C1 FOR 3 ROWS", "ABC", 0, 3, "00000"),
        ("NEXT ROWSET FROM C1", "DE-", 100, 2, "02000"),
        ("NEXT ROWSET FROM C1", "---", 100, 0, "02000"),
        ("FIRST ROWSET FROM C1 FOR 2 ROWS", "AB-", 0, 2, "00000"),
        ("ROWSET STARTING AT RELATIVE 1 FROM C1", "BC-", 0, 2, "00000"),
        ("PRIOR ROWSET FROM C1", "A--", 20237, 1, "02504"),
        ("LAST ROWSET FROM C1 FOR 3 ROWS", "CDE", 0, 3, "00000"),
        ("PRIOR ROWSET FROM C1 FOR 2 ROWS", "AB-", 0, 2, "00000"),
        ("CURRENT ROWSET FROM C1 FOR 3 ROWS", "ABC", 0, 3, "00000"),
        ("ROWSET STARTING AT ABSOLUTE -2 FROM C1", "DE-", 100, 2, "02000"),
        ("ROWSET STARTING AT RELATIVE -9 FROM C1", "---", 100, 0, "02000"),
    ]);
    // Without a number it is that of the last one, or one.
    checked(&[("NEXT ROWSET FROM C1", "A--", 0, 1, "00000"), ("ROWSET STARTING AT ABSOLUTE 2 FROM C1", "B--", 0, 1, "00000")]);
    let one = format!("{declare} SQL{{FETCH NEXT ROWSET FROM C1 FOR 2 ROWS {into}}}. DISPLAY NUMS(1) NUM-INDS(1) NUM-INDS(2).
        MOVE 1 TO N. SQL{{FETCH NEXT ROWSET FROM C1 FOR :N ROWS {into}}}. DISPLAY NUMS(1).");
    let d = check(&toml, &one, "+0001+0000-0001\n+0003\n");
    assert_eq!(d.statements()[2].values, [(":N".to_string(), Some("1".to_string()))]);
    // Its own answer is put into the tables as well.
    let own = format!("{toml}{}", answer("FETCH NEXT ROWSET ...", "rows = [['X', 1], ['Y', 2]]"));
    check(&own, &with(&["NEXT ROWSET FROM C1 FOR 3 ROWS"]), &shown("XY-", 100, 2, "02000"));

    let fetch = "FETCH NEXT ROWSET FROM C1 FOR 4 ROWS INTO :NAMES, :NUMS:NUM-INDS";
    fails(&toml, &with(&["NEXT ROWSET FROM C1 FOR 4 ROWS"]), &format!("there are 4 rows, but a table only has 3: {fetch}"));
    fails(&toml, &with(&["NEXT ROWSET FROM C1 FOR 0 ROWS"]), &format!("the number of rows is 0, and has to be from 1 to 32767: {}", fetch.replace('4', "0")));
    let start = "FETCH ROWSET STARTING AT ABSOLUTE 0 FROM C1 INTO :NAMES, :NUMS:NUM-INDS";
    fails(&toml, &with(&["ROWSET STARTING AT ABSOLUTE 0 FROM C1"]), &format!("not supported: a rowset cannot start at row 0: {start}"));
    refused(&format!("{declare} SQL{{FETCH NEXT ROWSET FROM C1 INTO :NAME, :N}}."), "as a rowset needs tables");
    refused(&format!("{declare} SQL{{FETCH C1 FOR 2 ROWS INTO :NAMES, :NUMS}}."), "as FOR n ROWS needs ROWSET");
    refused(&format!("{declare} SQL{{FETCH PRIOR C1 INTO :NAMES, :NUMS}}."), "as without ROWSET only the next rows can be put into tables");
    refused(&declare.replace("SQL{OPEN C1}", "SQL{FETCH NEXT ROWSET FROM C1 INTO :NAMES, :NUMS}").replace("WITH ROWSET POSITIONING", ""),
        "as the cursor C1 is not declared WITH ROWSET POSITIONING");
}

/// Tables as Oracle and HiRDB use them.
#[test]
fn tables() {
    let toml = answer("SELECT A, B FROM CUST", "rows = [['A', 1], ['B', 2], ['C', 3], ['D', 4], ['E', 5]]");
    let declare = "SQL{DECLARE C1 CURSOR FOR SELECT A, B FROM CUST}. SQL{OPEN C1}.";
    // SQLERRD(3) goes on with each FETCH.
    let round = "PERFORM 3 TIMES SQL{FETCH C1 INTO :NAMES, :NUMS} DISPLAY NAMES(1) NAMES(2) NAMES(3) SQLCODE SQLERRD(3) END-PERFORM.";
    check(&toml, &format!("{declare} {round}"), "A  B  C  +0000000000+0000000003\nD  E  C  +0000000100+0000000005\nD  E  C  +0000000100+0000000005\n");
    let limited = "MOVE 1 TO N. SQL{FOR :N FETCH C1 INTO :NAMES, :NUMS}. SQL{FETCH C1 INTO :NAME, :I}. DISPLAY NAMES(1) NAME I.";
    check(&toml, &format!("{declare} {limited}"), "A  B    +0002\n");
    // The shortest table counts.
    check(&toml, &format!("{declare} SQL{{FETCH C1 INTO :FEW, :NUMS}}. DISPLAY FEW(2) SQLERRD(3)."), "B+0000000002\n");
    // A table of groups, with indicators, and one in a group.
    let groups = toml.replace("['A', 1], ['B', 2]", "[1, 'ab'], [2, { null = true }]");
    let fetch = format!("{declare} SQL{{FETCH C1 INTO :G:GI}}. DISPLAY G-N(1) G-L(1) G-T(1) GI-V(1) G-N(2) GI-V(2).");
    check(&groups.replace("['C', 3], ['D', 4], ['E', 5]", ""), &fetch, "1+0002ab +00002-0001\n");
    check(&answer("SELECT ...", "rows = [['x'], ['y']]"), "SQL{SELECT A INTO :TAB FROM T}. DISPLAY T(1) T(2) SQLCODE.", "xy+0000000000\n");
    let select = "SQL{SELECT A, B INTO :NAMES, :NUMS FROM T}. DISPLAY NAMES(1) SQLCODE SQLERRD(3).";
    fails(&answer("SELECT ...", "rows = [['x', 1]]"), select, "the answer in line 2 of the description of the input needs `sqlcode`, as there are less rows than in the tables");
    check(&answer("SELECT ...", "rows = [['x', 1]]\nsqlcode = 100"), select, "x  +0000000100+0000000001\n");
    fails(&answer("SELECT ...", "rows = [['x', 1], ['x', 1], ['x', 1], ['x', 1]]"), select,
        "the answer in line 2 of the description of the input has 4 rows, but this statement gets 3: SELECT A, B INTO :NAMES, :NUMS FROM T");

    refused(&format!("{declare} SQL{{FETCH C1 INTO :NAMES, :N}}."), "as only some of its host variables are tables");
    refused(&format!("{declare} MOVE 2 TO N. SQL{{FOR :N FETCH C1 INTO :NAME, :I}}."), "as it has no tables");
    refused("SQL{SELECT A INTO :VS FROM T}.", "not supported: :VS, as it is a table of variable length");
    refused("SQL{SELECT A INTO :NAMES:INDS FROM T}.", ":INDS must be a table of indicators which is as long as :NAMES");
    refused("SQL{SELECT A INTO :NAMES FROM T WHERE B = :NUMS}.", "as it has tables");
    refused("SQL{DECLARE C2 CURSOR FOR SELECT A FROM T WHERE B = :NUMS}.", "not supported: the cursor C2, as it has tables");
    refused("SQL{CALL P1 (:NAMES)}.", "as it has tables");
}

#[test]
fn changing_several_rows() {
    let other = "other-sql = { sqlcode = 0, row-count = 1 }\n";
    let fill = "MOVE 'A' TO NAMES(1) MOVE 'B' TO NAMES(2) MOVE 'C' TO NAMES(3) MOVE 7 TO NUMS(1) NUMS(2) NUMS(3) MOVE -1 TO NUM-INDS(2) MOVE 2 TO N. ";
    let show = " DISPLAY SQLCODE SQLERRD(3).";
    let d = check(other, &format!("{fill} SQL{{INSERT INTO T1 (A, B) VALUES (:NAMES, :NUMS:NUM-INDS) FOR :N ROWS ATOMIC}}. {show}"), "+0000000000+0000000002\n");
    let values: Vec<_> = d.statements()[0].values.iter().map(|(n, v)| (n.as_str(), v.as_deref())).collect();
    assert_eq!(values, [(":NAMES(1)", Some("A")), (":NAMES(2)", Some("B")), (":NUMS(1)", Some("7")), (":NUMS(2)", None), (":N", Some("2"))]);
    // With Db2 single values are for each of the rows.
    check(other, &format!("{fill} SQL{{INSERT INTO T1 (A, B) VALUES (:NAMES, :I) FOR 3 ROWS}}. {show}"), "+0000000000+0000000003\n");
    let failed = answer("INSERT INTO T1 ...", "sqlcode = -253\nrow-count = 1");
    check(&failed, &format!("{fill} SQL{{INSERT INTO T1 (A) VALUES (:NAMES) FOR 3 ROWS NOT ATOMIC CONTINUE ON SQLEXCEPTION}}. {show}"), "-0000000253+0000000001\n");
    // As Oracle and HiRDB have it; the statement is found without its start.
    check(other, &format!("{fill} SQL{{INSERT INTO T1 (A, B) VALUES (:NAMES, :NUMS)}}. {show}"), "+0000000000+0000000003\n");
    let update = answer("UPDATE T1 SET B = :NUMS WHERE A = :NAMES", "sqlcode = 0\nrow-count = 9");
    check(&update, &format!("{fill} SQL{{FOR :N UPDATE T1 SET B = :NUMS WHERE A = :NAMES}}. {show}"), "+0000000000+0000000009\n");
    for (how, end) in [("", "BY :N ROWS"), ("", "FOR 2 ROWS"), ("FOR :N", "")] {
        let execute = format!("{fill} SQL{{PREPARE S1 FROM 'INSERT INTO T1 VALUES (?)'}}. SQL{{{how} EXECUTE S1 USING :NAMES {end}}}. {show}");
        check(other, &execute, "+0000000000+0000000002\n");
    }
    fails(other, &format!("MOVE 4 TO N. SQL{{FOR :N DELETE FROM T1 WHERE A = :NAMES}}."),
        "there are 4 rows, but a table only has 3: FOR :N DELETE FROM T1 WHERE A = :NAMES");
    refused("SQL{INSERT INTO T1 (A, B) VALUES (:NAMES, :N)}.", "as only some of its host variables are tables");
    refused("SQL{FOR :N DELETE FROM T1 WHERE A = :NAME}.", "as it has no tables");
}

/// Pro*COBOL: "Mixing simple host variables with host tables in the VALUES clause of an INSERT
/// ... causes only the first element of any host table to be processed because simple host
/// variables are treated as host tables of dimension one ... You receive a warning when this
/// occurs" (G 7-10).
#[test]
fn tables_and_scalars_in_values_of_pro_cobol() {
    let fill = "MOVE 'AA' TO NAMES(1). MOVE 'BB' TO NAMES(2). MOVE 7 TO N.";
    let insert = "INSERT INTO T1 (A, B) VALUES (:NAMES, :N)";
    let (out, result, d) = outcome_for("other-sql = { sqlcode = 0 }", &source(&format!("{fill} SQL{{{insert}}}. DISPLAY SQLCODE.")), true);
    assert_eq!((out.as_str(), result), ("+0000000000\n", Ok(0)));
    let pair = |a: &str, b: &str| (a.to_string(), Some(b.to_string()));
    // An element of a host table goes with its trailing blanks, as a scalar does (PICX=CHARF, 14-25; T0352).
    assert_eq!(d.statements()[0].values, [pair(":NAMES(1)", "AA "), pair(":N", "7")]);
    // FOR cannot go beyond the one element.
    let more = format!("{fill} MOVE 2 TO I. SQL{{FOR :I {insert}}}.");
    assert_eq!(outcome_for("other-sql = { sqlcode = 0 }", &source(&more), true).1.unwrap_err(), format!("there are 2 rows, but a table only has 1: FOR :I {insert}"));

    // The warning, which is not given where all are tables or all are scalars.
    let remarks = |statement: &str| {
        let text = source(&format!("SQL{{{statement}}}."));
        let results = CobolParser::new(ParserConfig { format: SourceFormat::FREE, ..Default::default() }).unwrap().parse_string(&text);
        let options = cobaltite_semantics::Options { pro_cobol: true, ..Default::default() };
        let model = cobaltite_semantics::analyze(&results.tree.unwrap(), options);
        let found: Vec<_> = model.programs[0].issues.iter().filter(|i| i.text.contains("7-10")).map(|i| (i.certainty, i.text.clone(), i.id)).collect();
        found
    };
    let warning = "only the first element of the host tables in VALUES is used, as the host variables which are not tables count as tables of one element (Pro*COBOL Programmer's Guide 10.2, 7-10)";
    assert_eq!(remarks(insert), [(cobaltite_semantics::Certainty::Remark, warning.to_string(), "lint.sql.values-first-element")]);
    assert_eq!(remarks("INSERT INTO T1 (A, B) VALUES (:NAMES, :NUMS:NUM-INDS)"), []);
    assert_eq!(remarks("INSERT INTO T1 (A, B) VALUES (:NAME, :N)"), []);
    assert_eq!(remarks("INSERT INTO T1 (A, B) VALUES (:G, :N)"), [(cobaltite_semantics::Certainty::Remark, warning.to_string(), "lint.sql.values-first-element")]);
}

/// `q'...'` and `nq'...'` in EXEC SQL are refused for Pro*COBOL, whatever its release: no guide of
/// Pro*COBOL (1.8, 8.0.5 to 26, with their release notes and Getting Started) nor the Pro*C/C++
/// Programmer's Guide 19 says how the precompiler reads them, while PL/SQL has them from 10.1 (2-6 of
/// the PL/SQL User's Guide and Reference 10.1). The tokens are those of COBOL, which split such a literal
/// at each quote in it; only Q or NQ right before a string is looked at, so other SQL and other
/// dialects of embedded SQL are as before.
#[test]
fn q_quotes_of_pro_cobol() {
    let why = "not supported: q'...' and nq'...' in EXEC SQL. No guide says how the precompiler reads them: \
               they are not in the Programmer's Guides of Pro*COBOL 1.8 and 8.0.5 to 26";
    let none: &[String] = &[];
    let release = |r: u16| Some(OracleOptions::of(&[none]).and_then(|o| o.for_release(&[none], r)).unwrap());
    for sql in ["SELECT A INTO :NAME FROM T WHERE B = q'[x]'", "SELECT A INTO :NAME FROM T WHERE B = NQ'<it''s>'", "INSERT INTO T VALUES (Q'!a!')"] {
        let text = source(&format!("SQL{{{sql}}}."));
        for oracle in [Some(OracleOptions::default()), release(1010), release(2600)] {
            let errors = lowered_with(&text, oracle).map(|p| p[0].to_string()).unwrap_err();
            assert!(errors.iter().any(|e| e.starts_with(why) && e.ends_with("(2-6 of the PL/SQL User's Guide and Reference 10.1).")), "{sql}: {errors:?}");
        }
        // Not for the SQL of other precompilers.
        assert!(lowered(&text).is_ok(), "{sql}");
    }
    // Q apart from the string is a name.
    for sql in ["SELECT Q || 'x' INTO :NAME FROM T", "SELECT A INTO :NAME FROM T WHERE B = 'q'", "SELECT A INTO :NAME FROM T Q WHERE Q.B = 'x'"] {
        assert!(lowered_with(&source(&format!("SQL{{{sql}}}.")), Some(OracleOptions::default())).is_ok(), "{sql}");
    }
    // In the data division too, also in a Declare Section: the tokens split the literal there as well.
    let table = "EXEC SQL DECLARE T TABLE (B VARCHAR2(5) DEFAULT q'[x]') END-EXEC.";
    let section = format!("EXEC SQL BEGIN DECLARE SECTION END-EXEC.\n01 H PIC X(5).\n{table}\nEXEC SQL END DECLARE SECTION END-EXEC.");
    for data in [table.to_string(), section] {
        let text = format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{SQLCA}\n{DATA}\n{data}\nPROCEDURE DIVISION.\nSTOP RUN.\n");
        let errors = lowered_with(&text, Some(OracleOptions::default())).map(|p| p[0].to_string()).unwrap_err();
        assert!(errors.iter().any(|e| e.starts_with(why)), "{data}: {errors:?}");
    }
}

#[test]
fn answers_by_values() {
    let one = |with: &str, name: &str| answer("SELECT NAME INTO ... WHERE N = :N", &format!("with = {{ {with} }}\nrepeat = true\nrows = [['{name}']]"));
    let toml = format!("{}{}{}", one("N = 2", "two"), one("\":n\" = 1.0", "one"), one("N = { null = true }", "none"));
    let get = |n: i32| format!("MOVE {n} TO N. SQL{{SELECT NAME INTO :NAME FROM T WHERE N = :N}}. DISPLAY NAME.");
    check(&toml, &format!("{} {} {}", get(1), get(2), get(1)), "one  \ntwo  \none  \n");
    let is_null = answer("SELECT NAME INTO ...", "with = { N = { null = true } }
rows = [['none']]");
    check(&is_null, "MOVE -1 TO I. SQL{SELECT NAME INTO :NAME FROM T WHERE N = :N:I}. DISPLAY NAME.", "none 
");
    let select = "SELECT NAME INTO :NAME FROM T WHERE N = :N";
    fails(&toml, &get(3), &format!("the description of the input has no answer with :N = 3 for {select}"));
    let wrong = one("M = 1", "x");
    fails(&wrong, &get(3), &format!("the answer in line 2 of the description of the input has M in `with`, which this does not use: {select}"));
    // Those in the query of a cursor, and one in a table.
    let open = format!("{}{}", answer("SELECT ...", "with = { NAME = 'A' }
rows = [['a']]"), answer("SELECT ...", "with = { NAME = 'B' }
rows = [['b']]"));
    let cursor = "SQL{DECLARE C1 CURSOR FOR SELECT X FROM T WHERE Y = :NAME}. MOVE 'B' TO NAME. SQL{OPEN C1}. SQL{FETCH C1 INTO :NAME}. DISPLAY NAME.";
    check(&open, cursor, "b    
");
    // USING of OPEN gives the values of those of the query, as in DECLARE CURSOR in the SQL
    // Reference of Db2 for z/OS.
    let using = "SQL{DECLARE C1 CURSOR FOR SELECT X FROM T WHERE Y = :NAME}. MOVE 'B' TO NAME. MOVE 'A' TO Q. SQL{OPEN C1 USING :Q}. SQL{FETCH C1 INTO :NAME}. DISPLAY NAME.";
    check(&open, using, "a    
");
    refused("SQL{DECLARE C1 CURSOR FOR SELECT X FROM T WHERE Y = :NAME}. SQL{OPEN C1 USING :Q, :NAME}.", "as USING has 2 host variables, but the query of C1 has 1");
    let insert = answer("INSERT ...", "with = { 'NAMES(2)' = 'B' }
sqlcode = -1");
    check(&insert, "MOVE 'B' TO NAMES(2). SQL{INSERT INTO T VALUES (:NAMES)}. DISPLAY SQLCODE.", "-0000000001
");
}

#[test]
fn describing() {
    let columns = "columns = [{ name = 'NAME', type = 448, length = 20000, ccsid = 37 }, { name = 'PRICE', type = 485, length = [7, 2] }]";
    let toml = format!("other-sql = {{ sqlcode = 0 }}
{}{}", answer("SELECT NAME, PRICE FROM CUST", &format!("{columns}
repeat = true")), answer("SELECT NAME, PRICE FROM CUST", "rows = [['A', 1]]"));
    let prepare = "SQL{DECLARE C1 CURSOR FOR S1}. SQL{PREPARE S1 FROM 'SELECT NAME, PRICE FROM CUST'}.";
    let show = "DISPLAY SQLDAID SQLDABC SQLN SQLD.";
    let all = format!("{prepare} MOVE 1 TO SQLN. SQL{{DESCRIBE S1 INTO :SQLDA}}. {show} MOVE SQLD TO SQLN. SQL{{DESCRIBE OUTPUT S1 INTO SQLDA USING NAMES}}. {show}
        DISPLAY SQLTYPE(1) SQLNAMEC(1)(1:SQLNAMEL(1)) SQLTYPE(2) SQLLEN(2) SQLNAMEC(2)(1:5). IF SQLLEN(1) = 20000 DISPLAY 'LONG'.
        SQL{{OPEN C1}}. SQL{{FETCH C1 INTO :NAME, :PRICE}}. DISPLAY NAME.");
    check(&toml, &all, "SQLDA   +000000060+0001+0002
SQLDA   +000000104+0002+0002
+0448NAME+0485+1794PRICE
LONG
A    
");
    let into = "MOVE 5 TO SQLN. SQL{PREPARE S1 INTO SQLDA FROM 'SELECT NAME, PRICE FROM CUST'}. DISPLAY SQLD SQLNAMEC(2)(1:5).";
    check(&toml, into, "+0002PRICE
");
    // SQLDATA gets X'0000' and the CCSID of a string column, and is left alone for others. See
    // "SQLDATA field of the SQLDA" in the SQL Reference of Db2 for z/OS.
    let codes = "MOVE 2 TO SQLN. SET SQLDATA(2) TO ADDRESS OF NAME. SQL{PREPARE S1 INTO SQLDA FROM 'SELECT NAME, PRICE FROM CUST'}.
        MOVE SQLVAR(1) TO SV. DISPLAY SV-DATA. IF SQLDATA(2) = ADDRESS OF NAME DISPLAY 'KEPT'.";
    check(&toml, codes, "+000000037
KEPT
");
    let bits = format!("other-sql = {{ sqlcode = 0 }}
{}", answer("SELECT B FROM T", "columns = [{ name = 'B', type = 453, length = 4, ccsid = 65535 }]"));
    check(&bits, "MOVE 1 TO SQLN. SQL{PREPARE S1 INTO SQLDA FROM 'SELECT B FROM T'}. MOVE SQLVAR(1) TO SV. DISPLAY SV-TYPE SV-DATA.", "+0453+000065535
");
    // A statement which is not a query has no columns.
    let none = format!("other-sql = {{ sqlcode = 0 }}
{}", answer("DELETE FROM T", "columns = []"));
    check(&none, "MOVE 5 TO SQLN. SQL{PREPARE S1 FROM 'DELETE FROM T'}. SQL{DESCRIBE S1 INTO SQLDA}. DISPLAY SQLD.", "+0000
");
    let describe = "SQL{PREPARE S1 FROM 'DELETE FROM T'}. SQL{DESCRIBE S1 INTO SQLDA}. DISPLAY SQLCODE.";
    fails("other-sql = { sqlcode = 0 }", describe, "the description of the input has no answer for DESCRIBE S1 INTO SQLDA, which is DELETE FROM T");
    check(&format!("other-sql = {{ sqlcode = 0 }}
{}", answer("DESCRIBE S1 ...", "sqlcode = -514")), describe, "-0000000514
");
    refused("SQL{DESCRIBE S1 INTO SQLDB}.", "SQLDB is not defined");
    refused("SQL{DESCRIBE S1 INTO :HOSTS}.", "not supported: HOSTS, as it has no SQL");
    refused("SQL{DESCRIBE INPUT S1 INTO SQLDA}.", "not supported: DESCRIBE INPUT S1 INTO SQLDA");
    refused("SQL{DESCRIBE S1 INTO SQLDA USING LABELS}.", "not supported: INTO SQLDA USING LABELS");
}

/// An SQLDA of OpenESQL declared with COMP-5 (HRDBRHESQL18 of Visual COBOL 11.0 gives it so, and
/// says COMP-5 equals BINARY there): SQLLEN of a DECIMAL holds the precision in its first byte and
/// the scale in its second, so DESCRIBE writes the two bytes and USING DESCRIPTOR reads them, whatever
/// the byte order of the field. Read as a COMP-5 number, little-endian, the bytes 7 and 2 are 519.
#[test]
fn describe_with_a_comp5_sqlda_hrdbrhesql18() {
    let comp5 = |procedure: &str| source(procedure).replace(SQLCA, OPEN_ESQL_SQLCA).replace(" BINARY.", " COMP-5.");
    let columns = "columns = [{ name = 'NAME', type = 452, length = 5, ccsid = 37 }, { name = 'PRICE', type = 485, length = [7, 2] }]";
    let toml = format!(
        "other-sql = {{ sqlcode = 0 }}\n{}{}",
        answer("SELECT NAME, PRICE FROM CUST", &format!("{columns}\nrepeat = true")),
        answer("SELECT NAME, PRICE FROM CUST", "rows = [['A', 12.34]]")
    );
    // DESCRIBE, then FETCH USING DESCRIPTOR with what it wrote.
    let described = "SQL{DECLARE C1 CURSOR FOR S1}. SQL{PREPARE S1 FROM 'SELECT NAME, PRICE FROM CUST'}. MOVE 2 TO SQLN.
        SQL{DESCRIBE S1 INTO :SQLDA}. DISPLAY SQLD ' ' SQLTYPE(2) ' ' SQLLEN(2).
        SET SQLDATA(1) TO ADDRESS OF NAME. SET SQLDATA(2) TO ADDRESS OF PRICE. SET SQLIND(2) TO ADDRESS OF I.
        SQL{OPEN C1}. SQL{FETCH C1 USING DESCRIPTOR :SQLDA}. DISPLAY SQLCODE ' ' NAME ' ' PRICE ' ' I.";
    // With the rules of Micro Focus COMP-5 is little-endian, so the bytes 7 and 2 read as 519; with
    // the default rules here it is big-endian, 1794. Either way the row goes where SQLDATA says.
    let (out, result, _) = open_esql(|| with_micro_focus(&|| outcome(&toml, &comp5(described))));
    assert_eq!((out.as_str(), result), ("+00002 +00485 +00519\n+0000000000 A     +00012.34 +0000\n", Ok(0)));
    let (out, result, _) = open_esql(|| outcome(&toml, &comp5(described)));
    assert_eq!((out.as_str(), result), ("+00002 +00485 +01794\n+0000000000 A     +00012.34 +0000\n", Ok(0)));
    // A program which sets the bytes itself: precision 7 in the first byte, scale 2 in the second.
    let set = "MOVE 1 TO SQLN SQLD. MOVE 484 TO SQLTYPE(1) COMPUTE SQLLEN(1) = 2 * 256 + 7 SET SQLDATA(1) TO ADDRESS OF PRICE.
        SQL{PREPARE S1 FROM 'INSERT INTO T VALUES (?)'}. MOVE 1.5 TO PRICE. SQL{EXECUTE S1 USING DESCRIPTOR :SQLDA}. DISPLAY SQLCODE.";
    let (out, result, d) = open_esql(|| with_micro_focus(&|| outcome("other-sql = { sqlcode = 0 }", &comp5(set))));
    assert_eq!((out.as_str(), result), ("+0000000000\n", Ok(0)));
    assert_eq!(d.statements()[1].values, [("SQLVAR(1)".to_string(), Some("1.50".to_string()))]);
}

/// DESCRIBE SELECT LIST FOR of OpenESQL is DESCRIBE: "If neither SELECT LIST FOR or BIND VARIABLES
/// FOR is specified, SELECT LIST FOR is used by default" (DESCRIBE, HRDBRHESQL0C of Visual COBOL
/// 11.0). BIND VARIABLES FOR describes the input parameters instead, which the answers of a
/// description of the input, which describe columns, cannot give: refused there before the SQLDA
/// is touched; it runs through ODBC (`describe_bind_variables_through_odbc_hrdbrhesql0c`).
#[test]
fn describe_select_list_and_bind_variables_hrdbrhesql0c() {
    let columns = "columns = [{ name = 'NAME', type = 452, length = 5, ccsid = 37 }, { name = 'PRICE', type = 485, length = [7, 2] }]";
    let toml = format!("other-sql = {{ sqlcode = 0 }}\n{}", answer("SELECT NAME, PRICE FROM CUST", &format!("{columns}\nrepeat = true")));
    let run = |procedure: &str| {
        let (out, result, _) = open_esql(|| outcome(&toml, &source(procedure).replace(SQLCA, OPEN_ESQL_SQLCA)));
        (out, result)
    };
    let prepare = "SQL{PREPARE S1 FROM 'SELECT NAME, PRICE FROM CUST'}. MOVE 2 TO SQLN.";
    let show = "DISPLAY SQLD ' ' SQLTYPE(2) ' ' SQLNAMEC(2)(1:5).";
    let plain = run(&format!("{prepare} SQL{{DESCRIBE S1 INTO :SQLDA}}. {show}"));
    assert_eq!(plain, ("+0002 +0485 PRICE\n".to_string(), Ok(0)));
    assert_eq!(run(&format!("{prepare} SQL{{DESCRIBE SELECT LIST FOR S1 INTO :SQLDA}}. {show}")), plain);
    let (out, result) = run(&format!("{prepare} SQL{{DESCRIBE BIND VARIABLES FOR S1 INTO :SQLDA}}. {show}"));
    assert_eq!(out, "");
    let failed = result.unwrap_err();
    assert!(failed.contains("not supported without a database through ODBC: DESCRIBE BIND VARIABLES FOR, as it describes the input parameters (HRDBRHESQL0C)"), "{failed}");
}

/// The host variables are where SQLDATA and SQLIND say, as in "Field descriptions of an
/// occurrence of a base SQLVAR" of the SQL Reference of Db2 for z/OS.
#[test]
fn descriptors() {
    let set = "MOVE 4 TO SQLN SQLD.
        MOVE 452 TO SQLTYPE(1) MOVE 5 TO SQLLEN(1) SET SQLDATA(1) TO ADDRESS OF NAME.
        MOVE 501 TO SQLTYPE(2) MOVE 2 TO SQLLEN(2) SET SQLDATA(2) TO ADDRESS OF N SET SQLIND(2) TO ADDRESS OF I.
        MOVE 484 TO SQLTYPE(3) COMPUTE SQLLEN(3) = 7 * 256 + 2 SET SQLDATA(3) TO ADDRESS OF PRICE.
        MOVE 448 TO SQLTYPE(4) MOVE 20 TO SQLLEN(4) SET SQLDATA(4) TO ADDRESS OF V.";
    let prepare = "SQL{PREPARE S1 FROM 'INSERT INTO T VALUES (?, ?, ?, ?)'}.";
    let execute = format!("{set} {prepare} MOVE 'ABC' TO NAME MOVE 7 TO N MOVE -1 TO I MOVE 1.5 TO PRICE MOVE 2 TO V-L MOVE 'xyz' TO V-T.
        SQL{{EXECUTE S1 USING DESCRIPTOR :SQLDA}}. DISPLAY SQLCODE.");
    let d = check("other-sql = { sqlcode = 0 }", &execute, "+0000000000\n");
    let values = |v: &[(&str, Option<&str>)]| v.iter().map(|(n, v)| (n.to_string(), v.map(str::to_string))).collect::<Vec<_>>();
    assert_eq!(d.statements()[1].values, values(&[("SQLVAR(1)", Some("ABC")), ("SQLVAR(2)", None), ("SQLVAR(3)", Some("1.50")), ("SQLVAR(4)", Some("xy"))]));
    // FETCH puts the row there.
    let toml = answer("SELECT ...", "rows = [['XY', 7, -3.25, 'a b'], ['Z', { null = true }, 0, 'b']]");
    let fetch = format!("{set} SQL{{DECLARE C2 CURSOR FOR SELECT A, B, C, D FROM T}}. SQL{{OPEN C2}}.
        PERFORM 2 TIMES SQL{{FETCH C2 USING DESCRIPTOR :SQLDA}} DISPLAY NAME '|' N '|' I '|' PRICE '|' V-L '|' V-T(1:V-L) END-PERFORM.
        SQL{{FETCH C2 INTO DESCRIPTOR SQLDA}}. DISPLAY SQLCODE.");
    check(&toml, &fetch, "XY   |+0007|+0000|-00003.25|+0003|a b\nZ    |+0007|-0001|+00000.00|+0001|b\n+0000000100\n");
    // What is wrong in it is found out when it is used.
    let open = |change: &str| format!("{set} {change} SQL{{DECLARE C2 CURSOR FOR S1}}. {prepare} SQL{{OPEN C2 USING DESCRIPTOR :SQLDA}}.");
    let toml = format!("other-sql = {{ sqlcode = 0 }}
{}", answer("INSERT ...", "rows = []"));
    fails(&toml, &open("SET SQLDATA(3) TO NULL."), "SQLVAR(3) is used, but it has no address");
    fails(&toml, &open("MOVE 5 TO SQLD."), "SQLD is 5, but it has to be from 0 to SQLN, which is 4");
    fails(&toml, &open("MOVE 392 TO SQLTYPE(1)."), "not supported: SQLTYPE 392 in SQLVAR(1)");
    fails(&toml, &open("MOVE 30 TO SQLLEN(1)."), "SQLVAR(1) has 30 bytes, but there are only 5 from its address on");
    fails(&toml, &open("MOVE 300 TO SQLLEN(4)."), "SQLLEN of SQLVAR(4) is 300");
    refused("SQL{DECLARE C1 CURSOR FOR SELECT A FROM T}. SQL{FETCH C1 FOR 2 ROWS USING DESCRIPTOR :SQLDA}.", "FOR n ROWS needs ROWSET");
    // COMP-2 is 480, and a VARCHAR of more than 255 bytes 456, by "Equivalent SQL and COBOL
    // data types" in the Application Programming and SQL Guide of Db2 for z/OS.
    let types = "MOVE 2 TO SQLN SQLD. MOVE 480 TO SQLTYPE(1) MOVE 8 TO SQLLEN(1) SET SQLDATA(1) TO ADDRESS OF F2.
        MOVE 456 TO SQLTYPE(2) MOVE 300 TO SQLLEN(2) SET SQLDATA(2) TO ADDRESS OF LV.
        SQL{DECLARE C2 CURSOR FOR SELECT A, B FROM T}. SQL{OPEN C2}. SQL{FETCH C2 INTO DESCRIPTOR :SQLDA}.
        COMPUTE N = F2 * 2. DISPLAY N '|' LV-L '|' LV-T(1:LV-L).";
    check(&answer("SELECT ...", "rows = [[2.5, 'long']]"), types, "+0005|+0004|long\n");
    fails(&answer("SELECT ...", "rows = []"), &types.replace("MOVE 8 TO SQLLEN(1)", "MOVE 6 TO SQLLEN(1)"), "SQLLEN of SQLVAR(1) is 6");
}

/// Host-variable arrays in an SQLDA: its SQLNAME has 8 bytes, X'0000', the flag X'0001' and the
/// number of elements, by "Field descriptions of an occurrence of a base SQLVAR" in the SQL
/// Reference of Db2 for z/OS, and SQLDATA and SQLIND are where the first ones are (FETCH,
/// EXECUTE).
#[test]
fn descriptors_with_arrays() {
    let set = |sqld: u32| format!("MOVE 3 TO SQLN. MOVE {sqld} TO SQLD.
        MOVE 452 TO SQLTYPE(1) MOVE 3 TO SQLLEN(1) SET SQLDATA(1) TO ADDRESS OF NAMES(1).
        MOVE 501 TO SQLTYPE(2) MOVE 2 TO SQLLEN(2) SET SQLDATA(2) TO ADDRESS OF NUMS(1) SET SQLIND(2) TO ADDRESS OF NUM-INDS(1).
        MOVE 8 TO SQLNAMEL(1) SQLNAMEL(2) SQLNAMEL(3). MOVE X'0000000000010003' TO SQLNAMEC(1) SQLNAMEC(2).
        MOVE X'0000000000020000' TO SQLNAMEC(3).");
    let declare = "SQL{DECLARE C3 CURSOR WITH ROWSET POSITIONING FOR SELECT A, B FROM T}. SQL{OPEN C3}.";
    let show = "DISPLAY NAMES(1) NAMES(2) NAMES(3) '|' NUMS(1) NUM-INDS(2) NUMS(3) '|' SQLERRD(3).";
    let toml = answer("SELECT ...", "rows = [['a', 1], ['b', { null = true }], ['c', 3]]");
    let fetch = |rest: &str| format!("{} {declare} SQL{{FETCH NEXT ROWSET FROM C3 FOR 3 ROWS INTO DESCRIPTOR :SQLDA}}. {show} {rest}", set(2));
    check(&toml, &fetch(""), "a  b  c  |+0001-0001+0003|+0000000003\n");
    fails(&toml, &fetch("").replace("FOR 3 ROWS", "FOR 4 ROWS"), "there are 4 rows, but a table only has 3: FETCH NEXT ROWSET FROM C3 FOR 4 ROWS INTO DESCRIPTOR :SQLDA");
    fails(&toml, &fetch("").replace("MOVE X'0000000000020000' TO SQLNAMEC(3).", "MOVE 0 TO SQLNAMEL(2)."),
        "SQLVAR(2) is not a host-variable array, which a FETCH of a rowset needs: the flag in its SQLNAME is not X'0001'");
    // One row goes into the first ones (FETCH).
    let one = format!("{} SQL{{DECLARE C2 CURSOR FOR SELECT A, B FROM T}}. SQL{{OPEN C2}}. SQL{{FETCH C2 INTO DESCRIPTOR :SQLDA}}. DISPLAY NAMES(1) NUMS(1).", set(2));
    check(&answer("SELECT ...", "rows = [['z', 9]]"), &one, "z  +0009\n");
    // EXECUTE with FOR n ROWS: the last SQLVAR is for the number of rows, with the flag X'0002'.
    let prepare = "SQL{PREPARE S1 FROM 'INSERT INTO T VALUES (?, ?)'}. MOVE 'x' TO NAMES(1) MOVE 'y' TO NAMES(2) MOVE 5 TO NUMS(1) MOVE -1 TO NUM-INDS(2).";
    for execute in ["EXECUTE S1 FOR 2 ROWS USING DESCRIPTOR :SQLDA", "EXECUTE S1 USING DESCRIPTOR :SQLDA FOR :N ROWS"] {
        let program = format!("{} {prepare} MOVE 2 TO N. SQL{{{execute}}}. DISPLAY SQLCODE SQLERRD(3).", set(3));
        let d = check("other-sql = { sqlcode = 0 }", &program, "+0000000000+0000000002\n");
        let values = |v: &[(&str, Option<&str>)]| v.iter().map(|(n, v)| (n.to_string(), v.map(str::to_string))).collect::<Vec<_>>();
        let expected = values(&[("SQLVAR(1)(1)", Some("x")), ("SQLVAR(1)(2)", Some("y")), ("SQLVAR(2)(1)", Some("5")), ("SQLVAR(2)(2)", None)]);
        let seen = d.statements().last().unwrap().values.iter().filter(|(n, _)| n.starts_with("SQLVAR")).cloned().collect::<Vec<_>>();
        assert_eq!(seen, expected, "{execute}");
    }
    let execute = format!("{} {prepare} SQL{{EXECUTE S1 FOR 2 ROWS USING DESCRIPTOR :SQLDA}}.", set(3));
    fails("other-sql = { sqlcode = 0 }", &execute.replace("MOVE X'0000000000020000' TO SQLNAMEC(3).", ""),
        "SQLVAR(3) is for the number of rows of FOR n ROWS, so its SQLNAME has to have the flag X'0002'");
    // Without FOR n ROWS, EXECUTE has no arrays (EXECUTE).
    let without = format!("{} {prepare} SQL{{EXECUTE S1 USING DESCRIPTOR :SQLDA}}.", set(2));
    fails("other-sql = { sqlcode = 0 }", &without, "SQLVAR(1) is a host-variable array, which only a FETCH, or an EXECUTE with FOR n ROWS, can have");
    fails("other-sql = { sqlcode = 0 }", &without.replace("X'0000000000010003' TO SQLNAMEC(1)", "X'0000000001000003' TO SQLNAMEC(1)"),
        "not supported: the flag X'0100' in the SQLNAME of SQLVAR(1)");
}

/// Cursors and prepared statements are known in the whole source.
#[test]
fn programs_of_one_source() {
    let two = |declaration: &str, main: &str, other: &str| {
        let sql = |text: &str| text.replace("SQL{", "EXEC SQL ").replace('}', " END-EXEC");
        let data = "DATA DIVISION. WORKING-STORAGE SECTION. 01 SQLCODE PIC S9(9) COMP. 01 NAME PIC X(5).";
        format!("IDENTIFICATION DIVISION. PROGRAM-ID. M. {data} PROCEDURE DIVISION. {} {} STOP RUN. END PROGRAM M.
            IDENTIFICATION DIVISION. PROGRAM-ID. O. {data} PROCEDURE DIVISION. {} GOBACK. END PROGRAM O.", sql(declaration), sql(main), sql(other))
    };
    let toml = format!("other-sql = {{ sqlcode = 0 }}
{}", answer("SELECT X FROM T ...", "rows = [['A'], ['B']]"));
    let fetch = "SQL{FETCH C1 INTO :NAME}. DISPLAY NAME.";
    let declare = "SQL{DECLARE C1 CURSOR FOR SELECT X FROM T}.";
    let run = |source: &str| {
        let (out, result, _) = outcome(&toml, source);
        assert_eq!(result, Ok(0));
        out
    };
    assert_eq!(run(&two(declare, &format!("SQL{{OPEN C1}}. {fetch} CALL 'O'."), fetch)), "A    
B    
");
    assert_eq!(run(&two(declare, &format!("CALL 'O'. {fetch}"), &format!("SQL{{OPEN C1}}. {fetch}"))), "A    
B    
");
    let prepared = "SQL{DECLARE C1 CURSOR FOR S1}.";
    assert_eq!(run(&two(prepared, &format!("CALL 'O'. SQL{{OPEN C1}}. {fetch}"), "SQL{PREPARE S1 FROM 'SELECT X FROM T'}.")), "A    
");
    // The names in its query are those of the program which declares it.
    let with = declare.replace("FROM T", "FROM T WHERE Y = :NAME");
    assert_eq!(run(&two(&with, "SQL{OPEN C1}. CALL 'O'.", fetch)), "A    
");
    let errors = lowered(&two(&with, "CALL 'O'.", "SQL{OPEN C1}.")).map(|_| ()).unwrap_err();
    assert_eq!(errors, ["not supported: OPEN C1, as the cursor is declared in another program, and has host variables, but OPEN has no USING"]);
    // With USING, the values are those which it gives.
    let given = answer("SELECT X FROM T WHERE Y = :NAME", "with = { NAME = 'B' }\nrows = [['b']]");
    let (out, result, _) = outcome(&given, &two(&with, "CALL 'O'.", &format!("MOVE 'B' TO NAME. SQL{{OPEN C1 USING :NAME}}. {fetch}")));
    assert_eq!((out.as_str(), result), ("b    \n", Ok(0)));
    let (_, result, _) = outcome(&given, &two(&with, "CALL 'O'.", "SQL{OPEN C1 USING :NAME, :NAME}."));
    assert_eq!(result, Err("not supported: OPEN C1 with 2 host variables in USING, but its query has 1".to_string()));
    let errors = lowered(&two(declare, "", declare)).map(|_| ()).unwrap_err();
    assert_eq!(errors, ["the cursor C1 is declared twice in this source"]);
    // Those of another source are others.
    let call = two(declare, "SQL{OPEN C1}. CALL 'P'.", "");
    let p = "IDENTIFICATION DIVISION. PROGRAM-ID. P. PROCEDURE DIVISION. EXEC SQL DECLARE C1 CURSOR FOR SELECT X FROM T END-EXEC. EXEC SQL CLOSE C1 END-EXEC. DISPLAY 'X'.";
    let (_, result, _) = ran(&[model_with(&call, None), model_with(p, None)], true, Some(&description(&answer("SELECT X FROM T", "rows = []"))));
    assert_eq!(result, Err("the description of the input has no answer for CLOSE C1".to_string()));
}

/// Comments, and so the optimizer hints of Oracle, are not in the text of a statement, and an
/// answer is for the statement without them: C-style ones and ANSI ones up to the end of the
/// line, 2.2.6 "Comments" and C.5.1.1 "Giving Hints" of the Pro*COBOL guide (12.2, 23). Comments in
/// the statements of the description do not count either.
#[test]
fn hints() {
    let toml = format!("{}{}{}", answer("SELECT A INTO :NAME FROM T", "rows = [['a']]"), answer("DELETE /* the rows */ FROM T -- all of them", "sqlcode = 0"), answer("SELECT A INTO :NAME FROM T", "rows = [['b']]"));
    let program = "SQL{SELECT /*+ INDEX(T I1) */ A INTO :NAME FROM T}. DISPLAY NAME.
        SQL{EXECUTE IMMEDIATE 'DELETE /*+ FULL(T) */ FROM T'}. DISPLAY SQLCODE.
        SQL{SELECT --+ FIRST_ROWS
        A INTO :NAME -- the name
        FROM T}. DISPLAY NAME.";
    let d = check(&toml, program, "a    \n+0000000000\nb    \n");
    assert_eq!(d.statements()[0].text, "SELECT A INTO :NAME FROM T");
    assert_eq!(d.statements()[1].dynamic.as_deref(), Some("DELETE /*+ FULL(T) */ FROM T"));
    assert_eq!(d.statements()[2].text, "SELECT A INTO :NAME FROM T");
}

#[test]
fn not_supported() {
    // Nothing is executed without a description.
    let (out, result, _) = ran(&[model_with(&source("DISPLAY 'X'. SQL{COMMIT}."), None)], true, None);
    let expected = "EXEC SQL is only executed with a description of the input, which has what it gives";
    assert_eq!((out.as_str(), result), ("", Err(expected.to_string())));
    refused("SQL{FETCH C1 USING DESCRIPTOR :Q}.", "not supported: Q, as it has no SQLNAME, so it is not an SQLDA of Db2");
    refused("SQL{SELECT A INTO :DEEP FROM T}.", "not supported: :DEEP, as it has groups in it, or a table in a table");
    refused("SQL{SELECT A INTO NAME FROM T}.", "not supported: INTO NAME, as a host variable without its colon is one only for Pro*COBOL");
    refused("SQL{FROB T1}.", "not understood: FROB T1");
    refused("SQL{SELECT A INTO :NONE FROM T}.", "NONE is not defined");
    // What the grammar does not know stays as it is.
    let d = check(&answer("LOCK TABLE T1 IN ROW MODE NOWAIT", "sqlcode = 0"), "SQL{LOCK TABLE T1 IN ROW MODE NOWAIT}. DISPLAY 'X'.", "X\n");
    assert_eq!(d.statements()[0].text, "LOCK TABLE T1 IN ROW MODE NOWAIT");
}

#[test]
fn wrong_answers() {
    let wrong = |toml: &str, expected: &str| {
        let error = Description::parse(&format!("format = 1\n{toml}"), "in.toml", Path::new("")).unwrap_err();
        assert_eq!(error.to_string(), format!("in.toml, {expected}"));
    };
    wrong("[[sql]]\nrows = []", "line 2: an answer of SQL must have a statement");
    wrong(&answer("SELECT", "with = { A = [1] }\nrows = []"), "line 4: A must be a text, a number, true, false, a date, a time, a timestamp, bytes as { hex = \"00FF\" } or { null = true }");
    wrong(&answer("SELECT", "columns = []\nrows = []"), "line 2: columns are only for DESCRIBE, which does not have rows or sets, nor an error");
    wrong(&answer("SELECT", "columns = [{ name = 'A' }]"), "line 4: a column must have name, type and length, as Db2 has them in SQLNAME, SQLTYPE and SQLLEN");
    wrong(&answer("SELECT", "columns = [{ name = 'A', type = 408, length = 0 }]"), "line 4: not supported: the type of a column is that of a LOB, which needs two variables in an SQLDA");
    wrong(&answer("SELECT", "columns = [{ name = 'A', type = 452, length = 1 }]"), "line 4: a column of the type 452 needs ccsid, which DESCRIBE puts into SQLDATA; it is 65535 for FOR BIT DATA");
    wrong(&answer("SELECT", "columns = [{ name = 'A', type = 496, length = 4, ccsid = 37 }]"), "line 4: ccsid is only for columns of character and graphic strings, not of the type 496");
    wrong(&answer("COMMIT", ""), "line 2: an answer of SQL must have rows or sqlcode");
    wrong(&answer("COMMIT", "rows = []\nsqlcode = -1"), "line 2: there are no rows after an error, but sqlcode is negative");
    wrong(&answer("COMMIT", "sqlcode = 0\nsqlstate = '0'"), "line 5: sqlstate must have 5 characters");
    wrong(&answer("COMMIT", "cols = 0"), "line 4: cols is not something which an answer of SQL has");
    wrong(&answer("SELECT", "rows = ['A']"), "line 4: rows must be a list of rows, which are lists of values: [[\"A\", 1], [\"B\", { null = true }]]");
    wrong(&answer("SELECT", "rows = [[[1]]]"), "line 4: a value must be a text, a number, true, false, { hex = \"00FF\" }, { date = \"2026-12-17\" }, { time = \"13:05:09\" }, { timestamp = \"2026-12-17 13:05:09.123456\" } or { null = true }");
    wrong("other-sql = { row-count = 1 }", "line 2: other-sql needs sqlcode");
    wrong("not-found = 0", "line 2: not-found must be more than zero");
}

/// A parameter which the description does not have, or only in part with `rest = "unknown"`:
/// what is not known can be moved into the text of a dynamic statement, which is then known in
/// part. What that statement does is not known, nor anything else which uses those bytes.
#[test]
fn text_known_in_part() {
    let program = |procedure: &str| {
        let procedure = procedure.replace("SQL{", "EXEC SQL ").replace('}', " END-EXEC");
        format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{SQLCA}\n01 Q PIC X(60). 01 N PIC 9.
LINKAGE SECTION.\n01 W PIC X(10). 01 K. 05 K-T PIC X(4). 05 K-W PIC X(6).\nPROCEDURE DIVISION USING W K.\n{procedure}\n"
        )
    };
    let run = |toml: &str, procedure: &str| outcome(toml, &program(procedure));
    let part = cobaltite_runtime::unknown::PART;
    let other = "other-sql = { sqlcode = 0 }";
    let text = "MOVE 'DELETE FROM T WHERE ' TO Q. MOVE W TO Q(21:10).";

    let (out, result, d) = run(other, &format!("{text} SQL{{EXECUTE IMMEDIATE :Q}}. DISPLAY 'ON'. SQL{{PREPARE S1 FROM :Q}}. SQL{{EXECUTE S1}}. DISPLAY 'END'."));
    assert_eq!((out.as_str(), result), ("ON\nEND\n", Ok(0)));
    let known = format!("DELETE FROM T WHERE {part}");
    let seen: Vec<_> = d.statements().iter().map(|s| (s.dynamic.clone(), s.executes.clone(), s.code, s.partial)).collect();
    assert_eq!(
        seen,
        [
            (Some(known.clone()), Some(known.clone()), None, true),
            (Some(known.clone()), None, Some(0), false),
            (None, Some(known.clone()), None, true),
        ]
    );
    // All of it can be not known.
    let (_, result, d) = run(other, "MOVE W TO Q. SQL{EXECUTE IMMEDIATE :Q}.");
    assert_eq!((result, d.statements()[0].executes.clone()), (Ok(0), Some(part.to_string())));

    let missing = "W is used, but what is in it is not known, as it comes from the parameter W, which the description of the input does not have";
    let fails = |toml: &str, procedure: &str| run(toml, procedure).1.unwrap_err();
    assert_eq!(fails(other, "IF W = SPACES DISPLAY 'X' END-IF."), missing);
    assert_eq!(fails(other, "MOVE W TO N."), missing);
    assert_eq!(fails(other, "DISPLAY W."), missing);
    // How the statement ended is not known.
    let executed = "an SQL statement of which only part of the text is known: EXECUTE IMMEDIATE :Q";
    assert_eq!(fails(other, &format!("{text} SQL{{EXECUTE IMMEDIATE :Q}}. DISPLAY SQLCODE.")), format!("SQLCODE is used, but what is in it is not known, as it comes from {executed}"));
    let whenever = format!("SQL{{WHENEVER SQLERROR GO TO E}}. {text} SQL{{EXECUTE IMMEDIATE :Q}}. STOP RUN. E. DISPLAY 'E'.");
    assert_eq!(fails(other, &whenever), format!("WHENEVER looks at how the last SQL statement ended, which is not known, as it is {executed}"));
    // After another statement it is known again.
    let (out, result, _) = run(other, &format!("{text} SQL{{EXECUTE IMMEDIATE :Q}}. SQL{{COMMIT}}. DISPLAY SQLCODE."));
    assert_eq!((out.as_str(), result), ("+0000000000\n", Ok(0)));
    let open = format!("SQL{{DECLARE C1 CURSOR FOR S1}}. {text} SQL{{PREPARE S1 FROM :Q}}. SQL{{OPEN C1}}.");
    assert!(fails(other, &open).starts_with("not supported: OPEN C1, as only part of the text of the statement is known"));

    // The description tells part of it.
    let k = format!("{other}\n[[parameters]]\nname = 'W'\nvalue = 'abc'\n[[parameters]]\nname = 'K'\nrest = 'unknown'\n[parameters.values]\nK-T = 'SELE'");
    let (out, result, _) = run(&k, "DISPLAY W '|' K-T. DISPLAY K-W.");
    let rest = "K-W is used, but what is in it is not known, as it comes from the parameter K, of which the description of the input does not tell all";
    assert_eq!((out.as_str(), result), ("abc       |SELE\n", Err(rest.to_string())));
    let (_, result, d) = run(&k, "MOVE K TO Q. SQL{EXECUTE IMMEDIATE :Q}.");
    assert_eq!((result, d.statements()[0].executes.clone()), (Ok(0), Some(format!("SELE{part}"))));

    // STRING of characters moves them on as MOVE does, and keeps what is not known of the
    // target where it does not put anything.
    let executes = |toml: &str, procedure: &str| {
        let (_, result, d) = run(toml, &format!("{procedure} SQL{{EXECUTE IMMEDIATE :Q}}."));
        (result, d.statements().first().and_then(|s| s.executes.clone()))
    };
    let string = "MOVE SPACES TO Q. STRING 'DELETE FROM T WHERE ' DELIMITED BY SIZE W DELIMITED BY SIZE INTO Q.";
    assert_eq!(executes(other, string), (Ok(0), Some(format!("DELETE FROM T WHERE {part}"))));
    assert_eq!(executes(other, "MOVE W TO Q. STRING 'AB' DELIMITED BY SIZE INTO Q."), (Ok(0), Some(format!("AB{part}"))));
    // A delimiter in what is known: what is after it is not moved.
    let (out, result, _) = run(&k, "MOVE SPACES TO Q. STRING K DELIMITED BY 'L' '-' DELIMITED BY SIZE INTO Q. DISPLAY Q(1:4) '|'.");
    assert_eq!((out.as_str(), result), ("SE- |\n", Ok(0)));
    // Not there, it may be in what is not known.
    let in_rest = "K is used, but what is in it is not known, as it comes from the parameter K, of which the description of the input does not tell all";
    assert_eq!(fails(&k, "STRING K DELIMITED BY 'Z' INTO Q."), in_rest);
    assert_eq!(fails(other, "STRING 'A' DELIMITED BY W INTO Q."), missing);

    // K is "SELE" and six characters which are not known. INSPECT TALLYING only counts if it does
    // not have to look at those: LEADING stops before them, CHARACTERS does not look at all.
    let shown = |procedure: &str| {
        let (out, result, _) = run(&k, procedure);
        (out, result)
    };
    let ok = |out: &str| (out.to_string(), Ok(0));
    assert_eq!(shown("MOVE 0 TO N. INSPECT K TALLYING N FOR LEADING 'S'. DISPLAY N."), ok("1\n"));
    assert_eq!(shown("MOVE 0 TO N. INSPECT K TALLYING N FOR CHARACTERS BEFORE 'L'. DISPLAY N."), ok("2\n"));
    assert_eq!(shown("MOVE 0 TO N. INSPECT K TALLYING N FOR CHARACTERS AFTER 'E'. DISPLAY N."), ok("8\n"));
    assert_eq!(fails(&k, "INSPECT K TALLYING N FOR ALL 'E'."), in_rest);
    // REPLACING: what it finds has to be known; then what it puts there is known.
    assert_eq!(shown("INSPECT K REPLACING CHARACTERS BY 'Z' AFTER 'L'. DISPLAY K."), ok("SELZZZZZZZ\n"));
    assert_eq!(fails(&k, "INSPECT K REPLACING ALL 'EL' BY 'XY' ALL 'E' BY 'X'."), in_rest);
    // Of one character each, those which are not known stay so, the others are replaced.
    assert_eq!(executes(&k, "MOVE K TO Q. INSPECT Q REPLACING ALL 'E' BY 'X'."), (Ok(0), Some(format!("SXLX{part}"))));
    // CONVERTING as well, if where it converts is known.
    assert_eq!(executes(&k, "MOVE K TO Q. INSPECT Q CONVERTING 'SE' TO 'se'."), (Ok(0), Some(format!("seLe{part}"))));
    assert_eq!(fails(&k, "INSPECT K CONVERTING 'SE' TO 'se' BEFORE 'Q'."), in_rest);

    // UNSTRING: where each piece ends has to be known; the pieces move what is not known on
    // into characters, not into numbers.
    assert_eq!(shown("MOVE SPACES TO Q. UNSTRING K DELIMITED BY 'L' INTO Q. DISPLAY Q(1:3) '|'."), ok("SE |\n"));
    assert_eq!(fails(&k, "UNSTRING K DELIMITED BY 'L' INTO Q(1:10) Q(11:10)."), in_rest);
    assert_eq!(executes(&k, "MOVE SPACES TO Q. UNSTRING K INTO Q(1:4) Q(5:6)."), (Ok(0), Some(format!("SELE{part}"))));
    assert_eq!(fails(&k, "UNSTRING K INTO Q(1:4) N."), in_rest);

    // Functions which move characters as they are, if where they go is known.
    assert_eq!(executes(&k, "MOVE FUNCTION LOWER-CASE(K) TO Q."), (Ok(0), Some(format!("sele{part}"))));
    assert_eq!(executes(&k, "MOVE FUNCTION REVERSE(K) TO Q."), (Ok(0), Some(format!("{part}ELES"))));
    assert_eq!(executes(&k, "MOVE FUNCTION TRIM(K LEADING) TO Q."), (Ok(0), Some(format!("SELE{part}"))));
    assert_eq!(executes(&k, "MOVE SPACES TO Q. STRING FUNCTION LOWER-CASE(K) DELIMITED BY 'l' INTO Q."), (Ok(0), Some("se".to_string())));
    // TRIM has to know its last character which is not a space.
    assert_eq!(fails(&k, "MOVE FUNCTION TRIM(K) TO Q."), in_rest);
    assert_eq!(fails(other, "MOVE FUNCTION TRIM(W LEADING) TO Q."), missing);
}

/// Pro*COBOL makes NAME-LEN and NAME-ARR at level 05 of `PIC X(n) VARYING`, a VARCHAR (G 4-21),
/// also for the text of a dynamic statement.
#[test]
fn varying_of_pro_cobol() {
    let source = |procedure: &str| {
        source(procedure).replace("01 C PIC -(4)9.", "01 C PIC -(4)9. 01 EN PIC X(10) VARYING. 77 TX PIC X(30) VARYING.")
    };
    let run = |toml: &str, procedure: &str| {
        let (out, result, d) = outcome_for(toml, &source(procedure), true);
        (out, result, d)
    };
    let (out, result, _) = run(&answer("SELECT ...", "rows = [['ab']]"), "SQL{SELECT NAME INTO :EN FROM T}. DISPLAY EN-LEN '[' EN-ARR ']'.");
    assert_eq!((out.as_str(), result), ("+0002[ab        ]\n", Ok(0)));
    let (out, result, d) = run(&answer("DELETE FROM T", "sqlcode = 0"), "MOVE 'DELETE FROM T WHERE' TO TX-ARR. MOVE 13 TO TX-LEN. SQL{EXECUTE IMMEDIATE :TX}. DISPLAY SQLCODE.");
    assert_eq!((out.as_str(), result), ("+0000000000\n", Ok(0)));
    assert_eq!(d.statements()[0].executes.as_deref(), Some("DELETE FROM T"));
}

/// Pro*COBOL: AT and its database go before the text of what an answer is for, also the AT of
/// the DECLARE of a cursor at OPEN, and that of DECLARE STATEMENT at EXECUTE (G 3-4 to 3-6,
/// E-19, E-20).
#[test]
fn databases_of_pro_cobol() {
    let run = |toml: &str, procedure: &str| {
        let (out, result, _) = outcome_for(toml, &source(procedure), true);
        (out, result)
    };
    let shown = |out: &str| (out.to_string(), Ok(0));
    let delete = "SQL{DECLARE REMOTE DATABASE}. SQL{AT REMOTE DELETE FROM T1}. DISPLAY SQLCODE.";
    assert_eq!(run(&answer("AT REMOTE DELETE FROM T1", "sqlcode = 100"), delete), shown("+0000000100\n"));
    // That for the default database is not for another one.
    let none = "the description of the input has no answer for AT REMOTE DELETE FROM T1";
    assert_eq!(run(&answer("DELETE FROM T1", "sqlcode = 100"), delete), (String::new(), Err(none.to_string())));

    // By the name in a host variable, when it is executed.
    let at = |name: &str, code: i32| answer("AT :NAME DELETE ...", &format!("with = {{ NAME = '{name}' }}\nsqlcode = {code}"));
    let toml = format!("{}{}", at("DB1", 100), at("DB2", -1));
    let by_name = "MOVE 'DB2' TO NAME. SQL{AT :NAME DELETE FROM T1}. DISPLAY SQLCODE. MOVE 'DB1' TO NAME. SQL{AT :NAME DELETE FROM T1}. DISPLAY SQLCODE.";
    assert_eq!(run(&toml, by_name), shown("-0000000001\n+0000000100\n"));

    // With MODE=ORACLE a COMMIT closes only the cursors FOR UPDATE or of CURRENT OF (G 14-11,
    // 3-10, 3-11, 5-11), and only those at its own database: not at another one.
    let other = "other-sql = { sqlcode = 0 }\n";
    let fetch = "SQL{FETCH C1 INTO :NAME}. DISPLAY NAME.";
    let cursor = |query: &str| {
        let toml = format!("{other}{}", answer(&format!("AT REMOTE {query}"), "rows = [['A'], ['B']]"));
        (toml, format!("SQL{{AT REMOTE DECLARE C1 CURSOR FOR {query}}}. SQL{{OPEN C1}}. SQL{{FETCH C1 INTO :NAME}}. DISPLAY NAME."))
    };
    let (toml, plain) = cursor("SELECT NAME FROM CUST");
    assert_eq!(run(&toml, &format!("{plain} SQL{{AT REMOTE COMMIT}}. {fetch}")), shown("A    \nB    \n"));
    let (toml, for_update) = cursor("SELECT NAME FROM CUST FOR UPDATE");
    assert_eq!(run(&toml, &format!("{for_update} SQL{{COMMIT}}. {fetch}")), shown("A    \nB    \n"));
    let unknown = "whether the cursor C1 is still open after COMMIT depends on the database: the description of the input needs an answer for FETCH C1 INTO :NAME";
    assert_eq!(run(&toml, &format!("{for_update} SQL{{AT REMOTE COMMIT}}. {fetch}")), ("A    \n".to_string(), Err(unknown.to_string())));

    // A prepared statement at the database of its DECLARE STATEMENT.
    let prepared = "SQL{AT REMOTE DECLARE S1 STATEMENT}. SQL{PREPARE S1 FROM 'DELETE FROM T1'}. SQL{EXECUTE S1}. DISPLAY SQLCODE.";
    assert_eq!(run(&format!("{other}{}", answer("AT REMOTE DELETE FROM T1", "sqlcode = 100")), prepared), shown("+0000000100\n"));

    let refused = |procedure: &str, expected: &str| {
        let errors = lowered_for(&source(procedure), true).map(|p| p[0].to_string()).unwrap_err();
        assert!(errors.iter().any(|e| e.contains(expected)), "{errors:?}");
    };
    refused("SQL{DECLARE C1 CURSOR FOR SELECT NAME FROM CUST}. SQL{AT REMOTE OPEN C1}.", "OPEN, FETCH and CLOSE have no AT");
    refused("SQL{AT REMOTE DECLARE S1 STATEMENT}. SQL{AT OTHER EXECUTE S1}.", "not supported: AT OTHER, as the statement is declared at a database as well");
    refused("SQL{AT :NAMES DELETE FROM T1}.", "not supported: AT :NAMES, as its host variable is not one item");
}

/// Pro*COBOL: a block of PL/SQL is executed as CALL is, and the description tells which of its
/// host variables it sets; a name without a colon in it is a variable of PL/SQL (G E-28, chapter 6).
#[test]
fn blocks_of_pl_sql() {
    let run = |toml: &str, procedure: &str| {
        let (out, result, d) = outcome_for(toml, &source(procedure), true);
        ((out, result), d)
    };
    let block = "MOVE 7 TO N MOVE 'x' TO NAME. SQL{EXECUTE BEGIN SELECT NAME INTO :NAME FROM CUST WHERE N = :N; :N := :N + 1; END;}. DISPLAY NAME N SQLCODE.";
    let toml = answer("EXECUTE BEGIN SELECT NAME INTO :NAME FROM CUST ...", "with = { N = 7 }\nsqlcode = 0\n[sql.sets]\nNAME = 'ABC'\nN = 8");
    let (shown, d) = run(&toml, block);
    assert_eq!(shown, ("ABC  +0008+0000000000\n".to_string(), Ok(0)));
    // NAME PIC X(5) goes with its trailing blanks: PICX=CHARF, the default (4-23, 14-25).
    assert_eq!(d.statements()[0].values, [(":NAME".to_string(), Some("x    ".to_string())), (":N".to_string(), Some("7".to_string()))]);
    let local = "SQL{EXECUTE DECLARE V NUMBER; BEGIN SELECT PRICE INTO V FROM CUST; END;}. DISPLAY SQLCODE.";
    assert_eq!(run("other-sql = { sqlcode = -6550 }", local).0, ("-0000006550\n".to_string(), Ok(0)));
    // A host table goes to the block whole, which is executed once (G 6-11); a table which a
    // PL/SQL table gives back sets its elements, as "NAMES(2)" (6-10 to 6-12, sample 9 on 6-18).
    let tables = "MOVE 'a' TO NAMES(1) MOVE 'b' TO NAMES(2) MOVE 'c' TO NAMES(3) MOVE 2 TO N.
        SQL{EXECUTE BEGIN pkg.load(:NAMES, :N); END;}. DISPLAY NAMES(1) NAMES(2) NAMES(3) SQLCODE.";
    let toml = answer("EXECUTE BEGIN pkg.load(...", "with = { 'NAMES(1)' = 'a', 'NAMES(3)' = 'c', N = 2 }\nsqlcode = 0");
    let (shown, d) = run(&toml, tables);
    assert_eq!(shown, ("a  b  c  +0000000000\n".to_string(), Ok(0)));
    let names: Vec<_> = d.statements()[0].values.iter().map(|(n, _)| n.as_str()).collect();
    assert_eq!(names, [":NAMES(1)", ":NAMES(2)", ":NAMES(3)", ":N"]);
    let toml = answer("EXECUTE BEGIN pkg.load(...", "sqlcode = 0\n[sql.sets]\n\"NAMES(2)\" = 'zz'");
    let (shown, _) = run(&toml, tables);
    assert_eq!(shown, ("a  zz c  +0000000000\n".to_string(), Ok(0)));
    // Not the table itself, nor an element which is not passed.
    let toml = answer("EXECUTE BEGIN pkg.load(...", "sqlcode = 0\n[sql.sets]\nNAMES = 'z'");
    let (shown, _) = run(&toml, tables);
    assert!(shown.1.as_ref().is_err_and(|e| e.contains("not the table itself")), "{shown:?}");
    let toml = answer("EXECUTE BEGIN pkg.load(...", "sqlcode = 0\n[sql.sets]\n\"NAMES(4)\" = 'z'");
    let (shown, _) = run(&toml, tables);
    assert!(shown.1.as_ref().is_err_and(|e| e.contains("as 3 elements of the host table are passed to the block")), "{shown:?}");
}

/// Pro*COBOL: the program sets the length field of a VARCHAR before a block of PL/SQL (Pro*COBOL Programmer's Guide 10.2,
/// 6-1, 6-2, 6-8), and "Pro*COBOL reads the value of the length field and uses that many characters of the string field"
/// (4-21). One which is negative or more than the declared length of the string field is refused before the block or CALL
/// is executed, also for EXEC SQL VAR ... IS VARCHAR (4-35). It is no point of the policy: with `unguaranteed` the same (T0571).
#[test]
fn a_length_field_out_of_range_before_a_block_6_1() {
    let options = || Some(OracleOptions::of(&[&["VARCHAR=YES".to_string()]]).unwrap());
    let toml = format!("{}{}", answer("EXECUTE BEGIN p(...", "sqlcode = 0"), answer("CALL p(...", "sqlcode = 0"));
    let program = |set: &str, statement: &str| {
        let procedure = format!("DISPLAY 'BEFORE'. {set} EXEC SQL {statement} END-EXEC. DISPLAY 'AFTER' SQLCODE.");
        source(&procedure).replace("\nPROCEDURE DIVISION.", "\n01 VE PIC X(22). EXEC SQL VAR VE IS VARCHAR(20) END-EXEC.\nPROCEDURE DIVISION.")
    };
    for name in ["V", "VE"] {
        for statement in [format!("EXECUTE BEGIN p(:{name}); END;"), format!("CALL p(:{name})")] {
            for n in [-1i16, 0, 20, 21] {
                // The rules of IBM: the high-order byte of the length field first.
                let set = if name == "V" { format!("MOVE {n} TO V-L.") } else { format!("MOVE X'{:04X}' TO VE(1:2).", n as u16) };
                let run = || outcome_with(&toml, &program(&set, &statement), options());
                for (level, (out, result, d)) in [("refuse", run()), ("unguaranteed", with_unspecified("unguaranteed", run))] {
                    let what = format!("{statement} with {n}, {level}");
                    if (0..=20).contains(&n) {
                        assert_eq!((out.as_str(), result), ("BEFORE\nAFTER+0000000000\n", Ok(0)), "{what}");
                        continue;
                    }
                    let why = if name == "V" { "the length of V is not from 0 to 20".to_string() } else { format!("the length field of VE is {n}, which is not from 0 to 20") };
                    assert_eq!((out.as_str(), result), ("BEFORE\n", Err(why)), "{what}");
                    assert!(d.statements().iter().all(|s| s.code.is_none()), "{what}: {:?}", d.statements());
                }
            }
        }
    }
}

/// The point USQ096 (T0634): a block of PL/SQL, static or dynamic, or CALL gives a VARCHAR a value longer than its length field was
/// before it, within its declared length. "For output variables, set the length field to the maximum length allowed by the string
/// field" (Pro*COBOL Programmer's Guide 19c, 6.1.2, GUID-9F511045; 6.4.3, GUID-823348E3; 10.2, 6-1, 6-8), which holds for CALL too,
/// whose INTO names "the optional host variable which receives the result" (10.2, 6-16); no page tells what happens otherwise.
/// Refused after the block by default and at `measured`, which has no source; with `unguaranteed` the value whole. A value as long as
/// the length field, or shorter, is no point, also where one host variable stands for two bind variables. The text has 6 bytes in
/// JA16SJIS, 3 characters. The same for EXEC SQL VAR ... IS VARCHAR and for a group of VARRAW.
#[test]
fn a_varchar_of_a_block_with_a_short_length_field_usq096_6_1() {
    let options = || Some(OracleOptions::of(&[&["VARCHAR=YES".to_string()]]).unwrap());
    let text = "\u{3042}\u{3044}\u{3046}";
    let head = "environment = { NLS_LANG = 'JAPANESE_JAPAN.JA16SJIS' }\nother-sql = { sqlcode = 0 }\n";
    for name in ["V", "VE"] {
        let statements = [
            (format!("EXEC SQL EXECUTE BEGIN p(:{name}); END; END-EXEC."), answer("EXECUTE BEGIN p(...", &format!("sqlcode = 0\nsets = {{ {name} = '{text}' }}"))),
            (format!("EXEC SQL CALL p(:{name}) END-EXEC."), answer("CALL p(...", &format!("sqlcode = 0\nsets = {{ {name} = '{text}' }}"))),
            (format!("EXEC SQL CALL f() INTO :{name} END-EXEC."), answer("CALL f ...", &format!("rows = [['{text}']]"))),
            (
                format!("MOVE 'BEGIN p(:A); END;' TO Q. EXEC SQL PREPARE S FROM :Q END-EXEC. EXEC SQL EXECUTE S USING :{name} END-EXEC."),
                answer("BEGIN p(:A); END;", &format!("sqlcode = 0\nsets = {{ A = '{text}' }}")),
            ),
            (
                format!("MOVE 'BEGIN p(:A, :B); END;' TO Q. EXEC SQL PREPARE S FROM :Q END-EXEC. EXEC SQL EXECUTE S USING :{name}, :{name} END-EXEC."),
                answer("BEGIN p(:A, :B); END;", &format!("sqlcode = 0\nsets = {{ A = '\u{3042}', B = '{text}' }}")),
            ),
        ];
        for (statement, toml) in statements {
            for before in [0, 5, 6, 20] {
                // The rules of IBM: the high-order byte of the length field first.
                let (set, six) = if name == "V" { (format!("MOVE {before} TO V-L."), "V-L = 6") } else { (format!("MOVE X'{before:04X}' TO VE(1:2)."), "VE(1:2) = X'0006'") };
                let procedure = format!("MOVE SPACES TO V-T VE. DISPLAY 'BEFORE'. {set} {statement} IF {six} DISPLAY 'SIX' END-IF.");
                let program = source(&procedure).replace("\nPROCEDURE DIVISION.", "\n01 VE PIC X(22). EXEC SQL VAR VE IS VARCHAR(20) END-EXEC.\nPROCEDURE DIVISION.");
                for level in [None, Some("USQ096=measured"), Some("USQ096=unguaranteed")] {
                    let run = || outcome_with(&format!("{head}{toml}"), &program, options());
                    let (out, result, _) = level.map_or_else(run, |l| with_unspecified(l, run));
                    let what = format!("{statement} with {before}, {level:?}");
                    if before >= 6 || level == Some("USQ096=unguaranteed") {
                        assert_eq!((out.as_str(), result), ("BEFORE\nSIX\n", Ok(0)), "{what}");
                        continue;
                    }
                    assert_eq!(out, "BEFORE\n", "{what}");
                    let why = result.unwrap_err();
                    assert!(why.contains(&format!("the block or CALL gave :{name}, whose length field was {before} before it, a value of")) && why.contains("bytes: \"For output variables, set the length field"), "{what}: {why}");
                    assert!(why.contains(&unspecified_text("USQ096", level)), "{what}: {why}");
                }
            }
        }
    }
    // The bytes of a RAW.
    let source = format!(
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{SQLCA}
01 RG. 05 RG-LEN PIC S9(4) COMP. 05 RG-ARR PIC X(2). EXEC SQL VAR RG IS VARRAW(2) END-EXEC.
PROCEDURE DIVISION.\nMOVE 1 TO RG-LEN. MOVE 'x' TO RG-ARR. EXEC SQL EXECUTE BEGIN p(:RG); END; END-EXEC. DISPLAY RG-LEN RG-ARR.\n"
    );
    let toml = answer("EXECUTE BEGIN p(...", "sqlcode = 0\nsets = { RG = { hex = '4142' } }");
    let run = || outcome_with(&toml, &source, Some(OracleOptions::default()));
    let (out, result, _) = run();
    assert_eq!(out, "");
    assert!(result.as_ref().is_err_and(|e| e.contains("gave :RG, whose length field was 1 before it, a value of 2 bytes") && e.contains(&unspecified_text("USQ096", None))), "{result:?}");
    let (out, result, _) = with_unspecified("USQ096=unguaranteed", run);
    assert_eq!((out.as_str(), result), ("+0002AB\n", Ok(0)));
}

/// Pro*COBOL with `plsql = "interpreter"` of `[database]`: the interpreter of PL/SQL executes the
/// blocks, as Oracle AI Database 26ai Free does them (apps/cobaltite-cli/tests/oracle/plsql.cbl),
/// of the version of `kind`, not of the release of Pro*COBOL; without `connect` the answers have
/// the other statements (docs/using/input/interpreters.md, "The interpreter of PL/SQL"). Without it, a block is answered
/// as any statement, by the description.
#[test]
fn blocks_of_pl_sql_by_the_interpreter() {
    const INTERPRETER: &str = "[database]\nkind = \"oracle:23\"\nplsql = \"interpreter\"\n";
    let run = |toml: &str, procedure: &str| outcome_for(&format!("{toml}{INTERPRETER}"), &source(procedure), true);
    let block = "MOVE 1 TO N MOVE 'x' TO NAME. SQL{EXECUTE DECLARE X NUMBER := 8; BEGIN :N := X; :NAME := 'abc'; END;}. DISPLAY NAME N SQLCODE.";
    let (out, result, _) = run("", block);
    assert_eq!((out.as_str(), result), ("abc  +0008+0000000000\n", Ok(0)));
    // A VARCHAR which the interpreter gives more than its length field: USQ096 (6-1; T0634).
    let varchar = "MOVE 2 TO V-L. MOVE 'ab' TO V-T. EXEC SQL EXECUTE BEGIN :V := :V || 'c'; END; END-EXEC. DISPLAY V-L V-T(1:4).";
    let short = || outcome_with(INTERPRETER, &source(varchar), Some(OracleOptions::of(&[&["VARCHAR=YES".to_string()]]).unwrap()));
    let (out, result, _) = short();
    assert_eq!(out, "");
    assert!(result.as_ref().is_err_and(|e| e.contains("whose length field was 2 before it, a value of 3 bytes") && e.contains(&unspecified_text("USQ096", None))), "{result:?}");
    let (out, result, _) = with_unspecified("USQ096=unguaranteed", short);
    assert_eq!((out.as_str(), result), ("+0003abc \n", Ok(0)));
    // An exception which no handler takes, with its message of 23.
    let error = "SQL{EXECUTE DECLARE X NUMBER NOT NULL := 1; Y NUMBER; BEGIN X := Y; END;}. DISPLAY SQLCODE. DISPLAY SQLERRMC(1:SQLERRML).";
    let (out, result, _) = run("", error);
    assert_eq!((out.as_str(), result), ("-0000006502\nORA-06502: PL/SQL: value or conversion error\nORA-06512: at line 1\nHelp\n", Ok(0)));
    // Releases 19 and 21: the texts of their error help pages, without the Help line; a feature of
    // 21c is refused for 19 (docs/evidence/plsql.md, "PL/SQL: the releases 19, 21, 23 and 26").
    for version in ["19", "21"] {
        let toml = format!("[database]\nkind = \"oracle:{version}\"\nplsql = \"interpreter\"\n");
        let (out, result, _) = outcome_for(&toml, &source(error), true);
        assert_eq!(
            (out.as_str(), result),
            ("-0000006502\nORA-06502: PL/SQL: numeric or value error\nORA-06512: at line 1\n", Ok(0)),
            "{version}"
        );
    }
    let toml = "[database]\nkind = \"oracle:19\"\nplsql = \"interpreter\"\n";
    let (_, result, _) = outcome_for(&toml, &source("SQL{EXECUTE BEGIN FOR I IN 1..3 BY 2 LOOP NULL; END LOOP; END;}."), true);
    assert!(result.as_ref().is_err_and(|e| e.contains("Oracle Database 19")), "{result:?}");
    // The interpreter, not an answer for the block; the answers have the other statements.
    let toml = answer("EXECUTE DECLARE X NUMBER := 8; ...", "sqlcode = 0\nsets = { N = 9 }");
    let (out, result, _) = run(&toml, block);
    assert_eq!((out.as_str(), result), ("abc  +0008+0000000000\n", Ok(0)));
    let (out, result, _) = run("other-sql = { sqlcode = 100 }\n", &format!("SQL{{UPDATE T SET A = 1}}. DISPLAY SQLCODE. {block}"));
    assert_eq!((out.as_str(), result), ("+0000000100\nabc  +0008+0000000000\n", Ok(0)));
    // Without plsql = "interpreter" (plsql = "mock", the default without connect) the answer.
    let (out, result, _) = outcome_for(&toml, &source(block), true);
    assert_eq!((out.as_str(), result), ("x    +0009+0000000000\n", Ok(0)));
    let (out, result, _) = outcome_for(&format!("{toml}[database]\nkind = \"oracle\"\n"), &source(block), true);
    assert_eq!((out.as_str(), result), ("x    +0009+0000000000\n", Ok(0)));
    let (_, result, _) = outcome_for("", &source(block), true);
    assert!(result.as_ref().is_err_and(|e| e.contains("the description of the input has no answer for EXECUTE DECLARE X NUMBER := 8;")), "{result:?}");
    // Pro*COBOL 12.2 too: the version is that of kind.
    let old = OracleOptions { release: 1202, ..Default::default() };
    let (out, result, _) = outcome_with(INTERPRETER, &source(block), Some(old));
    assert_eq!((out.as_str(), result), ("abc  +0008+0000000000\n", Ok(0)));
    // A text longer than its host variable of PICX=VARCHAR2 (a VARCHAR2 for the block) is refused,
    // as from an answer (`blocks_which_give_back_a_text_too_long`); one which fits is not. With
    // PICX=CHARF, the default, the block has a CHAR of the bytes of the item, which takes no
    // longer text: ORA-06502, USQ051 (`charf_host_variables_by_the_interpreter_guid_c6e97cc3`).
    let varchar2 = || Some(OracleOptions { picx: cobaltite_rules::oracle::Picx::Varchar2, ..Default::default() });
    let (_, result, _) = outcome_with(INTERPRETER, &source("MOVE 0 TO I. SQL{EXECUTE BEGIN :NAME:I := 'abcdef'; END;}. DISPLAY NAME I."), varchar2());
    assert!(result.as_ref().is_err_and(|e| e.contains(TOO_LONG_FROM_A_BLOCK)), "{result:?}");
    let (out, result, _) = outcome_with(INTERPRETER, &source("MOVE 0 TO I. SQL{EXECUTE BEGIN :NAME:I := 'abcde'; END;}. DISPLAY NAME I."), varchar2());
    assert_eq!((out.as_str(), result), ("abcde+0000\n", Ok(0)));
    let (out, result, _) = run("", "MOVE 0 TO I. SQL{EXECUTE BEGIN :NAME:I := 'abcde'; END;}. DISPLAY NAME I.");
    assert_eq!((out.as_str(), result), ("abcde+0000\n", Ok(0)));
    // Its statements of SQL get the answers of the description, found by their text with the
    // names of the host variables, and by their values (docs/using/input/interpreters.md, "The interpreter of PL/SQL").
    let select = "MOVE 2 TO N. SQL{EXECUTE BEGIN SELECT S INTO :NAME FROM T WHERE K = :N; :N := SQL%ROWCOUNT; END;}. DISPLAY NAME N SQLCODE.";
    let toml = answer("SELECT S INTO :NAME FROM T WHERE K = :N", "with = { N = 2 }\nrows = [['two']]");
    let (out, result, _) = run(&toml, select);
    assert_eq!((out.as_str(), result), ("two  +0001+0000000000\n", Ok(0)));
    // No row is NO_DATA_FOUND, an error its exception, by its message.
    let toml = answer("SELECT S INTO :NAME FROM T WHERE K = :N", "rows = []");
    let (out, result, _) = run(&toml, "MOVE 'x' TO NAME. SQL{EXECUTE BEGIN SELECT S INTO :NAME FROM T WHERE K = :N; EXCEPTION WHEN NO_DATA_FOUND THEN :NAME := 'none'; END;}. DISPLAY NAME.");
    assert_eq!((out.as_str(), result), ("none \n", Ok(0)));
    let toml = answer("UPDATE T SET S = 'x'", "sqlcode = -1\nmessage = 'ORA-00001: unique constraint (A.B) violated'");
    let (out, result, _) = run(&toml, "SQL{EXECUTE BEGIN UPDATE T SET S = 'x'; EXCEPTION WHEN DUP_VAL_ON_INDEX THEN :N := SQLCODE; END;}. DISPLAY N.");
    assert_eq!((out.as_str(), result), ("-0001\n", Ok(0)));
    let toml = answer("UPDATE T SET S = 'x'", "sqlcode = 0\nrow-count = 3");
    let (out, result, _) = run(&toml, "SQL{EXECUTE BEGIN UPDATE T SET S = 'x'; :N := SQL%ROWCOUNT; END;}. DISPLAY N.");
    assert_eq!((out.as_str(), result), ("+0003\n", Ok(0)));

    // SELECT INTO with a WITH clause, LOCK TABLE and SET TRANSACTION (LR 23, 7.1, 7.2): the
    // answers have them by their text, and neither LOCK TABLE nor SET TRANSACTION changes rows.
    let with_sql = "SQL{EXECUTE BEGIN WITH W AS (SELECT S FROM T WHERE K = 1) SELECT S INTO :NAME FROM W; :N := SQL%ROWCOUNT; END;}. DISPLAY NAME N SQLCODE.";
    let toml = answer("WITH W AS (SELECT S FROM T WHERE K = 1) SELECT S INTO :NAME FROM W", "rows = [['one']]");
    let (out, result, _) = run(&toml, with_sql);
    assert_eq!((out.as_str(), result), ("one  +0001+0000000000\n", Ok(0)));
    let lock = "SQL{EXECUTE BEGIN LOCK TABLE T IN SHARE MODE NOWAIT; :N := SQL%ROWCOUNT; END;}. DISPLAY N.";
    let (out, result, _) = run(&answer("LOCK TABLE T IN SHARE MODE NOWAIT", "sqlcode = 0"), lock);
    assert_eq!((out.as_str(), result), ("+0000\n", Ok(0)));
    let settr = "SQL{EXECUTE BEGIN COMMIT; SET TRANSACTION READ ONLY; :N := SQL%ROWCOUNT; END;}. DISPLAY N.";
    let toml = format!("{}{}", answer("COMMIT", "sqlcode = 0"), answer("SET TRANSACTION READ ONLY", "sqlcode = 0"));
    let (out, result, _) = run(&toml, settr);
    assert_eq!((out.as_str(), result), ("+0000\n", Ok(0)));
    // BULK COLLECT INTO (LR 23, ch. 13): all the rows of the answer, not two (a SELECT INTO
    // takes two to tell TOO_MANY_ROWS).
    let bulk = "SQL{EXECUTE DECLARE TYPE t IS TABLE OF NUMBER; a t; BEGIN SELECT N BULK COLLECT INTO a FROM T; :N := a.COUNT; END;}. DISPLAY N.";
    let (out, result, _) = run(&answer("SELECT N BULK COLLECT INTO a FROM T", "rows = [[1], [2], [3]]"), bulk);
    assert_eq!((out.as_str(), result), ("+0003\n", Ok(0)));
    // RETURNING INTO (LR 23, ch. 14): the answer gives its rows and row-count; with no row the
    // target keeps its value; and more rows than one is TOO_MANY_ROWS, with SQL%ROWCOUNT the
    // rows which the statement processed (measured on Oracle Free 23.26.4: 2).
    let ret = "MOVE 'z' TO NAME. SQL{EXECUTE BEGIN UPDATE T SET S = 'x' WHERE K = 1 RETURNING S INTO :NAME; :N := SQL%ROWCOUNT; END;}. DISPLAY NAME N SQLCODE.";
    let (out, result, _) = run(&answer("UPDATE T SET S = 'x' WHERE K = 1 RETURNING S INTO :NAME", "rows = [['xx']]\nrow-count = 1"), ret);
    assert_eq!((out.as_str(), result), ("xx   +0001+0000000000\n", Ok(0)));
    let (out, result, _) = run(&answer("UPDATE T SET S = 'x' WHERE K = 99 RETURNING S INTO :NAME", "rows = []\nrow-count = 0"), &ret.replace("K = 1", "K = 99"));
    assert_eq!((out.as_str(), result), ("z    +0000+0000000000\n", Ok(0)));
    let multi = "SQL{EXECUTE DECLARE v VARCHAR2(5); BEGIN UPDATE T SET S = 'x' RETURNING S INTO v; :N := 99; EXCEPTION WHEN TOO_MANY_ROWS THEN :N := SQL%ROWCOUNT; END;}. DISPLAY N.";
    let (out, result, _) = run(&answer("UPDATE T SET S = 'x' RETURNING S INTO v", "rows = [['a'], ['b']]\nrow-count = 2"), multi);
    assert_eq!((out.as_str(), result), ("+0002\n", Ok(0)));
    // FORALL (LR 23, ch. 13): the DML statement runs for each index, and SQL%ROWCOUNT is the
    // rows of them all.
    let forall = "SQL{EXECUTE DECLARE TYPE t IS TABLE OF NUMBER; a t := t(1, 2); BEGIN FORALL i IN 1 .. 2 DELETE FROM T WHERE K = a(i); :N := SQL%ROWCOUNT; END;}. DISPLAY N.";
    let (out, result, _) = run(&answer("DELETE FROM T WHERE K = a(i)", "repeat = true\nsqlcode = 0\nrow-count = 1"), forall);
    assert_eq!((out.as_str(), result), ("+0002\n", Ok(0)));
    // Columns of DATE and RAW into variables of those types from the answers (LR 23, ch. 4):
    // the answer gives them as texts of the database, which fit the variables.
    let types = "SQL{EXECUTE DECLARE vd DATE; vr RAW(3); BEGIN SELECT D, R INTO vd, vr FROM T WHERE K = 1; :N := CASE WHEN vd = DATE '2024-01-31' THEN 1 ELSE 0 END; :I := LENGTH(vr); END;}. DISPLAY N I.";
    let toml = answer("SELECT D, R INTO vd, vr FROM T WHERE K = 1", "rows = [['31-JAN-24', 'A1B2C3']]");
    let (out, result, _) = run(&toml, types);
    assert_eq!((out.as_str(), result), ("+0001+0006\n", Ok(0)));
    // WHERE CURRENT OF (LR 23, ch. 14): the answer of the cursor query gives its columns, and the
    // answer of UPDATE ... WHERE CURRENT OF C gives its row-count; the ROWID is the database\x27s.
    let cur = "SQL{EXECUTE DECLARE CURSOR C IS SELECT K FROM T WHERE K = 1 FOR UPDATE; VN NUMBER; BEGIN OPEN C; FETCH C INTO VN; UPDATE T SET S = 'x' WHERE CURRENT OF C; :N := SQL%ROWCOUNT; CLOSE C; END;}. DISPLAY N.";
    let toml = format!("{}{}", answer("SELECT K FROM T WHERE K = 1 FOR UPDATE", "rows = [[1]]"), answer("UPDATE T SET S = 'x' WHERE CURRENT OF C", "sqlcode = 0\nrow-count = 1"));
    let (out, result, _) = run(&toml, cur);
    assert_eq!((out.as_str(), result), ("+0001\n", Ok(0)));
    // Before a FETCH, and after the cursor is closed, the answers raise ORA-01410 and ORA-01001.
    let before = "SQL{EXECUTE DECLARE CURSOR C IS SELECT K FROM T WHERE K = 1 FOR UPDATE; VN NUMBER; BEGIN OPEN C; BEGIN UPDATE T SET S = 'x' WHERE CURRENT OF C; EXCEPTION WHEN OTHERS THEN :N := CASE WHEN SQLCODE = -1410 THEN 1 ELSE 0 END; END; CLOSE C; END;}. DISPLAY N.";
    let (out, result, _) = run(&answer("SELECT K FROM T WHERE K = 1 FOR UPDATE", "rows = [[1]]"), before);
    assert_eq!((out.as_str(), result), ("+0001\n", Ok(0)));
    let closed = "SQL{EXECUTE DECLARE CURSOR C IS SELECT K FROM T WHERE K = 1 FOR UPDATE; VN NUMBER; BEGIN OPEN C; FETCH C INTO VN; CLOSE C; BEGIN UPDATE T SET S = 'x' WHERE CURRENT OF C; EXCEPTION WHEN OTHERS THEN :N := CASE WHEN SQLCODE = -1001 THEN 1 ELSE 0 END; END; END;}. DISPLAY N.";
    let (out, result, _) = run(&answer("SELECT K FROM T WHERE K = 1 FOR UPDATE", "rows = [[1]]"), closed);
    assert_eq!((out.as_str(), result), ("+0001\n", Ok(0)));
    // Without an answer it is refused; a variable of PL/SQL in the statement is a bind
    // variable of the answers, by its name in `with`.
    let (_, result, _) = run("", "SQL{EXECUTE BEGIN COMMIT; END;}.");
    assert!(result.as_ref().is_err_and(|e| e.contains("the description of the input has no answer for this statement of SQL of a block of PL/SQL: COMMIT")), "{result:?}");
    let (_, result, _) = run("", "SQL{EXECUTE DECLARE K NUMBER := 1; BEGIN SELECT S INTO :NAME FROM T WHERE N = K; END;}.");
    assert!(result.as_ref().is_err_and(|e| e.contains("the description of the input has no answer for this statement of SQL of a block of PL/SQL")), "{result:?}");
    let toml = "[[sql]]\nstatement = \"SELECT S INTO :NAME FROM T WHERE N = K\"\nwith = { K = 1 }\nrows = [[\"one\"]]\n";
    let (out, result, _) = run(toml, "SQL{EXECUTE DECLARE K NUMBER := 1; BEGIN SELECT S INTO :NAME FROM T WHERE N = K; END;}. DISPLAY NAME.");
    assert_eq!((out.as_str(), result), ("one  \n", Ok(0)));
}

/// Pro*COBOL with `plsql = "interpreter"` and `[database.session]` of the description of the
/// input, without a database: USER, UID and SYS_CONTEXT('USERENV', parameter) have the values
/// there, and SYS_GUID and what it does not give are refused (docs/using/input/interpreters.md, "The interpreter of
/// PL/SQL"; SQL Language Reference 23, chapter 7; measured on Oracle Database Free 23.26.4).
#[test]
fn session_functions_by_the_interpreter() {
    let session = "[database]\nkind = \"oracle:23\"\nplsql = \"interpreter\"\n[database.session]\nuser = \"COBALTITE\"\nuid = 136\n[database.session.userenv]\ncurrent_schema = \"APP\"\nSESSION_USER = \"SCOTT\"\nPROXY_USER = false\n";
    let run = |toml: &str, procedure: &str| {
        let (out, result, _) = outcome_for(&format!("{toml}{session}"), &source(procedure), true);
        (out, result)
    };
    // USER and UID, as names and as calls, with the prefix of the package STANDARD.
    let functions = "SQL{EXECUTE BEGIN :N := CASE WHEN USER = 'COBALTITE' AND USER() = 'COBALTITE' AND STANDARD.USER = 'COBALTITE' AND SYS.STANDARD.USER = 'COBALTITE' AND LENGTH(USER) = 9 AND UID = 136 AND UID() = 136 AND UID + 0.5 = 136.5 THEN 1 ELSE 0 END; END;}. DISPLAY N.";
    assert_eq!(run("", functions), ("+0001\n".to_string(), Ok(0)));
    // SYS_CONTEXT('USERENV', ...): the namespace and the parameter without case; SESSION_USER is
    // the session user, which USER gives, and SESSION_USERID its identifier, which UID gives,
    // unless userenv gives them; false in userenv is NULL. The length: text, number, spaces
    // before it, 1 to 4096; 0, a negative number, NULL and more than 4096 give NULL. A named
    // namespace and attribute work in any order.
    let context = "SQL{EXECUTE BEGIN :N := CASE WHEN SYS_CONTEXT('USERENV','SESSION_USER') = 'SCOTT' AND SYS_CONTEXT('userenv','current_schema') = 'APP' AND SYS_CONTEXT('USERENV','SESSION_USERID') = '136' AND SYS_CONTEXT('USERENV','CURRENT_SCHEMA', 2) = 'AP' AND SYS_CONTEXT('USERENV','CURRENT_SCHEMA', '2') = 'AP' AND SYS_CONTEXT('USERENV','CURRENT_SCHEMA', 2.0) = 'AP' AND SYS_CONTEXT('USERENV','CURRENT_SCHEMA', ' 2') = 'AP' AND SYS_CONTEXT('USERENV','CURRENT_SCHEMA', 4096) = 'APP' AND SYS_CONTEXT('USERENV','CURRENT_SCHEMA', 4097) IS NULL AND SYS_CONTEXT('USERENV','CURRENT_SCHEMA', 0) IS NULL AND SYS_CONTEXT('USERENV','CURRENT_SCHEMA', -1) IS NULL AND SYS_CONTEXT('USERENV','CURRENT_SCHEMA', NULL) IS NULL AND SYS_CONTEXT('USERENV','PROXY_USER') IS NULL AND SYS_CONTEXT(NULL,'X') IS NULL AND SYS_CONTEXT('USERENV',NULL) IS NULL AND SYS_CONTEXT('NOPE_CTX','X',NULL) IS NULL AND SYS_CONTEXT(namespace => 'USERENV', attribute => 'CURRENT_SCHEMA') = 'APP' AND SYS_CONTEXT(attribute => 'CURRENT_SCHEMA', namespace => 'USERENV') = 'APP' THEN 1 ELSE 0 END; END;}. DISPLAY N.";
    assert_eq!(run("", context), ("+0001\n".to_string(), Ok(0)));
    // SESSION_USER and SESSION_USERID from user and uid: SQL Language Reference 23, SYS_CONTEXT,
    // Table 18, and USER and UID: the session user who logged on.
    let defaults = "[database]\nkind = \"oracle:23\"\nplsql = \"interpreter\"\n[database.session]\nuser = \"COBALTITE\"\nuid = 136\n";
    let default = "SQL{EXECUTE BEGIN :N := CASE WHEN SYS_CONTEXT('USERENV','SESSION_USER') = USER AND SYS_CONTEXT('USERENV','SESSION_USERID') = '136' AND TO_CHAR(UID) = '136' THEN 1 ELSE 0 END; END;}. DISPLAY N.";
    let (out, result, _) = outcome_for(defaults, &source(default), true);
    assert_eq!((out.as_str(), result), ("+0001\n", Ok(0)));
    // ORA-02003 of an attribute which is no parameter of USERENV, and ORA-01722 of a length
    // which is no number: SQLERRM has the message of ORA-01722 and not its line of details.
    let handled = "SQL{EXECUTE BEGIN :N := SYS_CONTEXT('USERENV','NOPE'); EXCEPTION WHEN OTHERS THEN :N := CASE WHEN SQLCODE = -2003 AND SQLERRM = 'ORA-02003: invalid USERENV attribute' THEN 1 ELSE 0 END; END;}. DISPLAY N.";
    assert_eq!(run("", handled), ("+0001\n".to_string(), Ok(0)));
    let length = "SQL{EXECUTE BEGIN :N := SYS_CONTEXT('USERENV','CURRENT_SCHEMA', 2.6); EXCEPTION WHEN OTHERS THEN :N := CASE WHEN SQLCODE = -1722 AND SQLERRM = 'ORA-01722: unable to convert string value containing ''.'' to a number: ' AND INSTR(SQLERRM, 'ORA-03302') = 0 THEN 1 ELSE 0 END; END;}. DISPLAY N.";
    assert_eq!(run("", length), ("+0001\n".to_string(), Ok(0)));
    // USER into a NUMBER is ORA-06502 at run time; into a variable too small, character string
    // buffer too small (measured).
    // SQLERRMC has the first 70 characters of the message.
    let shown = "DISPLAY SQLCODE. DISPLAY SQLERRMC(1:SQLERRML).";
    let number = run("", &format!("SQL{{EXECUTE DECLARE v NUMBER; BEGIN v := USER; END;}}. {shown}"));
    assert_eq!(number, ("-0000006502\nORA-06502: PL/SQL: value or conversion error: character to number conv\n".to_string(), Ok(0)));
    let small = run("", &format!("SQL{{EXECUTE DECLARE v VARCHAR2(3); BEGIN v := USER; END;}}. {shown}"));
    assert_eq!(small, ("-0000006502\nORA-06502: PL/SQL: value or conversion error: character string buffer \n".to_string(), Ok(0)));
    // What [database.session] does not give, and what it cannot: refused, with why.
    let refused = |toml: &str, procedure: &str| {
        let (_, result, _) = outcome_for(toml, &source(procedure), true);
        result.unwrap_err()
    };
    let sess = |procedure: &str| refused(session, procedure);
    let guid = sess("SQL{EXECUTE BEGIN :N := LENGTH(SYS_GUID); END;}. DISPLAY N.");
    assert!(guid.contains("not supported without a database: SYS_GUID: only the database generates one"), "{guid}");
    let ns = sess("SQL{EXECUTE BEGIN :N := LENGTH(SYS_CONTEXT('NOPE_CTX','X')); END;}. DISPLAY N.");
    assert!(ns.contains("not supported without a database: SYS_CONTEXT('NOPE_CTX', 'X'): the description of the input has only the namespace USERENV"), "{ns}");
    let missing = sess("SQL{EXECUTE BEGIN :N := LENGTH(SYS_CONTEXT('USERENV','CURRENT_USER')); END;}. DISPLAY N.");
    assert!(missing.contains("SYS_CONTEXT('USERENV', 'CURRENT_USER'): the description of the input has no CURRENT_USER in userenv of [database.session]"), "{missing}");
    let none = refused("[database]\nkind = \"oracle:23\"\nplsql = \"interpreter\"\n", "SQL{EXECUTE BEGIN :N := LENGTH(USER); END;}. DISPLAY N.");
    assert!(none.contains("not supported without a database: USER: the description of the input has no [database.session]"), "{none}");
    let round = refused(
        "[database]\nkind = \"oracle:23\"\nplsql = \"interpreter\"\n[database.session]\nuserenv = { CURRENT_SCHEMA = \"APP\" }\n",
        "SQL{EXECUTE BEGIN :N := LENGTH(USER); END;}. DISPLAY N.",
    );
    assert!(round.contains("USER: the description of the input has no user in [database.session]"), "{round}");
    let round = refused(
        "[database]\nkind = \"oracle:23\"\nplsql = \"interpreter\"\n[database.session]\nuserenv = { CURRENT_SCHEMA = \"APP\" }\n",
        "SQL{EXECUTE BEGIN :N := LENGTH(SYS_CONTEXT('USERENV','SESSION_USER')); END;}. DISPLAY N.",
    );
    assert!(round.contains("has no SESSION_USER in userenv and no user in [database.session]"), "{round}");
    let round = refused(
        "[database]\nkind = \"oracle:23\"\nplsql = \"interpreter\"\n[database.session]\nuserenv = { CURRENT_SCHEMA = \"APP\" }\n",
        "SQL{EXECUTE BEGIN :N := LENGTH(UID); END;}. DISPLAY N.",
    );
    assert!(round.contains("UID: the description of the input has no uid in [database.session]"), "{round}");
}

/// Pro*COBOL with `plsql = "interpreter"` without a database: the statements of SQL of a block
/// with cursors or dynamic SQL go to the answers of the description of the input, found by their
/// text as the block has it and by the values of their placeholders (docs/using/input/interpreters.md, "The interpreter
/// of PL/SQL").
#[test]
fn cursors_and_dynamic_sql_by_the_interpreter() {
    const INTERPRETER: &str = "[database]\nkind = \"oracle:23\"\nplsql = \"interpreter\"\n";
    let run = |toml: &str, procedure: &str| {
        let (out, result, _) = outcome_for(&format!("{toml}{INTERPRETER}"), &source(procedure), true);
        (out, result)
    };
    // An explicit cursor: its query is an answer with rows; FETCH takes them in order.
    let query = answer("SELECT NAME FROM CUST", "rows = [['abc']]");
    let cursor = "MOVE 'x' TO NAME.
        SQL{EXECUTE DECLARE CURSOR c IS SELECT NAME FROM CUST; BEGIN
        OPEN c; FETCH c INTO :NAME; CLOSE c; END;}. DISPLAY NAME.";
    assert_eq!(run(&query, cursor), ("abc  \n".to_string(), Ok(0)));
    // A host bind variable in the query of a cursor; the answer is chosen by its value.
    let query = answer("SELECT NAME FROM CUST WHERE N = :N", "with = { N = 2 }\nrows = [['two']]\nrepeat = true");
    let cursor = "MOVE 2 TO N. MOVE 'x' TO NAME.
        SQL{EXECUTE DECLARE CURSOR c IS SELECT NAME FROM CUST WHERE N = :N; BEGIN
        OPEN c; FETCH c INTO :NAME; CLOSE c; END;}. DISPLAY NAME.";
    assert_eq!(run(&query, cursor), ("two  \n".to_string(), Ok(0)));
    // A cursor parameter in its query is a name of PL/SQL, which only a database tells from a
    // column (as in any statement of SQL of a block without a database).
    let (_, result) = run("", "SQL{EXECUTE DECLARE CURSOR c(p NUMBER) IS SELECT NAME FROM CUST WHERE N = p; BEGIN OPEN c(2); CLOSE c; END;}.");
    assert!(result.as_ref().is_err_and(|e| e.contains("the name P of PL/SQL in a statement of SQL")), "{result:?}");
    // EXECUTE IMMEDIATE: the text of the dynamic SQL, its placeholders and their values.
    let dynamic = answer("SELECT NAME FROM CUST WHERE N = :N", "with = { N = 3 }\nrows = [['thr']]");
    let block = "MOVE 3 TO N. MOVE 'x' TO NAME.
        SQL{EXECUTE DECLARE v VARCHAR2(5); BEGIN
        EXECUTE IMMEDIATE 'SELECT NAME FROM CUST WHERE N = :N' INTO v USING :N;
        :NAME := v; END;}. DISPLAY NAME.";
    assert_eq!(run(&dynamic, block), ("thr  \n".to_string(), Ok(0)));
    let dynamic = answer("UPDATE T SET S = :S WHERE K = :K", "with = { S = 'x', K = 2 }\nsqlcode = 0\nrow-count = 1");
    let block = "MOVE 2 TO N. MOVE 'x' TO NAME.
        SQL{EXECUTE DECLARE v NUMBER; BEGIN
        EXECUTE IMMEDIATE 'UPDATE T SET S = :S WHERE K = :K' USING :NAME, :N;
        v := SQL%ROWCOUNT; :N := v; END;}. DISPLAY N.";
    assert_eq!(run(&dynamic, block), ("+0001\n".to_string(), Ok(0)));
    // OPEN FOR a string of SQL: the answer is the query of the dynamic string.
    let dynamic = answer("SELECT NAME FROM CUST", "rows = [['xyz']]");
    let block = "MOVE 'x' TO NAME.
        SQL{EXECUTE DECLARE cv SYS_REFCURSOR; s VARCHAR2(100); BEGIN
        s := 'SELECT NAME FROM CUST'; OPEN cv FOR s; FETCH cv INTO :NAME; CLOSE cv; END;}. DISPLAY NAME.";
    assert_eq!(run(&dynamic, block), ("xyz  \n".to_string(), Ok(0)));
    // A dynamic PL/SQL block runs in the interpreter, and its SQL goes to the answers.
    let dynamic = answer("UPDATE T SET S = 'y'", "sqlcode = 0\nrow-count = 2");
    let block = "MOVE 0 TO N.
        SQL{EXECUTE BEGIN
        EXECUTE IMMEDIATE 'BEGIN UPDATE T SET S = ''y''; :r := SQL%ROWCOUNT; END;' USING OUT :N;
        END;}. DISPLAY N.";
    assert_eq!(run(&dynamic, block), ("+0002\n".to_string(), Ok(0)));
}

/// Pro*COBOL with `plsql = "interpreter"` without a database: %ROWTYPE of a table and of a
/// cursor from the answers of the description of the input, which give their columns (`columns`,
/// docs/using/input/interpreters.md, "The interpreter of PL/SQL"), and SELECT INTO and FETCH into the record.
#[test]
fn rowtype_by_the_interpreter_with_answers() {
    const INTERPRETER: &str = "[database]\nkind = \"oracle:23\"\nplsql = \"interpreter\"\n";
    let run = |toml: &str, procedure: &str| {
        let (out, result, _) = outcome_for(&format!("{toml}{INTERPRETER}"), &source(procedure), true);
        (out, result)
    };
    let table = answer(
        "SELECT * FROM CUST",
        "columns = [{ name = \"ID\", oracle-type = 2, oracle-length = 22, precision = 4, scale = 0 }, { name = \"NAME\", oracle-type = 1, oracle-length = 10 }]",
    );
    let select = answer("SELECT ID, NAME INTO R FROM CUST", "rows = [[1, 'one']]");
    let block = "MOVE 'x' TO NAME.
        SQL{EXECUTE DECLARE R CUST%ROWTYPE; BEGIN
        SELECT ID, NAME INTO R FROM CUST; :NAME := R.ID || '|' || R.NAME; END;}. DISPLAY NAME.";
    assert_eq!(run(&format!("{table}{select}"), block), ("1|one\n".to_string(), Ok(0)));
    // cursor%ROWTYPE: the fields are the aliases of the columns answer; FETCH gives the record
    // its row from the answer of the query.
    let columns = answer(
        "SELECT ID AS X, NAME AS Y FROM CUST",
        "columns = [{ name = \"X\", oracle-type = 2, oracle-length = 22 }, { name = \"Y\", oracle-type = 1, oracle-length = 10 }]",
    );
    let rows = answer("SELECT ID AS X, NAME AS Y FROM CUST", "rows = [[7, 'seven']]");
    let cursor = "MOVE 'x' TO NAME.
        SQL{EXECUTE DECLARE CURSOR c IS SELECT ID AS X, NAME AS Y FROM CUST; R c%ROWTYPE; BEGIN
        OPEN c; FETCH c INTO R; CLOSE c; IF R.X = 7 THEN :NAME := R.Y; END IF; END;}. DISPLAY NAME.";
    assert_eq!(run(&format!("{columns}{rows}"), cursor), ("seven\n".to_string(), Ok(0)));
    // Without an answer with columns, %ROWTYPE is refused with the reason.
    let (_, result) = run("", "SQL{EXECUTE DECLARE R CUST%ROWTYPE; BEGIN NULL; END;}.");
    let why = result.unwrap_err();
    assert!(why.contains("%ROWTYPE of CUST without a database") && why.contains("no answer with columns for SELECT * FROM CUST"), "{why}");
}

/// Pro*COBOL: a host table passed to a block of PL/SQL is a PL/SQL table of `INDEX BY
/// BINARY_INTEGER`, whose elements `:T(i)` the block reads and writes (Pro*COBOL Programmer's
/// Guide 10.2, 6-10 to 6-13). The interpreter of PL/SQL does the same, without a database with
/// the answers of its statements (`tests/oracle/hosttab` has it with Oracle Database Free).
#[test]
fn host_tables_in_blocks_by_the_interpreter() {
    const INTERPRETER: &str = "[database]\nkind = \"oracle:23\"\nplsql = \"interpreter\"\n";
    let run = |toml: &str, procedure: &str| {
        let (out, result, _) = outcome_for(&format!("{toml}{INTERPRETER}"), &source(procedure), true);
        (out, result)
    };
    // CHARF (PIC X) is a CHAR of the bytes of the element (19c, 4.1.2.2 GUID-C6E97CC3, 6.6
    // GUID-F737A34F; T0387, T0391), and a value which OCI bound keeps the length
    // it has: an element goes with its trailing blanks (PICX=CHARF, 14-25), so LENGTH(:1(3)) of
    // "c  " is 3 (T0352).
    let block = "MOVE 'a' TO NAMES(1) MOVE 'b' TO NAMES(2) MOVE 'c' TO NAMES(3).
        SQL{EXECUTE BEGIN :NAMES(2) := :NAMES(1); :N := LENGTH(:NAMES(3)); END;}.
        DISPLAY NAMES(1) NAMES(2) NAMES(3) N.";
    assert_eq!(run("", block), ("a  a  c  +0003\n".to_string(), Ok(0)));
    // A number table is a table of NUMBER.
    let numbers = "MOVE 1 TO NUMS(1) MOVE 2 TO NUMS(2) MOVE 3 TO NUMS(3).
        SQL{EXECUTE BEGIN :NUMS(2) := :NUMS(1) + 5; :N := :NUMS(2) * 2; END;}.
        DISPLAY NUMS(1) NUMS(2) NUMS(3) N.";
    assert_eq!(run("", numbers), ("+0001+0006+0003+0012\n".to_string(), Ok(0)));
    // Reading an element which the host table does not have is NO_DATA_FOUND; writing one is
    // ORA-06513 when the block gives the host table back, and none is given back then.
    let read = "SQL{EXECUTE BEGIN :NAMES(1) := :NAMES(1); :N := LENGTH(:NAMES(4)); END;}.
        DISPLAY SQLCODE. DISPLAY SQLERRMC(1:SQLERRML).";
    let (out, result) = run("", read);
    assert_eq!((out.as_str(), result), ("-0000001403\nORA-01403: no data found\nORA-06512: at line 1\nHelp: https://docs.oracl\n", Ok(0)));
    let write = "MOVE 9 TO N. MOVE 'a' TO NAMES(1).
        SQL{EXECUTE BEGIN :NAMES(4) := :NAMES(1); :N := 7; END;}.
        DISPLAY SQLCODE N. DISPLAY SQLERRMC(1:SQLERRML).";
    let (out, result) = run("", write);
    assert_eq!(
        (out.as_str(), result),
        ("-0000006513+0009\nORA-06513: PL/SQL: index for PL/SQL table out-of-range for host langua\n", Ok(0))
    );
    // An element in a statement of SQL of the block: as a value, and as the target of INTO.
    let select = "MOVE 'b' TO NAMES(2).
        SQL{EXECUTE BEGIN SELECT LENGTH(:NAMES(2)) INTO :N FROM DUAL; END;}. DISPLAY N.";
    let toml = answer("SELECT LENGTH(:NAMES(2)) INTO :N FROM DUAL", "with = { 'NAMES(2)' = 'b' }\nrows = [[1]]");
    assert_eq!(run(&toml, select), ("+0001\n".to_string(), Ok(0)));
    let into = "MOVE 3 TO NUMS(1).
        SQL{EXECUTE BEGIN SELECT 42 INTO :NUMS(1) FROM DUAL; :N := :NUMS(1) + 1; END;}.
        DISPLAY NUMS(1) N.";
    let toml = answer("SELECT 42 INTO :NUMS(1) FROM DUAL", "rows = [[42]]");
    assert_eq!(run(&toml, into), ("+0042+0043\n".to_string(), Ok(0)));
    // BULK COLLECT INTO the host table whole (LR 23, ch. 13): a PL/SQL table of INDEX BY
    // BINARY_INTEGER, whose elements 1 to n the host table gets.
    let bulk = "SQL{EXECUTE BEGIN SELECT N BULK COLLECT INTO :NUMS FROM T; :N := SQL%ROWCOUNT; END;}.
        DISPLAY NUMS(1) NUMS(2) NUMS(3) N.";
    let toml = answer("SELECT N BULK COLLECT INTO :NUMS FROM T", "rows = [[1], [2], [3]]");
    assert_eq!(run(&toml, bulk), ("+0001+0002+0003+0003\n".to_string(), Ok(0)));
    let insert = "MOVE 1 TO NUMS(1) MOVE 'b' TO NAMES(2).
        SQL{EXECUTE BEGIN INSERT INTO T (K, V) VALUES (:NUMS(1), :NAMES(2)); END;}. DISPLAY SQLCODE.";
    let toml = answer("INSERT INTO T (K, V) VALUES (:NUMS(1), :NAMES(2))", "with = { 'NUMS(1)' = 1, 'NAMES(2)' = 'b' }\nsqlcode = 0\nrow-count = 1");
    assert_eq!(run(&toml, insert), ("+0000000000\n".to_string(), Ok(0)));
    // With PICX=VARCHAR2 a PIC X host table is a table of VARCHAR2(8000): it does not pad what
    // is assigned to an element, and LENGTH(:NAMES(2)) is 2 (measured on Oracle Database Free
    // 23.26.4: :1(2) := 'ZZ' gives back "ZZ").
    let varchar = "MOVE 'a' TO NAMES(1) MOVE 'b' TO NAMES(2).
        SQL{EXECUTE BEGIN :NAMES(2) := 'ZZ'; :N := LENGTH(:NAMES(2)); END;}.
        DISPLAY NAMES(2) N.";
    let options = OracleOptions { picx: cobaltite_rules::oracle::Picx::Varchar2, ..Default::default() };
    let (out, result, _) = outcome_with(INTERPRETER, &source(varchar), Some(options));
    assert_eq!((out.as_str(), result), ("ZZ +0002\n", Ok(0)));
}

/// Pro*COBOL with `plsql = "interpreter"`: a CHARF host variable (PIC X with PICX=CHARF, the
/// default) and an element of a CHARF host table are a CHAR of the bytes of the item in a block,
/// as the database path binds them ("Oracle reads the number of bytes specified for the input host
/// variable", Pro*COBOL Programmer's Guide 19c, 4.1.2.2 GUID-C6E97CC3; a table of them "can only be
/// mapped to PL/SQL tables of type CHAR", 6.6 GUID-F737A34F; T0387, T0391), and as Oracle Database
/// Free 23.26.4 has them (ledger T0384-afc.out): the value as it came, with its blanks; a shorter
/// value which the block gives padded to the bytes; compared blank-padded. A longer one is
/// ORA-06502, which is USQ051 (6.1.3.2 GUID-EDB24807): refused by default, the SQLCODE of the
/// database with `measured`; a handler of the block takes it. Without `connect` the interpreter
/// stands for a database in AL32UTF8 and counts the bytes in it (T0455); with NLS_LANG in another
/// set than the database (JA16SJIS here), USQ051 refuses a block which may give such a bind a
/// value before it runs by default, and the interpreter at `measured`, as Oracle then gives PL/SQL
/// a larger CHAR, which no manual sizes; a block which only reads such a bind runs.
#[test]
fn charf_host_variables_by_the_interpreter_guid_c6e97cc3() {
    const INTERPRETER: &str = "[database]\nkind = \"oracle:23\"\nplsql = \"interpreter\"\n";
    let run = |toml: &str, procedure: &str| {
        let (out, result, _) = outcome_for(&format!("{toml}{INTERPRETER}"), &source(procedure), true);
        (out, result)
    };
    // NAME is PIC X(5), NAMES PIC X(3) OCCURS 3.
    let lengths = "MOVE 'ab' TO NAME. SQL{EXECUTE BEGIN :N := LENGTH(:NAME); :NAME := 'q'; :I := LENGTH(:NAME); END;}. DISPLAY NAME N I.";
    assert_eq!(run("", lengths), ("q    +0005+0005\n".to_string(), Ok(0)));
    let compared = "MOVE 'ab' TO NAME. SQL{EXECUTE BEGIN :N := CASE WHEN :NAME = 'ab' THEN 1 ELSE 0 END; END;}. DISPLAY N.";
    assert_eq!(run("", compared), ("+0001\n".to_string(), Ok(0)));
    let table = "MOVE 'a' TO NAMES(1) MOVE 'b' TO NAMES(2) MOVE 'c' TO NAMES(3).
        SQL{EXECUTE BEGIN :NAMES(2) := 'z'; :N := LENGTH(:NAMES(2)); END;}.
        DISPLAY NAMES(1) NAMES(2) NAMES(3) N.";
    assert_eq!(run("", table), ("a  z  c  +0003\n".to_string(), Ok(0)));
    let handled = "MOVE 'ab' TO NAME. MOVE 0 TO N. SQL{EXECUTE BEGIN :NAME := 'abcdef'; EXCEPTION WHEN VALUE_ERROR THEN :N := 9; END;}. DISPLAY NAME N SQLCODE.";
    assert_eq!(run("", handled), ("ab   +0009+0000000000\n".to_string(), Ok(0)));
    // A longer value: USQ051 after the block by default, its SQLCODE with `measured`.
    let point = "USQ051 unspecified.sql.block-charf-longer";
    let longer = "MOVE 'ab' TO NAME. SQL{EXECUTE BEGIN :NAME := 'abcdef'; END;}. DISPLAY NAME SQLCODE.";
    let (out, result) = run("", longer);
    assert_eq!(out, "");
    assert!(result.as_ref().is_err_and(|e| e.contains("ended with ORA-06502 of a buffer or host bind array too small") && e.contains(point)), "{result:?}");
    let (out, result) = with_unspecified("USQ051=measured", || run("", longer));
    assert_eq!((out.as_str(), result), ("ab   -0000006502\n", Ok(0)));
    let element = "MOVE 'a' TO NAMES(1). SQL{EXECUTE BEGIN :NAMES(1) := 'abcd'; END;}. DISPLAY NAMES(1) SQLCODE.";
    let (out, result) = run("", element);
    assert_eq!(out, "");
    assert!(result.as_ref().is_err_and(|e| e.contains("ended with ORA-06502 of a buffer or host bind array too small") && e.contains(point)), "{result:?}");
    let (out, result) = with_unspecified("USQ051=measured", || run("", element));
    assert_eq!((out.as_str(), result), ("a  -0000006502\n", Ok(0)));
    // NLS_LANG in JA16SJIS: USQ051 before the block by default, the interpreter with `measured`,
    // for a variable, a table and CALL; a block which only reads them runs.
    let japanese = "environment = { NLS_LANG = \"JAPANESE_JAPAN.JA16SJIS\" }\n";
    let before = "with NLS_LANG in another character set than the database";
    let not_sized = "not supported yet in PL/SQL: a CHARF host variable or host table which the block may give a value, with NLS_LANG in JA16SJIS";
    let given = "DISPLAY 'BEFORE'. SQL{EXECUTE BEGIN :NAME := 'q'; END;}. DISPLAY NAME.";
    let given_table = "DISPLAY 'BEFORE'. SQL{EXECUTE BEGIN :NAMES(1) := 'q'; END;}. DISPLAY NAMES(1).";
    let call = "MOVE \"CREATE OR REPLACE PROCEDURE CBL_GIVES(X OUT CHAR) IS BEGIN X := 'q'; END;\" TO Q. SQL{EXECUTE IMMEDIATE :Q}. DISPLAY 'BEFORE'. SQL{CALL CBL_GIVES(:NAME)}. DISPLAY NAME.";
    for procedure in [given, given_table, call] {
        let (out, result) = run(japanese, procedure);
        assert_eq!(out, "BEFORE\n", "{procedure}");
        assert!(result.as_ref().is_err_and(|e| e.contains(before) && e.contains(point)), "{procedure}: {result:?}");
        let (out, result) = with_unspecified("USQ051=measured", || run(japanese, procedure));
        assert_eq!(out, "BEFORE\n", "{procedure}");
        assert!(result.as_ref().is_err_and(|e| e.contains(not_sized)), "{procedure}: {result:?}");
    }
    let read = "MOVE 'ab' TO NAME. MOVE 'a' TO NAMES(1). SQL{EXECUTE BEGIN :N := LENGTH(:NAME); :I := LENGTH(:NAMES(1)); END;}. DISPLAY N I.";
    assert_eq!(run(japanese, read), ("+0005+0003\n".to_string(), Ok(0)));
}

/// USQ056: with `plsql = "interpreter"` and NLS_LANG in another character set than the database
/// (US7ASCII here, at the AL32UTF8 for which the interpreter stands without `connect`), a block
/// gives a text bind variable a value longer than the bind of the client, 8191 bytes of US7ASCII.
/// Oracle Database Free 23.26.4 gives it back cut to them without an error, which no manual tells
/// (OCI Programmer's Guide 19c, GUID-2A4C92CD; T0455). Refused by default after the block, before
/// the host variables get a value; with `measured` cut as Oracle does.
#[test]
fn a_text_bind_cut_usq056() {
    let toml = "environment = { NLS_LANG = \"AMERICAN_AMERICA.US7ASCII\" }\n[database]\nkind = \"oracle:23\"\nplsql = \"interpreter\"\n";
    // With PICX=VARCHAR2 a PIC X host variable is a text bind (Pro*COBOL Programmer's Guide 10.2,
    // 14-25); BIG takes the 8191 bytes of the cut value.
    let run = |procedure: &str| {
        let text = source(procedure).replace("01 C PIC", "01 BIG PIC X(9000).\n01 C PIC");
        let (out, result, _) = outcome_with(toml, &text, Some(OracleOptions { picx: cobaltite_rules::oracle::Picx::Varchar2, ..Default::default() }));
        (out, result)
    };
    let cut = "DISPLAY 'BEFORE'. SQL{EXECUTE BEGIN :BIG := RPAD('a', 8192, 'b'); END;}. DISPLAY BIG(8190:3) '|' SQLCODE.";
    let (out, result) = run(cut);
    assert_eq!(out, "BEFORE\n");
    let why = result.unwrap_err();
    assert!(why.contains("gave a text bind variable a value of 8192 bytes") && why.contains("cut to the 8191 bytes of the bind of the client") && why.contains(&unspecified_text("USQ056", None)), "{why}");
    let (out, result) = with_unspecified("USQ056=measured", || run(cut));
    assert_eq!((out.as_str(), result), ("BEFORE\nbb |+0000000000\n", Ok(0)));
    // Within the bind of the client: no point.
    let within = "SQL{EXECUTE BEGIN :BIG := RPAD('a', 8191, 'b'); END;}. DISPLAY BIG(8190:3) '|' SQLCODE.";
    assert_eq!(run(within), ("bb |+0000000000\n".to_string(), Ok(0)));
}

/// USQ056 at a block of dynamic SQL with host tables without ARRAYLEN ... EXECUTE, which is
/// executed once for each element (Pro*COBOL Programmer's Guide 10.2, 6-13; 19c, 4.1.2.2
/// GUID-C6E97CC3): each time that cuts a text bind (OCI Programmer's Guide 19c, GUID-2A4C92CD;
/// T0455) is refused by default before its elements get the cut value; with `measured` cut.
#[test]
fn a_text_bind_cut_once_for_each_element_usq056() {
    let toml = "other-sql = { sqlcode = 0 }\nenvironment = { NLS_LANG = \"AMERICAN_AMERICA.US7ASCII\" }\n[database]\nkind = \"oracle:23\"\nplsql = \"interpreter\"\n";
    // The mock answers PREPARE; the block goes to the interpreter.
    // PICX=VARCHAR2 makes the PIC X elements text binds (14-25).
    let run = |procedure: &str| {
        let text = source(procedure).replace("01 C PIC", "01 BIGS. 05 BT PIC X(9000) OCCURS 2.\n01 C PIC");
        let (out, result, _) = outcome_with(toml, &text, Some(OracleOptions { picx: cobaltite_rules::oracle::Picx::Varchar2, ..Default::default() }));
        (out, result)
    };
    let block = |n: u32| {
        format!("MOVE \"BEGIN :A := RPAD('a', {n}, 'b'); END;\" TO Q. DISPLAY 'BEFORE'. SQL{{PREPARE S FROM :Q}}. SQL{{EXECUTE S USING :BT}}. DISPLAY BT(1)(8190:3) BT(2)(8190:3) '|' SQLCODE.")
    };
    let (out, result) = run(&block(8192));
    assert_eq!(out, "BEFORE\n");
    let why = result.unwrap_err();
    assert!(why.contains("gave a text bind variable a value of 8192 bytes") && why.contains("cut to the 8191 bytes of the bind of the client") && why.contains(&unspecified_text("USQ056", None)), "{why}");
    let (out, result) = with_unspecified("USQ056=measured", || run(&block(8192)));
    assert_eq!((out.as_str(), result), ("BEFORE\nbb bb |+0000000000\n", Ok(0)));
    assert_eq!(run(&block(8191)), ("BEFORE\nbb bb |+0000000000\n".to_string(), Ok(0)));
}

/// Pro*COBOL: a block of PL/SQL which gives back NULL, `{ null = true }` in `sets`. With an
/// indicator the host variable is left and the indicator is -1 (G 6-2, 6-9); without one it is
/// ORA-01405 with SQLSTATE 22002 whatever UNSAFE_NULL is (14-30), and as the manual does not tell
/// what the other host variables of the block get then, none is set and they are not known.
#[test]
fn blocks_which_give_back_null() {
    let run = |toml: &str, procedure: &str| outcome_for(toml, &source(procedure), true);
    let block = "MOVE 'x' TO NAME MOVE 0 TO I MOVE 7 TO N. SQL{EXECUTE BEGIN :NAME:I := NULL; :N := 8; END;}. DISPLAY NAME I N SQLCODE.";
    let toml = answer("EXECUTE BEGIN :NAME:I := NULL; ...", "sqlcode = 0\nsets = { NAME = { null = true }, N = 8 }");
    let (out, result, _) = run(&toml, block);
    assert_eq!((out.as_str(), result), ("x    -0001+0008+0000000000\n", Ok(0)));
    // A value sets the indicator to 0 again.
    let again = "MOVE -1 TO I. SQL{EXECUTE BEGIN :NAME:I := 'y'; END;}. DISPLAY NAME I.";
    let (out, result, _) = run(&answer("EXECUTE BEGIN :NAME:I := 'y'; END;", "sqlcode = 0\nsets = { NAME = 'y' }"), again);
    assert_eq!((out.as_str(), result), ("y    +0000\n", Ok(0)));
    // Without an indicator.
    let bare = "MOVE 7 TO N. SQL{EXECUTE BEGIN :NAME := NULL; :N := 8; END;}. DISPLAY SQLCODE ' ' SQLSTATE.";
    let toml = answer("EXECUTE BEGIN :NAME := NULL; ...", "sqlcode = 0\nsets = { NAME = { null = true }, N = 8 }");
    let (out, result, _) = run(&toml, bare);
    assert_eq!((out.as_str(), result), ("-0000001405 22002\n", Ok(0)));
    let (_, result, _) = run(&toml, &format!("{bare} DISPLAY N."));
    let why = result.unwrap_err();
    assert!(why.contains("ORA-01405, which the manual does not tell (Pro*COBOL Programmer's Guide 10.2, 14-30)") && why.contains(&unspecified_text("USQ034", None)), "{why}");
    // A block of dynamic SQL gives it back through USING (9-22).
    let dynamic = "MOVE 'BEGIN :A := NULL; END;' TO Q MOVE 0 TO I. SQL{PREPARE S FROM :Q}. SQL{EXECUTE S USING :NAME:I}. DISPLAY I SQLCODE.";
    let (out, result, _) = run(&format!("other-sql = {{ sqlcode = 0 }}\n{}", answer("BEGIN :A := NULL; END;", "sqlcode = 0\nsets = { A = { null = true } }")), dynamic);
    assert_eq!((out.as_str(), result), ("-0001+0000000000\n", Ok(0)));
    // Only for Pro*COBOL, and only `{ null = true }`.
    let call = "SQL{CALL P(:NAME)}.";
    let (_, result, _) = outcome_for(&answer("CALL P(:NAME)", "sqlcode = 0\nsets = { NAME = { null = true } }"), &source(call), false);
    assert!(result.as_ref().is_err_and(|e| e.contains("{ null = true } in `sets`, which is for Pro*COBOL")), "{result:?}");
    let wrong = Description::parse(&format!("format = 1\n{}", answer("CALL P(:NAME)", "sqlcode = 0\nsets = { NAME = { null = false } }")), "in.toml", Path::new("")).map(|_| ()).unwrap_err().to_string();
    assert!(wrong.contains("NAME can be { null = true }, but not { null = false }"), "{wrong}");
}

/// Pro*COBOL: a block which gives a host variable a text longer than it. The Pro*COBOL
/// Programmer's Guide tells that it is cut with no exception and that the indicator gets its
/// length (26, 6.1.3.2 and 6.5.2; 8.0.5, 10.2, 12.2 and 19 the same), but not whether SQLWARN and
/// SQLSTATE 01004 tell it, so it is refused; from the interpreter of PL/SQL as well, see
/// `blocks_of_pl_sql_by_the_interpreter`.
#[test]
fn blocks_which_give_back_a_text_too_long() {
    let run = |toml: &str, procedure: &str| outcome_for(toml, &source(procedure), true);
    let block = "MOVE 0 TO I. SQL{EXECUTE BEGIN :NAME:I := 'abcdef'; END;}. DISPLAY NAME I.";
    let toml = answer("EXECUTE BEGIN :NAME:I := 'abcdef'; END;", "sqlcode = 0\nsets = { NAME = 'abcdef' }");
    let (_, result, _) = run(&toml, block);
    assert!(result.as_ref().is_err_and(|e| e.contains(TOO_LONG_FROM_A_BLOCK)), "{result:?}");
    // One which fits is no truncation.
    let toml = answer("EXECUTE BEGIN :NAME:I := 'abcdef'; END;", "sqlcode = 0\nsets = { NAME = 'abcde' }");
    let (out, result, _) = run(&toml, block);
    assert_eq!((out.as_str(), result), ("abcde+0000\n", Ok(0)));
}

const TOO_LONG_FROM_A_BLOCK: &str = "the block gives \"abcdef\" to :NAME, which has 5 bytes: the Pro*COBOL Programmer's Guide (26, 6.1.3.2 and 6.5.2";

/// A host variable in START WITH of Oracle (G E-60) is one of the statement.
#[test]
fn start_with() {
    let get = "MOVE 7 TO N. SQL{SELECT NAME INTO :NAME FROM T START WITH N = :N CONNECT BY PRIOR A = B}. DISPLAY NAME.";
    let (out, result, d) = outcome_for(&answer("SELECT ... FROM T START WITH ...", "rows = [['x']]"), &source(get), true);
    assert_eq!((out.as_str(), result), ("x    \n", Ok(0)));
    assert_eq!(d.statements()[0].values, [(":N".to_string(), Some("7".to_string()))]);
}

/// Pro*COBOL: EXECUTE IMMEDIATE with its text without quotes (G E-32), and with a host
/// variable without its colon (G 10-17).
#[test]
fn execute_immediate_of_pro_cobol() {
    let run = |procedure: &str| {
        let (out, result, d) = outcome_for("other-sql = { sqlcode = 0 }", &source(procedure), true);
        assert_eq!((out.as_str(), &result), ("+0000000000\n", &Ok(0)), "{procedure}");
        d.statements()[0].executes.clone().unwrap()
    };
    assert_eq!(run("SQL{EXECUTE IMMEDIATE DELETE FROM T WHERE A = 1}. DISPLAY SQLCODE."), "DELETE FROM T WHERE A = 1");
    assert_eq!(run("MOVE 'DELETE FROM U' TO Q. SQL{EXECUTE IMMEDIATE Q}. DISPLAY SQLCODE."), "DELETE FROM U");
    refused("SQL{EXECUTE IMMEDIATE Q}.", "not supported: Q, as a host variable without its colon is one only for Pro*COBOL");
}

/// EXEC ORACLE OPTION (G 14-5): those which only tell how the precompiler works are left out, the
/// others refuse the program, also in the DATA DIVISION.
#[test]
fn oracle_options() {
    let option = |o: &str| format!("EXEC ORACLE OPTION ({o}) END-EXEC.");
    let ok = format!("{} DISPLAY 'A'. {}", option("RELEASE_CURSOR=YES"), option("HOLD_CURSOR = NO"));
    let (out, result, _) = outcome_for("", &source(&ok), true);
    assert_eq!((out.as_str(), result), ("A\n", Ok(0)));
    refused(&option("CLOSE_ON_COMMIT=YES"), "not supported: EXEC ORACLE OPTION (CLOSE_ON_COMMIT=YES), as Pro*COBOL takes CLOSE_ON_COMMIT only on its command line or in a configuration file (Pro*COBOL Programmer's Guide 10.2, 14-11)");
    refused(&option("COMMON_PARSER=YES"), "not supported: EXEC ORACLE OPTION (COMMON_PARSER=YES), as Pro*COBOL takes COMMON_PARSER only on its command line or in a configuration file (Pro*COBOL Programmer's Guide 11.1, 14-13)");
    // FORMAT, IRECLEN and ORECLEN: "Cannot be entered inline" (26, GUID-B054DAC4, GUID-251BA944,
    // GUID-0CB1B401; 10.2, 14-16, 14-19, 14-24). COMP5 is refused anywhere (10.2, A96113-04, 2-2).
    refused(&option("FORMAT=VARIABLE"), "not supported: EXEC ORACLE OPTION (FORMAT=VARIABLE), as Pro*COBOL takes FORMAT only on its command line or in a configuration file (Pro*COBOL Programmer's Guide 10.2, 14-16; 26, GUID-B054DAC4)");
    refused(&option("FORMAT=ANSI"), "EXEC ORACLE OPTION (FORMAT=ANSI), as Pro*COBOL takes FORMAT only on its command line");
    refused(&option("IRECLEN=132"), "EXEC ORACLE OPTION (IRECLEN=132), as Pro*COBOL takes IRECLEN only on its command line or in a configuration file (Pro*COBOL Programmer's Guide 10.2, 14-19; 26, GUID-251BA944)");
    refused(&option("ORECLEN=132"), "EXEC ORACLE OPTION (ORECLEN=132), as Pro*COBOL takes ORECLEN only on its command line or in a configuration file (Pro*COBOL Programmer's Guide 10.2, 14-24; 26, GUID-0CB1B401)");
    refused(&option("COMP5=YES"), "EXEC ORACLE OPTION (COMP5=YES): not supported: the option COMP5 of Pro*COBOL, as only the Getting Started for Windows describes it (10.2, A96113-04, 2-2;");
    refused(&option("COMP5=NO"), "EXEC ORACLE OPTION (COMP5=NO): not supported: the option COMP5 of Pro*COBOL");
    // Those which do nothing take only the values of their pages: HOLD_CURSOR and RELEASE_CURSOR
    // {YES | NO}, MAXLITERAL and MAXOPENCURSORS an integer, SQLCHECK {SEMANTICS | FULL | SYNTAX |
    // LIMITED} (Programmer's Guide 19c, 14.7.20 GUID-5E21903D, 14.7.51 GUID-79149A44, 14.7.31
    // GUID-EF5CB1FC, 14.7.32 GUID-19FB4C1D, 14.7.54 GUID-314BF652).
    let ok = format!("{} DISPLAY 'A'. {} {} {}", option("MAXLITERAL=132"), option("RELEASE_CURSOR=1"), option("MAXOPENCURSORS=20"), option("SQLCHECK=LIMITED"));
    let (out, result, _) = outcome_for("", &source(&ok), true);
    assert_eq!((out.as_str(), result), ("A\n", Ok(0)));
    refused(&option("HOLD_CURSOR=MAYBE"), "EXEC ORACLE OPTION (HOLD_CURSOR=MAYBE): HOLD_CURSOR=MAYBE is not one of YES, NO (Programmer's Guide 19c, 14.7.20, GUID-5E21903D)");
    refused(&option("RELEASE_CURSOR=2"), "EXEC ORACLE OPTION (RELEASE_CURSOR=2): RELEASE_CURSOR=2 is not one of YES, NO (Programmer's Guide 19c, 14.7.51, GUID-79149A44)");
    refused(&option("MAXLITERAL=LONG"), "EXEC ORACLE OPTION (MAXLITERAL=LONG): MAXLITERAL=LONG is not a whole number (MAXLITERAL=integer, Programmer's Guide 19c, 14.7.31, GUID-EF5CB1FC)");
    refused(&option("MAXOPENCURSORS=-1"), "MAXOPENCURSORS=-1 is not a whole number (MAXOPENCURSORS=integer, Programmer's Guide 19c, 14.7.32, GUID-19FB4C1D)");
    refused(&option("SQLCHECK=MOST"), "EXEC ORACLE OPTION (SQLCHECK=MOST): SQLCHECK=MOST is not one of SEMANTICS, FULL, SYNTAX, LIMITED, NONE");
    let data = source("DISPLAY 'A'.").replace("01 C PIC", &format!("{}\n01 C PIC", option("SELECT_ERROR=NO")));
    let errors = lowered(&data).unwrap_err();
    assert!(errors.iter().any(|e| e.contains("EXEC ORACLE OPTION (SELECT_ERROR=NO)")), "{errors:?}");
}

/// EXEC ORACLE OPTION by the pages of the options: "Unless the usage notes say otherwise, the option can
/// be entered on the command line, inline, or from a configuration file" (Pro*COBOL Developer's Guide 26,
/// 14.8). Taken, as they do nothing: FIPS (14.8.18), FILE_ID (14.8.17), STMT_CACHE (14.8.55), LITDELIM
/// (14.8.26), the defaults of DB2_ARRAY (14.8.10), MAX_ROW_INSERT (14.8.30), PICN_ENDIAN (14.8.42) and
/// OUTLINE (14.8.39), PLAN_FIXED (14.8.47), and INCLUDE= empty, which adds no folder (19c, 14.7.24,
/// GUID-FEDE115B). Refused: INCLUDE= with a folder, which holds for the EXEC SQL INCLUDE after it; those
/// which "Cannot be entered inline" (14.8.1,
/// 14.8.3, 14.8.4, 14.8.9, 14.8.21, 14.8.23, 14.8.27, 14.8.28, 14.8.35, 14.8.36, 14.8.41, 14.8.58),
/// CWH_SQL99, a "command-line option" (11.2, E-18), the values which change what a program does, OUTLINE
/// other than NO, as it needs SQLCHECK=SEMANTICS (14.8.39), SELECT_ERROR and DEFINE, whose scope inline is
/// positional (26, 14.6; 10.2, 14-7), options of a later release (11.1, 14-13), PLAN_RUN=YES, which executes a plan baseline
/// with SQLCHECK=FULL (14.8.46, 14.8.44), ambiguous abbreviations (26, 14.3)
/// and names which are no option (26, Table 14-2); an abbreviation is the option it stands for (26,
/// 14.3). The password of USERID is not shown.
#[test]
fn inline_options_by_table_14_2() {
    let option = |o: &str| format!("EXEC ORACLE OPTION ({o}) END-EXEC.\n");
    let taken = ["FIPS=YES", "FILE_ID=7", "STMT_CACHE=20", "LITDELIM=APOST", "DB2_ARRAY=NO", "MAX_ROW_INSERT=0", "PICN_ENDIAN=BIG", "OUTLINE=NO", "PLAN_FIXED=NO", "IMPLICIT_SVPT=NO", "INCLUDE="];
    let all: String = taken.iter().map(|o| option(o)).collect();
    let (out, result, _) = outcome_for("", &source(&format!("{all} DISPLAY 'A'.")), true);
    assert_eq!((out.as_str(), result), ("A\n", Ok(0)));
    for (name, page) in [
        ("ASACC=YES", "26, 14.8.1; 10.2, 14-9"),
        ("AUTO_CONNECT=NO", "26, 14.8.3; 10.2, 14-10"),
        ("CHARSET_PICX=DB_CHARSET", "26, 14.8.4; 10.2, 14-10"),
        ("CHARSET_PICN=NCHAR_CHARSET", "26, 14.8.5; 10.2, 14-11"),
        ("DATE_FORMAT=LOCAL", "26, 14.8.9; 10.2, 14-12"),
        ("HOST=COBOL", "26, 14.8.21; 11.1, 14-18"),
        ("INAME=P.PCO", "26, 14.8.23; 11.1, 14-19"),
        ("LNAME=P.LIS", "26, 14.8.27; 10.2, 14-19"),
        ("LRECLEN=132", "26, 14.8.28"),
        ("NLS_LOCAL=NO", "26, 14.8.35; 10.2, 14-23"),
        ("ONAME=P.COB", "26, 14.8.36; 11.1, 14-25"),
        ("PAGELEN=60", "26, 14.8.41; 11.1, 14-28"),
        ("CWH_SQL99=NO", "11.2, E-18, Table 14-2; 26, Table 14-2"),
    ] {
        let key = name.split('=').next().unwrap();
        refused(&option(name), &format!("not supported: EXEC ORACLE OPTION ({name}), as Pro*COBOL takes {key} only on its command line or in a configuration file (Pro*COBOL Programmer's Guide {page})"));
    }
    // The options of what a program does which "Cannot be entered inline" (10.2, 14-9 to 14-31).
    for (name, page) in [
        ("ASSUME_SQLCODE=YES", "10.2, 14-9"),
        ("DBMS=V7", "10.2, 14-13"),
        ("DECLARE_SECTION=YES", "10.2, 14-13"),
        ("DYNAMIC=ANSI", "10.2, 14-14"),
        ("END_OF_FETCH=100", "10.2, 14-14"),
        ("MODE=ANSI", "10.2, 14-22"),
        ("NESTED=NO", "10.2, 14-23"),
        ("PICX=VARCHAR2", "10.2, 14-25"),
        ("THREADS=YES", "10.2, 14-29"),
        ("TYPE_CODE=ANSI", "10.2, 14-29"),
        ("UNSAFE_NULL=YES", "10.2, 14-30"),
        ("VARCHAR=YES", "10.2, 14-31"),
    ] {
        let key = name.split('=').next().unwrap();
        refused(&option(name), &format!("not supported: EXEC ORACLE OPTION ({name}), as Pro*COBOL takes {key} only on its command line or in a configuration file (Pro*COBOL Programmer's Guide {page})"));
    }
    let errors = lowered(&source(&option("USERID=SCOTT/TIGER"))).unwrap_err();
    assert!(errors.iter().any(|e| e.contains("EXEC ORACLE OPTION (USERID=...), as Pro*COBOL takes USERID only on its command line")), "{errors:?}");
    assert!(errors.iter().all(|e| !e.contains("TIGER")), "{errors:?}");
    refused(&option("DB2_ARRAY=YES"), "EXEC ORACLE OPTION (DB2_ARRAY=YES): not supported: the option DB2_ARRAY=YES of Pro*COBOL, as it turns on the array syntax of DB2 in INSERT and SELECT, which Cobaltite does not read (26, 14.8.10; 11.1, 14-13)");
    refused(&option("MAX_ROW_INSERT=10"), "EXEC ORACLE OPTION (MAX_ROW_INSERT=10): not supported: the option MAX_ROW_INSERT=10 of Pro*COBOL, as it buffers that many rows");
    refused(&option("PICN_ENDIAN=OS"), "(26, 14.8.42; 11.1, 14-28)");
    refused(&option("FILE_ID=70000"), "EXEC ORACLE OPTION (FILE_ID=70000): FILE_ID=70000 is not a number from 0 to 65535 (26, 14.8.17)");
    // INCLUDE is allowed inline (Table 14-2) and holds for the EXEC SQL INCLUDE after it, which were
    // copied in before (19c, 14.7.24, GUID-FEDE115B); empty it adds no folder and is taken above.
    refused(&option("INCLUDE=/U/INC"), "not supported: EXEC ORACLE OPTION (INCLUDE=/U/INC), as an inline INCLUDE holds for the EXEC SQL INCLUDE statements after it in the source");
    refused(&option("CONFIG=MY.CFG"), "\"Can be entered only on the command line\"");
    refused(&option("OUTLINE=YES"), "not supported: EXEC ORACLE OPTION (OUTLINE=YES), as OUTLINE, OUTLNPREFIX and RUNOUTLINE need SQLCHECK=SEMANTICS or FULL (Programmer's Guide 26, 14.8.39, 14.8.40, 14.8.52)");
    refused(&option("RUNOUTLINE=MAYBE"), "RUNOUTLINE=MAYBE is neither YES nor NO (26, 14.8.52)");
    refused(&option("SELECT_ERROR=NO"), "not supported: EXEC ORACLE OPTION (SELECT_ERROR=NO), as an inline option holds for the SQL statements after it in the source, \"positional, not logical\" (Programmer's Guide 26, 14.6; 10.2, 14-7)");
    refused(&option("DEFINE=SITE2"), "or use EXEC ORACLE DEFINE on a line of its own");
    refused(&option("ORACA=MAYBE"), "EXEC ORACLE OPTION (ORACA=MAYBE): ORACA=MAYBE is neither YES nor NO (10.2, 14-24)");
    refused(&option("NOSUCH=1"), "EXEC ORACLE OPTION (NOSUCH=1): not supported: the option NOSUCH of Pro*COBOL, which is in none of the tables of options");
    // An abbreviation is the option it stands for, an ambiguous one is refused (26, 14.3).
    let (out, result, _) = outcome_for("", &source(&format!("{}{} DISPLAY 'A'.", option("STMT=20"), option("PLAN_F=NO"))), true);
    assert_eq!((out.as_str(), result), ("A\n", Ok(0)));
    refused(&option("MAX=1"), "EXEC ORACLE OPTION (MAX=1): the option MAX of Pro*COBOL is an ambiguous abbreviation of MAX_ROW_INSERT, MAXLITERAL, MAXOPENCURSORS, which Pro*COBOL does not allow (Programmer's Guide 26, 14.3; 10.2, 14-3)");
    refused(&option("SEL=NO"), "not supported: EXEC ORACLE OPTION (SELECT_ERROR=NO), as an inline option holds for the SQL statements after it in the source");
    refused(&option("AUTO=NO"), "not supported: EXEC ORACLE OPTION (AUTO_CONNECT=NO), as Pro*COBOL takes AUTO_CONNECT only on its command line");
    // PLAN_RUN: NO is taken; YES is refused, as it executes a plan baseline, which needs SQLCHECK=FULL,
    // and where an inline SQLCHECK holds is not followed (26, 14.8.46, 14.8.44).
    let (out, result, _) = outcome_for("", &source(&format!("{} DISPLAY 'A'.", option("PLAN_RUN=NO"))), true);
    assert_eq!((out.as_str(), result), ("A\n", Ok(0)));
    refused(&option("PLAN_RUN=YES"), "not supported: EXEC ORACLE OPTION (PLAN_RUN=YES), as OUTLINE, OUTLNPREFIX and RUNOUTLINE need SQLCHECK=SEMANTICS or FULL (Programmer's Guide 26, 14.8.39, 14.8.40, 14.8.52), and so does a plan baseline which PLAN_RUN executes (14.8.44, 14.8.46), and where an inline SQLCHECK holds is not followed; give them on the command line");
    refused(&option("PLAN_R=YES"), "not supported: EXEC ORACLE OPTION (PLAN_RUN=YES), as OUTLINE, OUTLNPREFIX and RUNOUTLINE need");
    // TRUE, FALSE, 1 and 0 of an option of YES or NO are YES and NO (26, 14.3).
    let (out, result, _) = outcome_for("", &source(&format!("{}{}{} DISPLAY 'A'.", option("FIPS=1"), option("IMPLICIT_SVPT=FALSE"), option("PLAN_RUN=0"))), true);
    assert_eq!((out.as_str(), result), ("A\n", Ok(0)));
    refused(&option("PLAN_RUN=TRUE"), "not supported: EXEC ORACLE OPTION (PLAN_RUN=YES), as OUTLINE, OUTLNPREFIX and RUNOUTLINE need");
    refused(&option("SELECT_ERROR=FALSE"), "not supported: EXEC ORACLE OPTION (SELECT_ERROR=NO), as an inline option holds");
    refused(&option("ORACA=2"), "EXEC ORACLE OPTION (ORACA=2): ORACA=2 is neither YES nor NO (10.2, 14-24)");
    refused(&option("PLAN_RUN=MAYBE"), "EXEC ORACLE OPTION (PLAN_RUN=MAYBE): PLAN_RUN=MAYBE is neither YES nor NO (26, 14.8.46)");
    let before = OracleOptions { release: 1102, ..Default::default() };
    let errors = lowered_with(&source(&option("PLAN_RUN=YES")), Some(before)).map(|_| ()).unwrap_err();
    assert!(errors.iter().any(|e| e.contains("EXEC ORACLE OPTION (PLAN_RUN=YES), as PLAN_RUN is only in Pro*COBOL from 12.1 on (Programmer's Guide 12.1, 14-31, 14-32), and this is 11.2")), "{errors:?}");
    // By the release: STMT_CACHE from 11.1 (11.1, 14-34).
    let old = OracleOptions { release: 1002, ..Default::default() };
    let errors = lowered_with(&source(&option("STMT_CACHE=20")), Some(old)).map(|_| ()).unwrap_err();
    assert!(errors.iter().any(|e| e.contains("EXEC ORACLE OPTION (STMT_CACHE=20), as STMT_CACHE is only in Pro*COBOL from 11.1 on (Programmer's Guide 11.1, 14-34), and this is 10.2")), "{errors:?}");
}

/// PREFETCH (Pro*COBOL Programmer's Guide 10.2, 5-13 and 14-26) only saves round trips to the server:
/// the rows of a cursor, and the end after them, are the same with it, inline before the OPEN or as
/// an option of the precompiler. No guide from 8.1.5 to 26 says that an error of a later row comes
/// at the OPEN with it. 8.1.5 to 10.2 allow 0 to 9999 (10.2, 5-13); from 11.1 on that section and the
/// one under Scrollable Cursors disagree, 9999 and 65535 (11.1, 5-13, 5-16; 26, 5.5.9, 5.6.3), and the page
/// of the option gives no range (26, 14.8.50), so 10000 to 65535 are refused. Before 8.1 there is no
/// PREFETCH (Programmer's Guide 9.2, xli; 8.1.5, A-2).
#[test]
fn prefetch() {
    let rows = answer("OPEN C1", "rows = [['A'], ['B']]");
    let fetch = "SQL{DECLARE C1 CURSOR FOR SELECT NAME FROM CUST}. SQL{OPEN C1}.\n\
                 PERFORM 3 TIMES SQL{FETCH C1 INTO :NAME} DISPLAY NAME SQLCODE END-PERFORM.";
    let with = |options: &[&str], before: &str| {
        let options: Vec<String> = options.iter().map(|s| s.to_string()).collect();
        let (out, result, _) = outcome_with(&rows, &source(&format!("{before}{fetch}")), Some(OracleOptions::of(&[&options]).unwrap()));
        (out, result)
    };
    let plain = with(&[], "");
    assert_eq!(plain.1, Ok(0));
    assert_eq!(plain.0.lines().count(), 3, "{}", plain.0);
    let option = |o: &str| format!("EXEC ORACLE OPTION ({o}) END-EXEC.\n");
    assert_eq!(with(&[], &option("PREFETCH=100")), plain);
    assert_eq!(with(&[], &format!("{}{}", option("PREFETCH = 0"), option("PREFETCH=9999"))), plain);
    assert_eq!(with(&["PREFETCH=0"], ""), plain);
    assert_eq!(with(&["PREFETCH=9999"], &option("PREFETCH=1")), plain);
    refused(&option("PREFETCH=10000"), "not supported: EXEC ORACLE OPTION (PREFETCH=10000), as PREFETCH=10000 is beyond the 9999 of the section \"The PREFETCH Precompiler Option\" (Programmer's Guide 11.1, 5-13; 26, 5.5.9) and within the 65535 of the section on PREFETCH under Scrollable Cursors (11.1, 5-16; 26, 5.6.3), which disagree");
    let old = OracleOptions { release: 1002, ..Default::default() };
    let errors = lowered_with(&source(&option("PREFETCH=10000")), Some(old)).map(|_| ()).unwrap_err();
    assert!(errors.iter().any(|e| e.contains("EXEC ORACLE OPTION (PREFETCH=10000), as PREFETCH=10000 is not a number from 0 to 9999 (Programmer's Guide 10.2, 5-13)")), "{errors:?}");
    let older = OracleOptions { release: 800, ..Default::default() };
    let errors = lowered_with(&source(&option("PREFETCH=1")), Some(older)).map(|_| ()).unwrap_err();
    assert!(errors.iter().any(|e| e.contains("EXEC ORACLE OPTION (PREFETCH=1), as PREFETCH is only in Pro*COBOL from 8.1 on (Programmer's Guide 9.2, xli")), "{errors:?}");
    refused(&option("PREFETCH=65536"), "PREFETCH=65536 is not a number from 0 to 9999 (Programmer's Guide 10.2, 5-13)");
    refused(&option("PREFETCH=-1"), "PREFETCH=-1 is not a number from 0 to 9999");
    let of = |o: &str| OracleOptions::of(&[&[o.to_string()]]).and_then(|x| x.for_release(&[&[o.to_string()]], 2600));
    assert!(of("PREFETCH=65535").unwrap_err().contains("which disagree"));
    assert!(of("PREFETCH=X").unwrap_err().contains("PREFETCH=X is not a number from 0 to 9999"));
}

/// MEMFORPREFETCH (Pro*COBOL Programmer's Guide 12.2, 14-35, 14-36), from 12.1 on: as PREFETCH it only
/// speeds up single row fetches, inline before the OPEN or as an option of the precompiler, and has no
/// default, so the rows are the same with it. The tables of options of the guides from 12.1 to 26 allow 0
/// to 4294967294; a release before 12.1 does not have it ("Support for Prefetch By Memory", new in 12.1).
#[test]
fn memforprefetch() {
    let rows = answer("OPEN C1", "rows = [['A'], ['B']]");
    let fetch = "SQL{DECLARE C1 CURSOR FOR SELECT NAME FROM CUST}. SQL{OPEN C1}.\n\
                 PERFORM 3 TIMES SQL{FETCH C1 INTO :NAME} DISPLAY NAME SQLCODE END-PERFORM.";
    let of = |options: &[&str], release: u16| {
        let options: Vec<String> = options.iter().map(|s| s.to_string()).collect();
        OracleOptions::of(&[&options]).and_then(|o| o.for_release(&[&options], release))
    };
    let with = |options: &[&str], before: &str| {
        let (out, result, _) = outcome_with(&rows, &source(&format!("{before}{fetch}")), Some(of(options, 2600).unwrap()));
        (out, result)
    };
    let plain = with(&[], "");
    assert_eq!(plain.1, Ok(0));
    assert_eq!(plain.0.lines().count(), 3, "{}", plain.0);
    let option = |o: &str| format!("EXEC ORACLE OPTION ({o}) END-EXEC.\n");
    assert_eq!(with(&[], &option("MEMFORPREFETCH=0")), plain);
    assert_eq!(with(&[], &option("MEMFORPREFETCH = 4294967294")), plain);
    assert_eq!(with(&["MEMFORPREFETCH=65536"], &option("PREFETCH=10")), plain);
    refused(&option("MEMFORPREFETCH=4294967295"), "not supported: EXEC ORACLE OPTION (MEMFORPREFETCH=4294967295), as MEMFORPREFETCH=4294967295 is not a number from 0 to 4294967294 (Programmer's Guide 12.2, 14-35, 14-36)");
    refused(&option("MEMFORPREFETCH=-1"), "MEMFORPREFETCH=-1 is not a number from 0 to 4294967294");
    assert!(of(&["MEMFORPREFETCH=X"], 2600).unwrap_err().contains("MEMFORPREFETCH=X is not a number"));
    // Before 12.1, inline and as an option.
    assert!(of(&["MEMFORPREFETCH=100"], 1201).is_ok());
    assert!(of(&["MEMFORPREFETCH=100"], 1102).unwrap_err().contains("only in Pro*COBOL from 12.1 on (Programmer's Guide 12.1, \"Support for Prefetch By Memory\"), and this is 11.2"));
    let old = OracleOptions { release: 1102, ..Default::default() };
    let errors = lowered_with(&source(&format!("{}{fetch}", option("MEMFORPREFETCH=100"))), Some(old)).map(|_| ()).unwrap_err();
    assert!(errors.iter().any(|e| e.contains("EXEC ORACLE OPTION (MEMFORPREFETCH=100), as MEMFORPREFETCH is only in Pro*COBOL from 12.1 on")), "{errors:?}");
}

/// What the semantics make of a program of Pro*COBOL, or not, with these symbols defined on the
/// command line: the programs, or why they are refused, and the remarks.
fn conditional(procedure: &str, pro_cobol: bool, defines: &[&str]) -> (Result<cobaltite_semantics::Model, Vec<String>>, Vec<String>) {
    let config = ParserConfig { format: SourceFormat::FREE, defines: defines.iter().map(|d| d.to_string()).collect(), ..Default::default() };
    let source = source(procedure);
    let results = CobolParser::new(config).unwrap().parse_string(&source);
    assert!(results.valid, "{:?}\n{source}", results.errors);
    let model = cobaltite_semantics::analyze(&results.tree.unwrap(), cobaltite_semantics::Options { pro_cobol, ..Default::default() });
    let remarks = model.programs.iter().flat_map(|p| &p.issues).map(|i| i.text.clone()).collect();
    let lowered = cobaltite_ir::lower(&model, cobaltite_ir::Options { utf8: true, coverage: false }).map(|_| model).map_err(|e| e.into_iter().map(|e| e.text).collect());
    (lowered, remarks)
}

/// EXEC ORACLE DEFINE, IFDEF, IFNDEF, ELSE and ENDIF (G 2-18).
#[test]
fn conditional_precompilation() {
    let exec = |s: &str| format!("\nEXEC ORACLE {s} END-EXEC.\n");
    let procedure = [
        exec("DEFINE A"),
        exec("IFDEF A"),
        "DISPLAY 'A'.".into(),
        exec("ELSE"),
        "DISPLAY 'NOT A'.".into(),
        exec("ENDIF"),
        exec("IFNDEF b"),
        "DISPLAY 'NOT B'.".into(),
        exec("ENDIF"),
        exec("IFDEF SITE2"),
        exec("IFDEF UNIX"),
        "not even COBOL".into(),
        exec("ENDIF"),
        exec("ENDIF"),
        exec("IFDEF C"),
        "DISPLAY 'C'.".into(),
        exec("ENDIF"),
    ]
    .concat();
    let run = |model: cobaltite_semantics::Model| {
        let (out, result, _) = ran(&[model], true, Some(&description("")));
        assert_eq!(result, Ok(0));
        out
    };
    let (programs, remarks) = conditional(&procedure, true, &[]);
    assert_eq!(run(programs.unwrap()), "A\nNOT B\n");
    // UNIX is in a branch which does not count.
    assert_eq!(remarks, ["EXEC ORACLE IFDEF and IFNDEF take B, SITE2, C as not defined, as neither the program nor --define defines them"]);
    let (programs, remarks) = conditional(&procedure, true, &["c"]);
    assert_eq!(run(programs.unwrap()), "A\nNOT B\nC\n");
    assert_eq!(remarks.len(), 1);

    let unix = format!("{}DISPLAY 'UNIX'.{}", exec("IFDEF UNIX"), exec("ENDIF"));
    let errors = conditional(&unix, true, &[]).0.unwrap_err();
    let why = "not supported: EXEC ORACLE IFDEF UNIX END-EXEC, as it is not known whether Pro*COBOL defines UNIX itself where it is installed; give --define UNIX if it does";
    assert!(errors.iter().any(|e| e.contains(why)), "{errors:?}");
    let (programs, remarks) = conditional(&unix, true, &["UNIX"]);
    assert_eq!((run(programs.unwrap()).as_str(), remarks.len()), ("UNIX\n", 0));

    let errors = conditional(&format!("{}DISPLAY 'A'.", exec("DEFINE A")), false, &[]).0.unwrap_err();
    let why = "not supported: EXEC ORACLE DEFINE A END-EXEC, which is of Pro*COBOL, as the precompiler is not that of Oracle";
    assert!(errors.iter().any(|e| e.contains(why)), "{errors:?}");
    let errors = conditional("EXEC ORACLE IFDEF A\nEND-EXEC. DISPLAY 'A'.", true, &[]).0.unwrap_err();
    assert!(errors.iter().any(|e| e.contains("not supported: EXEC ORACLE IFDEF A END-EXEC, as only that on a line of its own is followed")), "{errors:?}");
}

/// What Pro*COBOL does with its defaults, MODE=ORACLE among them (Pro*COBOL Programmer's Guide
/// 10.2, chapter 14).
#[test]
fn defaults_of_pro_cobol() {
    let oracle = |toml: &str, procedure: &str| {
        let (out, result, _) = outcome_for(toml, &source(procedure), true);
        (out, result)
    };
    let ok = |out: &str| (out.to_string(), Ok(0));
    // END_OF_FETCH=1403 (14-14), unless the description says otherwise.
    let get = "SQL{SELECT NAME INTO :NAME FROM CUST}. DISPLAY SQLCODE SQLSTATE.";
    let none = answer("SELECT NAME ...", "rows = []");
    assert_eq!(oracle(&none, get), ok("+000000140302000\n"));
    assert_eq!(oracle(&format!("not-found = 100\n{none}"), get), ok("+000000010002000\n"));
    // SQLERRD(3) of SELECT INTO, and the running total of FETCH (8-6).
    let one = answer("SELECT NAME ...", "rows = [['A']]");
    assert_eq!(oracle(&one, "SQL{SELECT NAME INTO :NAME FROM CUST}. DISPLAY SQLERRD(3)."), ok("+0000000001\n"));
    let declare = "SQL{DECLARE C1 CURSOR FOR SELECT NAME FROM CUST}. SQL{OPEN C1}.";
    let fetch = "SQL{FETCH C1 INTO :NAME}. DISPLAY SQLCODE SQLERRD(3).";
    let open = format!("other-sql = {{ sqlcode = 0 }}\n{}", answer("OPEN C1", "rows = [['A'], ['B']]"));
    assert_eq!(oracle(&open, &format!("{declare} {fetch} {fetch} {fetch}")), ok("+0000000000+0000000001\n+0000000000+0000000002\n+0000001403+0000000002\n"));
    // An open cursor is opened again (14-22).
    let twice = format!("{open}{}", answer("OPEN C1", "rows = [['B']]"));
    assert_eq!(oracle(&twice, &format!("{declare} {fetch} SQL{{OPEN C1}}. {fetch} DISPLAY NAME.")), ok("+0000000000+0000000001\n+0000000000+0000000001\nB    \n"));

    // COMMIT and ROLLBACK close only the cursors which are FOR UPDATE or of CURRENT OF (3-11,
    // 3-12, 5-11); a data definition statement commits (3-11). ROLLBACK TO does not end the
    // transaction (E-56).
    let with = |query: &str, end: &str| {
        format!("SQL{{DECLARE C1 CURSOR FOR {query}}}. SQL{{OPEN C1}}. SQL{{{end}}}. SQL{{FETCH C1 INTO :NAME}}. DISPLAY NAME. STOP RUN.
            NEVER. SQL{{UPDATE T2 SET N = 1 WHERE CURRENT OF C2}}.")
    };
    let open = format!("other-sql = {{ sqlcode = 0 }}\n{}", answer("SELECT ...", "rows = [['A'], ['B']]"));
    let unknown = |by: &str| {
        Err(format!("whether the cursor C1 is still open after {by} depends on the database: the description of the input needs an answer for FETCH C1 INTO :NAME"))
    };
    let plain = "SELECT NAME FROM CUST";
    let for_update = "SELECT NAME FROM CUST FOR UPDATE";
    assert_eq!(oracle(&open, &with(plain, "COMMIT")), ok("A    \n"));
    assert_eq!(oracle(&open, &with(plain, "ROLLBACK WORK")), ok("A    \n"));
    assert_eq!(oracle(&open, &with(for_update, "COMMIT")).1, unknown("COMMIT"));
    assert_eq!(oracle(&open, &with(for_update, "ROLLBACK")).1, unknown("ROLLBACK"));
    assert_eq!(oracle(&open, &with(for_update, "ROLLBACK TO S")), ok("A    \n"));
    assert_eq!(oracle(&open, &with(for_update, "EXECUTE IMMEDIATE 'CREATE TABLE T3 (A INT)'")).1, unknown("CREATE"));
    let current_of = with(plain, "COMMIT").replace("CURRENT OF C2", "CURRENT OF C1");
    assert_eq!(oracle(&open, &current_of).1, unknown("COMMIT"));
    // "You cannot use the CURRENT OF clause with a cursor declared with a join" (5-12), with the
    // answers as with a database.
    for join in ["SELECT NAME FROM CUST, T2", "SELECT NAME FROM CUST JOIN T2 ON A = B", "SELECT NAME FROM CUST UNION SELECT NAME FROM T2"] {
        let why = oracle(&open, &with(join, "COMMIT").replace("CURRENT OF C2", "CURRENT OF C1")).1.unwrap_err();
        assert!(why.starts_with("not allowed: CURRENT OF a cursor of more than one table") && why.contains("5-12"), "{why}");
    }
    assert_eq!(oracle(&open, &with("SELECT NAME FROM CUST WHERE A IN (SELECT B FROM T2, T3)", "ROLLBACK TO S").replace("CURRENT OF C2", "CURRENT OF C1")), ok("A    \n"));

    // A text which is too long is cut, with its length in the indicator and SQLWARN0 and
    // SQLWARN1 set (4-4, 4-19, 8-9); without an indicator the manual does not agree with itself.
    let long = answer("SELECT NAME ...", "rows = [['ABCDEFG']]");
    assert_eq!(oracle(&long, "SQL{SELECT NAME INTO :NAME:I FROM CUST}. DISPLAY NAME I SQLCODE SQLWARN0."), ok("ABCDE+0007+0000000000W\n"));
    let why = oracle(&long, "SQL{SELECT NAME INTO :NAME FROM CUST}.").1.unwrap_err();
    assert!(why.contains("not supported") && why.contains("on page 4-20 that this is an error with MODE=ORACLE, on 5-5 that it is not"), "{why}");

    // NULL without an indicator, with UNSAFE_NULL=NO (14-30).
    let null = answer("SELECT NAME ...", "rows = [[{ null = true }]]");
    assert_eq!(oracle(&null, get), ok("-000000140522002\n"));
    // SQLERRMC and SQLERRD then: see `null_without_indicator`.
}

/// Pro*COBOL: a NULL without an indicator ends with ORA-01405 (Programmer's Guide 10.2, 14-30, 7-4),
/// and SQLERRMC has its text in the Oracle Database Error Messages of the release: "fetched column
/// value is NULL" in those of 8.0.5 (15-112) to 19 (72-58), also for 10.1 to 11.2, whose manuals do
/// not have it, as those before and after them agree; "The fetched column returned a NULL value." in
/// the error help of 26ai. That of 21 (72-59) does not agree with its error help for 21c, and there
/// are none of 1.8, 20 and 23. SQLERRD(3) is not known then (8-9). The format is that of 12.2, 1-2.
#[test]
fn null_without_indicator() {
    let null = answer("SELECT NAME ...", "rows = [[{ null = true }]]");
    let at = |release: u16, procedure: &str| {
        let (out, result, _) = outcome_with(&null, &source(procedure), Some(OracleOptions { release, ..OracleOptions::default() }));
        (out, result)
    };
    let message = "SQL{SELECT NAME INTO :NAME FROM CUST}. DISPLAY SQLCODE SQLSTATE SQLERRML '[' SQLERRMC ']'.";
    let shown = |text: &str| (format!("-000000140522002+{:05}[{text:70}]\n", text.len()), Ok(0));
    let old = "ORA-01405: fetched column value is NULL";
    for release in [800, 801, 900, 902, 1001, 1002, 1101, 1102, 1201, 1202, 1800, 1900] {
        assert_eq!(at(release, message), shown(old), "{release}");
    }
    assert_eq!(at(2600, message), shown("ORA-01405: The fetched column returned a NULL value."));
    assert_eq!(at(OracleOptions::default().release, message), at(2600, message));
    let why = |release: u16| at(release, message).1.unwrap_err();
    assert!(why(2100).contains("SQLERRM, whose text is not known: the Error Messages manual of 21 (72-59) has"), "{}", why(2100));
    assert!(why(2100).ends_with(&unspecified_text("USQ017", None)), "{}", why(2100));
    assert!(why(2000).contains("there is no Error Messages manual of 20"), "{}", why(2000));
    assert!(why(2300).contains("there is no Error Messages manual of 23"), "{}", why(2300));
    assert!(why(108).contains("the oldest Error Messages manual here is that of 8.0.5"), "{}", why(108));
    // The same point for every release whose text is not known (inventory rows USQ017 to USQ020).
    for release in [2000, 2300, 2500, 108] {
        assert!(why(release).ends_with(&unspecified_text("USQ017", None)), "{}", why(release));
    }
    // Without SQLERRM in the program the release does not matter.
    let plain = "SQL{SELECT NAME INTO :NAME FROM CUST}. DISPLAY SQLCODE.";
    assert_eq!(at(2100, plain), ("-0000001405\n".to_string(), Ok(0)));
    let count = at(1202, "SQL{SELECT NAME INTO :NAME FROM CUST}. DISPLAY SQLERRD(3).").1.unwrap_err();
    assert!(count.contains("whose third element is undefined after a statement which failed") && count.contains("8-9"), "{count}");
    assert!(count.contains(&unspecified_text("USQ032", None)), "{count}");
    let release = cobaltite_rules::oracle::release_of;
    assert_eq!([release("8.0.5"), release("12.2"), release("26"), release("1.8"), release("x")], [Some(800), Some(1202), Some(2600), Some(108), None]);
}

/// Pro*COBOL: SQLERRMC "holds the message text for the error code stored in SQLCODE", and
/// SQLERRML its length (Pro*COBOL Programmer's Guide 12.2, 8-9; the same in 8.0.5 and 26), also
/// for +1403, or +100 with MODE=ANSI, "no data found" (8-13), which is "ORA-01403: no data found"
/// (Oracle Database Error Messages 8.0.5, 15-111; 11.2, 3-39; 12.2, 68-47; 21, 72-59; in the form of
/// "Message Format", 12.2, 1-2): after SELECT INTO without a row and after the last
/// FETCH. A message which the answer gives is kept.
#[test]
fn message_of_no_data_found() {
    let oracle = |toml: &str, procedure: &str| {
        let (out, result, _) = outcome_for(toml, &source(procedure), true);
        (out, result)
    };
    let ok = |out: &str| (out.to_string(), Ok(0));
    let show = "DISPLAY SQLCODE SQLERRML '|' SQLERRMC(1:SQLERRML) '|'.";
    let none = answer("SELECT NAME ...", "rows = []");
    let expected = "+0000001403+00024|ORA-01403: no data found|\n";
    assert_eq!(oracle(&none, &format!("SQL{{SELECT NAME INTO :NAME FROM CUST}}. {show}")), ok(expected));
    let open = format!("other-sql = {{ sqlcode = 0 }}\n{}", answer("OPEN C1", "rows = [['A']]"));
    let fetch = "SQL{DECLARE C1 CURSOR FOR SELECT NAME FROM CUST}. SQL{OPEN C1}. SQL{FETCH C1 INTO :NAME}. SQL{FETCH C1 INTO :NAME}.";
    assert_eq!(oracle(&open, &format!("{fetch} {show}")), ok(expected));
    let own = answer("SELECT NAME ...", "sqlcode = 1403\nmessage = \"ORA-01403: no rows\"");
    assert_eq!(oracle(&own, &format!("SQL{{SELECT NAME INTO :NAME FROM CUST}}. {show}")), ok("+0000001403+00018|ORA-01403: no rows|\n"));
}

/// Pro*COBOL: a NUMBER into a character host variable is converted to its characters: "The length
/// of the character host variable determines precision. If the host variable is too short for the
/// number, scientific notation is used" (Pro*COBOL Programmer's Guide 12.2, 4-8; the same in the
/// Precompilers 1.8 guide and the guides of 8.0.5 to 26), blank-padded (4-8); a PIC X item is CHARF
/// (4-4) and VARCHAR has the same conversions as VARCHAR2 (Table 4-9 on 4-36). What the guides do not
/// show is refused.
#[test]
fn numbers_into_character_host_variables() {
    let oracle = |toml: &str, procedure: &str| {
        let (out, result, _) = outcome_for(toml, &source(procedure), true);
        (out, result)
    };
    let ok = |out: &str| (out.to_string(), Ok(0));
    let count = answer("SELECT COUNT(1) ...", "rows = [[3]]");
    assert_eq!(oracle(&count, "SQL{SELECT COUNT(1) INTO :NAME FROM CUST}. DISPLAY '[' NAME ']' SQLCODE."), ok("[3    ]+0000000000\n"));
    let negative = answer("SELECT N ...", "rows = [[-1234]]");
    assert_eq!(oracle(&negative, "SQL{SELECT N INTO :NAME FROM CUST}. DISPLAY '[' NAME ']'."), ok("[-1234]\n"));
    let long = answer("SELECT N ...", "rows = [[123456789]]");
    assert_eq!(oracle(&long, "SQL{SELECT N INTO :Q FROM CUST}. DISPLAY '[' Q(1:10) ']'."), ok("[123456789 ]\n"));
    // Too short even for the form of the example, 1.2E08 in 6 characters.
    let why = oracle(&long, "SQL{SELECT N INTO :NAME FROM CUST}.").1.unwrap_err();
    assert!(why.contains("not supported: the number 123456789 of the description of the input into :NAME, which has room for 5 characters"), "{why}");
    assert!(why.contains("d.dEdd") && why.contains("12.2, 4-8"), "{why}");
}

/// Pro*COBOL: a NUMBER with more digits after the point than its numeric host variable has: an
/// INTEGER (COMP, COMP-5) gets them "truncated", a DECIMAL (COMP-3) "truncated to the declared
/// length" (Pro*COBOL Programmer's Guide 12.2, 4-5, 4-6; Table 4-6 on 4-12); the page of DISPLAY
/// does not tell, so that is refused.
#[test]
fn numbers_with_more_decimals() {
    let oracle = |toml: &str, procedure: &str| {
        let (out, result, _) = outcome_for(toml, &source(procedure), true);
        (out, result)
    };
    let ok = |out: &str| (out.to_string(), Ok(0));
    let rows = answer("SELECT A, B ...", "rows = [[1.239, -12.9]]");
    assert_eq!(oracle(&rows, "SQL{SELECT A, B INTO :PRICE, :N FROM T}. DISPLAY PRICE ' ' N ' ' SQLCODE."), ok("+00001.23 -0012 +0000000000\n"));
    let display = answer("SELECT A ...", "rows = [[1.5]]");
    let why = oracle(&display, "SQL{SELECT A INTO :R-N FROM T}.").1.unwrap_err();
    assert!(why.contains("not supported: the number 1.5 into :R-N") && why.contains("not a DISPLAY one"), "{why}");
}

/// Pro*COBOL: RETURNING of INSERT, UPDATE and DELETE gives a row back into its host variables,
/// as SELECT INTO does; without a row the statement is NOT FOUND (G 5-7, E-23, E-40, E-64, 7-6).
#[test]
fn returning_of_pro_cobol() {
    let run = |toml: &str, procedure: &str| {
        let (out, result, d) = outcome_for(toml, &source(procedure), true);
        ((out, result), d)
    };
    let insert = "MOVE 'x' TO NAME MOVE 1 TO PRICE. SQL{INSERT INTO CUST (NAME) VALUES (:NAME) RETURNING NAME, PRICE INTO :NAME, :PRICE:I}. DISPLAY NAME PRICE I SQLCODE SQLERRD(3).";
    let (shown, d) = run(&answer("INSERT INTO CUST ... RETURNING ...", "rows = [['ABC', -12.50]]"), insert);
    assert_eq!(shown, ("ABC  -00012.50+0000+0000000000+0000000001\n".to_string(), Ok(0)));
    // NAME PIC X(5) goes with its trailing blanks: PICX=CHARF, the default (4-23, 14-25).
    assert_eq!(d.statements()[0].values, [(":NAME".to_string(), Some("x    ".to_string()))]);
    let (shown, _) = run(&answer("INSERT INTO CUST ... RETURNING ...", "rows = [['ABC', { null = true }]]"), insert);
    assert_eq!(shown, ("ABC  +00001.00-0001+0000000000+0000000001\n".to_string(), Ok(0)));

    // Without a row the host variables keep what they had, and WHENEVER NOT FOUND goes.
    let update = "MOVE 'old' TO NAME. SQL{WHENEVER NOT FOUND GO TO NONE}. SQL{UPDATE CUST SET NAME = :NAME WHERE N = :N RETURNING NAME INTO :NAME}.
        DISPLAY 'AFTER' NAME SQLCODE SQLERRD(3). STOP RUN. NONE. DISPLAY 'NONE' NAME SQLCODE SQLERRD(3).";
    let (shown, _) = run(&answer("UPDATE CUST ... RETURNING ...", "rows = [['NEW']]"), update);
    assert_eq!(shown, ("AFTERNEW  +0000000000+0000000001\n".to_string(), Ok(0)));
    let (shown, _) = run(&answer("UPDATE CUST ... RETURNING ...", "rows = []"), update);
    assert_eq!(shown, ("NONEold  +0000001403+0000000000\n".to_string(), Ok(0)));
    let (_, result, _) = outcome_for(&answer("UPDATE CUST ... RETURNING ...", "rows = [['A'], ['B']]"), &source(update), true);
    // More rows than one: no guide tells what host variables which are not tables get (5-7, E-24,
    // E-42, E-65; 8.1.5 to 26).
    let why = result.unwrap_err();
    assert!(why.starts_with("not supported: RETURNING of more than one row into host variables which are not tables") && why.contains("8.1.5 to 26"), "{why}");

    let refused = |procedure: &str, expected: &str| {
        let errors = lowered_for(&source(procedure), true).map(|p| p[0].to_string()).unwrap_err();
        assert!(errors.iter().any(|e| e.contains(expected)), "{errors:?}");
    };
    refused("SQL{INSERT INTO T VALUES (:N) RETURNING A, B INTO :N}.", "has 2 expressions and 1 host variables in RETURNING");
    refused("SQL{DELETE FROM T RETURNING (SELECT A FROM U) INTO :N}.", "has a subquery in RETURNING, where none is allowed");
    refused("SQL{DELETE FROM T RETURNING A INTO :NAMES}.", "not supported: DELETE FROM T RETURNING A INTO :NAMES, as the host variables of its RETURNING are tables");
    // After a subquery it is not allowed, so it is not parsed.
    refused("SQL{INSERT INTO T SELECT * FROM U RETURNING A INTO :N}.", "INTO :N");
    let errors = lowered(&source("SQL{DELETE FROM T RETURNING A INTO :N}.")).map(|p| p[0].to_string()).unwrap_err();
    assert!(errors.iter().any(|e| e.contains("not supported: DELETE FROM T RETURNING A INTO :N, as RETURNING is of Pro*COBOL")), "{errors:?}");
}

/// Pro*COBOL with options from outside the source (G 14-3).
#[test]
fn precompiler_options() {
    let options = |given: &[&str]| {
        let given: Vec<String> = given.iter().map(|s| s.to_string()).collect();
        Some(OracleOptions::of(&[&given]).unwrap())
    };
    let program = |data: &str, procedure: &str| {
        let procedure = procedure.replace("SQL{", "EXEC SQL ").replace('}', " END-EXEC");
        format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{data}\nPROCEDURE DIVISION.\n{procedure}\n")
    };
    let run = |given: &[&str], toml: &str, data: &str, procedure: &str| {
        let (out, result, _) = outcome_with(toml, &program(data, procedure), options(given));
        (out, result)
    };
    let why = |given: &[&str], data: &str, procedure: &str| lowered_with(&program(data, procedure), options(given)).unwrap_err().join("\n");
    let ok = |out: &str| (out.to_string(), Ok(0));
    let ansi = ["MODE=ANSI"];
    let section = |inside: &str, outside: &str| {
        format!("EXEC SQL BEGIN DECLARE SECTION END-EXEC.\n{inside}\nEXEC SQL END DECLARE SECTION END-EXEC.\n{outside}")
    };
    let (code, state, hosts) = ("01 SQLCODE PIC S9(9) COMP.", "01 SQLSTATE PIC X(5).", "01 NAME PIC X(5). 01 I PIC S9(4) COMP.");
    let declared = section(&format!("{code} {state} {hosts}"), "");

    // END_OF_FETCH=100 (14-14), in SQLCODE and SQLSTATE of the Declare Section (Table 8-5 on 8-28).
    let get = "SQL{SELECT NAME INTO :NAME FROM CUST}. DISPLAY SQLCODE SQLSTATE.";
    let none = answer("SELECT NAME ...", "rows = []");
    assert_eq!(run(&ansi, &none, &declared, get), ok("+00000010002000\n"));
    // SQLCODE outside the Declare Section is not one with SQLSTATE in it; with DECLARE_SECTION=NO
    // all count as in it.
    let code_outside = section(&format!("{state} {hosts}"), code);
    assert_eq!(run(&ansi, &none, &code_outside, get), ok("+00000000002000\n"));
    assert_eq!(run(&["MODE=ANSI", "DECLARE_SECTION=NO"], &none, &code_outside, get), ok("+00000010002000\n"));
    // A text which is too long is cut without an indicator (5-5).
    let long = answer("SELECT NAME ...", "rows = [['ABCDEFG']]");
    assert_eq!(run(&ansi, &long, &declared, "SQL{SELECT NAME INTO :NAME FROM CUST}. DISPLAY NAME SQLCODE SQLSTATE."), ok("ABCDE+00000000001004\n"));
    // COMMIT closes all cursors (CLOSE_ON_COMMIT=YES, 14-11).
    let open = format!("other-sql = {{ sqlcode = 0 }}\n{}", answer("SELECT ...", "rows = [['A'], ['B']]"));
    let commit = "SQL{DECLARE C1 CURSOR FOR SELECT NAME FROM CUST}. SQL{OPEN C1}. SQL{COMMIT}. SQL{FETCH C1 INTO :NAME}. DISPLAY NAME.";
    let closed = format!(
        "not supported: FETCH C1 INTO :NAME, as COMMIT closed the cursor C1 as the options of the precompiler have it (3-11, 3-12, 14-11): a program cannot fetch from a closed cursor (Pro*COBOL Programmer's Guide 10.2, 5-11, E-10), and no page says what such a statement gives{}",
        unspecified_text("USQ077", None)
    );
    assert_eq!(run(&ansi, &open, &declared, commit).1, Err(closed));
    assert_eq!(run(&["MODE=ANSI", "CLOSE_ON_COMMIT=NO"], &open, &declared, commit), ok("A    \n"));
    // An open cursor must be closed before it is opened again (5-11): SQL-02117, SQLSTATE 24000 (Database Error Messages 19, 154-3; T0559).
    let twice = "SQL{DECLARE C1 CURSOR FOR SELECT NAME FROM CUST}. SQL{OPEN C1}. SQL{OPEN C1}. DISPLAY SQLCODE SQLSTATE. SQL{FETCH C1 INTO :NAME}. DISPLAY NAME.";
    assert_eq!(run(&ansi, &open, &declared, twice), ok("-00000211724000\nA    \n"));

    // Host variables only from the Declare Section (2-15).
    let outside = section(&format!("{code} {state}"), hosts);
    let text = why(&ansi, &outside, get);
    assert!(text.contains("the host variable NAME, which is not declared in a Declare Section, while DECLARE_SECTION=YES"), "{text}");
    assert_eq!(run(&["MODE=ANSI", "DECLARE_SECTION=NO"], &none, &outside, get), ok("+00000010002000\n"));
    // What Table 8-5 does not support, and what the manual does not agree on.
    let text = why(&ansi, &section(&format!("{code} {state} {hosts}"), SQLCA), get);
    assert!(text.contains("both SQLCODE and the SQLCA"), "{text}");
    let text = why(&ansi, &section(hosts, ""), "SQL{SELECT NAME INTO :NAME FROM CUST}.");
    assert!(text.contains("declares none of SQLCODE, SQLSTATE and SQLCA"), "{text}");
    let text = why(&["MODE=ANSI14"], &declared, get);
    assert!(text.contains("SQLSTATE with MODE=ANSI14"), "{text}");

    // UNSAFE_NULL=YES leaves a NULL without an indicator as it is (5-4).
    let null = answer("SELECT NAME ...", "rows = [[{ null = true }]]");
    let (_, result, _) = outcome_with(&null, &source("SQL{SELECT NAME INTO :NAME FROM CUST}. DISPLAY NAME."), options(&["UNSAFE_NULL=YES"]));
    let text = result.unwrap_err();
    assert!(text.contains("UNSAFE_NULL=YES (Pro*COBOL Programmer's Guide 10.2, 5-4)"), "{text}");
}

/// A host variable whose name several records have. "Elementary names need not be unique because
/// you can qualify them" as GROUP.ITEM, and "Qualify elementary names to avoid ambiguity"
/// (Pro*COBOL Programmer's Guide 10.2, 4-17 and 4-18; 12.2, 4-18 and 4-19; the same in every Guide
/// from 8.0.5 to 26; Pro*COBOL 1.8 Supplement, chapter 1: "you must qualify HOUR and MINUTE").
/// Pro*COBOL refuses the name with PCB-00224 "Ambiguously referenced variable" (Error Messages 9.2,
/// 10.1, 10.2, 11.1 and 11.2). With DECLARE_SECTION=YES only items in a Declare Section are host
/// variables, so those outside one do not count (10.2, 2-15, 2-17 and 2-18; 12.2, 2-19 and 2-20).
#[test]
fn unqualified_host_names() {
    let options = |given: &[&str]| {
        let given: Vec<String> = given.iter().map(|s| s.to_string()).collect();
        Some(OracleOptions::of(&[&given]).unwrap())
    };
    let records = |inside: &str| {
        let all = [("REC-A", 'a'), ("REC-B", 'b'), ("REC-C", 'c')].map(|(r, v)| format!("01 {r}. 05 N1 PIC 9 VALUE 0. 05 N2 PIC X VALUE '{v}'."));
        let (declared, rest): (Vec<String>, Vec<String>) = all.into_iter().partition(|r| inside.split(' ').any(|i| r.starts_with(&format!("01 {i}."))));
        format!("{SQLCA}\nEXEC SQL BEGIN DECLARE SECTION END-EXEC.\n{}\nEXEC SQL END DECLARE SECTION END-EXEC.\n{}", declared.join("\n"), rest.join("\n"))
    };
    let program = |data: &str, procedure: &str| {
        let procedure = procedure.replace("SQL{", "EXEC SQL ").replace('}', " END-EXEC");
        format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{data}\nPROCEDURE DIVISION.\n{procedure}\n")
    };
    let run = |given: &[&str], toml: &str, text: &str| {
        let (out, result, _) = outcome_with(toml, text, options(given));
        (out, result)
    };
    let why = |given: &[&str], text: &str| lowered_with(text, options(given)).unwrap_err().join("\n");
    let ok = |out: &str| (out.to_string(), Ok(0));
    let inserted = "other-sql = { sqlcode = 0 }\n";
    let insert = "SQL{INSERT INTO T1 (A, B) VALUES (:N1, :N2)}. DISPLAY SQLCODE.";
    let pcb = "N1 is ambiguous: it has 3 definitions; Pro*COBOL refuses it with PCB-00224 \"Ambiguously referenced variable\", and asks to qualify it as GROUP.ITEM";

    // DECLARE_SECTION=NO, the default with MODE=ORACLE: all three records count.
    let text = why(&[], &program(&records("REC-A"), insert));
    assert!(text.contains(pcb), "{text}");
    assert!(text.contains("It runs if it is qualified, as :GROUP.N1 (OF and IN are not allowed in SQL statements, 4-18), or if only one of them is in a Declare Section, with DECLARE_SECTION=YES or MODE=ANSI"), "{text}");
    let qualified = "SQL{INSERT INTO T1 (A, B) VALUES (:REC-B.N1, :REC-B.N2)}. DISPLAY SQLCODE.";
    assert_eq!(run(&[], inserted, &program(&records("REC-A"), qualified)), ok("+0000000000\n"));
    // DECLARE_SECTION=YES: only the record in the Declare Section.
    let yes = ["DECLARE_SECTION=YES"];
    assert_eq!(run(&yes, inserted, &program(&records("REC-A"), insert)), ok("+0000000000\n"));
    let select = "SQL{SELECT A, B INTO :N1, :N2 FROM T1}. DISPLAY N1 OF REC-A N2 OF REC-A N1 OF REC-B N2 OF REC-B N1 OF REC-C N2 OF REC-C.";
    let row = answer("SELECT A, B INTO ... FROM T1", "rows = [[7, 'x']]");
    assert_eq!(run(&yes, &row, &program(&records("REC-B"), select)), ok("0a7x0c\n"));
    // Two in the Declare Section, which are ambiguous again.
    let text = why(&yes, &program(&records("REC-A REC-C"), insert));
    assert!(text.contains("N1 is ambiguous: it has 2 definitions; Pro*COBOL refuses it with PCB-00224"), "{text}");

    // The nested program of 2-17: its own VAR1 goes before the global ones with DECLARE_SECTION=NO;
    // with YES it is not a host variable, and the two global ones are ambiguous (2-18).
    let nested = "IDENTIFICATION DIVISION.\nPROGRAM-ID. MAINPROG.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 SQLCA GLOBAL. 05 SQLCODE PIC S9(9) COMP.\n\
        EXEC SQL BEGIN DECLARE SECTION END-EXEC.\n01 REC1 GLOBAL. 05 VAR1 PIC X(10). 05 VAR2 PIC X(10). 01 VAR1 PIC X(10) GLOBAL.\n\
        EXEC SQL END DECLARE SECTION END-EXEC.\nPROCEDURE DIVISION.\nCALL 'NESTEDPROG'. STOP RUN.\n\
        IDENTIFICATION DIVISION.\nPROGRAM-ID. NESTEDPROG.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 VAR1 PIC S9(4).\n\
        PROCEDURE DIVISION.\nEXEC SQL SELECT X INTO :VAR1 FROM T1 END-EXEC.\nEXEC SQL SELECT X INTO :REC1.VAR1 FROM T2 END-EXEC.\n\
        DISPLAY VAR1 '/' VAR1 OF REC1 '/'.\nEND PROGRAM NESTEDPROG.\nEND PROGRAM MAINPROG.\n";
    let rows = format!("{}{}", answer("SELECT X INTO ... FROM T1", "rows = [[5]]"), answer("SELECT X INTO ... FROM T2", "rows = [['abc']]"));
    assert_eq!(run(&[], &rows, nested), ok("+0005/abc       /\n"));
    let text = why(&yes, nested);
    assert!(text.contains("VAR1 is ambiguous: it has 2 definitions; Pro*COBOL refuses it with PCB-00224"), "{text}");
}

/// ANSI dynamic SQL as Sample Program 12 of the guide writes it (G 10-23): the descriptor and the
/// number of a VALUE in host variables without indicators, so that `GET DESCRIPTOR :D :N = COUNT`
/// and `VALUE :I :H = NAME` are not a host variable with its indicator ("{:desc_nam | string}",
/// "VALUE item_number", 10-12 to 10-14); NAME into a VARCHAR, a character string; and
/// RETURNED_LENGTH, one word.
#[test]
fn ansi_dynamic_sql_with_host_variables() {
    // MODE=ANSI has DECLARE_SECTION=YES (2-15).
    let data = "01 SQLCA. 05 SQLCODE PIC S9(9) COMP. 01 SQLSTATE PIC X(5).
        EXEC SQL BEGIN DECLARE SECTION END-EXEC.
        01 DYN-STATEMENT PIC X(30) VALUE \"SELECT ENAME FROM EMP\".
        01 DSC PIC X(10) VALUE \"OUT\". 01 I PIC S9(9) COMP VALUE 1.
        01 CNT PIC S9(9) COMP. 01 TYP PIC S9(9) COMP.
        01 SELNAME PIC X(30) VARYING.
        01 VC-TYP PIC S9(9) COMP VALUE 1. 01 VC-LEN PIC S9(9) COMP VALUE 10.
        01 ENAME-DAT PIC X(10). 01 RLEN PIC S9(4) COMP.
        EXEC SQL END DECLARE SECTION END-EXEC.";
    let procedure = "SQL{ALLOCATE DESCRIPTOR :DSC}.
        SQL{PREPARE s FROM :DYN-STATEMENT}.
        SQL{DECLARE c CURSOR FOR s}.
        SQL{OPEN c}.
        SQL{DESCRIBE OUTPUT s USING DESCRIPTOR :DSC}.
        SQL{GET DESCRIPTOR :DSC :CNT = COUNT}. DISPLAY CNT.
        SQL{GET DESCRIPTOR :DSC VALUE :I
            :SELNAME = NAME, :TYP = TYPE}. DISPLAY SELNAME-LEN. DISPLAY SELNAME-ARR(1:SELNAME-LEN). DISPLAY TYP.
        SQL{SET DESCRIPTOR :DSC VALUE :I TYPE = :VC-TYP, LENGTH = :VC-LEN, DATA = :ENAME-DAT}.
        SQL{FETCH c INTO DESCRIPTOR :DSC}.
        SQL{GET DESCRIPTOR :DSC VALUE :I
            :ENAME-DAT = DATA, :RLEN = RETURNED_LENGTH}. DISPLAY ENAME-DAT. DISPLAY RLEN.
        SQL{CLOSE c}.
        SQL{DEALLOCATE DESCRIPTOR :DSC}."
        .replace("SQL{", "EXEC SQL ")
        .replace('}', " END-EXEC");
    let program = format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{data}\nPROCEDURE DIVISION.\n{procedure}\n");
    let toml = "other-sql = { sqlcode = 0 }\n\
        [[sql]]\nstatement = 'SELECT ENAME FROM EMP'\nrows = [['SMITH']]\n\
        [[sql]]\nstatement = 'DESCRIBE OUTPUT S ...'\ncolumns = [{ name = 'ENAME', oracle-type = 1, oracle-length = 10, nullable = 1 }]\n";
    // MODE=ANSI, so that VARCHAR2 (1) is for PIC X(n) (Table 11-2 on 11-12).
    let options = Some(OracleOptions::of(&[&["DYNAMIC=ANSI".to_string(), "MODE=ANSI".to_string()]]).unwrap());
    let (out, result, _) = outcome_with(toml, &program, options);
    assert_eq!(result, Ok(0), "{out}");
    assert_eq!(out, "+000000001\n+0005\nENAME\n+000000001\nSMITH     \n+0005\n");
}

/// ANSI dynamic SQL of Pro*COBOL (G chapter 10): descriptors which the session keeps.
#[test]
fn ansi_dynamic_sql() {
    let data = "01 SQLCA. 05 SQLCODE PIC S9(9) COMP. 01 SQLSTATE PIC X(5).
        01 DYN-STATEMENT PIC X(58) VALUE \"SELECT ENAME, EMPNO FROM EMP WHERE DEPTNO =:DEPTNO-DAT\".
        01 EMPNO-DAT PIC S9(9) COMP. 01 EMPNO-TYP PIC S9(9) COMP VALUE 3. 01 EMPNO-LEN PIC S9(9) COMP VALUE 4.
        01 DEPTNO-TYP PIC S9(9) COMP VALUE 3. 01 DEPTNO-LEN PIC S9(9) COMP VALUE 4. 01 DEPTNO-DAT PIC S9(9) COMP VALUE 10.
        01 ENAME-TYP PIC S9(9) COMP VALUE 96. 01 ENAME-LEN PIC S9(9) COMP VALUE 30. 01 ENAME-DAT PIC X(30).
        01 CNT PIC S9(9) COMP. 01 TYP PIC S9(9) COMP. 01 LEN PIC S9(9) COMP. 01 NAM PIC X(30).";
    let program = |procedure: &str| {
        let procedure = procedure.replace("SQL{", "EXEC SQL ").replace('}', " END-EXEC");
        format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{data}\nPROCEDURE DIVISION.\n{procedure}\n")
    };
    let options = |given: &[&str]| {
        let given: Vec<String> = given.iter().map(|s| s.to_string()).collect();
        Some(OracleOptions::of(&[&given]).unwrap())
    };
    let run = |given: &[&str], toml: &str, procedure: &str| {
        let (out, result, _) = outcome_with(toml, &program(procedure), options(given));
        (out, result)
    };
    let why = |given: &[&str], procedure: &str| lowered_with(&program(procedure), options(given)).unwrap_err().join("\n");
    let ansi = ["DYNAMIC=ANSI"];
    let toml = "other-sql = { sqlcode = 0 }\n\
        [[sql]]\nstatement = 'SELECT ENAME, EMPNO FROM EMP WHERE DEPTNO =:DEPTNO-DAT'\nwith = { 'DEPTNO-DAT' = 10 }\nrows = [['SMITH', 7369]]\n\
        [[sql]]\nstatement = 'DESCRIBE OUTPUT S ...'\ncolumns = [{ name = 'ENAME', oracle-type = 1, oracle-length = 10, nullable = 1 }, { name = 'EMPNO', oracle-type = 2, oracle-length = 22, precision = 4, scale = 0, nullable = 0 }]\n";
    // The sample of G 10-5: DESCRIBE INPUT tells COUNT and the names, SET gives the values, and
    // GET takes what a FETCH put into the descriptor.
    let sample = "SQL{ALLOCATE DESCRIPTOR 'in'}. SQL{ALLOCATE DESCRIPTOR 'out'}.
        SQL{PREPARE s FROM :DYN-STATEMENT}.
        SQL{DESCRIBE INPUT s USING DESCRIPTOR 'in'}.
        SQL{GET DESCRIPTOR 'in' :CNT = COUNT}. DISPLAY CNT.
        SQL{GET DESCRIPTOR 'in' VALUE 1 :NAM = NAME}. DISPLAY NAM.
        SQL{SET DESCRIPTOR 'in' VALUE 1 TYPE=:DEPTNO-TYP, LENGTH=:DEPTNO-LEN, DATA=:DEPTNO-DAT}.
        SQL{DECLARE c CURSOR FOR s}.
        SQL{OPEN c USING DESCRIPTOR 'in'}.
        SQL{DESCRIBE OUTPUT s USING DESCRIPTOR 'out'}.
        SQL{GET DESCRIPTOR 'out' :CNT = COUNT}. DISPLAY CNT.
        SQL{GET DESCRIPTOR 'out' VALUE 1 :TYP = TYPE, :LEN = LENGTH, :NAM = NAME}. DISPLAY TYP. DISPLAY LEN. DISPLAY NAM.
        SQL{SET DESCRIPTOR 'out' VALUE 1 TYPE=:ENAME-TYP, LENGTH=:ENAME-LEN, DATA=:ENAME-DAT}.
        SQL{SET DESCRIPTOR 'out' VALUE 2 TYPE=:EMPNO-TYP, LENGTH=:EMPNO-LEN, DATA=:EMPNO-DAT}.
        SQL{FETCH c INTO DESCRIPTOR 'out'}.
        SQL{GET DESCRIPTOR 'out' VALUE 1 :ENAME-DAT = DATA}.
        SQL{GET DESCRIPTOR 'out' VALUE 2 :EMPNO-DAT = DATA}.
        DISPLAY ENAME-DAT. DISPLAY EMPNO-DAT.
        SQL{CLOSE c}.
        SQL{DEALLOCATE DESCRIPTOR 'in'}. SQL{DEALLOCATE DESCRIPTOR 'out'}.";
    let (out, result) = run(&ansi, toml, sample);
    assert_eq!(result, Ok(0), "{out}");
    let pad = |t: &str| format!("{t:<30}");
    let expected = format!("+000000001\n{}\n+000000002\n+000000001\n+000000010\n{}\n{}\n+000007369\n", pad("DEPTNO-DAT"), pad("ENAME"), pad("SMITH"));
    assert_eq!(out, expected);
    // An item which is not there: the "no data found" condition (10-11).
    let beyond = "SQL{ALLOCATE DESCRIPTOR 'out'}. SQL{PREPARE s FROM :DYN-STATEMENT}. SQL{DESCRIBE OUTPUT s USING DESCRIPTOR 'out'}.
        SQL{GET DESCRIPTOR 'out' VALUE 3 :TYP = TYPE}. DISPLAY SQLCODE.";
    let (out, result) = run(&ansi, toml, beyond);
    assert_eq!(result, Ok(0), "{out}");
    assert!(out.ends_with("+000001403\n"), "{out}");
    // The type of an item must be that of the host variable of its data (Table 11-2 on 11-12).
    let wrong = "SQL{ALLOCATE DESCRIPTOR 'in'}. SQL{PREPARE s FROM :DYN-STATEMENT}. SQL{SET DESCRIPTOR 'in' COUNT = 1}.
        SQL{SET DESCRIPTOR 'in' VALUE 1 TYPE=:EMPNO-TYP, LENGTH=:ENAME-LEN, DATA=:ENAME-DAT}.
        SQL{EXECUTE s USING DESCRIPTOR 'in'}.";
    let text = run(&ansi, toml, wrong).1.unwrap_err();
    assert!(text.contains("INTEGER (3) is for PIC S9(n) COMP"), "{text}");
    // Without the option.
    let text = why(&[], "SQL{ALLOCATE DESCRIPTOR 'in'}.");
    assert!(text.contains("need the precompiler option DYNAMIC=ANSI"), "{text}");
    let text = why(&ansi, "SQL{ALLOCATE DESCRIPTOR 'out'}. SQL{FOR 20 SET DESCRIPTOR 'out' VALUE 1 TYPE = :EMPNO-TYP}.");
    assert!(text.contains("in a SET DESCRIPTOR with FOR"), "{text}");
    let text = why(&ansi, "SQL{EXECUTE s INTO DESCRIPTOR 'b' USING DESCRIPTOR 'a'}.");
    assert!(text.contains("Pro*COBOL has USING before INTO in EXECUTE"), "{text}");
}

/// Pro*COBOL: FOR :n before OPEN tells how many elements of the tables of USING are processed; the
/// elements go by the name of the host variable of the query (G 7-12, E-51, 9-21).
#[test]
fn for_of_open() {
    let declare = "SQL{DECLARE C1 CURSOR FOR SELECT NAME FROM CUST WHERE A = :Q}.";
    let open = |how: &str| {
        format!("MOVE 'AA' TO NAMES(1). MOVE 'BB' TO NAMES(2). MOVE 'CC' TO NAMES(3). MOVE 2 TO N. {declare} SQL{{{how} OPEN C1 USING :NAMES}}. SQL{{FETCH C1 INTO :NAME}}. DISPLAY NAME.")
    };
    let of = |element: &str, row: &str| answer("SELECT NAME FROM CUST WHERE A = :Q", &format!("with = {{ '{element}' = '{row}' }}\nrows = [['B']]"));
    let run = |toml: &str, how: &str| {
        let (out, result, d) = outcome(toml, &source(&open(how)));
        ((out, result), d)
    };
    let (shown, d) = run(&of("Q(2)", "BB"), "FOR :N");
    assert_eq!(shown, ("B    \n".to_string(), Ok(0)));
    assert_eq!(d.statements()[0].values, [(":Q(1)".to_string(), Some("AA".to_string())), (":Q(2)".to_string(), Some("BB".to_string())), (":N".to_string(), Some("2".to_string()))]);
    // Without FOR all the elements are used.
    assert_eq!(run(&of("Q(3)", "CC"), "").0, ("B    \n".to_string(), Ok(0)));
    // The answer can be for the OPEN itself, with or without the FOR clause.
    let own = answer("OPEN C1 USING :NAMES", "with = { 'Q(2)' = 'BB' }\nrows = [['C']]");
    assert_eq!(run(&own, "FOR :N").0, ("C    \n".to_string(), Ok(0)));
    let why = run(&answer("OPEN C1 USING :NAMES", "with = { 'Q(2)' = 'CC' }\nrows = [['C']]"), "FOR :N").0.1.unwrap_err();
    assert!(why.contains("has no answer with :Q(1) = AA, :Q(2) = BB, :N = 2 for FOR :N OPEN C1 USING :NAMES"), "{why}");
    // More than the table has.
    let too_many = format!("MOVE 'AA' TO NAMES(1). MOVE 4 TO N. {declare} SQL{{FOR :N OPEN C1 USING :NAMES}}.");
    assert_eq!(outcome(&of("Q(1)", "AA"), &source(&too_many)).1.unwrap_err(), "there are 4 rows, but a table only has 3: FOR :N OPEN C1 USING :NAMES");

}

/// Pro*COBOL: "simple host variables are treated as host tables of dimension one and Pro*COBOL
/// always uses the smallest declared dimension" (G 7-10; 7-7 for INTO). So OPEN with tables and
/// scalars in USING is for the first element of the tables, and FOR :n before an OPEN without
/// tables can only be 1, as FOR must not exceed the smallest dimension (G 7-12, E-51, 9-21).
#[test]
fn open_with_scalars_of_pro_cobol() {
    let fill = "MOVE 'AA' TO NAMES(1). MOVE 'BB' TO NAMES(2). MOVE 'CC' TO NAMES(3). MOVE 'ZZ' TO Q.";
    let one = "SQL{DECLARE C1 CURSOR FOR SELECT NAME FROM CUST WHERE A = :Q}.";
    let two = "SQL{DECLARE C2 CURSOR FOR SELECT NAME FROM CUST WHERE A = :Q AND B = :NAME}.";
    let run = |toml: &str, n: u32, declare: &str, open: &str| {
        let cursor = if declare == two { "C2" } else { "C1" };
        let text = format!("{fill} MOVE {n} TO N. {declare} SQL{{{open}}}. SQL{{FETCH {cursor} INTO :NAME}}. DISPLAY NAME.");
        let (out, result, d) = outcome_for(toml, &source(&text), true);
        ((out, result), d.statements().first().map(|s| s.values.clone()).unwrap_or_default())
    };
    let of_two = answer("SELECT NAME FROM CUST WHERE A = :Q AND B = :NAME", "with = { 'Q(1)' = 'AA', 'NAME' = 'ZZ' }\nrows = [['B']]");
    let pair = |a: &str, b: &str| (a.to_string(), Some(b.to_string()));
    // With PICX=CHARF, the default, a PIC X goes with its trailing blanks (4-23, 14-25): Q PIC X(80),
    // and an element of a host table, NAMES PIC X(3) (T0352).
    let zz = format!("{:<80}", "ZZ");
    // Tables and a scalar: the first element of the table.
    let (shown, values) = run(&of_two, 0, two, "OPEN C2 USING :NAMES, :Q");
    assert_eq!(shown, ("B    \n".to_string(), Ok(0)));
    assert_eq!(values, [pair(":Q(1)", "AA "), pair(":NAME", &zz)]);
    let (shown, values) = run(&of_two, 1, two, "FOR :N OPEN C2 USING :NAMES, :Q");
    assert_eq!(shown, ("B    \n".to_string(), Ok(0)));
    assert_eq!(values, [pair(":Q(1)", "AA "), pair(":NAME", &zz), pair(":N", "1")]);
    let ((_, result), _) = run(&of_two, 2, two, "FOR :N OPEN C2 USING :NAMES, :Q");
    assert_eq!(result.unwrap_err(), "there are 2 rows, but a table only has 1: FOR :N OPEN C2 USING :NAMES, :Q");
    // No table: FOR can only be 1.
    let of_one = answer("SELECT NAME FROM CUST WHERE A = :Q", "with = { 'Q' = 'ZZ' }\nrows = [['C']]");
    for open in ["FOR :N OPEN C1 USING :Q", "FOR :N OPEN C1"] {
        let (shown, values) = run(&of_one, 1, one, open);
        assert_eq!(shown, ("C    \n".to_string(), Ok(0)), "{open}");
        assert!(values.contains(&pair(":Q", &zz)) && values.contains(&pair(":N", "1")), "{open}: {values:?}");
        let ((_, result), _) = run(&of_one, 3, one, open);
        assert_eq!(result.unwrap_err(), format!("there are 3 rows, but a table only has 1: {open}"));
    }
}

/// Pro*COBOL: CALL ... INTO receives the value which the function returns, with its indicator
/// (G E-9, 6-16). What happens when there is none is not told, so the SQLCODE is the one of the
/// answer.
#[test]
fn call_into_of_pro_cobol() {
    let run = |toml: &str, procedure: &str| {
        let (out, result, d) = outcome_for(toml, &source(procedure), true);
        ((out, result), d)
    };
    let call = "MOVE 5 TO N MOVE 1 TO PRICE. SQL{CALL MATHPKG.FACT(:N) INTO :PRICE:I}. DISPLAY N PRICE I SQLCODE.";
    let of = |rest: &str| answer("CALL MATHPKG.FACT ... INTO ...", rest);
    let (shown, d) = run(&of("rows = [[120]]"), call);
    assert_eq!(shown, ("+0005+00120.00+0000+0000000000\n".to_string(), Ok(0)));
    assert_eq!(d.statements()[0].values, [(":N".to_string(), Some("5".to_string()))]);
    let (shown, _) = run(&of("rows = [[{ null = true }]]"), call);
    assert_eq!(shown, ("+0005+00001.00-0001+0000000000\n".to_string(), Ok(0)));
    // What it sets as well.
    let (shown, _) = run(&of("rows = [[6]]\n[sql.sets]\nN = 7"), call);
    assert_eq!(shown, ("+0007+00006.00+0000+0000000000\n".to_string(), Ok(0)));
    let (shown, _) = run(&of("rows = []"), call);
    assert_eq!(shown, ("+0005+00001.00+0000+0000000000\n".to_string(), Ok(0)));
    let (shown, _) = run(&of("sqlcode = -1403"), call);
    assert_eq!(shown, ("+0005+00001.00+0000-0000001403\n".to_string(), Ok(0)));
    assert_eq!(run(&of("sqlcode = 0"), call).0.1.unwrap_err(), "the answer in line 2 of the description of the input needs `rows`, as this statement gets a row");
    assert_eq!(run(&of("rows = [[1], [2]]"), call).0.1.unwrap_err(), "the answer in line 2 of the description of the input has 2 rows, but this statement gets one: \
        CALL MATHPKG.FACT(:N) INTO :PRICE:I");
    // Without host variables in its arguments.
    assert_eq!(run(&answer("CALL P INTO :N", "rows = [[7]]"), "SQL{CALL P INTO :N}. DISPLAY N.").0, ("+0007\n".to_string(), Ok(0)));

    let refused = |procedure: &str, expected: &str| {
        let errors = lowered_for(&source(procedure), true).map(|p| p[0].to_string()).unwrap_err();
        assert!(errors.iter().any(|e| e.contains(expected)), "{errors:?}");
    };
    refused("SQL{CALL P(:N) INTO :NAMES}.", "not supported: CALL P(:N) INTO :NAMES, as it has tables");
    refused("SQL{CALL P(:N) INTO :N, :C}.", "not understood");
    let errors = lowered(&source("SQL{CALL P(:N) INTO :C}.")).map(|p| p[0].to_string()).unwrap_err();
    assert!(errors.iter().any(|e| e.contains("not supported: CALL P(:N) INTO :C, as INTO of CALL is of Pro*COBOL")), "{errors:?}");
}

/// ANSI dynamic SQL of Pro*COBOL with FOR n: tables in the descriptors, for OPEN, EXECUTE and
/// FETCH (G 10-7), and the INTO descriptor of OPEN for RETURNING (10-18).
#[test]
fn ansi_arrays() {
    let data = "01 SQLCA. 05 SQLCODE PIC S9(9) COMP. 01 SQLSTATE PIC X(5).
        01 DYN-STATEMENT PIC X(80) VALUE \"SELECT ENAME FROM EMP WHERE DEPTNO =:DEPTNO-DAT\".
        01 DML-STATEMENT PIC X(120) VALUE \"INSERT INTO EMP (ENAME, DEPTNO) VALUES (:ENAME-DAT, :DEPTNO-DAT) RETURNING EMPNO INTO :EMPNO-OUT\".
        01 DEPTNO-TYP PIC S9(9) COMP VALUE 96. 01 DEPTNO-LEN PIC S9(9) COMP VALUE 5.
        01 DEPTNO-TAB. 05 DEPTNO-DAT PIC X(5) OCCURS 3.
        01 ENAME-TYP PIC S9(9) COMP VALUE 96. 01 ENAME-LEN PIC S9(9) COMP VALUE 6.
        01 ENAME-TAB. 05 ENAME-DAT PIC X(6) OCCURS 3.
        01 EMPNO-TYP PIC S9(9) COMP VALUE 3. 01 EMPNO-LEN PIC S9(9) COMP VALUE 4.
        01 EMPNO-TAB. 05 EMPNO-OUT PIC S9(9) COMP OCCURS 2.
        01 NAME PIC X(6). 01 N PIC S9(9) COMP VALUE 2.";
    let program = |procedure: &str| {
        let procedure = procedure.replace("SQL{", "EXEC SQL ").replace('}', " END-EXEC");
        format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{data}\nPROCEDURE DIVISION.\n{procedure}\n")
    };
    let options = |given: &[&str]| {
        let given: Vec<String> = given.iter().map(|s| s.to_string()).collect();
        Some(OracleOptions::of(&[&given]).unwrap())
    };
    let run = |toml: &str, procedure: &str| {
        let (out, result, _) = outcome_with(toml, &program(procedure), options(&["DYNAMIC=ANSI"]));
        (out, result)
    };
    let values = "MOVE 'AA' TO DEPTNO-DAT(1). MOVE 'BB' TO DEPTNO-DAT(2). MOVE 'CC' TO DEPTNO-DAT(3).";
    // The elements go by the name of the bind variable with the number of the element, as for a
    // table of host variables.
    let query = "other-sql = { sqlcode = 0 }\n[[sql]]\nstatement = 'SELECT ENAME FROM EMP WHERE DEPTNO =:DEPTNO-DAT'\nwith = { 'DEPTNO-DAT(2)' = 'BB' }\nrows = [['SMITH'], ['JONES']]\n";
    let open = format!("{values}
        SQL{{FOR :N ALLOCATE DESCRIPTOR 'in'}}. SQL{{ALLOCATE DESCRIPTOR 'out'}}.
        SQL{{PREPARE s FROM :DYN-STATEMENT}}.
        SQL{{SET DESCRIPTOR 'in' COUNT = 1}}.
        SQL{{SET DESCRIPTOR 'in' VALUE 1 TYPE = :DEPTNO-TYP, LENGTH = :DEPTNO-LEN}}.
        SQL{{FOR :N SET DESCRIPTOR 'in' VALUE 1 DATA = :DEPTNO-DAT}}.
        SQL{{DECLARE c CURSOR FOR s}}.
        SQL{{FOR :N OPEN c USING DESCRIPTOR 'in'}}.
        SQL{{FETCH c INTO :NAME}}. DISPLAY NAME.");
    assert_eq!(run(query, &open), ("SMITH \n".to_string(), Ok(0)));
    // Two rows into a table with value semantics, which GET DESCRIPTOR takes.
    let fetch = format!("{values}
        SQL{{FOR :N ALLOCATE DESCRIPTOR 'in'}}. SQL{{FOR :N ALLOCATE DESCRIPTOR 'out'}}.
        SQL{{PREPARE s FROM :DYN-STATEMENT}}.
        SQL{{SET DESCRIPTOR 'in' COUNT = 1}}.
        SQL{{SET DESCRIPTOR 'in' VALUE 1 TYPE = :DEPTNO-TYP, LENGTH = :DEPTNO-LEN}}.
        SQL{{FOR :N SET DESCRIPTOR 'in' VALUE 1 DATA = :DEPTNO-DAT}}.
        SQL{{SET DESCRIPTOR 'out' COUNT = 1}}.
        SQL{{SET DESCRIPTOR 'out' VALUE 1 TYPE = :ENAME-TYP, LENGTH = :ENAME-LEN}}.
        SQL{{FOR :N SET DESCRIPTOR 'out' VALUE 1 DATA = :ENAME-DAT}}.
        SQL{{DECLARE c CURSOR FOR s}}.
        SQL{{FOR :N OPEN c USING DESCRIPTOR 'in'}}.
        SQL{{FOR :N FETCH c INTO DESCRIPTOR 'out'}}.
        SQL{{FOR :N GET DESCRIPTOR 'out' VALUE 1 :ENAME-DAT = DATA}}.
        DISPLAY ENAME-DAT(1). DISPLAY ENAME-DAT(2). DISPLAY SQLCODE.");
    assert_eq!(run(query, &fetch), ("SMITH \nJONES \n+000000000\n".to_string(), Ok(0)));
    // The sizes must be the same (10-7).
    let other = open.replace("SQL{FOR :N OPEN c", "SQL{OPEN c");
    let text = run(query, &other).1.unwrap_err();
    assert!(text.contains("the manual says that the sizes must be the same"), "{text}");
    // INTO DESCRIPTOR of OPEN is for RETURNING, and the manual does not say which descriptor the host
    // variables of RETURNING belong to.
    let dml = "other-sql = { sqlcode = 0 }\n[[sql]]\nstatement = 'INSERT INTO EMP ...'\nrows = [[8001], [8002]]\n";
    let insert = format!("{values}
        SQL{{FOR :N ALLOCATE DESCRIPTOR 'in'}}. SQL{{FOR :N ALLOCATE DESCRIPTOR 'out'}}.
        SQL{{PREPARE d FROM :DML-STATEMENT}}.
        SQL{{SET DESCRIPTOR 'in' COUNT = 2}}.
        SQL{{SET DESCRIPTOR 'in' VALUE 1 TYPE = :ENAME-TYP, LENGTH = :ENAME-LEN}}.
        SQL{{FOR :N SET DESCRIPTOR 'in' VALUE 1 DATA = :ENAME-DAT}}.
        SQL{{SET DESCRIPTOR 'in' VALUE 2 TYPE = :DEPTNO-TYP, LENGTH = :DEPTNO-LEN}}.
        SQL{{FOR :N SET DESCRIPTOR 'in' VALUE 2 DATA = :DEPTNO-DAT}}.
        SQL{{SET DESCRIPTOR 'out' COUNT = 1}}.
        SQL{{SET DESCRIPTOR 'out' VALUE 1 TYPE = :EMPNO-TYP, LENGTH = :EMPNO-LEN}}.
        SQL{{FOR :N SET DESCRIPTOR 'out' VALUE 1 REF DATA = :EMPNO-OUT}}.
        SQL{{DECLARE d1 CURSOR FOR d}}.
        SQL{{FOR :N OPEN d1 USING DESCRIPTOR 'in' INTO DESCRIPTOR 'out'}}.");
    let text = run(dml, &insert).1.unwrap_err();
    assert!(text.contains("does not say which descriptor the host variables of RETURNING belong to"), "{text}");
    assert!(text.contains(&unspecified_text("USQ027", None)), "{text}");

}
/// Pro*COBOL: COMMIT with COMMENT ends the current transaction as COMMIT does; COMMIT FORCE commits
/// only the in-doubt transaction, and leaves the current one (G E-11, 3-17).
#[test]
fn commit_of_pro_cobol() {
    let after = |query: &str, commit: &str| {
        let toml = format!("other-sql = {{ sqlcode = 0 }}\n{}", answer(query, "rows = [['A'], ['B']]"));
        let text = format!("SQL{{DECLARE C1 CURSOR FOR {query}}}. SQL{{OPEN C1}}. SQL{{FETCH C1 INTO :NAME}}. DISPLAY NAME. {commit} SQL{{FETCH C1 INTO :NAME}}. DISPLAY NAME.");
        let (out, result, _) = outcome_for(&toml, &source(&text), true);
        (out, result)
    };
    let unknown = "whether the cursor C1 is still open after COMMIT depends on the database: the description of the input needs an answer for FETCH C1 INTO :NAME";
    let stays = ("A    \nB    \n".to_string(), Ok(0));
    // A cursor which is not FOR UPDATE stays open across COMMIT with MODE=ORACLE.
    for commit in ["SQL{COMMIT}", "SQL{COMMIT WORK COMMENT 'In-doubt trans; notify Order Entry'}", "SQL{COMMIT FORCE '22.31.83'}", "SQL{COMMIT FORCE '22.31.83', 5}"] {
        assert_eq!(after("SELECT NAME FROM CUST", commit), stays, "{commit}");
    }
    // One which is FOR UPDATE is closed by COMMIT with COMMENT, but not by COMMIT FORCE, which
    // does not affect the current transaction whatever else is in the statement.
    let for_update = "SELECT NAME FROM CUST FOR UPDATE";
    assert_eq!(after(for_update, "SQL{COMMIT COMMENT 'x'}"), ("A    \n".to_string(), Err(unknown.to_string())));
    assert_eq!(after(for_update, "SQL{COMMIT FORCE '22.31.83'}"), stays);
    // RELEASE comes after COMMENT, and is not shown after FORCE (G E-11).
    // RELEASE logs off (3-11), so the FETCH after it is the point USQ067 (`statements_after_release_3_11_3_12`).
    let logged_off = "RELEASE logged off the database (Pro*COBOL Programmer's Guide 10.2, 3-11, 3-12) and no CONNECT followed";
    for (query, commit) in [
        (for_update, "SQL{COMMIT COMMENT 'x' RELEASE}"),
        (for_update, "SQL{COMMIT WORK COMMENT 'x' RELEASE}"),
        ("SELECT NAME FROM CUST", "SQL{COMMIT WORK RELEASE}"),
        ("SELECT NAME FROM CUST", "SQL{COMMIT RELEASE}"),
    ] {
        let (out, result) = after(query, commit);
        let failed = result.unwrap_err();
        assert_eq!(out, "A    \n", "{commit}: {failed}");
        assert!(failed.contains(logged_off) && failed.contains("USQ067"), "{commit}: {failed}");
    }

    let refused = |procedure: &str, expected: &str| {
        let errors = lowered_for(&source(procedure), true).map(|p| p[0].to_string()).unwrap_err();
        assert!(errors.iter().any(|e| e.contains(expected)), "{errors:?}");
    };
    refused("SQL{COMMIT COMMENT '123456789012345678901234567890123456789012345678901'}.", "has a comment of 51 characters, of which there can be 50 at most");
    // Fifty characters are allowed.
    assert!(lowered_for(&source("SQL{COMMIT COMMENT '12345678901234567890123456789012345678901234567890'}."), true).is_ok());
    // COMMENT and FORCE are alternatives, and RELEASE follows COMMENT, not FORCE.
    refused("SQL{COMMIT COMMENT 'x' FORCE 'y'}.", "not understood");
    refused("SQL{COMMIT FORCE 'x' RELEASE}.", "not understood");
    refused("SQL{COMMIT RELEASE FORCE 'x'}.", "not understood");
    let errors = lowered(&source("SQL{COMMIT FORCE '22.31.83'}.")).map(|p| p[0].to_string()).unwrap_err();
    assert!(errors.iter().any(|e| e.contains("not supported: COMMIT FORCE '22.31.83', as COMMENT and FORCE of COMMIT are of Pro*COBOL")), "{errors:?}");
}

/// Pro*COBOL: a subquery as the table of INSERT, UPDATE and DELETE, which changes the rows of its
/// base table as that of a view is (G E-23, E-40, E-64). The database refuses it where the query
/// has a set operator, DISTINCT, an aggregate or analytic function, GROUP BY, ORDER BY, CONNECT BY
/// or START WITH, or a subquery in its list of columns (SQL Language Reference 23, CREATE VIEW,
/// "Notes on Updatable Views", and DELETE), so its answer must be an error. For a join, functions
/// which are not aggregates of the manual, and expressions, the answer tells what happens.
#[test]
fn subquery_as_the_table() {
    let with = |toml: &str, procedure: &str| {
        let (out, result, d) = outcome_for(toml, &source(procedure), true);
        ((out, result), d)
    };
    let run = |procedure: &str| with("other-sql = { sqlcode = 0 }", procedure);
    let (shown, d) = run("MOVE 7 TO N. SQL{DELETE FROM (SELECT A FROM T WHERE A = :N) WHERE B = 1}. DISPLAY SQLCODE.");
    assert_eq!(shown, ("+0000000000\n".to_string(), Ok(0)));
    assert_eq!(d.statements()[0].values, [(":N".to_string(), Some("7".to_string()))]);
    assert_eq!(run("SQL{UPDATE (SELECT A FROM T) SET A = :N}. DISPLAY SQLCODE.").0, ("+0000000000\n".to_string(), Ok(0)));
    assert_eq!(run("SQL{INSERT INTO (SELECT * FROM U) VALUES (:N)}. DISPLAY SQLCODE.").0, ("+0000000000\n".to_string(), Ok(0)));
    assert_eq!(run("SQL{DELETE FROM (SELECT A FROM T WHERE B IN (SELECT B FROM U))}. DISPLAY SQLCODE.").0, ("+0000000000\n".to_string(), Ok(0)));

    // What the database refuses: an error is the answer, and none other.
    let error = "other-sql = { sqlcode = -1732 }";
    for (query, why) in [
        ("SELECT DISTINCT A FROM T", "has DISTINCT"),
        ("SELECT A FROM T UNION SELECT A FROM U", "has a set operator"),
        ("SELECT A FROM T ORDER BY A", "has an ORDER BY clause"),
        ("SELECT A FROM T GROUP BY A", "has a GROUP BY clause"),
        ("SELECT A FROM T GROUP BY A HAVING A > 1", "has a GROUP BY clause"),
        ("SELECT A FROM T START WITH A = 1 CONNECT BY PRIOR A = B", "has a CONNECT BY or START WITH clause"),
        ("SELECT COUNT(*) FROM T", "has the aggregate function COUNT"),
        ("SELECT A, REGR_SLOPE(A, B) FROM T", "has the aggregate function REGR_SLOPE"),
        ("SELECT A, RANK() OVER (ORDER BY A) FROM T", "has an analytic function"),
        ("SELECT A, (SELECT B FROM U) FROM T", "has a subquery in its list of columns"),
        ("SELECT A FROM (SELECT DISTINCT A FROM T)", "has DISTINCT"),
    ] {
        let statement = format!("DELETE FROM ({query})");
        let ((shown, result), _) = with(error, &format!("SQL{{{statement}}}. DISPLAY SQLCODE."));
        assert_eq!((shown.as_str(), result), ("-0000001732\n", Ok(0)), "{query}");
        let ((_, result), _) = run(&format!("SQL{{{statement}}}."));
        let expected = format!("the answer gives SQLCODE 0, but the database refuses this statement, as the subquery of its table {why} (SQL Language Reference 23, CREATE VIEW and DELETE), so it has to be an error: {statement}");
        assert_eq!(result, Err(expected), "{query}");
    }
    // What the database tells.
    for statement in [
        "DELETE FROM (SELECT A FROM T, U WHERE T.B = U.B)",
        "DELETE FROM (SELECT A FROM T JOIN U ON T.B = U.B)",
        "UPDATE (SELECT A FROM (SELECT A FROM T)) SET A = 1",
        "UPDATE (SELECT A, UPPER(B) C FROM T) SET A = 1",
        "DELETE FROM (SELECT A + 1 FROM T)",
        "INSERT INTO (SELECT A, B FROM T, U) VALUES (1, 2)",
    ] {
        assert_eq!(run(&format!("SQL{{{statement}}}. DISPLAY SQLCODE.")).0, ("+0000000000\n".to_string(), Ok(0)), "{statement}");
        assert_eq!(with(error, &format!("SQL{{{statement}}}. DISPLAY SQLCODE.")).0, ("-0000001732\n".to_string(), Ok(0)), "{statement}");
    }
    // What the notes on updatable views do not tell: only the database decides (with one, see
    // apps/cobaltite-cli/tests/oracle/subquery.cbl), and without one it is refused when executed,
    // whatever the answer is.
    for (statement, why) in [
        ("DELETE FROM (SELECT A FROM T FOR UPDATE)", "has updatability, of which the notes on updatable views tell nothing"),
        ("DELETE FROM (SELECT A FROM T FOR READ ONLY)", "has updatability"),
        ("DELETE FROM (SELECT A FROM T WITH READ ONLY)", "has "),
        ("DELETE FROM (SELECT A FROM T MODEL DIMENSION BY (A) MEASURES (B) RULES (B[1] = 0))", "has "),
    ] {
        for answer in ["other-sql = { sqlcode = 0 }", error] {
            let ((_, result), _) = with(answer, &format!("SQL{{{statement}}}."));
            let message = result.unwrap_err();
            let expected = format!("not supported without a database: {statement}, as the subquery of its table {why}");
            assert!(message.starts_with(&expected) && message.contains("only the database of [database] decides"), "{message}");
        }
    }
    let errors = lowered(&source("SQL{DELETE FROM (SELECT A FROM T)}.")).map(|p| p[0].to_string()).unwrap_err();
    assert!(errors.iter().any(|e| e.contains("not supported: DELETE FROM (SELECT A FROM T), as a subquery as the table of INSERT, UPDATE and DELETE is of Pro*COBOL")), "{errors:?}");
}

/// Pro*COBOL: a name of its own for the table of INSERT, t_alias of insert_into_clause::= (INSERT, SQL
/// Language Reference 26, chapter 18), goes to the database as the program has it. "You cannot specify
/// t_alias during a multi-table insert" (the same page), and AS is not in the diagram: with a host variable
/// these are refused before the program runs, as is any name without Pro*COBOL; without one the text goes to
/// the database as it is, which tells.
#[test]
fn a_name_for_the_table_of_insert() {
    let run = |sql: &str| {
        let (out, result, d) = outcome_for("other-sql = { sqlcode = 0 }", &source(&format!("MOVE 7 TO N. SQL{{{sql}}}. DISPLAY SQLCODE.")), true);
        assert_eq!((out.as_str(), result), ("+0000000000\n", Ok(0)), "{sql}");
        assert_eq!(d.statements()[0].text, sql);
        d.statements()[0].values.clone()
    };
    let n = || (":N".to_string(), Some("7".to_string()));
    for (sql, values) in [
        ("INSERT INTO T E (E.A, B) VALUES (:N, 'X')", vec![n()]),
        ("INSERT INTO T E VALUES (:N)", vec![n()]),
        ("INSERT INTO T PARTITION (P1) E (A) VALUES (:N)", vec![n()]),
        ("INSERT INTO (SELECT A FROM T WHERE A < :N) E (E.A) VALUES (:N)", vec![n(), n()]),
        ("INSERT INTO T E (A) SELECT U.A FROM U WHERE U.B = :N", vec![n()]),
        ("INSERT INTO T E (A) VALUES (1)", vec![]),
        ("INSERT ALL INTO T E (A) VALUES (1) SELECT B FROM U", vec![]),
        ("INSERT INTO T AS E (A) VALUES (1)", vec![]),
    ] {
        assert_eq!(run(sql), values, "{sql}");
    }
    let returning = "MOVE 7 TO N. SQL{INSERT INTO T E (A) VALUES (:N) RETURNING E.A INTO :I}. DISPLAY I.";
    let (out, result, _) = outcome_for(&answer("insert into t e ...", "rows = [[8]]"), &source(returning), true);
    assert_eq!((out.as_str(), result), ("+0008\n", Ok(0)));

    let errors = |sql: &str, pro_cobol: bool| lowered_for(&source(&format!("DISPLAY 'RAN'. SQL{{{sql}}}.")), pro_cobol).map(|_| ()).unwrap_err();
    let several = errors("INSERT ALL INTO T E (A) VALUES (:N) SELECT B FROM U", true);
    assert!(several.iter().any(|e| e.starts_with("not understood: ") && e.contains("INTO T E (A) VALUES (:N)")), "{several:?}");
    let with_as = errors("INSERT INTO T AS E (A) VALUES (:N)", true);
    assert!(with_as.iter().any(|e| e == "not understood: AS E (A) VALUES (:N)"), "{with_as:?}");
    let other = errors("INSERT INTO T E (A) VALUES (:N)", false);
    assert_eq!(other, ["not supported: INSERT INTO T E (A) VALUES (:N), as a name of its own for the table of INSERT is of Pro*COBOL"]);
    let d = check("other-sql = { sqlcode = 0 }", "SQL{INSERT INTO T E (A) VALUES (1)}. DISPLAY SQLCODE.", "+0000000000\n");
    assert_eq!(d.statements().len(), 1);
}

/// Pro*COBOL: EXPLAIN PLAN, AUDIT, NOAUDIT, ANALYZE and COMMENT ON, whose syntax and what they do
/// to a transaction are in the SQL Language Reference 23 (chapter 10, and the statements).
#[test]
fn explain_and_auditing_statements() {
    let run = |procedure: &str| {
        let (out, result, d) = outcome_for("other-sql = { sqlcode = 0 }", &source(procedure), true);
        ((out, result), d)
    };
    let ((shown, result), d) = run("MOVE 7 TO N. SQL{EXPLAIN PLAN SET STATEMENT_ID = 'P' INTO PLAN_TABLE FOR SELECT A FROM T WHERE A = :N}. DISPLAY SQLCODE.");
    assert_eq!((shown.as_str(), result), ("+0000000000\n", Ok(0)));
    assert_eq!(d.statements()[0].text, "EXPLAIN PLAN SET STATEMENT_ID = 'P' INTO PLAN_TABLE FOR SELECT A FROM T WHERE A = :N");
    assert_eq!(d.statements()[0].values, [(":N".to_string(), Some("7".to_string()))]);
    for statement in [
        "EXPLAIN PLAN FOR UPDATE T SET A = 1",
        "AUDIT SELECT TABLE BY hr",
        "AUDIT POLICY pol BY USERS WITH GRANTED ROLES DBA",
        "AUDIT CONTEXT NAMESPACE userenv ATTRIBUTES current_user, db_name BY hr",
        "NOAUDIT SELECT ON hr.employees WHENEVER SUCCESSFUL",
        "NOAUDIT POLICY pol BY hr",
        "ANALYZE TABLE orders PARTITION (P1) COMPUTE STATISTICS FOR ALL INDEXED COLUMNS SIZE 2",
        "ANALYZE INDEX inv_ix VALIDATE STRUCTURE CASCADE ONLINE",
        "ANALYZE TABLE customers LIST CHAINED ROWS INTO chained_rows",
        "ANALYZE CLUSTER personnel DELETE STATISTICS",
        "COMMENT ON TABLE hr.employees IS 'People'",
        "COMMENT ON COLUMN hr.employees.job_id IS 'Job'",
    ] {
        let ((shown, result), d) = run(&format!("SQL{{{statement}}}. DISPLAY SQLCODE."));
        assert_eq!((shown.as_str(), result), ("+0000000000\n", Ok(0)), "{statement}");
        assert_eq!(d.statements()[0].text, statement);
    }

    // AUDIT, NOAUDIT, ANALYZE and COMMENT are data definition statements, which commit before and
    // after themselves, and so close the cursors which a COMMIT closes; EXPLAIN PLAN is one of data
    // manipulation, and does not.
    let after = |query: &str, end: &str| {
        let toml = format!("other-sql = {{ sqlcode = 0 }}\n{}", answer(query, "rows = [['A'], ['B']]"));
        let text = format!("SQL{{DECLARE C1 CURSOR FOR {query}}}. SQL{{OPEN C1}}. SQL{{FETCH C1 INTO :NAME}}. DISPLAY NAME. {end} SQL{{FETCH C1 INTO :NAME}}. DISPLAY NAME.");
        let (out, result, _) = outcome_for(&toml, &source(&text), true);
        (out, result)
    };
    let unknown = |by: &str| {
        Err(format!("whether the cursor C1 is still open after {by} depends on the database: the description of the input needs an answer for FETCH C1 INTO :NAME"))
    };
    let for_update = "SELECT NAME FROM CUST FOR UPDATE";
    for (end, by) in [
        ("SQL{AUDIT SELECT TABLE}", "AUDIT"),
        ("SQL{NOAUDIT SELECT TABLE}", "NOAUDIT"),
        ("SQL{ANALYZE TABLE T COMPUTE STATISTICS}", "ANALYZE"),
        ("SQL{COMMENT ON TABLE T IS 'x'}", "COMMENT"),
        ("SQL{EXECUTE IMMEDIATE 'AUDIT SELECT TABLE'}", "AUDIT"),
        ("SQL{EXECUTE IMMEDIATE 'NOAUDIT SELECT TABLE'}", "NOAUDIT"),
        ("SQL{EXECUTE IMMEDIATE 'ANALYZE TABLE T COMPUTE STATISTICS'}", "ANALYZE"),
        ("SQL{EXECUTE IMMEDIATE 'COMMENT ON TABLE T IS ''x'''}", "COMMENT"),
    ] {
        assert_eq!(after(for_update, end), ("A    \n".to_string(), unknown(by)), "{end}");
    }
    let stays = ("A    \nB    \n".to_string(), Ok(0));
    assert_eq!(after(for_update, "SQL{EXPLAIN PLAN FOR SELECT A FROM T2}"), stays);
    assert_eq!(after(for_update, "SQL{EXECUTE IMMEDIATE 'EXPLAIN PLAN FOR SELECT A FROM T2'}"), stays);
    // A cursor which is not FOR UPDATE stays open across them with MODE=ORACLE.
    assert_eq!(after("SELECT NAME FROM CUST", "SQL{AUDIT SELECT TABLE}"), stays);
}

/// Oracle dynamic SQL Method 4 of Pro*COBOL (G chapter 11): the SQLDA which the program declares,
/// SQLADR, SQLNUL and SQLPRC, DESCRIBE BIND VARIABLES FOR, DESCRIBE SELECT LIST FOR, OPEN ... USING
/// DESCRIPTOR and FETCH ... USING DESCRIPTOR.
#[test]
fn oracle_method_4() {
    let data = r#"
01 BNDDSC.
   05 SQLDNUM PIC S9(9) COMP.
   05 SQLDFND PIC S9(9) COMP.
   05 BNDDVAR OCCURS 3 TIMES.
      10 BNDDV PIC S9(9) COMP.
      10 BNDDFMT PIC S9(9) COMP.
      10 BNDDVLN PIC S9(9) COMP.
      10 BNDDFMTL PIC S9(4) COMP.
      10 BNDDVTYP PIC S9(4) COMP.
      10 BNDDI PIC S9(9) COMP.
      10 BNDDH-VNAME PIC S9(9) COMP.
      10 BNDDH-MAX-VNAMEL PIC S9(4) COMP.
      10 BNDDH-CUR-VNAMEL PIC S9(4) COMP.
      10 BNDDI-VNAME PIC S9(9) COMP.
      10 BNDDI-MAX-VNAMEL PIC S9(4) COMP.
      10 BNDDI-CUR-VNAMEL PIC S9(4) COMP.
      10 BNDDFCLP PIC S9(9) COMP.
      10 BNDDFCRCP PIC S9(9) COMP.
01 SELDSC.
   05 SQLDNUM PIC S9(9) COMP.
   05 SQLDFND PIC S9(9) COMP.
   05 SELDVAR OCCURS 3 TIMES.
      10 SELDV PIC S9(9) COMP.
      10 SELDFMT PIC S9(9) COMP.
      10 SELDVLN PIC S9(9) COMP.
      10 SELDFMTL PIC S9(4) COMP.
      10 SELDVTYP PIC S9(4) COMP.
      10 SELDI PIC S9(9) COMP.
      10 SELDH-VNAME PIC S9(9) COMP.
      10 SELDH-MAX-VNAMEL PIC S9(4) COMP.
      10 SELDH-CUR-VNAMEL PIC S9(4) COMP.
      10 SELDI-VNAME PIC S9(9) COMP.
      10 SELDI-MAX-VNAMEL PIC S9(4) COMP.
      10 SELDI-CUR-VNAMEL PIC S9(4) COMP.
      10 SELDFCLP PIC S9(9) COMP.
      10 SELDFCRCP PIC S9(9) COMP.
01 XBNDDI. 05 BND-DI OCCURS 3 TIMES PIC S9(4) COMP.
01 XBNDDV. 05 BND-DV OCCURS 3 TIMES PIC X(10).
01 XBNDDHVNAME. 05 BND-DH-VNAME OCCURS 3 TIMES PIC X(10).
01 XBNDDIVNAME. 05 BND-DI-VNAME OCCURS 3 TIMES PIC X(10).
01 XSELDI. 05 SEL-DI OCCURS 3 TIMES PIC S9(4) COMP.
01 XSELDV. 05 SEL-DV OCCURS 3 TIMES PIC X(10).
01 XSELDHVNAME. 05 SEL-DH-VNAME OCCURS 3 TIMES PIC X(10).
01 DYN-STATEMENT PIC X(80) VALUE "SELECT ENAME, EMPNO, COMM FROM EMP WHERE COMM < :BONUS".
01 J PIC S9(4) COMP.
01 PRECISION PIC S9(9) COMP.
01 SCALE PIC S9(9) COMP.
01 NULL-STATUS PIC S9(9) COMP.
01 DISPLAY-LENGTH PIC S9(9) COMP.
"#;
    let program = |procedure: &str| {
        let procedure = procedure.replace("SQL{", "EXEC SQL ").replace('}', " END-EXEC");
        format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{SQLCA}\n{data}\nPROCEDURE DIVISION.\n{procedure}\n"
        )
    };
    let procedure = r#"
MOVE 3 TO SQLDNUM IN BNDDSC.
MOVE 3 TO SQLDNUM IN SELDSC.
PERFORM VARYING J FROM 1 BY 1 UNTIL J > 3
    MOVE SPACES TO BND-DV(J)
    MOVE SPACES TO BND-DH-VNAME(J)
    MOVE SPACES TO BND-DI-VNAME(J)
    MOVE SPACES TO SEL-DV(J)
    MOVE SPACES TO SEL-DH-VNAME(J)
    MOVE 10 TO BNDDH-MAX-VNAMEL(J)
    MOVE 10 TO BNDDI-MAX-VNAMEL(J)
    MOVE 10 TO SELDH-MAX-VNAMEL(J)
    MOVE 0 TO BND-DI(J)
    MOVE 0 TO SEL-DI(J)
    CALL "SQLADR" USING BND-DV(J) BNDDV(J)
    CALL "SQLADR" USING BND-DH-VNAME(J) BNDDH-VNAME(J)
    CALL "SQLADR" USING BND-DI(J) BNDDI(J)
    CALL "SQLADR" USING BND-DI-VNAME(J) BNDDI-VNAME(J)
    CALL "SQLADR" USING SEL-DV(J) SELDV(J)
    CALL "SQLADR" USING SEL-DH-VNAME(J) SELDH-VNAME(J)
    CALL "SQLADR" USING SEL-DI(J) SELDI(J)
END-PERFORM.
SQL{PREPARE SQLSTMT FROM :DYN-STATEMENT}.
SQL{DECLARE EMPCURSOR CURSOR FOR SQLSTMT}.
SQL{DESCRIBE BIND VARIABLES FOR SQLSTMT INTO BNDDSC}.
DISPLAY SQLDFND IN BNDDSC.
DISPLAY BNDDH-CUR-VNAMEL(1).
DISPLAY BND-DH-VNAME(1).
MOVE SQLDFND IN BNDDSC TO SQLDNUM IN BNDDSC.
MOVE 1 TO BNDDVTYP(1).
MOVE "625" TO BND-DV(1).
MOVE 3 TO BNDDVLN(1).
SQL{OPEN EMPCURSOR USING DESCRIPTOR BNDDSC}.
SQL{DESCRIBE SELECT LIST FOR SQLSTMT INTO SELDSC}.
DISPLAY SQLDFND IN SELDSC.
MOVE SQLDFND IN SELDSC TO SQLDNUM IN SELDSC.
PERFORM VARYING J FROM 1 BY 1 UNTIL J > SQLDNUM IN SELDSC
    CALL "SQLNUL" USING SELDVTYP(J) SELDVTYP(J) NULL-STATUS
    DISPLAY SELDVTYP(J) NULL-STATUS
    IF SELDVTYP(J) = 2
        CALL "SQLPRC" USING SELDVLN(J) PRECISION SCALE
        DISPLAY PRECISION SCALE
        IF PRECISION = 0
            MOVE 10 TO DISPLAY-LENGTH
        ELSE
            COMPUTE DISPLAY-LENGTH = PRECISION + 2
        END-IF
        MOVE DISPLAY-LENGTH TO SELDVLN(J)
    END-IF
    MOVE 1 TO SELDVTYP(J)
END-PERFORM.
DISPLAY SEL-DH-VNAME(2).
SQL{FETCH EMPCURSOR USING DESCRIPTOR SELDSC}.
DISPLAY "[" SEL-DV(1) "]".
DISPLAY "[" SEL-DV(2) "]".
DISPLAY "[" SEL-DV(3) "]".
DISPLAY SEL-DI(1) SEL-DI(2) SEL-DI(3).
DISPLAY SQLCODE.
SQL{CLOSE EMPCURSOR}.
"#;
    // DESCRIBE SELECT LIST FOR ... is the same as DESCRIBE ... INTO (G 11-17), so both forms run,
    // with the columns answer by the text of the prepared statement.
    let toml = "other-sql = { sqlcode = 0 }\n\
        [[sql]]\nstatement = 'SELECT ENAME, EMPNO, COMM FROM EMP WHERE COMM < :BONUS'\nwith = { 'BONUS' = 625 }\nrows = [['MARTIN', 7654, 482.50]]\n\
        [[sql]]\nstatement = 'SELECT ENAME, EMPNO, COMM FROM EMP WHERE COMM < :BONUS'\ncolumns = [{ name = 'ENAME', oracle-type = 1, oracle-length = 10, nullable = 1 }, { name = 'EMPNO', oracle-type = 2, oracle-length = 22, precision = 4, scale = 0, nullable = 0 }, { name = 'COMM', oracle-type = 2, oracle-length = 22, precision = 7, scale = 2, nullable = 1 }]\n";
    // The manual's example has 482.50 in a NUMBER(7,2) column, coerced to VARCHAR2 with a length of 9,
    // right-justified: the rows of the description have the number as they write it (482.5), as they
    // do not tell its scale.
    let expected = "+000000001\n\
        +0005\n\
        BONUS     \n\
        +000000003\n\
        +0001+000000001\n\
        +0002+000000000\n\
        +000000004+000000000\n\
        +0002+000000001\n\
        +000000007+000000002\n\
        EMPNO     \n\
        [MARTIN    ]\n\
        [  7654    ]\n\
        [    482.5 ]\n\
        +0000+0000+0000\n\
        +0000000000\n";
    let (out, result, _) = outcome_with(toml, &program(procedure), Some(OracleOptions::default()));
    assert_eq!(result, Ok(0), "{out}");
    assert_eq!(out, expected);
    let plain = procedure.replace("DESCRIBE SELECT LIST FOR SQLSTMT INTO SELDSC", "DESCRIBE SQLSTMT INTO SELDSC");
    assert_ne!(plain, procedure);
    let (out, result, _) = outcome_with(toml, &program(&plain), Some(OracleOptions::default()));
    assert_eq!(result, Ok(0), "{out}");
    assert_eq!(out, expected);
    // A NUMBER which is not coerced comes in the internal format of Oracle (11-14), only the
    // bytes of the number (G 8.0.5, 4-13).
    let internal = procedure
        .replace("        MOVE DISPLAY-LENGTH TO SELDVLN(J)\n", "        MOVE 10 TO SELDVLN(J)\n")
        .replace("    MOVE 1 TO SELDVTYP(J)\n", "    IF SELDVTYP(J) NOT = 2 MOVE 1 TO SELDVTYP(J) END-IF\n")
        .replace(
            "DISPLAY \"[\" SEL-DV(2) \"]\".\nDISPLAY \"[\" SEL-DV(3) \"]\".",
            "IF SEL-DV(2)(1:3) = X'C24D37' AND SEL-DV(2)(4:7) = SPACES DISPLAY 'NUMBER2' END-IF.\nIF SEL-DV(3)(1:4) = X'C2055333' AND SEL-DV(3)(5:6) = SPACES DISPLAY 'NUMBER3' END-IF.",
        );
    assert_ne!(internal, procedure);
    let (out, result, _) = outcome_with(toml, &program(&internal), Some(OracleOptions::default()));
    assert_eq!(result, Ok(0), "{out}");
    assert!(out.contains("[MARTIN    ]\nNUMBER2\nNUMBER3\n"), "{out}");
    // The name of a select-list item in the character set of NLS_LANG, as the text of host
    // variables (Pro*COBOL Programmer's Guide 12.2, 4-33; 11-9): あ of JA16SJIS is X'82A0', 2 bytes.
    let sjis = format!("environment = {{ NLS_LANG = 'JAPANESE_JAPAN.JA16SJIS' }}\n{}", toml.replace("name = 'EMPNO'", "name = '\u{3042}'"));
    let named = procedure.replace("DISPLAY SEL-DH-VNAME(2).", "DISPLAY SELDH-CUR-VNAMEL(2).\nIF SEL-DH-VNAME(2)(1:2) = X'82A0' DISPLAY 'SJIS NAME' END-IF.");
    assert_ne!(named, procedure);
    let (out, result, _) = outcome_with(&sjis, &program(&named), Some(OracleOptions::default()));
    assert_eq!(result, Ok(0), "{out}");
    assert!(out.contains("+0002\nSJIS NAME\n"), "{out}");
    // Points no manual settles (docs/unspecified-behaviour.md): a name longer than its buffer
    // (11-9, USQ030), and bind variables other than SQLDNUM (11-5, 11-6, USQ031).
    let short_buffer = procedure.replace("    MOVE 10 TO BNDDH-MAX-VNAMEL(J)\n", "    MOVE 3 TO BNDDH-MAX-VNAMEL(J)\n");
    assert_ne!(short_buffer, procedure);
    let failed = outcome_with(toml, &program(&short_buffer), Some(OracleOptions::default())).1.unwrap_err();
    assert!(failed.contains("the manual does not tell what DESCRIBE puts there when the name is longer") && failed.contains(&unspecified_text("USQ030", None)), "{failed}");
    let other_count = procedure.replace("MOVE SQLDFND IN BNDDSC TO SQLDNUM IN BNDDSC.", "MOVE 2 TO SQLDNUM IN BNDDSC.");
    assert_ne!(other_count, procedure);
    let failed = outcome_with(toml, &program(&other_count), Some(OracleOptions::default())).1.unwrap_err();
    assert!(failed.contains("has 1 bind variables, but SQLDNUM is 2") && failed.contains(&unspecified_text("USQ031", None)), "{failed}");
}

/// EXECUTE ... USING DESCRIPTOR of Oracle dynamic SQL Method 4 (G 11-17, 11-29, 11-30): a statement
/// which is not a query, with the values in the bind SQLDA, and FOR :n of host tables.
#[test]
fn oracle_method_4_execute() {
    let data = r#"
01 BNDDSC.
   05 SQLDNUM PIC S9(9) COMP.
   05 SQLDFND PIC S9(9) COMP.
   05 BNDDVAR OCCURS 3 TIMES.
      10 BNDDV PIC S9(9) COMP.
      10 BNDDFMT PIC S9(9) COMP.
      10 BNDDVLN PIC S9(9) COMP.
      10 BNDDFMTL PIC S9(4) COMP.
      10 BNDDVTYP PIC S9(4) COMP.
      10 BNDDI PIC S9(9) COMP.
      10 BNDDH-VNAME PIC S9(9) COMP.
      10 BNDDH-MAX-VNAMEL PIC S9(4) COMP.
      10 BNDDH-CUR-VNAMEL PIC S9(4) COMP.
      10 BNDDI-VNAME PIC S9(9) COMP.
      10 BNDDI-MAX-VNAMEL PIC S9(4) COMP.
      10 BNDDI-CUR-VNAMEL PIC S9(4) COMP.
      10 BNDDFCLP PIC S9(9) COMP.
      10 BNDDFCRCP PIC S9(9) COMP.
01 XBNDDI. 05 BND-DI OCCURS 3 TIMES PIC S9(4) COMP.
01 XBNDDV. 05 BND-DV OCCURS 3 TIMES PIC X(10).
01 XBNDDHVNAME. 05 BND-DH-VNAME OCCURS 3 TIMES PIC X(10).
01 TBL. 05 TBL-E OCCURS 2 TIMES PIC X(5).
01 DYN-STATEMENT PIC X(80) VALUE "DELETE FROM T WHERE ID = :ID".
01 N PIC S9(4) COMP VALUE 2.
"#;
    let program = |procedure: &str| {
        let procedure = procedure.replace("SQL{", "EXEC SQL ").replace('}', " END-EXEC");
        format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{SQLCA}\n{data}\nPROCEDURE DIVISION.\n{procedure}\n"
        )
    };
    let procedure = r#"
MOVE 1 TO SQLDNUM IN BNDDSC.
MOVE 10 TO BNDDH-MAX-VNAMEL(1).
CALL "SQLADR" USING BND-DV(1) BNDDV(1)
CALL "SQLADR" USING BND-DH-VNAME(1) BNDDH-VNAME(1)
SQL{PREPARE S1 FROM :DYN-STATEMENT}.
SQL{DESCRIBE BIND VARIABLES FOR S1 INTO BNDDSC}.
DISPLAY SQLDFND IN BNDDSC.
MOVE 1 TO BNDDVTYP(1).
MOVE "7" TO BND-DV(1).
MOVE 1 TO BNDDVLN(1).
SQL{EXECUTE S1 USING DESCRIPTOR BNDDSC}.
DISPLAY SQLCODE.
MOVE "100" TO TBL-E(1).
MOVE "200" TO TBL-E(2).
MOVE 1 TO BNDDVTYP(1).
MOVE 5 TO BNDDVLN(1).
CALL "SQLADR" USING TBL-E(1) BNDDV(1)
SQL{FOR :N EXECUTE S1 USING DESCRIPTOR BNDDSC}.
DISPLAY SQLCODE.
"#;
    let toml = "other-sql = { sqlcode = 0 }\n\
        [[sql]]\nstatement = 'DELETE FROM T WHERE ID = :ID'\nwith = { 'ID' = 7 }\nsqlcode = 0\n\
        [[sql]]\nstatement = 'DELETE FROM T WHERE ID = :ID'\nwith = { 'ID(1)' = 100, 'ID(2)' = 200 }\nsqlcode = 0\n";
    let (out, result, _) = outcome_with(toml, &program(procedure), Some(OracleOptions::default()));
    assert_eq!(result, Ok(0), "{out}");
    // SQLDFND = 1 (the placeholder ID); SQLCODE 0 after each EXECUTE, matched by the values.
    assert_eq!(out, "+000000001\n+0000000000\n+0000000000\n", "{out}");
}

/// FETCH ... FOR :n USING DESCRIPTOR of Oracle dynamic SQL Method 4: the table of buffers of each
/// select-list item, one after the other at SELDVLN bytes (G 11-29).
#[test]
fn oracle_method_4_fetch_for() {
    let data = r#"
01 SELDSC.
   05 SQLDNUM PIC S9(9) COMP.
   05 SQLDFND PIC S9(9) COMP.
   05 SELDVAR OCCURS 2 TIMES.
      10 SELDV PIC S9(9) COMP.
      10 SELDFMT PIC S9(9) COMP.
      10 SELDVLN PIC S9(9) COMP.
      10 SELDFMTL PIC S9(4) COMP.
      10 SELDVTYP PIC S9(4) COMP.
      10 SELDI PIC S9(9) COMP.
      10 SELDH-VNAME PIC S9(9) COMP.
      10 SELDH-MAX-VNAMEL PIC S9(4) COMP.
      10 SELDH-CUR-VNAMEL PIC S9(4) COMP.
      10 SELDI-VNAME PIC S9(9) COMP.
      10 SELDI-MAX-VNAMEL PIC S9(4) COMP.
      10 SELDI-CUR-VNAMEL PIC S9(4) COMP.
      10 SELDFCLP PIC S9(9) COMP.
      10 SELDFCRCP PIC S9(9) COMP.
01 XSELDV. 05 SEL-DV OCCURS 2 TIMES PIC X(5).
01 XSELDHVNAME. 05 SEL-DH-VNAME OCCURS 2 TIMES PIC X(10).
01 XSELDI. 05 SEL-DI OCCURS 2 TIMES PIC S9(4) COMP.
01 DYN-STATEMENT PIC X(80) VALUE "SELECT NAME FROM T".
01 N PIC S9(4) COMP VALUE 2.
"#;
    let program = |procedure: &str| {
        let procedure = procedure.replace("SQL{", "EXEC SQL ").replace('}', " END-EXEC");
        format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{SQLCA}\n{data}\nPROCEDURE DIVISION.\n{procedure}\n"
        )
    };
    let procedure = r#"
MOVE 1 TO SQLDNUM IN SELDSC.
MOVE 10 TO SELDH-MAX-VNAMEL(1).
CALL "SQLADR" USING SEL-DV(1) SELDV(1)
CALL "SQLADR" USING SEL-DH-VNAME(1) SELDH-VNAME(1)
CALL "SQLADR" USING SEL-DI(1) SELDI(1)
SQL{PREPARE S1 FROM :DYN-STATEMENT}.
SQL{DECLARE C1 CURSOR FOR S1}.
SQL{OPEN C1}.
SQL{DESCRIBE SELECT LIST FOR S1 INTO SELDSC}.
MOVE 1 TO SELDVTYP(1).
MOVE 5 TO SELDVLN(1).
SQL{FOR :N FETCH C1 USING DESCRIPTOR SELDSC}.
DISPLAY "[" SEL-DV(1) "]".
DISPLAY "[" SEL-DV(2) "]".
DISPLAY SEL-DI(1) SEL-DI(2).
DISPLAY SQLCODE.
SQL{CLOSE C1}.
"#;
    let toml = "other-sql = { sqlcode = 0 }\n\
        [[sql]]\nstatement = 'SELECT NAME FROM T'\nrows = [['AAA'], ['BBB']]\n\
        [[sql]]\nstatement = 'SELECT NAME FROM T'\ncolumns = [{ name = 'NAME', oracle-type = 1, oracle-length = 5, nullable = 0 }]\n";
    let (out, result, _) = outcome_with(toml, &program(procedure), Some(OracleOptions::default()));
    assert_eq!(result, Ok(0), "{out}");
    assert_eq!(out, "[AAA  ]\n[BBB  ]\n+0000+0000\n+0000000000\n", "{out}");
}

/// The buffers of the external datatype INTEGER (3) and the indicators of Oracle dynamic SQL
/// Method 4 are in the order of the bytes of the machine, which the rules tell (run.byte-order):
/// "For byte-swapped platforms, use COMP5 instead of COMP when declaring a SQLDA" (Pro*COBOL
/// Programmer's Guide 10.2, 11-3; 26, GUID-55C667BD, "11.2.3 Declaring a SQLDA"), and Table 11-2
/// has COMP5 for INTEGER there. With the rules of IBM, COMP as in Figure 11-1; with those of Micro
/// Focus (little-endian), COMP-5; a COMP buffer there is read with its bytes swapped, as SQLLIB
/// reads it. The fields of a COMP-5 SQLDA hold whatever fits their bytes, as those of COMP do: the
/// high bit which DESCRIBE sets in SELDVTYP for a column which allows NULL (11-8, 11-15). Without a
/// rule for the byte order the program is refused.
#[test]
fn oracle_method_4_integer_byte_order() {
    let program = |sqlda: &str, buffers: &str| {
        let data = format!(
            "01 BNDDSC. 05 SQLDNUM PIC S9(9) {sqlda}. 05 SQLDFND PIC S9(9) {sqlda}.
   05 BNDDVAR OCCURS 1 TIMES. 10 BNDDV PIC S9(9) {sqlda}. 10 BNDDFMT PIC S9(9) {sqlda}. 10 BNDDVLN PIC S9(9) {sqlda}.
      10 BNDDFMTL PIC S9(4) {sqlda}. 10 BNDDVTYP PIC S9(4) {sqlda}. 10 BNDDI PIC S9(9) {sqlda}.
      10 BNDDH-VNAME PIC S9(9) {sqlda}. 10 BNDDH-MAX-VNAMEL PIC S9(4) {sqlda}. 10 BNDDH-CUR-VNAMEL PIC S9(4) {sqlda}.
01 SELDSC. 05 SQLDNUM PIC S9(9) {sqlda}. 05 SQLDFND PIC S9(9) {sqlda}.
   05 SELDVAR OCCURS 1 TIMES. 10 SELDV PIC S9(9) {sqlda}. 10 SELDFMT PIC S9(9) {sqlda}. 10 SELDVLN PIC S9(9) {sqlda}.
      10 SELDFMTL PIC S9(4) {sqlda}. 10 SELDVTYP PIC S9(4) {sqlda}. 10 SELDI PIC S9(9) {sqlda}.
      10 SELDH-VNAME PIC S9(9) {sqlda}. 10 SELDH-MAX-VNAMEL PIC S9(4) {sqlda}. 10 SELDH-CUR-VNAMEL PIC S9(4) {sqlda}.
01 BND-NUM PIC S9(9) {buffers}. 01 BND-DI PIC S9(4) {sqlda}.
01 SEL-NUM PIC S9(9) {buffers}. 01 SEL-DI PIC S9(4) {sqlda}.
01 SEL-NAME PIC X(10). 01 NULL-STATUS PIC S9(9) {sqlda}.
01 SHOWN PIC -(10)9.
01 DYN-STATEMENT PIC X(80) VALUE \"SELECT EMPNO FROM EMP WHERE DEPTNO = :D\"."
        );
        let procedure = r#"
MOVE 1 TO SQLDNUM IN BNDDSC.
MOVE 3 TO BNDDVTYP(1).
MOVE 4 TO BNDDVLN(1).
MOVE 1 TO BND-NUM.
MOVE 0 TO BND-DI.
CALL "SQLADR" USING BND-NUM BNDDV(1)
CALL "SQLADR" USING BND-DI BNDDI(1)
MOVE 1 TO SQLDNUM IN SELDSC.
CALL "SQLADR" USING SEL-NUM SELDV(1)
CALL "SQLADR" USING SEL-DI SELDI(1)
MOVE 10 TO SELDH-MAX-VNAMEL(1).
CALL "SQLADR" USING SEL-NAME SELDH-VNAME(1)
SQL{PREPARE S1 FROM :DYN-STATEMENT}.
SQL{DECLARE C1 CURSOR FOR S1}.
SQL{OPEN C1 USING DESCRIPTOR BNDDSC}.
SQL{DESCRIBE SELECT LIST FOR S1 INTO SELDSC}.
CALL "SQLNUL" USING SELDVTYP(1) SELDVTYP(1) NULL-STATUS
MOVE NULL-STATUS TO SHOWN. DISPLAY SHOWN.
MOVE 3 TO SELDVTYP(1).
MOVE 4 TO SELDVLN(1).
SQL{FETCH C1 USING DESCRIPTOR SELDSC}.
MOVE SEL-NUM TO SHOWN. DISPLAY SHOWN.
MOVE SEL-DI TO SHOWN. DISPLAY SHOWN.
SQL{FETCH C1 USING DESCRIPTOR SELDSC}.
MOVE SEL-DI TO SHOWN. DISPLAY SHOWN.
SQL{CLOSE C1}.
"#
        .replace("SQL{", "EXEC SQL ")
        .replace('}', " END-EXEC");
        format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{SQLCA}\n{data}\nPROCEDURE DIVISION.\n{procedure}\n")
    };
    let toml = |deptno: i64| {
        format!(
            "other-sql = {{ sqlcode = 0 }}\n[[sql]]\nstatement = 'SELECT EMPNO FROM EMP WHERE DEPTNO = :D'\nwith = {{ 'D' = {deptno} }}\nrows = [[7654], [{{ null = true }}]]\n[[sql]]\nstatement = 'SELECT EMPNO FROM EMP WHERE DEPTNO = :D'\ncolumns = [{{ name = 'EMPNO', oracle-type = 2, oracle-length = 22, precision = 4, scale = 0, nullable = 1 }}]\n"
        )
    };
    let micro_focus = |f: &dyn Fn() -> (String, Result<i32, String>, Described)| {
        MICRO_FOCUS.with(|m| m.set(true));
        let out = f();
        MICRO_FOCUS.with(|m| m.set(false));
        out
    };
    let expected = "          1\n       7654\n          0\n         -1\n";
    // IBM, big-endian: COMP, as Figure 11-1 has the SQLDA and its buffers.
    let (out, result, _) = outcome_with(&toml(1), &program("COMP", "COMP"), Some(OracleOptions::default()));
    assert_eq!((out.as_str(), result), (expected, Ok(0)));
    // Micro Focus, little-endian: COMP-5 for the SQLDA and the buffers, as the note of 11-3 says.
    let (out, result, _) = micro_focus(&|| outcome_with(&toml(1), &program("COMP-5", "COMP-5"), Some(OracleOptions::default())));
    assert_eq!((out.as_str(), result), (expected, Ok(0)));
    // A COMP buffer there holds 1 as 00 00 00 01, which the machine reads as 16777216. The indicators stay COMP-5 with the
    // SQLDA, as one in COMP is refused (USQ053, `oracle_method_4_indicators_big_endian_usq053_11_3`).
    let (out, result, _) = micro_focus(&|| outcome_with(&toml(16777216), &program("COMP-5", "COMP"), Some(OracleOptions::default())));
    assert_eq!(result, Ok(0), "{out}");
    // Without a rule for the byte order nothing is executed.
    NO_BYTE_ORDER.with(|n| n.set(true));
    let errors = lowered_with(&program("COMP", "COMP"), Some(OracleOptions::default())).map(|_| ()).unwrap_err();
    NO_BYTE_ORDER.with(|n| n.set(false));
    assert!(errors.iter().any(|e| e.contains("run.byte-order")), "{errors:?}");
}

/// A program of Oracle dynamic SQL Method 4 which shows its indicators, for the tests below. `sqlda`: the USAGE of
/// the SQLDA; `address`: the PICTURE of its addresses, S9(9), or S9(18) of the 64-bit SQLDA, which also has SELDFILL1
/// and SELDFILL2 (Pro*COBOL Programmer's Guide 26, Figure 11-1 "(64 bit)"); `indicator`: the PICTURE and USAGE of the
/// indicators, which have `before` until the FETCH; `rows`: also FOR :n of FETCH and EXECUTE.
fn method_4_indicators(sqlda: &str, address: &str, indicator: &str, before: i32, rows: bool) -> String {
    let fill = |name: &str| if address == "S9(18)" { format!("10 {name} PIC S9(9) {sqlda}.") } else { String::new() };
    let descriptor = |p: &str, group: &str, table: &str| {
        format!(
            "01 {group}. 05 SQLDNUM PIC S9(9) {sqlda}. 05 SQLDFND PIC S9(9) {sqlda}.
   05 {table} OCCURS 3 TIMES. 10 {p}DV PIC {address} {sqlda}. 10 {p}DFMT PIC {address} {sqlda}. 10 {p}DVLN PIC S9(9) {sqlda}.
      10 {p}DFMTL PIC S9(4) {sqlda}. 10 {p}DVTYP PIC S9(4) {sqlda}. 10 {p}DI PIC {address} {sqlda}.
      10 {p}DH-VNAME PIC {address} {sqlda}. 10 {p}DH-MAX-VNAMEL PIC S9(4) {sqlda}. 10 {p}DH-CUR-VNAMEL PIC S9(4) {sqlda}. {}
      10 {p}DI-VNAME PIC {address} {sqlda}. 10 {p}DI-MAX-VNAMEL PIC S9(4) {sqlda}. 10 {p}DI-CUR-VNAMEL PIC S9(4) {sqlda}. {}
      10 {p}DFCLP PIC {address} {sqlda}. 10 {p}DFCRCP PIC {address} {sqlda}.",
            fill(&format!("{p}DFILL1")),
            fill(&format!("{p}DFILL2"))
        )
    };
    let data = format!(
        "{}\n{}
01 XSELDI. 05 G1 PIC X(2) VALUE \"<<\". 05 SEL-DI OCCURS 4 TIMES {indicator}. 05 G2 PIC X(2) VALUE \">>\".
01 XBNDDI. 05 BND-DI OCCURS 3 TIMES {indicator}.
01 XSELDV. 05 SEL-DV OCCURS 3 TIMES PIC X(4) VALUE \"****\". 01 XBNDDV. 05 BND-DV OCCURS 3 TIMES PIC X(2).
01 J PIC S9(4) COMP. 01 N PIC S9(4) COMP VALUE 3. 01 SHOWN PIC -(7)9.
01 STMT-1 PIC X(80) VALUE \"SELECT A, B, C FROM T WHERE D = :D AND E = :E\".
01 STMT-2 PIC X(80) VALUE \"SELECT V FROM T2\". 01 STMT-3 PIC X(80) VALUE \"INSERT INTO T2 VALUES (:V)\".",
        descriptor("SEL", "SELDSC", "SELDVAR"),
        descriptor("BND", "BNDDSC", "BNDDVAR")
    );
    // A bind variable which is NULL before one which is not, and a row with a cut text, a NULL and a whole text.
    let one = r#"
MOVE 2 TO SQLDNUM IN BNDDSC. MOVE 3 TO SQLDNUM IN SELDSC.
PERFORM VARYING J FROM 1 BY 1 UNTIL J > 3
    MOVE 1 TO SELDVTYP(J) BNDDVTYP(J)
    MOVE 4 TO SELDVLN(J)
    MOVE 2 TO BNDDVLN(J)
    CALL "SQLADR" USING SEL-DV(J) SELDV(J)
    CALL "SQLADR" USING SEL-DI(J) SELDI(J)
    CALL "SQLADR" USING BND-DV(J) BNDDV(J)
    CALL "SQLADR" USING BND-DI(J) BNDDI(J)
END-PERFORM.
MOVE BEFORE-FETCH TO SEL-DI(1) SEL-DI(2) SEL-DI(3) SEL-DI(4).
MOVE "AA" TO BND-DV(1). MOVE -1 TO BND-DI(1).
MOVE "BB" TO BND-DV(2). MOVE 0 TO BND-DI(2).
SQL{PREPARE S1 FROM :STMT-1}.
SQL{DECLARE C1 CURSOR FOR S1}.
SQL{OPEN C1 USING DESCRIPTOR BNDDSC}.
SQL{FETCH C1 USING DESCRIPTOR SELDSC}.
DISPLAY SEL-DV(1) "|" SEL-DV(2) "|" SEL-DV(3) "|" G1 G2.
PERFORM VARYING J FROM 1 BY 1 UNTIL J > 4 MOVE SEL-DI(J) TO SHOWN DISPLAY SHOWN END-PERFORM.
SQL{CLOSE C1}.
"#;
    // Three rows of one item: indicators one after the other, without a word between them.
    let more = r#"
MOVE 1 TO SQLDNUM IN BNDDSC SQLDNUM IN SELDSC.
MOVE BEFORE-FETCH TO SEL-DI(1) SEL-DI(2) SEL-DI(3) SEL-DI(4).
SQL{PREPARE S2 FROM :STMT-2}.
SQL{DECLARE C2 CURSOR FOR S2}.
SQL{OPEN C2}.
SQL{FOR :N FETCH C2 USING DESCRIPTOR SELDSC}.
DISPLAY SEL-DV(1) "|" SEL-DV(2) "|" G1 G2.
PERFORM VARYING J FROM 1 BY 1 UNTIL J > 4 MOVE SEL-DI(J) TO SHOWN DISPLAY SHOWN END-PERFORM.
SQL{CLOSE C2}.
MOVE "V1" TO BND-DV(1). MOVE "V2" TO BND-DV(2). MOVE "V3" TO BND-DV(3).
MOVE 0 TO BND-DI(1) BND-DI(3). MOVE -1 TO BND-DI(2).
SQL{PREPARE S3 FROM :STMT-3}.
SQL{FOR :N EXECUTE S3 USING DESCRIPTOR BNDDSC}.
"#;
    let procedure = format!("{one}{}", if rows { more } else { "" }).replace("BEFORE-FETCH", &before.to_string()).replace("SQL{", "EXEC SQL ").replace('}', " END-EXEC");
    format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{SQLCA}\n{data}\nPROCEDURE DIVISION.\n{procedure}\n")
}

/// The answers for [`method_4_indicators`]: "ABCあい", 7 bytes in JA16SJIS, a NULL and "X"; and three rows, a text of 32768
/// bytes, one of `length` and a NULL.
fn method_4_indicator_rows(length: usize) -> String {
    format!(
        "environment = {{ NLS_LANG = 'JAPANESE_JAPAN.JA16SJIS' }}\nother-sql = {{ sqlcode = 0 }}
[[sql]]\nstatement = 'SELECT A, B, C FROM T WHERE D = :D AND E = :E'\nrows = [['ABC\u{3042}\u{3044}', {{ null = true }}, 'X']]
[[sql]]\nstatement = 'SELECT V FROM T2'\nrows = [['{}'], ['{}'], [{{ null = true }}]]\n",
        "a".repeat(32768),
        "b".repeat(length)
    )
}

/// The indicators whose addresses are in SELDI and BNDDI of Oracle dynamic SQL Method 4 have 2 bytes, and those of the
/// rows of FOR :n are 2 bytes apart (T0632): these are "data buffers that store indicator-variable values" (Pro*COBOL
/// Programmer's Guide 10.2, 11-8; 19 and 26, GUID-50504330), an indicator variable "must be declared as a 2-byte integer"
/// (5-3), and SEL-DI and BND-DI are PIC S9(4) COMP (Figure 11-1 on 11-4; 11-29; Sample Program 10, 11-32, 11-33, GUID-C057FFDB).
/// FOR :n takes an array of short (Pro*C/C++ Programmer's Guide 19c, 15.6.19, GUID-94EB52EA; short **I, 15.2.3,
/// GUID-54CB400D). A NULL sets -1, a cut text "a positive integer", else 0 (11-8). That this
/// integer is the length, and -2 above 32767, is inferred from what 5-3 says of an indicator variable; and that it is in bytes, as 5-3
/// has characters for "multibyte Globalization Support host variables", the PIC N (4-23), which dynamic SQL does not take (4-29). The neighbours of an indicator stay as they are. With the
/// 64-bit SQLDA too, whose addresses are S9(18).
#[test]
fn oracle_method_4_indicators_have_2_bytes_5_3_11_4_11_8() {
    let shown = |numbers: [i64; 4]| numbers.iter().map(|n| format!("{n:>8}\n")).collect::<String>();
    for (micro_focus, address, length) in [(false, "S9(9)", 9000), (true, "S9(9)", 32767), (true, "S9(18)", 32767), (false, "S9(18)", 9000)] {
        // COMP with the rules of IBM; COMP-5 for a byte-swapped platform (11-3).
        let usage = if micro_focus { "COMP-5" } else { "COMP" };
        MICRO_FOCUS.with(|m| m.set(micro_focus));
        let (out, result, d) = outcome_with(&method_4_indicator_rows(length), &method_4_indicators(usage, address, &format!("PIC S9(4) {usage}"), 99, true), Some(OracleOptions::default()));
        MICRO_FOCUS.with(|m| m.set(false));
        assert_eq!(result, Ok(0), "{usage} {address}: {out}");
        let expected = format!("ABC |****|X   |<<>>\n{}aaaa|bbbb|<<>>\n{}", shown([7, -1, 0, 99]), shown([-2, length as i64, -1, 99]));
        assert_eq!(out, expected, "{usage} {address}");
        let sent = |start: &str| d.statements().iter().find(|s| s.text.contains(start)).unwrap_or_else(|| panic!("{start}: {:?}", d.statements())).values.clone();
        let value = |name: &str, v: Option<&str>| (name.to_string(), v.map(str::to_string));
        assert_eq!(sent("OPEN C1"), [value(":D", None), value(":E", Some("BB"))], "{usage} {address}");
        assert_eq!(sent("EXECUTE S3"), [value(":V(1)", Some("V1")), value(":V(2)", None), value(":V(3)", Some("V3"))], "{usage} {address}");
    }
}

/// A FETCH of Method 4 which cuts a text warns as any other (T0645): SQLWARN1 "is set if a truncated column value was assigned to
/// an output host variable" (Pro*COBOL Programmer's Guide 10.2, 8-9; SQLWARN0 with it, 8-8), SQLSTATE is 01004, "string data -
/// right truncation" (Table 8-4 on 8-23), and WHENEVER SQLWARNING acts (8-11); not where nothing is cut. Where SELDI has no
/// address the rules of a host variable without an indicator hold: refused with MODE=ORACLE (4-20 against 5-5), cut with a warning
/// with DBMS=V8 (7-4), but refused there with FOR :n (8.0.5, 10-6). A NUMBER is not cut for its buffer of characters: "If the
/// host variable is too short for the number, scientific notation is used" (12.2, 4-8), as for a host variable, right-justified (11-28).
#[test]
fn oracle_method_4_cut_text_warns_8_8_8_9_4_20() {
    let shown = |numbers: [i64; 4]| numbers.iter().map(|n| format!("{n:>8}\n")).collect::<String>();
    // The indicators in COMP-5 with the rules of Micro Focus (11-3); SQLWARN1 in the SQLCA, and what the FETCH told.
    let told = " END-EXEC. DISPLAY \"[\" SQLWARN0 SQLWARN1 \"] \" SQLSTATE.";
    let program = |usage: &str, rows: bool| {
        let source = method_4_indicators(usage, "S9(9)", &format!("PIC S9(4) {usage}"), 99, rows).replace("10 SQLWARN0 PIC X.", "10 SQLWARN0 PIC X. 10 SQLWARN1 PIC X.");
        source.replace("USING DESCRIPTOR SELDSC END-EXEC.", &format!("USING DESCRIPTOR SELDSC{told}"))
    };
    let expected = format!("[WW] 01004\nABC |****|X   |<<>>\n{}[WW] 01004\naaaa|bbbb|<<>>\n{}", shown([7, -1, 0, 99]), shown([-2, 300, -1, 99]));
    for (micro_focus, usage) in [(false, "COMP"), (true, "COMP-5")] {
        MICRO_FOCUS.with(|m| m.set(micro_focus));
        let (out, result, _) = outcome_with(&method_4_indicator_rows(300), &program(usage, true), Some(OracleOptions::default()));
        MICRO_FOCUS.with(|m| m.set(false));
        assert_eq!((out.as_str(), result), (expected.as_str(), Ok(0)), "{usage}");
    }
    let one = |row: &str| format!("environment = {{ NLS_LANG = 'JAPANESE_JAPAN.JA16SJIS' }}\nother-sql = {{ sqlcode = 0 }}\n[[sql]]\nstatement = 'SELECT A, B, C FROM T WHERE D = :D AND E = :E'\nrows = [[{row}]]\n");
    // A text of two characters, 4 bytes, fits: no warning.
    let fits = program("COMP", false).replace("DISPLAY SEL-DV(1) \"|\"", "IF SEL-DV(1) = X\"82A082A2\" DISPLAY \"WHOLE\" END-IF.\nDISPLAY \"|\"");
    let (out, result, _) = outcome_with(&one("'\u{3042}\u{3044}', { null = true }, 'X'"), &fits, Some(OracleOptions::default()));
    assert_eq!((out.as_str(), result), (format!("[  ] 00000\nWHOLE\n|****|X   |<<>>\n{}", shown([0, -1, 0, 99])).as_str(), Ok(0)));
    // Three characters, 6 bytes: two of them, and the paragraph of WHENEVER SQLWARNING.
    let whenever = fits.replace(" END-EXEC. DISPLAY \"[\"", " END-EXEC. EXEC SQL WHENEVER SQLWARNING CONTINUE END-EXEC. DISPLAY \"[\"").replace("EXEC SQL FETCH C1", "EXEC SQL WHENEVER SQLWARNING DO PERFORM WARNED END-EXEC. EXEC SQL FETCH C1");
    let whenever = format!("{whenever}\nSTOP RUN.\nWARNED.\nDISPLAY \"WARNED\".\n");
    let three = one("'\u{3042}\u{3044}\u{3046}', { null = true }, 'X'");
    let (out, result, _) = outcome_with(&three, &whenever, Some(OracleOptions::default()));
    assert_eq!((out.as_str(), result), (format!("WARNED\n[WW] 01004\nWHOLE\n|****|X   |<<>>\n{}", shown([6, -1, 0, 99])).as_str(), Ok(0)));
    // No address in SELDI.
    let without = |rows: bool| program("COMP", rows).replace("CALL \"SQLADR\" USING SEL-DI(J) SELDI(J)", "MOVE 0 TO SELDI(J)");
    let failed = outcome_with(&one("'ABC\u{3042}\u{3044}', 'Y', 'X'"), &without(false), Some(OracleOptions::default()));
    let why = failed.1.unwrap_err();
    assert!(
        failed.0.is_empty() && why.contains("has \"ABC\u{3042}\u{3044}\" for the buffer of select-list item 1 (SELDV(1), SELDI(1)), which has 4 bytes and no indicator") && why.contains("on page 4-20 that this is an error with MODE=ORACLE, on 5-5 that it is not"),
        "{}{why}",
        failed.0
    );
    let v8 = || Some(OracleOptions::of(&[&["DBMS=V8".to_string()]]).unwrap());
    let (out, result, _) = outcome_with(&one("'ABC\u{3042}\u{3044}', 'Y', 'X'"), &without(false), v8());
    assert_eq!((out.as_str(), result), (format!("[WW] 01004\nABC |Y   |X   |<<>>\n{}", shown([99, 99, 99, 99])).as_str(), Ok(0)));
    let rows = format!("{}[[sql]]\nstatement = 'SELECT V FROM T2'\nrows = [['ABCDE'], ['B'], ['C']]\n", one("'A', 'Y', 'X'"));
    let failed = outcome_with(&rows, &without(true), v8());
    let why = failed.1.unwrap_err();
    assert!(failed.0.starts_with("[  ] 00000\nA   |Y   |X   |") && why.contains("for the buffer of select-list item 1 (SELDV(1), SELDI(1)), which has 4 bytes and no indicator: with DBMS=V7 or V8"), "{}{why}", failed.0);
    // Numbers: the example of 4-8 in a buffer of 6 bytes, and one which is too short for that form.
    let six = program("COMP", false).replace("PIC X(4) VALUE \"****\"", "PIC X(6) VALUE \"******\"").replace("MOVE 4 TO SELDVLN(J)", "MOVE 6 TO SELDVLN(J)");
    let (out, result, _) = outcome_with(&one("'AB', 123456789, 7654"), &six, Some(OracleOptions::default()));
    assert_eq!((out.as_str(), result), (format!("[  ] 00000\nAB    |1.2E08|  7654|<<>>\n{}", shown([0, 0, 0, 99])).as_str(), Ok(0)));
    let failed = outcome_with(&one("'AB', 12345, 7654"), &program("COMP", false), Some(OracleOptions::default()));
    let why = failed.1.unwrap_err();
    assert!(
        failed.0.is_empty() && why.contains("not supported: the number 12345 for select-list item 2, whose buffer has room for 4 characters (SELDVLN(2)), as it is too short even for the form of the example") && why.contains("12.2, 4-8"),
        "{}{why}",
        failed.0
    );
}

/// An indicator of Method 4 which is a number but no signed binary of 2 bytes is the point USQ095 (T0632): the example "Declare
/// the SQLDAs" has SEL-DI PIC S9(9) COMP (Pro*COBOL Programmer's Guide 10.2, 11-18; the same in every guide to 26, 11.6.2,
/// GUID-6F093975), against 5-3 and 11-4, and no page tells what it gets. Refused before anything runs, at the default and
/// at `measured`, which has no source; with `unguaranteed` 2 bytes at the address are read and written, so that a NULL is
/// not -1 in the item. Also in a contained program, whose GLOBAL items are those of the program around it. What is no
/// number is not looked at.
#[test]
fn oracle_method_4_indicators_of_other_sizes_usq095_11_18() {
    let micro_focus = |on: bool, f: &dyn Fn() -> (String, Result<i32, String>, Described)| {
        MICRO_FOCUS.with(|m| m.set(on));
        let out = f();
        MICRO_FOCUS.with(|m| m.set(false));
        out
    };
    let errors = |source: &str| lowered_with(source, Some(OracleOptions::default())).map(|_| ()).unwrap_err();
    for (indicator, size) in [("PIC S9(9) COMP", 4), ("PIC S9(4) COMP-3", 3), ("PIC S9(4)", 4), ("PIC S9(18) COMP", 8), ("COMP-1", 4), ("PIC 9(4) COMP", 2)] {
        let source = method_4_indicators("COMP", "S9(9)", indicator, 0, false);
        for level in [None, Some("USQ095=measured")] {
            let refused = level.map_or_else(|| errors(&source), |l| with_unspecified(l, || errors(&source)));
            for (item, field) in [("SEL-DI", "SELDI"), ("BND-DI", "BNDDI")] {
                let place = format!("not supported: the indicator {item} of CALL \"SQLADR\", whose address goes into {field}, is no signed 2-byte binary integer: it has {size} bytes");
                assert!(refused.iter().any(|e| e.contains(&place) && e.ends_with(&unspecified_text("USQ095", level))), "{indicator} {level:?}: {refused:?}");
            }
        }
    }
    // PIC X(2) has the 2 bytes, whatever they are.
    assert!(lowered_with(&method_4_indicators("COMP", "S9(9)", "PIC X(2)", 0, false).replace("MOVE SEL-DI(J) TO SHOWN", "CONTINUE").replace("MOVE -1 TO", "MOVE X'FFFF' TO"), Some(OracleOptions::default())).is_ok());
    // The table of the example, in both orders of the bytes: 7 is the length of the cut text.
    for (is_micro_focus, usage, cut, null) in [(false, "COMP", 7 * 65536, -65536), (true, "COMP-5", 7, 65535)] {
        let source = method_4_indicators(usage, "S9(9)", &format!("PIC S9(9) {usage}"), 0, false);
        let (out, result, d) = with_unspecified("USQ095=unguaranteed", || micro_focus(is_micro_focus, &|| outcome_with(&method_4_indicator_rows(1), &source, Some(OracleOptions::default()))));
        assert_eq!((out, result), (format!("ABC |****|X   |<<>>\n{cut:>8}\n{null:>8}\n       0\n       0\n"), Ok(0)), "{usage}");
        let opened = d.statements().iter().find(|s| s.text.contains("OPEN C1")).expect("it was opened");
        assert_eq!(opened.values, [(":D".to_string(), None), (":E".to_string(), Some("BB".to_string()))], "{usage}");
    }
    // Without a sign the 2 bytes of -1 are no -1 in the item.
    let unsigned = method_4_indicators("COMP", "S9(9)", "PIC 9(4) COMP", 0, false);
    assert!(errors(&unsigned).iter().any(|e| e.contains("it has 2 bytes and no sign: ")));
    let (out, result, _) = with_unspecified("USQ095=unguaranteed", || outcome_with(&method_4_indicator_rows(1), &unsigned, Some(OracleOptions::default())));
    assert!(result == Ok(0) && out.starts_with("ABC |****|X   |<<>>\n       7\n") && !out.contains("-1\n"), "{out}");
    let programs = with_unspecified("USQ095=unguaranteed", || lowered_with(&method_4_indicators("COMP", "S9(9)", "PIC S9(9) COMP", 0, false), Some(OracleOptions::default()))).unwrap();
    let notices: Vec<&str> = programs[0].unspecified_notices.iter().map(|n| n.code.as_str()).collect();
    assert_eq!(notices, ["USQ095"]);
    // A contained program, with the items of the one around it: the indicator, and the length field of USQ053.
    let nested = |call: &str| {
        format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.
01 SELDSC GLOBAL. 05 SELDVAR OCCURS 3 TIMES. 10 SELDV PIC S9(9) COMP-5. 10 SELDI PIC S9(9) COMP-5.
01 XSELDI GLOBAL. 05 SEL-DI OCCURS 3 TIMES PIC S9(9) COMP-5. 01 VC GLOBAL. 05 VC-LEN PIC S9(4) COMP. 05 VC-ARR PIC X(4).
PROCEDURE DIVISION.\nCALL \"Q\". STOP RUN.
IDENTIFICATION DIVISION.\nPROGRAM-ID. Q.\nPROCEDURE DIVISION.\nCALL \"SQLADR\" USING {call}.\nEND PROGRAM Q.\nEND PROGRAM P.\n"
        )
    };
    let refused = errors(&nested("SEL-DI(1) SELDI(1)"));
    assert!(refused.iter().any(|e| e.contains("the indicator SEL-DI of CALL") && e.ends_with(&unspecified_text("USQ095", None))), "{refused:?}");
    MICRO_FOCUS.with(|m| m.set(true));
    let refused = errors(&nested("VC SELDV(1)"));
    MICRO_FOCUS.with(|m| m.set(false));
    assert!(refused.iter().any(|e| e.contains("the buffer VC of CALL \"SQLADR\" begins with VC-LEN") && e.ends_with(&unspecified_text("USQ053", None))), "{refused:?}");
}

/// With little-endian rules (Micro Focus) an indicator whose address goes into SELDI or BNDDI is COMP-5: "For byte-swapped platforms,
/// use COMP5 instead of COMP when declaring a SQLDA" (Pro*COBOL Programmer's Guide 10.2, 11-3), as "Oracle libraries expect binary
/// numbers to be stored in Little Endian format (machine format)" (19c, F.1.2, GUID-5EBBE48C). COMP is big-endian there, and a length
/// of 7 would show as 1792. Whether the precompiler makes it COMP-5 is the point USQ053 (Getting Started for Windows 10.2, 2-2), which
/// no level accepts; so for the item and for its group, which is no length field of a VARCHAR. COMP-5 runs, and so does COMP with
/// MAKESYN "COMP-5" = "COMP" (19c, F.1.1, GUID-68A666E6), with the same values (T0632).
#[test]
fn oracle_method_4_indicators_big_endian_usq053_11_3() {
    let item = method_4_indicators("COMP-5", "S9(9)", "PIC S9(4) COMP", 99, true);
    let group = item.replace("USING SEL-DI(J) ", "USING XIND ").replace("USING BND-DI(J) ", "USING XBNDDI ").replace("01 XSELDI.", "01 XIND. 05 XI PIC S9(4) COMP OCCURS 3. 01 XSELDI.");
    for (source, items) in [(&item, ["SEL-DI", "BND-DI"]), (&group, ["XI", "BND-DI"])] {
        for level in [None, Some("unguaranteed"), Some("measured")] {
            let lowered = || with_micro_focus_lowered(source);
            let refused = level.map_or_else(lowered, |l| with_unspecified(l, lowered));
            for (item, field) in items.iter().zip(["SELDI", "BNDDI"]) {
                let place = format!("not supported: the indicator {item} of CALL \"SQLADR\", whose address goes into {field}, is COMP (big-endian) here");
                assert!(
                    refused.iter().any(|e| e.contains(&place) && e.contains("10.2, 11-3") && e.contains("MAKESYN") && e.contains(&unspecified_text("USQ053", level)) && e.ends_with("no level accepts it)")),
                    "{level:?}: {refused:?}"
                );
            }
            assert!(!refused.iter().any(|e| e.contains("as the length field of VARCHAR")), "{refused:?}");
        }
    }
    // A PIC S9(9) COMP is refused by its size first, and by its order where the size is accepted.
    let wide = method_4_indicators("COMP-5", "S9(9)", "PIC S9(9) COMP", 0, false);
    assert!(with_micro_focus_lowered(&wide).iter().any(|e| e.contains("it has 4 bytes") && e.contains(&unspecified_text("USQ095", None))));
    assert!(with_unspecified("USQ095=unguaranteed", || with_micro_focus_lowered(&wide)).iter().any(|e| e.contains("SEL-DI of CALL \"SQLADR\"") && e.contains(&unspecified_text("USQ053", None))));
    // COMP-5, and COMP which MAKESYN makes COMP-5, in the SQLDA too.
    let toml = method_4_indicator_rows(300);
    let shown = |numbers: [i64; 4]| numbers.iter().map(|n| format!("{n:>8}\n")).collect::<String>();
    let expected = format!("ABC |****|X   |<<>>\n{}aaaa|bbbb|<<>>\n{}", shown([7, -1, 0, 99]), shown([-2, 300, -1, 99]));
    let native = method_4_indicators("COMP-5", "S9(9)", "PIC S9(4) COMP-5", 99, true);
    let (out, result, _) = with_micro_focus(&|| outcome_with(&toml, &native, Some(OracleOptions::default())));
    assert_eq!((out.as_str(), result), (expected.as_str(), Ok(0)));
    let makesyn = format!("$SET MAKESYN \"COMP-5\" = \"COMP\"\n{}", method_4_indicators("COMP", "S9(9)", "PIC S9(4) COMP", 99, true));
    let (out, result, _) = ran(&[micro_focus_model(&makesyn)], true, Some(&description(&toml)));
    assert_eq!((out.as_str(), result), (expected.as_str(), Ok(0)));
}

/// A program of Oracle dynamic SQL Method 4 with buffers of the external datatypes VARCHAR (9),
/// LONG VARRAW (95), LONG VARCHAR (94) and VARRAW (15), and of FLOAT (4) if `floats`, otherwise
/// VARCHAR2 (1) in their place. `sqlda`: the USAGE of the SQLDA; `length`: that of the length
/// fields. For [`oracle_method_4_length_fields`] and [`oracle_method_4_float`].
fn method_4_buffers(sqlda: &str, length: &str, floats: bool) -> String {
    let (bind, select, bind_type, show) = match floats {
        true => ("COMP-1", "COMP-2", 4, "MOVE SEL-F TO SHOWN-F. DISPLAY SHOWN-F."),
        false => ("PIC X(4)", "PIC X(8)", 1, "DISPLAY SEL-F."),
    };
    let data = format!(
        "01 BNDDSC. 05 SQLDNUM PIC S9(9) {sqlda}. 05 SQLDFND PIC S9(9) {sqlda}.
   05 BNDDVAR OCCURS 3 TIMES. 10 BNDDV PIC S9(9) {sqlda}. 10 BNDDFMT PIC S9(9) {sqlda}. 10 BNDDVLN PIC S9(9) {sqlda}.
      10 BNDDFMTL PIC S9(4) {sqlda}. 10 BNDDVTYP PIC S9(4) {sqlda}. 10 BNDDI PIC S9(9) {sqlda}.
      10 BNDDH-VNAME PIC S9(9) {sqlda}. 10 BNDDH-MAX-VNAMEL PIC S9(4) {sqlda}. 10 BNDDH-CUR-VNAMEL PIC S9(4) {sqlda}.
01 SELDSC. 05 SQLDNUM PIC S9(9) {sqlda}. 05 SQLDFND PIC S9(9) {sqlda}.
   05 SELDVAR OCCURS 3 TIMES. 10 SELDV PIC S9(9) {sqlda}. 10 SELDFMT PIC S9(9) {sqlda}. 10 SELDVLN PIC S9(9) {sqlda}.
      10 SELDFMTL PIC S9(4) {sqlda}. 10 SELDVTYP PIC S9(4) {sqlda}. 10 SELDI PIC S9(9) {sqlda}.
      10 SELDH-VNAME PIC S9(9) {sqlda}. 10 SELDH-MAX-VNAMEL PIC S9(4) {sqlda}. 10 SELDH-CUR-VNAMEL PIC S9(4) {sqlda}.
01 BND-F {bind}. 01 BND-VC. 05 BND-VC-LEN PIC S9(4) {length}. 05 BND-VC-ARR PIC X(10).
01 BND-LV. 05 BND-LV-LEN PIC S9(9) {length}. 05 BND-LV-ARR PIC X(4).
01 SEL-F {select}. 01 SEL-VC. 05 SEL-VC-LEN PIC S9(9) {length}. 05 SEL-VC-ARR PIC X(10).
01 SEL-LV. 05 SEL-LV-LEN PIC S9(4) {length}. 05 SEL-LV-ARR PIC X(4).
01 SHOWN PIC -(10)9. 01 SHOWN-F PIC -(4)9.99.
01 DYN-STATEMENT PIC X(80) VALUE \"SELECT A, B, C FROM T WHERE A = :F AND B = :V AND C = :L\"."
    );
    let procedure = format!(
        r#"
MOVE 3 TO SQLDNUM IN BNDDSC.
MOVE 0 TO BNDDI(1) BNDDI(2) BNDDI(3) SELDI(1) SELDI(2) SELDI(3).
MOVE {bind_type} TO BNDDVTYP(1). MOVE 4 TO BNDDVLN(1).
MOVE 9 TO BNDDVTYP(2). MOVE 12 TO BNDDVLN(2).
MOVE 95 TO BNDDVTYP(3). MOVE 8 TO BNDDVLN(3).
MOVE {value} TO BND-F.
MOVE 2 TO BND-VC-LEN. MOVE "AB" TO BND-VC-ARR.
MOVE 2 TO BND-LV-LEN. MOVE "PQ" TO BND-LV-ARR.
CALL "SQLADR" USING BND-F BNDDV(1)
CALL "SQLADR" USING BND-VC BNDDV(2)
CALL "SQLADR" USING BND-LV BNDDV(3)
MOVE 3 TO SQLDNUM IN SELDSC.
MOVE {bind_type} TO SELDVTYP(1). MOVE 8 TO SELDVLN(1).
MOVE 94 TO SELDVTYP(2). MOVE 14 TO SELDVLN(2).
MOVE 15 TO SELDVTYP(3). MOVE 6 TO SELDVLN(3).
CALL "SQLADR" USING SEL-F SELDV(1)
CALL "SQLADR" USING SEL-VC SELDV(2)
CALL "SQLADR" USING SEL-LV SELDV(3)
SQL<PREPARE S1 FROM :DYN-STATEMENT>.
SQL<DECLARE C1 CURSOR FOR S1>.
SQL<OPEN C1 USING DESCRIPTOR BNDDSC>.
SQL<FETCH C1 USING DESCRIPTOR SELDSC>.
{show}
MOVE SEL-VC-LEN TO SHOWN. DISPLAY SHOWN.
DISPLAY "[" SEL-VC-ARR "]".
MOVE SEL-LV-LEN TO SHOWN. DISPLAY SHOWN.
SQL<CLOSE C1>.
"#,
        value = if floats { "2.5" } else { "\"2.5\"" }
    )
    .replace("SQL<", "EXEC SQL ")
    .replace('>', " END-EXEC");
    format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{SQLCA}\n{data}\nPROCEDURE DIVISION.\n{procedure}\n")
}

const METHOD_4_BUFFERS: &str = "other-sql = { sqlcode = 0 }\n[[sql]]\nstatement = 'SELECT A, B, C FROM T WHERE A = :F AND B = :V AND C = :L'\n\
    with = { 'F' = 2.5, 'V' = 'AB', 'L' = '5051' }\nrows = [[-0.75, 'XYZ', { hex = 'D1D2D3D4' }]]\n";

fn with_micro_focus(f: &dyn Fn() -> (String, Result<i32, String>, Described)) -> (String, Result<i32, String>, Described) {
    MICRO_FOCUS.with(|m| m.set(true));
    let out = f();
    MICRO_FOCUS.with(|m| m.set(false));
    out
}

/// Oracle dynamic SQL Method 4: the length fields of VARCHAR (9), VARRAW (15), LONG VARCHAR (94)
/// and LONG VARRAW (95) ("Include the n-byte length field", note 2 of Table 11-2 on 11-12) are in
/// the order of the bytes of the machine, as INTEGER (3) (10.2, 11-3; 26, GUID-55C667BD):
/// Pro*COBOL declares them `PIC S9(4) COMP` (10.2, 4-21), which is COMP-5 with `COMP-5=yes`, and
/// with `COMP-5=no` "precompiled files generally do not run on Intel platforms" (Getting Started
/// for Windows 10.2, 2-2; 10.2, A-2).
#[test]
fn oracle_method_4_length_fields() {
    let expected = "   -0.75\n          3\n[XYZ       ]\n          4\n";
    // IBM: big-endian COMP length fields.
    let (out, result, _) = outcome_with(METHOD_4_BUFFERS, &method_4_buffers("COMP", "COMP", false), Some(OracleOptions::default()));
    assert_eq!((out.as_str(), result), (expected, Ok(0)));
    // Micro Focus: COMP-5 length fields, lowest byte first.
    let (out, result, _) = with_micro_focus(&|| outcome_with(METHOD_4_BUFFERS, &method_4_buffers("COMP-5", "COMP-5", false), Some(OracleOptions::default())));
    assert_eq!((out.as_str(), result), (expected, Ok(0)));
    // A COMP length field there is big-endian, which SQLLIB would read byte-swapped: 256 as 1, a
    // silently wrong length. With COMP-5=no "precompiled files generally do not run on Intel
    // platforms" (Getting Started for Windows 10.2, 2-2), so a buffer which begins with a COMP of 2
    // or 4 bytes is refused before the program runs, whatever it holds: the point USQ053, as the length field of EXEC
    // SQL VAR in such an item, which no level accepts ("Oracle libraries expect binary numbers to be stored in Little
    // Endian format (machine format)", 19c, F.1.2, GUID-5EBBE48C).
    for level in [None, Some("unguaranteed"), Some("measured")] {
        let lowered = || with_micro_focus_lowered(&method_4_buffers("COMP-5", "COMP", false));
        let errors = match level {
            Some(level) => with_unspecified(level, lowered),
            None => lowered(),
        };
        assert!(
            errors.iter().any(|e| e.contains("BND-VC-LEN, which is COMP (big-endian) here") && e.contains("GUID-5EBBE48C") && e.contains(&unspecified_text("USQ053", level)) && e.ends_with("no level accepts it)")),
            "{level:?}: {errors:?}"
        );
    }
    // With the rules of IBM a COMP length field is what SQLLIB reads.
    assert!(lowered_with(&method_4_buffers("COMP", "COMP", false), Some(OracleOptions::default())).is_ok());
}

/// A program with host variables of EXEC SQL VAR ... IS VARCHAR, VARRAW, LONG VARCHAR and LONG VARRAW, whose length
/// fields are `PIC X(n)` (VE, VR) and a binary item of `usage` (VG, LV, LR), set to the bytes of `order`
/// (`"low"` or `"high"` byte first). For [`var_length_fields_in_the_order_of_the_machine_guid_5ebbe48c`].
fn var_length_fields(usage: &str, order: &str) -> String {
    let n = |v: u8| if order == "low" { format!("{v:02X}00") } else { format!("00{v:02X}") };
    let data = format!(
        "01 VE PIC X(7). EXEC SQL VAR VE IS VARCHAR(5) END-EXEC.
01 VR PIC X(6). EXEC SQL VAR VR IS VARRAW(4) END-EXEC.
01 VG. 05 VG-LEN PIC S9(4) {usage}. 05 VG-ARR PIC X(5). EXEC SQL VAR VG IS VARCHAR(5) END-EXEC.
01 LV. 05 LV-LEN PIC S9(9) {usage}. 05 LV-ARR PIC X(6). EXEC SQL VAR LV IS LONG VARCHAR(6) END-EXEC.
01 LR. 05 LR-LEN PIC S9(9) {usage}. 05 LR-ARR PIC X(4). EXEC SQL VAR LR IS LONG VARRAW(4) END-EXEC.
01 SHOWN PIC -(4)9."
    );
    let procedure = format!(
        "MOVE X\"{three}\" TO VE(1:2). MOVE \"ABCDE\" TO VE(3:5).
MOVE X\"{two}0102ABFF\" TO VR.
MOVE 2 TO VG-LEN. MOVE \"XYZ\" TO VG-ARR.
MOVE 4 TO LV-LEN. MOVE \"LONGER\" TO LV-ARR.
MOVE 1 TO LR-LEN. MOVE \"PQRS\" TO LR-ARR.
EXEC SQL INSERT INTO T VALUES (:VE, :VR, :VG, :LV, :LR) END-EXEC.
MOVE SQLCODE TO SHOWN. DISPLAY \"CODE\" SHOWN.
EXEC SQL SELECT A, B, C, D, E INTO :VE, :VR, :VG, :LV, :LR FROM T END-EXEC.
IF VE(1:2) = X\"{four}\" DISPLAY \"VE \" VE(3:4) END-IF.
IF VR(1:6) = X\"{four}D1D2D3D4\" DISPLAY \"VR\" END-IF.
MOVE VG-LEN TO SHOWN. DISPLAY \"VG\" SHOWN \" [\" VG-ARR \"]\".
MOVE LV-LEN TO SHOWN. DISPLAY \"LV\" SHOWN \" [\" LV-ARR \"]\".
MOVE LR-LEN TO SHOWN. DISPLAY \"LR\" SHOWN \" [\" LR-ARR \"]\".",
        two = n(2),
        three = n(3),
        four = n(4)
    );
    format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{SQLCA}\n{data}\nPROCEDURE DIVISION.\n{procedure}\n")
}

const VAR_LENGTH_FIELDS: &str = "[[sql]]\nstatement = 'INSERT INTO T VALUES (:VE, :VR, :VG, :LV, :LR)'\n\
    with = { VE = 'ABC', VR = { hex = '0102' }, VG = 'XY', LV = 'LONG', LR = 'P' }\nsqlcode = 0\n\
    [[sql]]\nstatement = 'SELECT A, B, C, D, E INTO ... FROM T'\nrows = [['WXYZ', { hex = 'D1D2D3D4' }, 'AB', 'ABCDE', 'ABCD']]\n";

const VAR_LENGTH_EXPECTED: &str = "CODE    0\nVE WXYZ\nVR\nVG    2 [AB   ]\nLV    5 [ABCDE ]\nLR    4 [ABCD]\n";

/// Pro*COBOL: the length field of EXEC SQL VAR ... IS VARCHAR, VARRAW, LONG VARCHAR and LONG VARRAW is in the order
/// of the bytes of the machine, as SQLLIB reads and writes it: "Oracle libraries expect binary numbers to be stored in
/// Little Endian format (machine format)" (Pro*COBOL Programmer's Guide 19c, F.1.2, GUID-5EBBE48C; 23 and 26 the
/// same). A host variable of `PIC X(n)` holds it in its first 2 or 4 bytes (VAR, 4-39 of 19c); so does a group, whose
/// first item is the length when it is a binary item of those bytes in that order (4.1.2.11, GUID-98DB158D; 4.1.2.19,
/// GUID-967EC0BE; 4.1.2.12, GUID-E2CC1BD7; 4.1.2.22, GUID-2B8C56B9), as INTEGER, whose "order of the bytes in a word is
/// platform-dependent" (4.1.2.8, GUID-282854D2). With the rules of IBM that is the high-order byte first and COMP, with
/// those of Micro Focus the lowest first and COMP-5. Without a rule for the byte order the program is refused.
#[test]
fn var_length_fields_in_the_order_of_the_machine_guid_5ebbe48c() {
    let expected = VAR_LENGTH_EXPECTED;
    let options = || Some(OracleOptions::default());
    // IBM, big-endian.
    let (out, result, _) = outcome_with(VAR_LENGTH_FIELDS, &var_length_fields("COMP", "high"), options());
    assert_eq!((out.as_str(), result), (expected, Ok(0)));
    // Micro Focus, little-endian: the same values with the lowest byte first.
    let (out, result, _) = with_micro_focus(&|| outcome_with(VAR_LENGTH_FIELDS, &var_length_fields("COMP-5", "low"), options()));
    assert_eq!((out.as_str(), result), (expected, Ok(0)));
    // There the high-order byte first is another length: X"0003" is 768, more than VE holds.
    let (_, result, _) = with_micro_focus(&|| outcome_with(VAR_LENGTH_FIELDS, &var_length_fields("COMP-5", "high"), options()));
    assert!(result.as_ref().is_err_and(|e| e.contains("the length field of VE is 768, which is not from 0 to 5")), "{result:?}");
    // Without a rule for the byte order nothing is executed.
    NO_BYTE_ORDER.with(|n| n.set(true));
    let errors = lowered_with(&var_length_fields("COMP", "high"), options()).map(|_| ()).unwrap_err();
    NO_BYTE_ORDER.with(|n| n.set(false));
    assert!(errors.iter().any(|e| e.contains("there is no rule for run.byte-order")), "{errors:?}");
}

/// Pro*COBOL: a group of EXEC SQL VAR ... IS VARRAW or LONG VARRAW, a length item and the data (Programmer's Guide
/// 10.2, 4-6, 4-8; 23, 4.1.2.22), gets a RAW as its bytes, with no conversion (Table 4-9 on 4-31), and their number in
/// its length item, as a `PIC X(n)` host variable of VARRAW does. Bytes longer than its data are cut, see
/// `raw_longer_than_its_host_variable_is_cut_4_18_4_19_7_4`: here, without an indicator and with MODE=ORACLE, that is
/// refused as for a text (4-20, 5-5).
#[test]
fn varraw_groups_get_bytes_table_4_9_4_1_2_22() {
    let program = |rows: &str| -> (String, String) {
        let data = "01 RG. 05 RG-LEN PIC S9(4) COMP. 05 RG-ARR PIC X(4). EXEC SQL VAR RG IS VARRAW(4) END-EXEC.
01 LG. 05 LG-LEN PIC S9(9) COMP. 05 LG-ARR PIC X(4). EXEC SQL VAR LG IS LONG VARRAW(4) END-EXEC.
01 SHOWN PIC -(4)9.";
        let procedure = "EXEC SQL SELECT A, B INTO :RG, :LG FROM T END-EXEC.
MOVE SQLCODE TO SHOWN. DISPLAY \"CODE\" SHOWN.
MOVE RG-LEN TO SHOWN. DISPLAY \"RG\" SHOWN.
IF RG-ARR(1:2) = X\"D1D2\" DISPLAY \"RG BYTES\" END-IF.
MOVE LG-LEN TO SHOWN. DISPLAY \"LG\" SHOWN.
IF LG-ARR(1:3) = X\"00FF01\" DISPLAY \"LG BYTES\" END-IF.";
        let source = format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{SQLCA}\n{data}\nPROCEDURE DIVISION.\n{procedure}\n");
        (format!("[[sql]]\nstatement = 'SELECT A, B INTO ... FROM T'\nrows = [[{rows}]]\n"), source)
    };
    let (toml, source) = program("{ hex = 'D1D2D3D4' }, { hex = '00FF01EE' }");
    let (out, result, _) = outcome_with(&toml, &source, Some(OracleOptions::default()));
    assert_eq!((out.as_str(), result), ("CODE    0\nRG    4\nRG BYTES\nLG    4\nLG BYTES\n", Ok(0)));
    // Five bytes for the four of the data of RG.
    let (toml, source) = program("{ hex = '4142434445' }, { hex = '00' }");
    let (_, result, _) = outcome_with(&toml, &source, Some(OracleOptions::default()));
    let without_indicator = "which has 4 bytes and no indicator: the Pro*COBOL Programmer's Guide says on page 4-20 that this is an error with MODE=ORACLE";
    assert!(result.as_ref().is_err_and(|e| e.contains(&format!("\"ABCDE\" for :RG, {without_indicator}"))), "{result:?}");
    let (toml, source) = program("{ hex = '00010203' }, { hex = '4142434445' }");
    let (_, result, _) = outcome_with(&toml, &source, Some(OracleOptions::default()));
    assert!(result.as_ref().is_err_and(|e| e.contains(&format!("\"ABCDE\" for :LG, {without_indicator}"))), "{result:?}");
}

/// Pro*COBOL (T0518): a RAW longer than its host variable of EXEC SQL VAR ... IS VARRAW (a `PIC X(n)` and a group of
/// a length item and the data), RAW, LONG RAW or LONG VARRAW, which gets its bytes with no conversion (Programmer's
/// Guide 10.2, Table 4-9 on 4-31). "If a value is truncated when fetched into a host variable, no error is generated.
/// In all cases a WARNING will be signalled" (4-18): it is cut to the bytes which fit, SQLWARN0 and SQLWARN1 are 'W'
/// and SQLSTATE 01004 (8-6, Table 8-1), and the indicator gets "the original length of the column value" (4-19). With
/// DBMS=V7 or V8 "your program does not consider truncation to be an error" (7-4). Refused as for a text: without an
/// indicator with MODE=ORACLE (4-20 against 5-5), a host table without an indicator table with DBMS=V7 or V8 (7-4
/// against 10-6 of the guide of 8.0.5), and a block which gives such bytes (26, 6.1.3.2, 6.5.2: SQLWARN not told).
/// Fewer bytes than a fixed RAW or LONG RAW: the point USQ070, see `raw_shorter_than_a_fixed_raw_usq070`.
#[test]
fn raw_longer_than_its_host_variable_is_cut_4_18_4_19_7_4() {
    let program = |into: &str, data: &str, procedure: &str| -> String {
        let data = format!(
            "EXEC SQL BEGIN DECLARE SECTION END-EXEC.
01 VR PIC X(6). EXEC SQL VAR VR IS VARRAW(4) END-EXEC.
01 RG. 05 RG-LEN PIC S9(4) COMP. 05 RG-ARR PIC X(4). EXEC SQL VAR RG IS VARRAW(4) END-EXEC.
01 RW PIC X(4). EXEC SQL VAR RW IS RAW(4) END-EXEC.
01 LW PIC X(4). EXEC SQL VAR LW IS LONG RAW(4) END-EXEC.
01 LG. 05 LG-LEN PIC S9(9) COMP. 05 LG-ARR PIC X(4). EXEC SQL VAR LG IS LONG VARRAW(4) END-EXEC.
01 I1 PIC S9(4) COMP. 01 I2 PIC S9(4) COMP. 01 I3 PIC S9(4) COMP. 01 I4 PIC S9(4) COMP. 01 I5 PIC S9(4) COMP.
01 SHOWN PIC -(4)9.
{data}
EXEC SQL END DECLARE SECTION END-EXEC."
        );
        let procedure = format!(
            "{procedure}EXEC SQL SELECT A, B, C, D, E INTO {into} FROM T END-EXEC.
MOVE SQLCODE TO SHOWN. DISPLAY \"CODE\" SHOWN \" \" SQLWARN0 \" \" SQLSTATE.
IF (VR(1:2) = X\"0004\" OR VR(1:2) = X\"0400\") AND VR(3:4) = \"ABCD\" DISPLAY \"VR ABCD\" END-IF.
MOVE RG-LEN TO SHOWN. DISPLAY \"RG\" SHOWN \" \" RG-ARR.
DISPLAY \"RW \" RW \" LW \" LW.
MOVE LG-LEN TO SHOWN. DISPLAY \"LG\" SHOWN \" \" LG-ARR.
DISPLAY I1 I2 I3 I4 I5."
        );
        format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{SQLCA}\n{data}\nPROCEDURE DIVISION.\n{procedure}\n")
    };
    let five = "{ hex = '4142434445' }";
    let toml = format!("[[sql]]\nstatement = 'SELECT A, B, C, D, E INTO ... FROM T'\nrows = [[{five}, {five}, {five}, {five}, {five}]]\n");
    let with_indicators = ":VR:I1, :RG:I2, :RW:I3, :LW:I4, :LG:I5";
    let cut = "CODE    0 W 01004\nVR ABCD\nRG    4 ABCD\nRW ABCD LW ABCD\nLG    4 ABCD\n";
    let oracle = |given: &[&str]| Some(OracleOptions::of(&[&given.iter().map(|g| g.to_string()).collect::<Vec<_>>()]).unwrap());
    // Each cut with the indicator (MODE=ORACLE, DBMS=NATIVE, the defaults), and with DBMS=V7.
    for options in [Some(OracleOptions::default()), oracle(&["DBMS=V7"])] {
        let (out, result, _) = outcome_with(&toml, &program(with_indicators, "", ""), options);
        assert_eq!((out.as_str(), result), (format!("{cut}+0005+0005+0005+0005+0005\n").as_str(), Ok(0)), "{options:?}");
    }
    // Four bytes are no truncation: the indicators get 0.
    let four = toml.replace("4142434445", "41424344");
    let (out, result, _) = outcome_with(&four, &program(with_indicators, "", ""), Some(OracleOptions::default()));
    assert_eq!(result, Ok(0));
    assert!(out.starts_with("CODE    0 ") && out.ends_with("\nVR ABCD\nRG    4 ABCD\nRW ABCD LW ABCD\nLG    4 ABCD\n+0000+0000+0000+0000+0000\n") && !out.contains("01004"), "{out}");
    // Without indicators: no error with MODE=ANSI (4-20, 14-22) or DBMS=V7 (7-4), an error with MODE=ORACLE.
    let without = ":VR, :RG, :RW, :LW, :LG";
    for options in [oracle(&["MODE=ANSI"]), oracle(&["DBMS=V7"])] {
        let (out, result, _) = outcome_with(&toml, &program(without, "", ""), options);
        // SQLSTATE in SQLEXT is not looked at here: with MODE=ANSI the program has its own SQLSTATE variable.
        let rest = cut.split_once("\n").unwrap().1;
        assert_eq!(result, Ok(0), "{options:?}");
        assert!(out.starts_with("CODE    0 W ") && out.ends_with(&format!("\n{rest}+0000+0000+0000+0000+0000\n")), "{options:?}: {out:?}");
    }
    let (out, result, _) = outcome_with(&toml, &program(without, "", ""), Some(OracleOptions::default()));
    assert_eq!(out, "");
    assert!(result.as_ref().is_err_and(|e| e.contains("\"ABCDE\" for :VR, which has 4 bytes and no indicator: the Pro*COBOL Programmer's Guide says on page 4-20")), "{result:?}");
    // A host table without an indicator table, with DBMS=V7: the guides do not agree (7-4; 8.0.5, 10-6).
    let table = "01 TB PIC X(4) OCCURS 2. EXEC SQL VAR TB IS RAW(4) END-EXEC.";
    let table_toml = format!("[[sql]]\nstatement = 'SELECT A INTO ... FROM T'\nrows = [[{five}], [{five}]]\n");
    let source = program(with_indicators, table, "EXEC SQL SELECT A INTO :TB FROM T END-EXEC. DISPLAY \"NOT HERE\". ");
    let (out, result, _) = outcome_with(&table_toml, &source, oracle(&["DBMS=V7"]));
    assert_eq!(out, "");
    assert!(result.as_ref().is_err_and(|e| e.contains("\"ABCDE\" for :TB(1), which has 4 bytes and no indicator: with DBMS=V7 or V8 the Pro*COBOL Programmer's Guide 10.2 says on page 7-4")), "{result:?}");
    // A block which gives five bytes to the VARRAW group, whose length field is 0 before, which Java binds as run does (T0542).
    let block_toml = "[[sql]]\nstatement = 'EXECUTE BEGIN :RG:I2 := F; END;'\nsqlcode = 0\nsets = { RG = { hex = '4142434445' } }\n";
    let source = program(with_indicators, "", "MOVE 0 TO RG-LEN. EXEC SQL EXECUTE BEGIN :RG:I2 := F; END; END-EXEC. DISPLAY \"NOT HERE\". ");
    let (out, result, _) = outcome_with(block_toml, &source, Some(OracleOptions::default()));
    assert_eq!(out, "");
    assert!(result.as_ref().is_err_and(|e| e.contains("the block gives \"ABCDE\" to :RG, which has 4 bytes: the Pro*COBOL Programmer's Guide (26, 6.1.3.2")), "{result:?}");
}

/// Pro*COBOL (T0518): a RAW, or a text as a column of characters gives it, of fewer bytes than a fixed host variable of
/// EXEC SQL VAR ... IS RAW or LONG RAW. RAW is
/// "fixed-length binary data" which gets the bytes with no conversion (Programmer's Guide 10.2, 4-6, Table 4-9 on
/// 4-31), but no page tells what the rest of the host variable gets then (4-18 and 4-19 only tell of a longer value):
/// the point USQ070, refused at every level, as SQLLIB decides it and no allowed source can be measured for it.
/// VARRAW, whose length field tells how many bytes there are, takes it.
#[test]
fn raw_shorter_than_a_fixed_raw_usq070() {
    let source = |var: &str| {
        let data = format!("01 RW PIC X(4) VALUE \"WXYZ\". EXEC SQL VAR RW IS {var}(4) END-EXEC.\n01 RG. 05 RG-LEN PIC S9(4) COMP. 05 RG-ARR PIC X(2). EXEC SQL VAR RG IS VARRAW(2) END-EXEC.");
        format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{SQLCA}\n{data}\nPROCEDURE DIVISION.\n\
             EXEC SQL SELECT A INTO :RG FROM T END-EXEC. DISPLAY RG-LEN.\nEXEC SQL SELECT A INTO :RW FROM T END-EXEC. DISPLAY \"NOT HERE \" RW.\n"
        )
    };
    // Two bytes of a RAW, and a text of two characters, as a column of VARCHAR2 gives it.
    for row in ["{ hex = '4142' }", "'AB'"] {
        let toml = format!("[[sql]]\nstatement = 'SELECT A INTO ... FROM T'\nrows = [[{row}]]\n").repeat(2);
        for var in ["RAW", "LONG RAW"] {
            for argument in [None, Some("USQ070=unguaranteed"), Some("USQ=measured")] {
                let run = || outcome_with(&toml, &source(var), Some(OracleOptions::default()));
                let (out, result, _) = match argument {
                    Some(a) => with_unspecified(a, run),
                    None => run(),
                };
                assert_eq!(out, "+0002\n", "{row} {var} {argument:?}");
                let failed = result.unwrap_err();
                let place = format!("not supported: 2 bytes for :RW, which has 4 bytes of {var}, as the Pro*COBOL Programmer's Guide (10.2, 4-6, Table 4-9 on 4-31, 4-18, 4-19)");
                assert!(failed.contains(&place) && failed.ends_with(&unspecified_text("USQ070", argument)), "{row} {var} {argument:?}: {failed}");
            }
        }
    }
}

/// Pro*COBOL (T0541): a host variable of EXEC SQL VAR ... IS VARRAW or LONG VARRAW, a `PIC X(n)` or a group of a length
/// item and the data (Programmer's Guide 10.2, 4-6, 4-8; 23, 4.1.2.22), which gets fewer bytes than its data holds: it
/// gets them and their number in its length field, "to get the length of a VARRAW variable, simply refer to its length
/// field" (4-8), but no page tells what the rest of the data gets (4-18 and 4-19 only tell of a longer value; 19,
/// 4.6.4.2 of VARCHAR on output only of the length field). That is the point USQ078: the rest is not known, so a program
/// which uses it ends there, at every level, as SQLLIB decides it and no allowed source can be measured. The bytes it
/// got, the host variable as an input host variable (which sends only those, 4-8), and bytes the program puts into the
/// rest are known. A compiled program and Java, which keep no such marks of parts of fields, are refused at the statement
/// (apps/cobaltite-cli/tests/oracle-refused/varraw-rest.cbl).
#[test]
fn varraw_rest_is_not_known_usq078_4_8() {
    let source = |read: &str| {
        let data = "01 VR PIC X(6). EXEC SQL VAR VR IS VARRAW(4) END-EXEC.
01 RG. 05 RG-LEN PIC S9(4) COMP. 05 RG-ARR PIC X(4). EXEC SQL VAR RG IS VARRAW(4) END-EXEC.
01 LR PIC X(8). EXEC SQL VAR LR IS LONG VARRAW(4) END-EXEC.
01 LG. 05 LG-LEN PIC S9(9) COMP. 05 LG-ARR PIC X(4). EXEC SQL VAR LG IS LONG VARRAW(4) END-EXEC.";
        let procedure = format!(
            "MOVE ALL \"*\" TO VR RG-ARR LR LG-ARR.
EXEC SQL SELECT A, B, C, D INTO :VR, :RG, :LR, :LG FROM T END-EXEC.
DISPLAY \"VR \" VR(3:2) \" RG \" RG-LEN \" \" RG-ARR(1:RG-LEN) \" LR \" LR(5:2) \" LG \" LG-LEN \" \" LG-ARR(1:2).
EXEC SQL INSERT INTO U VALUES (:VR, :RG, :LR, :LG) END-EXEC.
MOVE \"YZ\" TO RG-ARR(3:2). DISPLAY \"RG \" RG-ARR.
{read}
DISPLAY \"NOT HERE\"."
        );
        format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{SQLCA}\n{data}\nPROCEDURE DIVISION.\n{procedure}\n")
    };
    // Two bytes of a RAW for each, and a text of two characters, as a column of VARCHAR2 gives it.
    for cell in ["{ hex = '4142' }", "'AB'"] {
        let toml = format!(
            "[[sql]]\nstatement = 'SELECT A, B, C, D INTO ... FROM T'\nrows = [[{cell}, {cell}, {cell}, {cell}]]\n\
             [[sql]]\nstatement = 'INSERT INTO U VALUES (:VR, :RG, :LR, :LG)'\nsqlcode = 0\n\
             with = {{ VR = {{ hex = '4142' }}, RG = {{ hex = '4142' }}, LR = {{ hex = '4142' }}, LG = {{ hex = '4142' }} }}\n"
        );
        let known = "VR AB RG +0002 AB LR AB LG +000000002 AB\nRG ABYZ\n";
        for (read, name, kind, of) in [("DISPLAY VR.", "VR", "VARRAW", ":VR"), ("DISPLAY LR.", "LR", "LONG VARRAW", ":LR"), ("DISPLAY LG-ARR.", "LG-ARR", "LONG VARRAW", ":LG")] {
            for argument in [None, Some("USQ078=unguaranteed"), Some("USQ=measured")] {
                let run = || outcome_with(&toml, &source(read), Some(OracleOptions::default()));
                let (out, result, _) = match argument {
                    Some(a) => with_unspecified(a, run),
                    None => run(),
                };
                assert_eq!(out, known, "{cell} {read} {argument:?}");
                let failed = result.unwrap_err();
                let place = format!(
                    "{name} is used, but what is in it is not known, as it comes from the 2 bytes of the data of {of} after the 2 which its {kind} got, \
                     as the Pro*COBOL Programmer's Guide (10.2, 4-8, 4-18, 4-19; 23, 4.1.2.22, 4.6.4.2) does not tell what they get"
                );
                assert!(failed.contains(&place) && failed.ends_with(&unspecified_text("USQ078", argument)), "{cell} {read} {argument:?}: {failed}");
            }
        }
    }
    // Four bytes fill the data: nothing is left which is not known.
    let toml = "[[sql]]\nstatement = 'SELECT A, B, C, D INTO ... FROM T'\nrows = [[{ hex = '41424344' }, { hex = '41424344' }, { hex = '41424344' }, { hex = '41424344' }]]\n\
                [[sql]]\nstatement = 'INSERT INTO U VALUES (:VR, :RG, :LR, :LG)'\nsqlcode = 0\n";
    let (out, result, _) = outcome_with(toml, &source("DISPLAY VR(3:4) \" \" LR(5:4) \" \" LG-ARR."), Some(OracleOptions::default()));
    assert_eq!((out.as_str(), result), ("VR AB RG +0004 ABCD LR AB LG +000000004 AB\nRG ABYZ\nABCD ABCD ABCD\nNOT HERE\n", Ok(0)));
}

/// Pro*COBOL (T0544): a value cut for its host variable whose length is too large for the indicator, a 2-byte integer
/// ("an indicator variable must be declared as a 2-byte integer", Programmer's Guide 10.2, 5-3): the indicator gets -2,
/// "Oracle assigned a truncated column value to the host variable, but could not assign the original length of the
/// column value to the indicator variable because the number was too large" (5-3; 4-19: "the original column value
/// could not be determined (a LONG column, for example)"), text and RAW alike, with SQLWARN as for any cut (4-18).
/// 32767 is put. A length which a 2-byte integer holds but the PICTURE of the indicator does not is refused before the host
/// variable or the indicator gets anything: with S9(4) COMP by the rules of IBM it is the point USQ097, which `unguaranteed` takes.
#[test]
fn indicator_minus_2_where_the_length_is_too_large_4_19_5_3() {
    let source = |usage: &str| {
        let data = format!(
            "01 X PIC X(4) VALUE \"****\". 01 RW PIC X(4) VALUE \"****\". EXEC SQL VAR RW IS LONG RAW(4) END-EXEC.
01 RG. 05 RG-LEN PIC S9(4) COMP. 05 RG-ARR PIC X(4). EXEC SQL VAR RG IS VARRAW(4) END-EXEC.
01 I1 PIC S9(4) {usage}. 01 I2 PIC S9(4) {usage}. 01 I3 PIC S9(4) {usage}. 01 SHOWN PIC -(5)9."
        );
        let procedure = "EXEC SQL SELECT A, B, C INTO :X:I1, :RW:I2, :RG:I3 FROM T END-EXEC.
MOVE SQLCODE TO SHOWN. DISPLAY \"CODE\" SHOWN \" \" SQLWARN0 \" \" SQLSTATE.
DISPLAY X \" \" RW \" \" RG-LEN \" \" RG-ARR.
MOVE I1 TO SHOWN. DISPLAY \"I1\" SHOWN. MOVE I2 TO SHOWN. DISPLAY \"I2\" SHOWN. MOVE I3 TO SHOWN. DISPLAY \"I3\" SHOWN.";
        format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{SQLCA}\n{data}\nPROCEDURE DIVISION.\n{procedure}\n")
    };
    let toml = |a: usize, b: usize, c: usize| {
        format!(
            "[[sql]]\nstatement = 'SELECT A, B, C INTO ... FROM T'\nrows = [['{}', {{ hex = '{}' }}, {{ hex = '{}' }}]]\n",
            "A".repeat(a),
            "42".repeat(b),
            "43".repeat(c)
        )
    };
    // Too large for a 2-byte integer: -2.
    let (out, result, _) = outcome_with(&toml(40000, 32768, 65533), &source("COMP"), Some(OracleOptions::default()));
    assert_eq!((out.as_str(), result), ("CODE     0 W 01004\nAAAA BBBB +0004 CCCC\nI1    -2\nI2    -2\nI3    -2\n", Ok(0)));
    // 32767 fits a 2-byte integer, which COMP-5 holds whole.
    let (out, result, _) = outcome_with(&toml(32767, 32767, 5), &source("COMP-5"), Some(OracleOptions::default()));
    assert_eq!((out.as_str(), result), ("CODE     0 W 01004\nAAAA BBBB +0004 CCCC\nI1 32767\nI2 32767\nI3     5\n", Ok(0)));
    // 10000 fits a 2-byte integer but not the PICTURE of S9(4) COMP: nothing runs after the SELECT.
    let comp = || outcome_with(&toml(10000, 4, 5), &source("COMP"), Some(OracleOptions::default()));
    for level in [None, Some("USQ097=measured")] {
        let (out, result, _) = level.map_or_else(comp, |l| with_unspecified(l, comp));
        let failed = result.unwrap_err();
        assert!(out.is_empty() && failed.contains("not supported: 10000 into I1, whose 2 bytes hold it but whose PICTURE is too short for it") && failed.contains(&unspecified_text("USQ097", level)), "{level:?}: {out}{failed}");
    }
    let (out, result, _) = with_unspecified("USQ097=unguaranteed", comp);
    assert_eq!((out.as_str(), result), ("CODE     0 W 01004\nAAAA BBBB +0004 CCCC\nI1 10000\nI2     0\nI3     5\n", Ok(0)));
    // One of DISPLAY has not the bytes of an integer.
    let (out, result, _) = outcome_with(&toml(10000, 1, 1), &source(""), Some(OracleOptions::default()));
    let failed = result.unwrap_err();
    assert!(
        out.is_empty()
            && failed.contains("not supported: the indicator I1 of :X gets 10000, the length of the value which is cut for it, which a 2-byte integer holds but its PICTURE does not")
            && failed.contains("gets the length, -2 only where it is too large for it (4-19, 5-3)"),
        "{out}{failed}"
    );
}

/// Binary host variables of `usage` which get numbers in every way: H, F, D and U by SELECT INTO, the group G, the table TH
/// by a FETCH, I as the indicator of a double-byte text cut to X, by a block and a CALL, and from the items of an ANSI
/// descriptor. For the tests of T0647.
fn binary_host_variables(usage: &str) -> String {
    let show = |names: &[&str]| names.iter().map(|n| format!("MOVE {n} TO SHOWN. DISPLAY \"{n}\" SHOWN.\n")).collect::<String>();
    let data = format!(
        "01 H PIC S9(4) {usage}. 01 F PIC S9(9) {usage}. 01 D PIC S9(18) {usage}. 01 U PIC 9(4) {usage}.
01 G. 05 GA PIC S9(4) {usage}. 05 GB PIC S9(9) {usage}. 01 TH-TAB. 05 TH PIC S9(4) {usage} OCCURS 2.
01 X PIC X(4). 01 I PIC S9(4) {usage}. 01 J PIC S9(4) {usage}. 01 K PIC S9(4) {usage}.
01 DYN PIC X(30) VALUE \"SELECT V, W FROM T4\". 01 T1 PIC S9(9) COMP VALUE 1. 01 T3 PIC S9(9) COMP VALUE 3. 01 L2 PIC S9(9) COMP VALUE 4.
01 SHOWN PIC -(19)9."
    );
    let procedure = format!(
        "SQL{{SELECT A, B, C, E INTO :H, :F, :D, :U FROM T1}}.
{}SQL{{SELECT A, B INTO :G FROM T2}}.
{}SQL{{DECLARE c CURSOR FOR SELECT A FROM T3}}. SQL{{OPEN c}}. SQL{{FETCH c INTO :TH}}.
{}SQL{{SELECT V INTO :X:I FROM T5}}. IF X = X\"82A082A0\" DISPLAY \"SJIS\" END-IF.
{}SQL{{EXECUTE BEGIN p(:H); END;}}. SQL{{CALL q(:F)}}.
{}SQL{{PREPARE s FROM :DYN}}. SQL{{DECLARE c2 CURSOR FOR s}}. SQL{{ALLOCATE DESCRIPTOR 'out'}}. SQL{{SET DESCRIPTOR 'out' COUNT = 2}}.
SQL{{SET DESCRIPTOR 'out' VALUE 1 TYPE = :T1, LENGTH = :L2, REF INDICATOR = :J}}.
SQL{{SET DESCRIPTOR 'out' VALUE 2 TYPE = :T3, LENGTH = :L2}}. SQL{{OPEN c2}}. SQL{{FETCH c2 INTO DESCRIPTOR 'out'}}.
SQL{{GET DESCRIPTOR 'out' VALUE 1 :K = INDICATOR}}. SQL{{GET DESCRIPTOR 'out' VALUE 2 :H = DATA}}.
{}",
        show(&["H", "F", "D", "U"]),
        show(&["GA", "GB"]),
        show(&["TH(1)", "TH(2)"]),
        show(&["I"]),
        show(&["H", "F"]),
        show(&["J", "K", "H"])
    )
    .replace("SQL{", "EXEC SQL ")
    .replace('}', " END-EXEC");
    format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{SQLCA}\n{data}\nPROCEDURE DIVISION.\n{procedure}\n")
}

/// The answers for [`binary_host_variables`]: `first` is the row of the first SELECT.
fn binary_answers(first: &str) -> String {
    let row = |statement: &str, rows: &str| answer(statement, &format!("rows = [{rows}]"));
    format!(
        "environment = {{ NLS_LANG = 'JAPANESE_JAPAN.JA16SJIS' }}\nother-sql = {{ sqlcode = 0 }}\n{}{}{}{}{}{}{}",
        row("SELECT A, B, C, E INTO ... FROM T1", first),
        row("SELECT A, B INTO ... FROM T2", "[10000, 1000000000]"),
        row("SELECT A FROM T3", "[32767], [-32768]"),
        row("SELECT V INTO ... FROM T5", &format!("['{}']", "\u{3042}".repeat(10000))),
        answer("EXECUTE BEGIN p(...", "sqlcode = 0\nsets = { H = 12345 }"),
        answer("CALL q(...", "sqlcode = 0\nsets = { F = -2147483648 }"),
        row("SELECT V, W FROM T4", &format!("['{}', 32767]", "\u{3042}".repeat(16383)))
    )
}

/// What [`binary_host_variables`] shows with these numbers of the first SELECT.
fn binary_shown(first: [&str; 4]) -> String {
    let all = |names: &[&str], values: &[&str]| names.iter().zip(values).map(|(n, v)| format!("{n}{v:>20}\n")).collect::<String>();
    format!(
        "{}SJIS\n{}",
        all(&["H", "F", "D", "U", "GA", "GB", "TH(1)", "TH(2)"], &[first[0], first[1], first[2], first[3], "10000", "1000000000", "32767", "-32768"]),
        all(&["I", "H", "F", "J", "K", "H"], &["20000", "12345", "-2147483648", "32766", "32766", "32767"])
    )
}

/// Pro*COBOL (T0647): a number goes into a binary host variable by its bytes. The INTEGER datatype "is a signed, 2-byte,
/// 4-byte, or 8-byte binary number" (Programmer's Guide 10.2, 4-5), and "you can convert a CHAR value of 1234 to a 2-byte integer.
/// But, you cannot convert a CHAR value of 65543 (number too large)" (4-31). COMP-5 of Micro Focus holds a number "to the
/// largest binary number for which the allocated storage has space" (HRLHLHCLANU943; gor1gbCfj_mv7KpGDb7mTQ: the 9s only tell a
/// size error), as does COMP-5 of the other rules. So every number of those bytes is taken, by SELECT INTO, a group, a host
/// table, an indicator, a block, CALL and a descriptor, and one beyond them is refused before anything is put or shown.
/// An item without a sign: [`unsigned_comp_is_a_2_or_4_byte_unsigned_integer_readme_8_0_5_w28_4_5`].
#[test]
fn numbers_in_comp_5_by_their_bytes_4_5_4_31_hrlhlhclanu943() {
    let options = || Some(OracleOptions::of(&[&["DYNAMIC=ANSI".to_string()]]).unwrap());
    let source = binary_host_variables("COMP-5");
    let most = ["32767", "2147483647", "9223372036854775807", "65535"];
    let least = ["-32768", "-2147483648", "-9223372036854775808", "10000"];
    for first in [most, least] {
        let toml = binary_answers(&format!("[{}]", first.join(", ")));
        let (out, result, _) = with_micro_focus(&|| outcome_with(&toml, &source, options()));
        assert_eq!((out.as_str(), result), (binary_shown(first).as_str(), Ok(0)), "Micro Focus");
        let (out, result, _) = outcome_with(&toml, &source, options());
        assert_eq!((out.as_str(), result), (binary_shown(first).as_str(), Ok(0)), "IBM");
    }
    // COMP which MAKESYN makes COMP-5 (19c, F.1.2, GUID-5EBBE48C).
    let makesyn = format!("$SET MAKESYN \"COMP-5\" = \"COMP\"\n{}", binary_host_variables("COMP"));
    let (out, result, _) = ran(&[micro_focus_model_with(&makesyn, options().unwrap())], true, Some(&description(&binary_answers(&format!("[{}]", most.join(", "))))));
    assert_eq!((out.as_str(), result), (binary_shown(most).as_str(), Ok(0)), "MAKESYN");
    // Beyond the bytes.
    for (row, of) in [("[32768, 1, 1, 1]", "32768 does not fit into :H"), ("[-32769, 1, 1, 1]", "-32769 does not fit into :H"), ("[1, 2147483648, 1, 1]", "2147483648 does not fit into :F"), ("[1, 1, 1, 65536]", "65536 does not fit into :U")] {
        let (out, result, _) = with_micro_focus(&|| outcome_with(&binary_answers(row), &source, options()));
        let failed = result.unwrap_err();
        assert!(out.is_empty() && failed.contains(of) && failed.contains("SQLSTATE 22003") && failed.contains("4-31, Table 8-4 on 8-24"), "{out}{failed}");
    }
}

/// Pro*COBOL (T0647): "unsigned comp will be treated as a 2 or 4 byte unsigned integer" (readme of Pro*COBOL 8.0.5, w28.htm, for 2.0.2
/// on; the same in the Japanese readmes of 10.1, ch09.htm, and of 11.1), so that an item without a sign takes 0 to 65535 in 2 bytes and
/// to 4294967295 in 4, and sends them as those numbers, by the rules of IBM and of Micro Focus, COMP-5 and COMP (beyond its PICTURE
/// the point USQ097). Refused before anything is shown: a number below 0, and in 8 bytes one above the most of a signed INTEGER
/// (Programmer's Guide 10.2, 4-5), which the readme does not name. One beyond the bytes is an error of Oracle (4-31).
#[test]
fn unsigned_comp_is_a_2_or_4_byte_unsigned_integer_readme_8_0_5_w28_4_5() {
    let source = |usage: &str, var: &str| {
        format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{SQLCA}
01 U PIC 9(4) {usage}. {var} 01 W PIC 9(9) {usage}. 01 B PIC 9(18) {usage}. 01 SHOWN PIC -(19)9.
PROCEDURE DIVISION.\nEXEC SQL SELECT A, B, C INTO :U, :W, :B FROM T END-EXEC.
MOVE U TO SHOWN. DISPLAY SHOWN. MOVE W TO SHOWN. DISPLAY SHOWN. MOVE B TO SHOWN. DISPLAY SHOWN.
EXEC SQL INSERT INTO T VALUES (:U, :W, :B) END-EXEC.\n"
        )
    };
    let toml = |row: [&str; 3]| format!("other-sql = {{ sqlcode = 0 }}\n{}", answer("SELECT A, B, C INTO ... FROM T", &format!("rows = [[{}]]", row.join(", "))));
    for micro_focus in [false, true] {
        let run = |toml: &str, source: &str| {
            let run = || outcome_with(toml, source, Some(OracleOptions::default()));
            if micro_focus { with_micro_focus(&run) } else { run() }
        };
        for (usage, var) in [("COMP-5", ""), ("COMP", ""), ("COMP-5", "EXEC SQL VAR U IS UNSIGNED END-EXEC.")] {
            let source = source(usage, var);
            for row in [["32767", "2147483647", "9223372036854775807"], ["32768", "2147483648", "0"], ["40000", "3000000000", "1"], ["65535", "4294967295", "9223372036854775807"]] {
                let (out, result, d) = with_unspecified("USQ097=unguaranteed", || run(&toml(row), &source));
                assert_eq!((out, result), (row.iter().map(|n| format!("{n:>20}\n")).collect::<String>(), Ok(0)), "{usage} {var} {micro_focus}");
                let sent = [":U", ":W", ":B"].iter().zip(row).map(|(name, n)| (name.to_string(), Some(n.to_string()))).collect::<Vec<_>>();
                assert_eq!(d.statements().last().unwrap().values, sent, "{usage} {var} {micro_focus}");
            }
            // The sign is the reason, not the PICTURE, also where COMP is cut to it.
            for (row, of) in [(["-1", "1", "1"], "-1 into :U"), (["-10000", "1", "1"], "-10000 into :U"), (["1", "-1", "1"], "-1 into :W"), (["1", "1", "-1"], "-1 into :B")] {
                let (out, result, _) = run(&toml(row), &source);
                unsigned_refused(&out, result, &format!("not supported: {of}, which has no sign: "), "no page gives it a number below 0");
            }
            let (out, result, _) = run(&toml(["1", "1", "9223372036854776000.0"]), &source);
            unsigned_refused(&out, result, "not supported: 9223372036854776000 into :B, which has no sign and 8 bytes: ", "(Pro*COBOL Programmer's Guide 10.2, 4-5)");
            for (row, of) in [(["65536", "1", "1"], "65536 does not fit into :U"), (["1", "4294967296", "1"], "4294967296 does not fit into :W")] {
                let (out, result, _) = run(&toml(row), &source);
                let failed = result.unwrap_err();
                assert!(out.is_empty() && failed.contains(of) && failed.contains("SQLSTATE 22003"), "{out}{failed}");
            }
        }
        // COMP cut to its PICTURE, at the default level.
        let (out, result, _) = run(&toml(["40000", "1", "1"]), &source("COMP", ""));
        let failed = result.unwrap_err();
        assert!(out.is_empty() && failed.contains("not supported: 40000 into :U, whose 2 bytes hold it") && failed.contains(&unspecified_text("USQ097", None)), "{out}{failed}");
    }
}

/// Statements for [`arithmetic_with_what_binary_items_hold_4_5_hrlhlhclanu943`] with items of `usage`.
fn binary_arithmetic(usage: &str, more: &str) -> String {
    let show = |statements: &[&str]| statements.iter().map(|s| format!("{s}. DISPLAY SHOWN.\n")).collect::<String>();
    let most = show(&[
        "ADD 1 H GIVING SHOWN", "MULTIPLY H BY H GIVING SHOWN", "ADD 1 F GIVING SHOWN", "MULTIPLY 1000 BY F GIVING SHOWN", "ADD 1 W GIVING SHOWN", "MULTIPLY 2 BY W GIVING SHOWN",
        "COMPUTE SHOWN = H * W + H", "COMPUTE SHOWN = F * F", "COMPUTE SHOWN = W - F - H",
    ]);
    let least = show(&["COMPUTE SHOWN = - F", "SUBTRACT 1 FROM F GIVING SHOWN", "COMPUTE SHOWN = H * F", "COMPUTE SHOWN = FUNCTION ABS(F)"]);
    format!(
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{SQLCA}
01 H PIC S9(4) {usage}. 01 F PIC S9(9) {usage}. 01 W PIC 9(9) {usage}. 01 K PIC S9(4) {usage}. 01 SHOWN PIC -(19)9.
PROCEDURE DIVISION.\nEXEC SQL SELECT A, B, C INTO :H, :F, :W FROM T1 END-EXEC.
DISPLAY H. DISPLAY F. DISPLAY W.\n{most}IF W > F AND F > H DISPLAY \"IN ORDER\" END-IF.
EXEC SQL INSERT INTO T VALUES (:H, :F, :W) END-EXEC.
{more}EXEC SQL SELECT A, B INTO :H, :F FROM T2 END-EXEC.\nDISPLAY H. DISPLAY F.\n{least}EXEC SQL INSERT INTO T VALUES (:H, :F, :W) END-EXEC.\n"
    )
}

/// Pro*COBOL (T0649): what a binary item holds beyond its PICTURE goes into arithmetic, DISPLAY and SQL whole, and no
/// intermediate result overflows: COMP-5 (HRLHLHCLANU943; an INTEGER of 2 and 4 bytes, Programmer's Guide 10.2, 4-5; without a
/// sign, the readme of 8.0.5, w28.htm), COMP under MAKESYN, and COMP which has such a number at the level `unguaranteed` of USQ097.
/// Java has a type and bounds for them by their bytes. What COBOL stores into that COMP is cut to its PICTURE as ever.
#[test]
fn arithmetic_with_what_binary_items_hold_4_5_hrlhlhclanu943() {
    let toml = format!(
        "other-sql = {{ sqlcode = 0 }}\n{}{}",
        answer("SELECT A, B, C INTO ... FROM T1", "rows = [[32767, 2147483647, 4294967295]]"),
        answer("SELECT A, B INTO ... FROM T2", "rows = [[-32768, -2147483648]]")
    );
    let lines = |numbers: &[i64]| numbers.iter().map(|n| format!("{n:>20}\n")).collect::<String>();
    let most = lines(&[32768, 1073676289, 2147483648, 2147483647000, 4294967296, 8589934590, 140733193388032, 4611686014132420609, 2147450881]);
    let least = lines(&[2147483648, -2147483649, 70368744177664, 2147483648]);
    let expected = |more: &str| format!("+32767\n+2147483647\n4294967295\n{most}IN ORDER\n{more}-32768\n-2147483648\n{least}");
    let right = |what: &str, more: &str, (out, result, d): (String, Result<i32, String>, Described)| {
        assert_eq!((out, result), (expected(more), Ok(0)), "{what}");
        let sent: Vec<_> = d.statements().iter().filter(|s| s.values.len() == 3).map(|s| s.values.iter().map(|(_, v)| v.clone().unwrap()).collect::<Vec<_>>()).collect();
        assert_eq!(sent, [["32767", "2147483647", "4294967295"], ["-32768", "-2147483648", "4294967295"]], "{what}");
    };
    let oracle = || Some(OracleOptions::default());
    let comp_5 = binary_arithmetic("COMP-5", "");
    right("COMP-5, IBM", "", outcome_with(&toml, &comp_5, oracle()));
    right("COMP-5, Micro Focus", "", with_micro_focus(&|| outcome_with(&toml, &comp_5, oracle())));
    let makesyn = format!("$SET MAKESYN \"COMP-5\" = \"COMP\"\n{}", binary_arithmetic("COMP", ""));
    let (out, result, d) = ran(&[micro_focus_model_with(&makesyn, oracle().unwrap())], true, Some(&description(&toml)));
    right("MAKESYN", "", (out, result, d.expect("it has a description")));
    let comp = binary_arithmetic("COMP", "");
    right("COMP, Micro Focus", "", with_unspecified("USQ097=unguaranteed", || with_micro_focus(&|| outcome_with(&toml, &comp, oracle()))));
    // TRUNC(STD) of IBM: the store of COBOL keeps the 4 digits of the PICTURE.
    let cut = binary_arithmetic("COMP", "MOVE H TO K. DISPLAY K. ADD 1 TO H. DISPLAY H.\n");
    right("COMP, IBM", "+2767\n+2768\n", with_unspecified("USQ097=unguaranteed", || outcome_with(&toml, &cut, oracle())));
    // At the default level nothing gets there.
    let (out, result, _) = outcome_with(&toml, &comp, oracle());
    let failed = result.unwrap_err();
    assert!(out.is_empty() && failed.contains("not supported: 32767 into :H, whose 2 bytes hold it") && failed.contains(&unspecified_text("USQ097", None)), "{out}{failed}");
}

/// Pro*COBOL (T0647): an item without a sign and 8 bytes, which the readme of 8.0.5 (w28.htm) does not name, sends up to the most
/// of a signed INTEGER (Programmer's Guide 10.2, 4-5), as it takes; a larger number is refused before the statement, but for
/// `EXEC SQL VAR ... IS UNSIGNED`.
#[test]
fn unsigned_numbers_of_8_bytes_sent_4_5_readme_8_0_5_w28() {
    let source = |var: &str| {
        format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{SQLCA}
01 B PIC 9(18) COMP-5. {var}
PROCEDURE DIVISION.\nEXEC SQL SELECT A INTO :B FROM T END-EXEC. EXEC SQL INSERT INTO T VALUES (:B) END-EXEC.
DISPLAY \"SENT\". ADD 1 TO B. EXEC SQL INSERT INTO T VALUES (:B) END-EXEC. DISPLAY \"SENT\".\n"
        )
    };
    let toml = format!("other-sql = {{ sqlcode = 0 }}\n{}", answer("SELECT A INTO ... FROM T", "rows = [[9223372036854775807]]"));
    for micro_focus in [false, true] {
        let run = |var: &str| {
            let run = || outcome_with(&toml, &source(var), Some(OracleOptions::default()));
            if micro_focus { with_micro_focus(&run) } else { run() }
        };
        let (out, result, d) = run("");
        let failed = result.unwrap_err();
        assert_eq!(out, "SENT\n", "{failed}");
        assert!(failed.contains("not supported: 9223372036854775808 from B, which has no sign and 8 bytes: ") && failed.contains("(Pro*COBOL Programmer's Guide 10.2, 4-5)"), "{failed}");
        assert_eq!(d.statements().last().unwrap().values, [(":B".to_string(), Some("9223372036854775807".to_string()))]);
        let (out, result, d) = run("EXEC SQL VAR B IS UNSIGNED END-EXEC.");
        assert_eq!((out.as_str(), result), ("SENT\nSENT\n", Ok(0)));
        assert_eq!(d.statements().last().unwrap().values, [(":B".to_string(), Some("9223372036854775808".to_string()))]);
    }
}

/// The refusal of a number of Oracle for a host variable which has no sign, before anything is shown.
#[track_caller]
fn unsigned_refused(out: &str, result: Result<i32, String>, what: &str, why: &str) {
    let failed = result.unwrap_err();
    assert!(out.is_empty() && failed.contains(what) && failed.contains("(readme of Pro*COBOL 8.0.5, w28.htm)") && failed.contains(why) && !failed.contains("COMP-5 takes it"), "{out}{failed}");
}

/// The point USQ097 (T0648): COMP which COBOL cuts to its PICTURE, by the rules of IBM (TRUNC(STD)) and of Micro Focus (TRUNC"ANSI",
/// HRCDRHCDIR73), gets a number which its bytes hold but its PICTURE does not. Oracle puts an integer at the address of the item
/// (Programmer's Guide 10.2, 4-5, 4-31, 9-2), and no page tells what the program then finds. Refused by default and at `measured`,
/// which has no source, before the item gets anything; with `unguaranteed` it has the number whole: a column, a group, a table, the
/// indicator of a double-byte text, a block, CALL, a descriptor, and the length field of a VARCHAR.
#[test]
fn numbers_beyond_the_picture_of_comp_usq097_4_5_4_31_9_2() {
    let options = || Some(OracleOptions::of(&[&["DYNAMIC=ANSI".to_string()], &["VARCHAR=YES".to_string()]]).unwrap());
    let source = binary_host_variables("COMP");
    let varchar = format!(
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{SQLCA}
01 W. 49 W-L PIC S9(4) COMP. 49 W-T PIC X(12000). 01 SHOWN PIC -(5)9.
PROCEDURE DIVISION.\nEXEC SQL SELECT V INTO :W FROM T5 END-EXEC. MOVE W-L TO SHOWN. DISPLAY SHOWN. IF W-T(9999:2) = X\"82A0\" DISPLAY \"SJIS\" END-IF.\n"
    );
    let text = format!("environment = {{ NLS_LANG = 'JAPANESE_JAPAN.JA16SJIS' }}\n{}", answer("SELECT V INTO ... FROM T5", &format!("rows = [['{}']]", "\u{3042}".repeat(5000))));
    let most = ["32767", "2147483647", "9223372036854775807", "65535"];
    let least = ["-32768", "-2147483648", "-9223372036854775808", "10000"];
    for micro_focus in [false, true] {
        let run = |toml: &str, source: &str, level: Option<&str>| {
            let run = || if micro_focus { with_micro_focus(&|| outcome_with(toml, source, options())) } else { outcome_with(toml, source, options()) };
            let (out, result, _) = level.map_or_else(run, |l| with_unspecified(l, run));
            (out, result)
        };
        for level in [None, Some("USQ097=measured")] {
            let shown = |n: usize| ["H", "F", "D", "U"][..n].iter().zip(["1", "2", "3", "4"]).map(|(name, v)| format!("{name}{v:>20}\n")).collect::<String>();
            for (toml, source, expected, n, size) in [
                (binary_answers("[10000, 1, 1, 1]"), &source, String::new(), "10000 into :H", 2),
                (binary_answers("[1, 1000000000, 1, 1]"), &source, String::new(), "1000000000 into :F", 4),
                (binary_answers("[1, 1, 1000000000000000000, 1]"), &source, String::new(), "1000000000000000000 into :D", 8),
                (binary_answers("[1, 1, 1, 10000]"), &source, String::new(), "10000 into :U", 2),
                (binary_answers("[1, 2, 3, 4]"), &source, shown(4), "10000 into ", 2),
                (text.clone(), &varchar, String::new(), "10000 into W, ", 2),
            ] {
                let (out, result) = run(&toml, source, level);
                let failed = result.unwrap_err();
                assert_eq!(out, expected, "{n} {level:?}: {failed}");
                assert!(failed.contains(&format!("not supported: {n}")) && failed.contains(&format!("whose {size} bytes hold it but whose PICTURE is too short for it")) && failed.contains(&unspecified_text("USQ097", level)), "{n} {level:?}: {failed}");
            }
        }
        for first in [most, least] {
            let (out, result) = run(&binary_answers(&format!("[{}]", first.join(", "))), &source, Some("USQ097=unguaranteed"));
            assert_eq!((out.as_str(), result), (binary_shown(first).as_str(), Ok(0)), "Micro Focus: {micro_focus}");
        }
        let (out, result) = run(&text, &varchar, Some("USQ097=unguaranteed"));
        assert_eq!((out.as_str(), result), (" 10000\nSJIS\n", Ok(0)));
        // Beyond the bytes no level takes it: it is an error of Oracle.
        for level in [None, Some("USQ097=unguaranteed")] {
            let (out, result) = run(&binary_answers("[32768, 1, 1, 1]"), &source, level);
            let failed = result.unwrap_err();
            assert!(out.is_empty() && failed.contains("32768 does not fit into :H: Oracle gives an error then, with SQLSTATE 22003"), "{out}{failed}");
        }
    }
}

/// OpenESQL (T0647): SQL_SMALLINT is `PIC S9(4) COMP-5` and SQL_INTEGER `PIC S9(9) COMP-5` (uie1742952528511 of Visual COBOL 12.0,
/// HRDBRHESQL13), whose values go beyond the PICTURE, and COMP-5 holds what its bytes hold (HRLHLHCLANU943): the item has its own
/// bounds here, so that one without a sign takes 65535.
#[test]
fn numbers_in_comp_5_of_open_esql_by_their_bytes_uie1742952528511_hrlhlhclanu943() {
    let source = format!(
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{OPEN_ESQL_SQLCA}
01 H PIC S9(4) COMP-5. 01 F PIC S9(9) COMP-5. 01 U PIC 9(4) COMP-5. 01 SHOWN PIC -(10)9.
PROCEDURE DIVISION.\nEXEC SQL SELECT A, B, C INTO :H, :F, :U FROM T END-EXEC.
MOVE H TO SHOWN. DISPLAY SHOWN. MOVE F TO SHOWN. DISPLAY SHOWN. MOVE U TO SHOWN. DISPLAY SHOWN.\n"
    );
    let run = |row: &str| open_esql(|| with_micro_focus(&|| outcome(&answer("SELECT A, B, C INTO ... FROM T", &format!("rows = [[{row}]]")), &source)));
    let (out, result, _) = run("-32768, 2147483647, 65535");
    assert_eq!((out.as_str(), result), ("     -32768\n 2147483647\n      65535\n", Ok(0)));
    let (out, result, _) = run("32768, 1, 1");
    let failed = result.unwrap_err();
    assert!(out.is_empty() && failed.contains("32768 does not fit into"), "{out}{failed}");
}

/// As [`numbers_in_comp_5_by_their_bytes_4_5_4_31_hrlhlhclanu943`], with COMP under NOTRUNC of Micro Focus, which holds what its
/// bytes hold (e_tGrNvvqQi1SuyfwFUsHw, HRCDRHCDIR73). Java does not translate NOTRUNC binary items.
#[test]
fn numbers_in_comp_with_notrunc_by_their_bytes_4_5_4_31_hrcdrhcdir73() {
    let options = || OracleOptions::of(&[&["DYNAMIC=ANSI".to_string()]]).unwrap();
    let source = format!("$SET NOTRUNC\n{}", binary_host_variables("COMP"));
    let run = |row: &str| ran(&[micro_focus_model_with(&source, options())], true, Some(&description(&binary_answers(row))));
    let most = ["32767", "2147483647", "9223372036854775807", "65535"];
    let (out, result, _) = run(&format!("[{}]", most.join(", ")));
    assert_eq!((out.as_str(), result), (binary_shown(most).as_str(), Ok(0)));
    let (out, result, _) = run("[32768, 1, 1, 1]");
    let failed = result.unwrap_err();
    assert!(out.is_empty() && failed.contains("32768 does not fit into :H: Oracle gives an error then"), "{out}{failed}");
    let (out, result, _) = run("[1, 1, 1, -1]");
    unsigned_refused(&out, result, "not supported: -1 into :U, which has no sign: ", "no page gives it a number below 0");
}

/// ANSI dynamic SQL of Pro*COBOL (T0561): the indicator of an item of a descriptor is an indicator variable
/// ("The associated indicator value", Programmer's Guide 10.2, 10-12; REF INDICATOR, 10-13; its host variable is `PIC S9(4)
/// COMP`, 10-4, 10-5), so that it gets -2 for a cut length which is too large for a 2-byte integer (4-19, 5-3), as
/// with a static INTO (T0544): REF INDICATOR of an item with REF DATA and of one which keeps its value, and GET
/// DESCRIPTOR ... = INDICATOR, text and RAW alike. LENGTH and so the length which is shown are in bytes (10-12), for a character item in
/// the character set of NLS_LANG. With REF DATA and REF INDICATOR a cut value has its indicator: MODE=ORACLE takes it.
#[test]
fn indicator_minus_2_in_ansi_descriptors_10_12_10_13_4_19_5_3() {
    let run = |toml: &str, ref_indicator: &str, shown: &str| {
        let data = "01 DYN PIC X(30) VALUE \"SELECT A, B, C FROM T\". 01 T1 PIC S9(9) COMP VALUE 1. 01 T23 PIC S9(9) COMP VALUE 23.
01 L4 PIC S9(9) COMP VALUE 4. 01 L5 PIC S9(9) COMP VALUE 5.
01 X PIC X(4) VALUE \"****\". 01 Y PIC X(5) VALUE \"*****\". 01 RW PIC X(4). EXEC SQL VAR RW IS RAW(4) END-EXEC.
01 I1 PIC S9(4) COMP VALUE 9. 01 I2 PIC S9(4) COMP VALUE 9. 01 I3 PIC S9(4) COMP VALUE 9.
01 I4 PIC S9(4) COMP VALUE 9. 01 I5 PIC S9(4) COMP VALUE 9. 01 SHOWN PIC -(5)9.";
        let procedure = format!(
            "SQL{{PREPARE s FROM :DYN}}. SQL{{DECLARE c CURSOR FOR s}}. SQL{{ALLOCATE DESCRIPTOR 'out'}}. SQL{{SET DESCRIPTOR 'out' COUNT = 3}}.
SQL{{SET DESCRIPTOR 'out' VALUE 1 TYPE = :T1, REF DATA = :X{ref_indicator}}}.
SQL{{SET DESCRIPTOR 'out' VALUE 2 TYPE = :T1, LENGTH = :L5, REF INDICATOR = :I2}}.
SQL{{SET DESCRIPTOR 'out' VALUE 3 TYPE = :T23, LENGTH = :L4}}.
SQL{{OPEN c}}. SQL{{FETCH c INTO DESCRIPTOR 'out'}}.
MOVE SQLCODE TO SHOWN. DISPLAY \"CODE\" SHOWN \" \" SQLWARN0 \" \" SQLSTATE.
SQL{{GET DESCRIPTOR 'out' VALUE 1 :I3 = INDICATOR}}. SQL{{GET DESCRIPTOR 'out' VALUE 2 :Y = DATA, :I4 = INDICATOR}}.
SQL{{GET DESCRIPTOR 'out' VALUE 3 :RW = DATA, :I5 = INDICATOR}}.
{shown}
MOVE I1 TO SHOWN. DISPLAY \"I1\" SHOWN. MOVE I2 TO SHOWN. DISPLAY \"I2\" SHOWN. MOVE I3 TO SHOWN. DISPLAY \"I3\" SHOWN.
MOVE I4 TO SHOWN. DISPLAY \"I4\" SHOWN. MOVE I5 TO SHOWN. DISPLAY \"I5\" SHOWN."
        )
        .replace("SQL{", "EXEC SQL ")
        .replace('}', " END-EXEC");
        let program = format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{SQLCA}\n{data}\nPROCEDURE DIVISION.\n{procedure}\n");
        let options = Some(OracleOptions::of(&[&["DYNAMIC=ANSI".to_string()]]).unwrap());
        let (out, result, _) = outcome_with(toml, &program, options);
        (out, result)
    };
    let toml = |environment: &str, a: String, b: String, raw: usize| {
        format!("{environment}other-sql = {{ sqlcode = 0 }}\n[[sql]]\nstatement = 'SELECT A, B, C FROM T'\nrows = [['{a}', '{b}', {{ hex = '{}' }}]]\n", "43".repeat(raw))
    };
    let (with, plain) = (", REF INDICATOR = :I1", "DISPLAY X \" \" Y \" \" RW.");
    // Too large for a 2-byte integer: -2.
    let (out, result) = run(&toml("", "A".repeat(40000), "B".repeat(32768), 65533), with, plain);
    assert_eq!((out.as_str(), result), ("CODE     0 W 01004\nAAAA BBBBB CCCC\nI1    -2\nI2    -2\nI3    -2\nI4    -2\nI5    -2\n", Ok(0)));
    // 9999 fits the PICTURE.
    let (out, result) = run(&toml("", "A".repeat(9999), "B".repeat(9999), 9999), with, plain);
    assert_eq!((out.as_str(), result), ("CODE     0 W 01004\nAAAA BBBBB CCCC\nI1  9999\nI2  9999\nI3  9999\nI4  9999\nI5  9999\n", Ok(0)));
    // Double-byte text counts in the bytes of NLS_LANG: 4000 characters are 8000 bytes in JA16SJIS (12000 in UTF-8), and
    // 20000 are 40000. The cut is before a character: four of the five bytes of VALUE 2.
    let sjis = "environment = { NLS_LANG = 'JAPANESE_JAPAN.JA16SJIS' }\n";
    let japanese = "IF X = X\"82A082A0\" AND Y = X\"82A282A220\" DISPLAY \"SJIS\" END-IF.";
    let (out, result) = run(&toml(sjis, "\u{3042}".repeat(4000), "\u{3044}".repeat(4000), 4), with, japanese);
    assert_eq!((out.as_str(), result), ("CODE     0 W 01004\nSJIS\nI1  8000\nI2  8000\nI3  8000\nI4  8000\nI5     0\n", Ok(0)));
    let (out, result) = run(&toml(sjis, "\u{3042}".repeat(20000), "\u{3044}".repeat(20000), 4), with, japanese);
    assert_eq!((out.as_str(), result), ("CODE     0 W 01004\nSJIS\nI1    -2\nI2    -2\nI3    -2\nI4    -2\nI5     0\n", Ok(0)));
    // 10000 and 32767, the most, fit a 2-byte integer but not the PICTURE of S9(4) COMP, the one of an indicator (10-4): the
    // point USQ097, for REF DATA and for a value which is kept.
    for (a, b, of) in [(10000, 1, "I1"), (32767, 1, "I1"), (1, 10000, "I2"), (1, 32767, "I2")] {
        for level in [None, Some("USQ097=measured")] {
            let run = || run(&toml("", "A".repeat(a), "B".repeat(b), 1), with, plain);
            let (out, result) = level.map_or_else(run, |l| with_unspecified(l, run));
            let failed = result.unwrap_err();
            assert!(out.is_empty() && failed.contains(&format!("not supported: {} into {of}, whose 2 bytes hold it", a.max(b))) && failed.contains(&unspecified_text("USQ097", level)), "{level:?}: {out}{failed}");
        }
    }
    let (out, result) = with_unspecified("USQ097=unguaranteed", || run(&toml("", "A".repeat(10000), "B".repeat(32767), 4), with, plain));
    assert_eq!((out.as_str(), result), ("CODE     0 W 01004\nAAAA BBBBB CCCC\nI1 10000\nI2 32767\nI3 10000\nI4 32767\nI5     0\n", Ok(0)));
    // REF DATA without an indicator: refused with MODE=ORACLE, as a host variable without one is (4-20, 5-5).
    let (out, result) = run(&toml("", "A".repeat(5), "B".to_string(), 1), "", plain);
    let failed = result.unwrap_err();
    assert!(out.is_empty() && failed.contains("which has 4 bytes and no indicator"), "{out}{failed}");
}

/// ANSI dynamic SQL of Pro*COBOL (T0643): the host variables of the numbers of a descriptor "must be declared as either PIC
/// S9(9) COMP or PIC S9(4) COMP except for indicator and returned length values which you must declare as PIC S9(4)COMP"
/// (Programmer's Guide 10.2, 10-4; 10-5; 26, the same). COMP-5 is taken too: Table 4-6 (4-12) has PIC S9(n) COMP-5, a
/// "byte-swapped integer", beside COMP; COMP-5=yes makes COMP host variables COMP-5 (Getting Started for Windows 10.2, 2-2), and
/// so does MAKESYN "COMP-5" = "COMP" (19c, F.1.2, GUID-5EBBE48C). COUNT, the number of a VALUE, TYPE, LENGTH, PRECISION, SCALE,
/// NULLABLE, INDICATOR, RETURNED_LENGTH, REF INDICATOR, REF RETURNED_LENGTH and the tables of FOR, by the rules of IBM and of
/// Micro Focus. "Only signed numbers (PIC S...) are allowed" (4-13, note 4), and other usages and sizes stay refused.
#[test]
fn ansi_numbers_in_comp5_10_4_4_12_f_1_2() {
    let options = || OracleOptions::of(&[&["DYNAMIC=ANSI".to_string()]]).unwrap();
    let program = |usage: &str, procedure: &str| {
        let data = format!(
            "01 DYN PIC X(30) VALUE \"SELECT A, B, C FROM T\". 01 DYN2 PIC X(30) VALUE \"SELECT V FROM T2\".
01 T1 PIC S9(9) {usage} VALUE 1. 01 L4 PIC S9(4) {usage} VALUE 4. 01 L9 PIC S9(9) {usage} VALUE 4. 01 T3 PIC S9(4) {usage} VALUE 3.
01 CNT PIC S9(4) {usage} VALUE 3. 01 ITEM-NO PIC S9(4) {usage} VALUE 1. 01 ITEM-9 PIC S9(9) {usage} VALUE 3. 01 ROWS-N PIC S9(9) {usage} VALUE 2.
01 TYP PIC S9(9) {usage}. 01 SIZ PIC S9(4) {usage}. 01 PRC PIC S9(4) {usage}. 01 SCL PIC S9(9) {usage}. 01 NB PIC S9(4) {usage}.
01 I1 PIC S9(4) {usage} VALUE 9. 01 I2 PIC S9(4) {usage} VALUE 9. 01 I3 PIC S9(4) {usage} VALUE 9. 01 R2 PIC S9(4) {usage}. 01 RR PIC S9(4) {usage}.
01 TI-TAB. 05 TI PIC S9(4) {usage} OCCURS 2 VALUE 0. 01 TD-TAB. 05 TD PIC X(4) OCCURS 2 VALUE \"****\".
01 X PIC X(4). 01 Y PIC X(4). 01 Z PIC S9(9) {usage}. 01 SHOWN PIC -(5)9.
01 U4 PIC 9(4) {usage}. 01 U9 PIC 9(9) {usage}. 01 S9 PIC S9(9) {usage}. 01 D4 PIC S9(4). 01 P4 PIC S9(4) COMP-3."
        );
        let procedure = procedure.replace("SQL{", "EXEC SQL ").replace('}', " END-EXEC");
        format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{SQLCA}\n{data}\nPROCEDURE DIVISION.\n{procedure}\n")
    };
    let show = |names: &[&str]| names.iter().map(|n| format!("MOVE {n} TO SHOWN. DISPLAY \"{n}\" SHOWN.\n")).collect::<String>();
    let procedure = format!(
        "SQL{{PREPARE s FROM :DYN}}. SQL{{DECLARE c CURSOR FOR s}}. SQL{{ALLOCATE DESCRIPTOR 'out'}}.
SQL{{DESCRIBE OUTPUT s USING DESCRIPTOR 'out'}}. MOVE 0 TO CNT. SQL{{GET DESCRIPTOR 'out' :CNT = COUNT}}. {}
SQL{{GET DESCRIPTOR 'out' VALUE :ITEM-9 :TYP = TYPE, :SIZ = LENGTH, :PRC = PRECISION, :SCL = SCALE, :NB = NULLABLE}}.
{}
SQL{{SET DESCRIPTOR 'out' COUNT = :CNT}}. SQL{{SET DESCRIPTOR 'out' VALUE :ITEM-NO TYPE = :T1, LENGTH = :L4}}.
SQL{{SET DESCRIPTOR 'out' VALUE 2 TYPE = :T1, LENGTH = :L9, REF INDICATOR = :I2, REF RETURNED_LENGTH = :RR}}.
SQL{{SET DESCRIPTOR 'out' VALUE :ITEM-9 TYPE = :T3, LENGTH = :L4, DATA = :Z}}.
SQL{{OPEN c}}. SQL{{FETCH c INTO DESCRIPTOR 'out'}}.
SQL{{GET DESCRIPTOR 'out' VALUE :ITEM-NO :X = DATA, :I1 = INDICATOR}}.
SQL{{GET DESCRIPTOR 'out' VALUE 2 :Y = DATA, :R2 = RETURNED_LENGTH}}. SQL{{GET DESCRIPTOR 'out' VALUE :ITEM-9 :Z = DATA, :I3 = INDICATOR}}.
IF X = X\"82A082A2\" AND Y = X\"82A42020\" DISPLAY \"SJIS\" END-IF.
{}
SQL{{PREPARE s2 FROM :DYN2}}. SQL{{DECLARE c2 CURSOR FOR s2}}. SQL{{FOR :ROWS-N ALLOCATE DESCRIPTOR 'tab'}}.
SQL{{SET DESCRIPTOR 'tab' COUNT = 1}}. SQL{{SET DESCRIPTOR 'tab' VALUE 1 TYPE = :T1, LENGTH = :L4}}.
SQL{{FOR :ROWS-N SET DESCRIPTOR 'tab' VALUE 1 INDICATOR = :TI}}. SQL{{OPEN c2}}.
SQL{{FOR :ROWS-N FETCH c2 INTO DESCRIPTOR 'tab'}}. SQL{{FOR :ROWS-N GET DESCRIPTOR 'tab' VALUE 1 :TD = DATA, :TI = INDICATOR}}.
IF TD(1) = X\"82A682A8\" DISPLAY \"ROWS\" END-IF.
{}",
        show(&["CNT"]),
        show(&["TYP", "SIZ", "PRC", "SCL", "NB"]),
        show(&["I1", "I2", "RR", "R2", "Z", "I3"]),
        show(&["TI(1)", "TI(2)"])
    );
    let toml = "environment = { NLS_LANG = 'JAPANESE_JAPAN.JA16SJIS' }\nother-sql = { sqlcode = 0 }
[[sql]]\nstatement = 'DESCRIBE OUTPUT S ...'\ncolumns = [{ name = 'A', oracle-type = 1, oracle-length = 10, nullable = 1 }, { name = 'B', oracle-type = 1, oracle-length = 10, nullable = 1 }, { name = 'C', oracle-type = 2, oracle-length = 22, precision = 7, scale = 2, nullable = 0 }]
[[sql]]\nstatement = 'SELECT A, B, C FROM T'\nrows = [['\u{3042}\u{3044}\u{3046}', '\u{3046}', 70000]]
[[sql]]\nstatement = 'SELECT V FROM T2'\nrows = [['\u{3048}\u{304a}\u{304b}'], [{ null = true }]]\n";
    let shown = |all: &[(&str, i64)]| all.iter().map(|(n, v)| format!("{n}{v:>6}\n")).collect::<String>();
    let expected = format!(
        "{}SJIS\n{}ROWS\n{}",
        shown(&[("CNT", 3), ("TYP", 2), ("SIZ", 22), ("PRC", 7), ("SCL", 2), ("NB", 0)]),
        shown(&[("I1", 6), ("I2", 0), ("RR", 2), ("R2", 2), ("Z", 70000), ("I3", 0)]),
        shown(&[("TI(1)", 6), ("TI(2)", -1)])
    );
    for usage in ["COMP", "COMP-5"] {
        let source = program(usage, &procedure);
        let (out, result, _) = outcome_with(toml, &source, Some(options()));
        assert_eq!((out.as_str(), result), (expected.as_str(), Ok(0)), "IBM, {usage}");
        let (out, result, _) = with_micro_focus(&|| outcome_with(toml, &source, Some(options())));
        assert_eq!((out.as_str(), result), (expected.as_str(), Ok(0)), "Micro Focus, {usage}");
    }
    let makesyn = format!("$SET MAKESYN \"COMP-5\" = \"COMP\"\n{}", program("COMP", &procedure));
    let (out, result, _) = ran(&[micro_focus_model_with(&makesyn, options())], true, Some(&description(toml)));
    assert_eq!((out.as_str(), result), (expected.as_str(), Ok(0)), "MAKESYN");
    // No sign, another usage, or another size: refused before anything runs.
    let any = "as it must be PIC S9(4 or 9) COMP or COMP-5 (Pro*COBOL Programmer's Guide 10.2, 10-3, 10-4, Table 4-6 on 4-12)";
    let short = "as it must be PIC S9(4) COMP or COMP-5 (Pro*COBOL Programmer's Guide 10.2, 10-3, 10-4, Table 4-6 on 4-12)";
    for micro_focus in [false, true] {
        for (statement, place) in [
            ("GET DESCRIPTOR 'd' :U4 = COUNT", format!("not supported: COUNT in :U4, {any}")),
            ("GET DESCRIPTOR 'd' VALUE :U9 :TYP = TYPE", format!("not supported: the number of a VALUE in :U9, {any}")),
            ("SET DESCRIPTOR 'd' VALUE 1 TYPE = :D4", format!("not supported: TYPE in :D4, {any}")),
            ("SET DESCRIPTOR 'd' VALUE 1 LENGTH = :P4", format!("not supported: LENGTH in :P4, {any}")),
            ("GET DESCRIPTOR 'd' VALUE 1 :U4 = INDICATOR", format!("not supported: INDICATOR in :U4, {short}")),
            ("GET DESCRIPTOR 'd' VALUE 1 :S9 = INDICATOR", format!("not supported: INDICATOR in :S9, {short}")),
            ("GET DESCRIPTOR 'd' VALUE 1 :S9 = RETURNED_LENGTH", format!("not supported: RETURNED_LENGTH in :S9, {short}, though its example on page 10-6 has PIC S9(9) COMP")),
        ] {
            MICRO_FOCUS.with(|m| m.set(micro_focus));
            let errors = lowered_with(&program("COMP-5", &format!("SQL{{{statement}}}.")), Some(options())).map(|_| ());
            MICRO_FOCUS.with(|m| m.set(false));
            let errors = errors.unwrap_err();
            assert!(errors.iter().any(|e| *e == place), "{statement}: {errors:?}");
        }
    }
}

/// ANSI dynamic SQL of Pro*COBOL (T0561): what an item without DATA counts its value in. LENGTH is "In characters for
/// NCHAR, and otherwise in bytes", RETURNED_LENGTH "in bytes or characters as described for LENGTH" (Programmer's Guide
/// 10.2, 10-12), and so is the indicator of a cut value (4-20, 5-3): an item of NATIONAL_CHARACTER 2 counts and is cut
/// in characters, of UTF-16, as a PIC N host variable is; a character item in bytes of the character set of NLS_LANG, which
/// is refused where the description does not tell it; an item of a RAW type in the bytes of the text as they are (4-7),
/// with no character set, as a static host variable of RAW is. RETURNED_OCTET_LENGTH of a national item is USQ093.
#[test]
fn ansi_items_count_in_characters_or_bytes_10_12_4_20_4_7() {
    let run = |toml: &str, procedure: &str| {
        let data = "01 DYN PIC X(30) VALUE \"SELECT A, B, C FROM T\". 01 T1 PIC S9(9) COMP VALUE 1. 01 T23 PIC S9(9) COMP VALUE 23.
01 L3 PIC S9(9) COMP VALUE 3. 01 L5 PIC S9(9) COMP VALUE 5. 01 L10 PIC S9(9) COMP VALUE 10.
01 X PIC X(20). 01 Y PIC X(20). 01 RW PIC X(3). EXEC SQL VAR RW IS RAW(3) END-EXEC. 01 RR PIC X(3). EXEC SQL VAR RR IS RAW(3) END-EXEC.
01 I1 PIC S9(4) COMP. 01 I2 PIC S9(4) COMP. 01 I3 PIC S9(4) COMP. 01 RL PIC S9(4) COMP. 01 SHOWN PIC -(5)9.";
        let procedure = format!(
            "SQL{{PREPARE s FROM :DYN}}. SQL{{DECLARE c CURSOR FOR s}}. SQL{{ALLOCATE DESCRIPTOR 'out'}}. SQL{{OPEN c}}.
SQL{{DESCRIBE OUTPUT s USING DESCRIPTOR 'out'}}. {procedure}"
        )
        .replace("SQL{", "EXEC SQL ")
        .replace('}', " END-EXEC");
        let program = format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{SQLCA}\n{data}\nPROCEDURE DIVISION.\n{procedure}\n");
        let options = Some(OracleOptions::of(&[&["DYNAMIC=ANSI".to_string()]]).unwrap());
        let (out, result, _) = outcome_with(toml, &program, options);
        (out, result)
    };
    // The columns A and B, NVARCHAR2 (NATIONAL_CHARACTER 2) or VARCHAR2 (1), and C.
    let toml = |set: &str, national: u8, a: &str, b: &str, c: &str| {
        let environment = if set.is_empty() { String::new() } else { format!("environment = {{ NLS_LANG = 'JAPANESE_JAPAN.{set}' }}\n") };
        let column = |name: &str, national: u8| format!("{{ name = '{name}', oracle-type = 1, oracle-length = 10, nullable = 1, national-character = {national} }}");
        format!(
            "{environment}other-sql = {{ sqlcode = 0 }}\n[[sql]]\nstatement = 'SELECT A, B, C FROM T'\nrows = [['{a}', '{b}', '{c}']]\n\
             [[sql]]\nstatement = 'DESCRIBE OUTPUT S ...'\ncolumns = [{}, {}, {}]\n",
            column("A", national),
            column("B", national),
            column("C", 1)
        )
    };
    let shown = "MOVE I1 TO SHOWN. DISPLAY \"I1\" SHOWN. MOVE I2 TO SHOWN. DISPLAY \"I2\" SHOWN. MOVE I3 TO SHOWN. DISPLAY \"I3\" SHOWN. MOVE RL TO SHOWN. DISPLAY \"RL\" SHOWN.";
    let get = |length: &str, check: &str| {
        format!(
            "SQL{{SET DESCRIPTOR 'out' VALUE 1 TYPE = :T1, LENGTH = :{length}}}. SQL{{SET DESCRIPTOR 'out' VALUE 2 TYPE = :T1, LENGTH = :L10}}.
SQL{{SET DESCRIPTOR 'out' VALUE 3 TYPE = :T23, LENGTH = :L3}}. SQL{{FETCH c INTO DESCRIPTOR 'out'}}.
SQL{{GET DESCRIPTOR 'out' VALUE 1 :X = DATA, :I1 = INDICATOR}}. SQL{{GET DESCRIPTOR 'out' VALUE 2 :Y = DATA, :I2 = INDICATOR, :RL = RETURNED_LENGTH}}.
SQL{{GET DESCRIPTOR 'out' VALUE 3 :RW = DATA, :I3 = INDICATOR}}.
IF {check} DISPLAY \"DATA\" ELSE DISPLAY \"OTHER\" END-IF. {shown}"
        )
    };
    let (a, b) = ("\u{3042}", "\u{3044}");
    let sjis = |code: &str, n: usize| code.repeat(n);
    // National: 4000 characters cut to five, ten which fit LENGTH 10. RAW: the 9 bytes of UTF-8 of the description, cut to 3.
    let check = format!("X = X\"{}\" AND Y = X\"{}\" AND RW = X\"E38186\"", sjis("82A0", 5), sjis("82A2", 10));
    let (out, result) = run(&toml("JA16SJIS", 2, &a.repeat(4000), &b.repeat(10), "\u{3046}\u{3046}\u{3046}"), &get("L5", &check));
    assert_eq!((out.as_str(), result), ("DATA\nI1  4000\nI2     0\nI3     9\nRL    10\n", Ok(0)));
    // 32768 characters are too many for a 2-byte integer.
    let (out, result) = run(&toml("JA16SJIS", 2, &a.repeat(32768), &b.repeat(10), "\u{3046}\u{3046}\u{3046}"), &get("L5", &check));
    assert_eq!((out.as_str(), result), ("DATA\nI1    -2\nI2     0\nI3     9\nRL    10\n", Ok(0)));
    // U+20BB7 is two characters of UTF-16, never cut between them: of five, three fit LENGTH 3 (X'E38182 F0A0AEB7' in AL32UTF8).
    let surrogates = "X = X\"E38182F0A0AEB7\" AND Y = X\"E38184\" AND RW = X\"414243\"";
    let (out, result) = run(&toml("AL32UTF8", 2, "\u{3042}\u{20BB7}\u{20BB7}", b, "ABC"), &get("L3", surrogates));
    assert_eq!((out.as_str(), result), ("DATA\nI1     5\nI2     0\nI3     0\nRL     1\n", Ok(0)));
    // Character items: bytes of NLS_LANG. LENGTH 5 holds two characters of JA16SJIS; RETURNED_LENGTH of two is 4, not 6.
    let check = format!("X = X\"{}\" AND Y = X\"{}\" AND RW = X\"E38186\"", sjis("82A0", 2), sjis("82A2", 2));
    let (out, result) = run(&toml("JA16SJIS", 1, &a.repeat(3), &b.repeat(2), "\u{3046}"), &get("L5", &check));
    assert_eq!((out.as_str(), result), ("DATA\nI1     6\nI2     0\nI3     0\nRL     4\n", Ok(0)));
    // Without NLS_LANG such a text is refused by the FETCH.
    let (out, result) = run(&toml("", 1, a, "B", "ABC"), &format!("DISPLAY \"OPENED\". {}", get("L5", "X = SPACES")));
    let failed = result.unwrap_err();
    assert!(out == "OPENED\n" && failed.contains("does not tell NLS_LANG") && failed.contains("VALUE 1 of the descriptor"), "{out}{failed}");
    // A RAW type needs none, kept in the item or by REF DATA.
    let raw = "SQL{SET DESCRIPTOR 'out' VALUE 1 TYPE = :T23, LENGTH = :L3, REF DATA = :RR, REF INDICATOR = :I1}. SQL{SET DESCRIPTOR 'out' VALUE 2 TYPE = :T1, LENGTH = :L10}.
SQL{SET DESCRIPTOR 'out' VALUE 3 TYPE = :T23, LENGTH = :L3}. SQL{FETCH c INTO DESCRIPTOR 'out'}.
SQL{GET DESCRIPTOR 'out' VALUE 3 :RW = DATA, :I3 = INDICATOR}. IF RR = X\"E38182\" AND RW = X\"E38186\" DISPLAY \"RAW\" END-IF.
MOVE I1 TO SHOWN. DISPLAY \"I1\" SHOWN. MOVE I3 TO SHOWN. DISPLAY \"I3\" SHOWN.";
    for set in ["", "JA16SJIS"] {
        let (out, result) = run(&toml(set, 1, &a.repeat(2), "B", "\u{3046}\u{3046}\u{3046}"), raw);
        assert_eq!((out.as_str(), result), ("RAW\nI1     6\nI3     9\n", Ok(0)), "{set}");
    }
    // RETURNED_OCTET_LENGTH of a national item: in the bytes of which character set (USQ093; 26, 4.10.7), refused before
    // anything is got, at every level. That of a character item is its bytes.
    let octets = "SQL{FETCH c INTO DESCRIPTOR 'out'}. MOVE 7 TO I1. DISPLAY \"FETCHED\".
SQL{GET DESCRIPTOR 'out' VALUE 1 :I1 = INDICATOR, :RL = RETURNED_OCTET_LENGTH}. MOVE RL TO SHOWN. DISPLAY \"RL\" SHOWN.";
    for level in [None, Some("unguaranteed"), Some("USQ093=measured")] {
        let go = || run(&toml("JA16SJIS", 2, a, b, "ABC"), octets);
        let (out, result) = match level {
            Some(level) => with_unspecified(level, go),
            None => go(),
        };
        let failed = result.unwrap_err();
        assert!(
            out == "FETCHED\n" && failed.contains("VALUE 1 RETURNED_OCTET_LENGTH, as the item has NATIONAL_CHARACTER 2 and no DATA") && failed.contains("26, 4.10.7") && failed.contains(&unspecified_text("USQ093", level)),
            "{level:?}: {out}{failed}"
        );
    }
    let (out, result) = run(&toml("JA16SJIS", 1, a, b, "ABC"), octets);
    assert_eq!((out.as_str(), result), ("FETCHED\nRL     2\n", Ok(0)));
}

/// Pro*COBOL (T0542): a group of EXEC SQL VAR ... IS VARRAW whose length field is 0, bound in a block of PL/SQL, sends
/// no byte: "to get the length of a VARRAW variable, simply refer to its length field" (Programmer's Guide 10.2, 4-8),
/// and "if the VARCHAR is an input host variable ... set the length field to the actual length of the value" (6-8).
/// The interpreter and Java bind it alike; before, Java stopped at it ("(1:0) is not within 4 characters").
#[test]
fn an_empty_varraw_group_bound_in_a_block_4_8_6_8() {
    let data = "01 RG. 05 RG-LEN PIC S9(4) COMP. 05 RG-ARR PIC X(4). EXEC SQL VAR RG IS VARRAW(4) END-EXEC.";
    let procedure = "MOVE 0 TO RG-LEN. MOVE \"ABCD\" TO RG-ARR.
EXEC SQL EXECUTE BEGIN INSERT INTO T VALUES (:RG); END; END-EXEC.
DISPLAY \"CODE \" SQLCODE \" \" RG-LEN \" \" RG-ARR.";
    let source = format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{SQLCA}\n{data}\nPROCEDURE DIVISION.\n{procedure}\n");
    let toml = "[[sql]]\nstatement = 'EXECUTE BEGIN INSERT INTO T VALUES (:RG); END;'\nsqlcode = 0\n";
    let (out, result, _) = outcome_with(toml, &source, Some(OracleOptions::default()));
    assert_eq!((out.as_str(), result), ("CODE +0000000000 +0000 ABCD\n", Ok(0)));
}

/// Pro*COBOL with little-endian rules: the length field of EXEC SQL VAR ... IS VARCHAR and the like in a binary item
/// which is big-endian there (COMP, BINARY and COMP-4 of Micro Focus, which "stores binary numbers in Big Endian
/// format", Pro*COBOL Programmer's Guide 19c, F.1.2, GUID-5EBBE48C) is the point USQ053: SQLLIB reads it in the order
/// of the machine, unless the precompiler made the item COMP-5, as COMP-5=yes does with "all COMP data items (if they
/// are potential host variables)" (Getting Started for Windows 10.2, 2-2), which no manual explains. It is refused at
/// every level, before anything runs, also where the item is only part of the length field; COMP-5, or MAKESYN
/// "COMP-5" = "COMP" as Appendix F builds the programs (19c, F.1.1, GUID-68A666E6), make it little-endian. With the
/// rules of IBM COMP is what SQLLIB reads.
#[test]
fn var_length_field_big_endian_usq053_guid_5ebbe48c() {
    let refused = |source: &str, level: Option<&str>| -> Vec<String> {
        let lowered = || with_micro_focus_lowered(source);
        match level {
            Some(level) => with_unspecified(level, lowered),
            None => lowered(),
        }
    };
    let source = var_length_fields("COMP", "low");
    for level in [None, Some("unguaranteed"), Some("measured")] {
        let errors = refused(&source, level);
        let place = "as its length field of 2 bytes is in VG-LEN, a binary item of 2 bytes which is big-endian here";
        assert!(errors.iter().any(|e| e.contains(place) && e.contains("GUID-5EBBE48C") && e.contains("Getting Started for Windows 10.2, 2-2")), "{errors:?}");
        assert!(errors.iter().any(|e| e.contains(&unspecified_text("USQ053", level)) && e.ends_with("no level accepts it)")), "{level:?}: {errors:?}");
        assert!(errors.iter().any(|e| e.contains("LV-LEN, a binary item of 4 bytes")), "{errors:?}");
    }
    // BINARY and COMP-4 too, and an item which is only part of the length field.
    for usage in ["BINARY", "COMP-4"] {
        let errors = refused(&var_length_fields(usage, "low"), None);
        assert!(errors.iter().any(|e| e.contains("VG-LEN, a binary item of 2 bytes") && e.contains("(USQ053 ")), "{usage}: {errors:?}");
    }
    let part = var_length_fields("COMP-5", "low").replace("05 VG-LEN PIC S9(4) COMP-5.", "05 VG-LEN PIC S9(2) COMP. 05 VG-PAD PIC X.");
    let errors = refused(&part, None);
    assert!(errors.iter().any(|e| e.contains("its length field of 2 bytes is in VG-LEN, a binary item of 1 byte which") && e.contains("(USQ053 ")), "{errors:?}");
    // With the rules of IBM the same program runs.
    assert!(lowered_with(&source, Some(OracleOptions::default())).is_ok());
    // MAKESYN "COMP-5" = "COMP" makes COMP stand for COMP-5 (HRCDRHCDIR4C), as Appendix F of the guide builds the
    // programs for Micro Focus (19c, F.1.1, GUID-68A666E6): the COMP length items are little-endian, and the same
    // program runs as with COMP-5.
    let makesyn = format!("$SET MAKESYN \"COMP-5\" = \"COMP\"\n{source}");
    let (out, result, _) = ran(&[micro_focus_model(&makesyn)], true, Some(&description(VAR_LENGTH_FIELDS)));
    assert_eq!((out.as_str(), result), (VAR_LENGTH_EXPECTED, Ok(0)));
}

/// The model of `source` as Pro*COBOL with the rules of Micro Focus, parsed in its dialect, so that `$SET`
/// lines are read.
fn micro_focus_model(source: &str) -> cobaltite_semantics::Model {
    micro_focus_model_with(source, OracleOptions::default())
}

/// As [`micro_focus_model`], with these options of Pro*COBOL.
fn micro_focus_model_with(source: &str, oracle: OracleOptions) -> cobaltite_semantics::Model {
    let dialect = cobaltite_parser::Dialect::from_name("MF").unwrap();
    let parser = CobolParser::new(ParserConfig { format: SourceFormat::FREE, dialect: Some(dialect), ..Default::default() }).unwrap();
    let results = parser.parse_string(source);
    assert!(results.valid, "{:?}\n{source}", results.errors);
    let mut rules = (*cobaltite_semantics::Rules::of(cobaltite_semantics::Dialect::MicroFocus)).clone();
    rules.run.shown = Some(cobaltite_rules::Shown::Readable);
    let rules: std::sync::Arc<cobaltite_semantics::Rules> = rules.into();
    cobaltite_semantics::analyze(&results.tree.unwrap(), cobaltite_semantics::Options { rules, pro_cobol: true, oracle, ..Default::default() })
}

/// Groups of EXEC SQL VAR ... IS VARCHAR or LONG VARCHAR which are not a binary length item of the 2 or 4 bytes of
/// the length field, in the order of the machine, followed by the text: a 4-byte length item for VARCHAR (G4), a
/// 2-byte one for LONG VARCHAR (L2), a `PIC X(2)` one (GX), one item (G1) and three (G3); `uses` is what INSERT
/// sends. For [`var_group_of_another_shape_usq054`].
fn var_groups(mf: bool, uses: &str) -> String {
    let (u, two, four) = if mf { ("COMP-5", "0300", "02000000") } else { ("COMP", "0003", "00000002") };
    let data = format!(
        "01 G4. 05 G4-LEN PIC S9(9) {u}. 05 G4-ARR PIC X(6). EXEC SQL VAR G4 IS VARCHAR(8) END-EXEC.
01 L2. 05 L2-LEN PIC S9(4) {u}. 05 L2-ARR PIC X(6). EXEC SQL VAR L2 IS LONG VARCHAR(4) END-EXEC.
01 GX. 05 GX-LEN PIC X(2). 05 GX-ARR PIC X(5). EXEC SQL VAR GX IS VARCHAR(5) END-EXEC.
01 G1. 05 G1-ALL PIC X(7). EXEC SQL VAR G1 IS VARCHAR(5) END-EXEC.
01 G3. 05 G3-LEN PIC S9(4) {u}. 05 G3-A PIC X(2). 05 G3-B PIC X(3). EXEC SQL VAR G3 IS VARCHAR(5) END-EXEC.
01 SHOWN PIC -(4)9."
    );
    let procedure = format!(
        "MOVE \"ABCDEF\" TO G4-ARR. MOVE X\"{two}4142\" TO G4(1:4).
MOVE X\"{four}\" TO L2(1:4). MOVE \"GHIJ\" TO L2(5:4).
MOVE X\"{two}\" TO GX-LEN. MOVE \"MNOPQ\" TO GX-ARR.
MOVE X\"{two}\" TO G1-ALL(1:2). MOVE \"RSTUV\" TO G1-ALL(3:5).
MOVE 1 TO G3-LEN. MOVE \"WX\" TO G3-A. MOVE \"YZ!\" TO G3-B.
EXEC SQL INSERT INTO T VALUES ({uses}) END-EXEC.
MOVE SQLCODE TO SHOWN. DISPLAY \"CODE\" SHOWN."
    );
    format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{SQLCA}\n{data}\nPROCEDURE DIVISION.\n{procedure}\n")
}

/// The guides give a group of EXEC SQL VAR ... IS VARCHAR and the like only as a length item and a text (10.2, 4-35;
/// 19c, 4.1.2.11, GUID-98DB158D; 4.1.2.19, GUID-967EC0BE), not how SQLLIB takes another group: the point USQ054,
/// refused before anything runs by default and at `measured`, under the rules of IBM and of Micro Focus.
/// `unguaranteed` takes the group as its bytes, as SQLLIB gets the address of the host variable (VAR, 4-38, 4-39 of
/// 19c): the length field is its first 2 or 4 bytes in the order of the machine, the data after them. So G4 sends
/// "AB" and the first byte of G4-ARR, and G3 the first byte after its length item.
#[test]
fn var_group_of_another_shape_usq054() {
    for mf in [false, true] {
        let with_rules = |f: &dyn Fn() -> Vec<String>| {
            MICRO_FOCUS.with(|m| m.set(mf));
            let out = f();
            MICRO_FOCUS.with(|m| m.set(false));
            out
        };
        for name in ["G4", "L2", "GX", "G1", "G3"] {
            for level in [None, Some("measured")] {
                let source = var_groups(mf, &format!(":{name}"));
                let lowered = || lowered_with(&source, Some(OracleOptions::default())).map(|_| ()).unwrap_err();
                let errors = with_rules(&|| match level {
                    Some(level) => with_unspecified(level, lowered),
                    None => lowered(),
                });
                assert!(
                    errors.iter().any(|e| e.contains(&format!("{name}, as VAR gives it")) && e.contains("GUID-98DB158D") && e.contains(&unspecified_text("USQ054", level))),
                    "{mf} {name} {level:?}: {errors:?}"
                );
            }
        }
        let toml = "[[sql]]\nstatement = 'INSERT INTO T VALUES (:G4, :L2, :GX, :G1, :G3)'\n\
            with = { G4 = 'ABA', L2 = 'GH', GX = 'MNO', G1 = 'RST', G3 = 'W' }\nsqlcode = 0\n";
        let source = var_groups(mf, ":G4, :L2, :GX, :G1, :G3");
        let run = || with_unspecified("USQ054=unguaranteed", || outcome_with(toml, &source, Some(OracleOptions::default())));
        let (out, result, _) = if mf { with_micro_focus(&run) } else { run() };
        assert_eq!((out.as_str(), result), ("CODE    0\n", Ok(0)), "{mf}");
    }
}

/// SQLERRD(1), (2), (4) and (6) of Pro*COBOL: "This field is reserved for future use" (Pro*COBOL Programmer's Guide 19
/// and 23, 8.3.4.5 "SQLERRD", p. 8-9; ja GUID-FC85E714), and no guide says what SQLLIB leaves there: the point USQ057.
/// A program which looks at one, or at SQLERRD with a subscript which is not a number, is refused before it runs by
/// default and at `measured` (no source for the precompiler), with MODE=ORACLE and ANSI, also without statements of
/// its own. `unguaranteed` takes 0: every statement leaves 0 in the four. Giving one a value only, and SQLERRD(3), are
/// not the point. A SCROLL cursor of Pro*COBOL whose FETCH has its own answer does not meet the refusal of Db2 for the
/// rows of the cursor in SQLERRD(1) and SQLERRD(2) (SQL Reference of Db2 for z/OS), which is not of Pro*COBOL.
#[test]
fn sqlerrd_reserved_for_future_use_usq057() {
    let ansi = || Some(OracleOptions::of(&[&["MODE=ANSI".to_string(), "DECLARE_SECTION=NO".to_string()][..]]).unwrap());
    let get = "SQL{SELECT NAME INTO :NAME FROM CUST}.";
    let toml = answer("SELECT NAME ...", "rows = [['A']]\nrepeat = true");
    for (looks, which) in [
        ("DISPLAY SQLERRD(1).", "SQLERRD(1)"),
        ("MOVE SQLERRD(2) TO N.", "SQLERRD(2)"),
        ("IF SQLERRD(4) = 0 DISPLAY 'X' END-IF.", "SQLERRD(4)"),
        ("ADD 1 TO SQLERRD(6).", "SQLERRD(6)"),
        ("MOVE 1 TO I. DISPLAY SQLERRD(I).", "SQLERRD with a subscript which is not a number"),
    ] {
        for oracle in [Some(OracleOptions::default()), ansi()] {
            let program = source(&format!("{get} {looks}"));
            for level in [None, Some("measured")] {
                let lowered = || lowered_with(&program, oracle.clone()).map(|_| ()).unwrap_err();
                let errors = match level {
                    Some(level) => with_unspecified(level, lowered),
                    None => lowered(),
                };
                let place = format!("not supported: the program looks at {which}");
                assert!(
                    errors.iter().any(|e| e.contains(&place) && e.contains("of the SQLCA of Pro*COBOL") && e.contains("8.3.4.5, p. 8-9; GUID-FC85E714") && e.contains(&unspecified_text("USQ057", level))),
                    "{looks} {level:?}: {errors:?}"
                );
            }
        }
    }
    // Also in a program without statements, which can look at the SQLCA of another program.
    let errors = lowered_with(&source("DISPLAY SQLERRD(2)."), Some(OracleOptions::default())).map(|_| ()).unwrap_err();
    assert!(errors.iter().any(|e| e.contains("looks at SQLERRD(2)") && e.contains(&unspecified_text("USQ057", None))), "{errors:?}");
    // Giving one a value only does not look at it, and SQLERRD(3) is the rows processed (8-9).
    let (out, result, _) = outcome_for(&toml, &source(&format!("MOVE 7 TO SQLERRD(1). {get} DISPLAY SQLERRD(3).")), true);
    assert_eq!((out.as_str(), result), ("+0000000001\n", Ok(0)));
    // Moving the whole SQLCA is not the point: the move carries the four fields as they are.
    assert!(lowered_with(&source(&format!("{get} MOVE SQLCA TO Q.")), Some(OracleOptions::default())).is_ok());
    // unguaranteed: 0 after each statement, whatever the program put there, with MODE=ORACLE and ANSI.
    let shown = "MOVE 7 TO SQLERRD(1) SQLERRD(2) SQLERRD(4) SQLERRD(6) SQLERRD(5). SQL{SELECT NAME INTO :NAME FROM CUST}.
        MOVE 6 TO I. DISPLAY SQLERRD(1) SQLERRD(2) SQLERRD(4) SQLERRD(I) SQLERRD(3).";
    for oracle in [Some(OracleOptions::default()), ansi()] {
        let (out, result, _) = with_unspecified("USQ057=unguaranteed", || outcome_with(&toml, &source(shown), oracle.clone()));
        assert_eq!((out.as_str(), result), ("+0000000000+0000000000+0000000000+0000000000+0000000001\n", Ok(0)));
    }
    // A SCROLL cursor whose FETCH has its own answer: 0 in SQLERRD(2), not the refusal of Db2.
    let scroll = format!("{toml}{}", answer("FETCH LAST C1 ...", "rows = [['B']]"));
    let fetched = source(
        "SQL{DECLARE C1 SCROLL CURSOR FOR SELECT NAME FROM CUST}. SQL{OPEN C1}. MOVE 7 TO SQLERRD(2).
        SQL{FETCH LAST C1 INTO :NAME}. DISPLAY NAME SQLERRD(2).",
    );
    let (out, result, _) = with_unspecified("USQ057=unguaranteed", || outcome_for(&scroll.replace("SELECT NAME ...", "SELECT NAME FROM CUST"), &fetched, true));
    assert_eq!((out.as_str(), result), ("B    +0000000000\n", Ok(0)));
    let errors = lowered_with(&fetched, Some(OracleOptions::default())).map(|_| ()).unwrap_err();
    assert!(errors.iter().any(|e| e.contains("looks at SQLERRD(2)") && !e.contains("Db2")), "{errors:?}");
    // The same FETCH LAST and FETCH NEXT beyond the end taken from the rows of the OPEN, without an answer of their own
    // (Programmer's Guide 23, 5.6.1.3): 0 as well, not USQ029 of Db2.
    let from_rows = source(
        "SQL{DECLARE C1 SCROLL CURSOR FOR SELECT NAME FROM CUST}. SQL{OPEN C1}. MOVE 7 TO SQLERRD(2).
        SQL{FETCH LAST C1 INTO :NAME}. DISPLAY NAME SQLERRD(2). MOVE 7 TO SQLERRD(2). SQL{FETCH ABSOLUTE 1 C1 INTO :NAME}. DISPLAY NAME SQLERRD(2).",
    );
    let (out, result, _) = with_unspecified("USQ057=unguaranteed", || outcome_for(&answer("SELECT NAME FROM CUST", "rows = [['A'], ['B']]"), &from_rows, true));
    assert_eq!((out.as_str(), result), ("B    +0000000000\nA    +0000000000\n", Ok(0)));
    // The warning of the point goes with the program, which `run` prints (apps/cobaltite-cli/src/run.rs).
    let programs = with_unspecified("USQ057=unguaranteed", || lowered_with(&from_rows, Some(OracleOptions::default()))).unwrap();
    let notices: Vec<&str> = programs[0].unspecified_notices.iter().filter(|n| n.code == "USQ057").map(|n| n.text.as_str()).collect();
    assert!(notices.len() == 1 && notices[0].contains("zero is used, which no manual guarantees") && notices[0].contains("8.3.4.5"), "{notices:?}");
    // After a statement of which only part of the text is known, they have 0 too, while SQLCODE is not known.
    let partly = "IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 SQLCA. 05 SQLCODE PIC S9(9) COMP-5.
        05 SQLERRM. 49 SQLERRML PIC S9(4) COMP-5. 49 SQLERRMC PIC X(70). 05 SQLERRD OCCURS 6 TIMES PIC S9(9) COMP-5.
        05 SQLWARN. 10 SQLWARN0 PIC X. 05 SQLEXT. 10 SQLSTATE PIC X(5).\n01 Q PIC X(60).
LINKAGE SECTION.\n01 W PIC X(10).\nPROCEDURE DIVISION USING W.
MOVE 7 TO SQLERRD(2). MOVE 'DELETE FROM T WHERE ' TO Q. MOVE W TO Q(21:10). EXEC SQL EXECUTE IMMEDIATE :Q END-EXEC. DISPLAY SQLERRD(2).\n";
    let (out, result, _) = with_unspecified("USQ057=unguaranteed", || outcome_with("other-sql = { sqlcode = 0 }", partly, Some(OracleOptions::default())));
    assert_eq!((out.as_str(), result), ("+0000000000\n", Ok(0)));
}

/// SQLERRD(5) of Pro*COBOL, the offset of a parse error: "If Oracle finds an error, an offset is stored in the SQLCA
/// variable SQLERRD(5)", and "If your SQL statement does not cause a parse error, Oracle sets SQLERRD(5) to zero"
/// (Pro*COBOL Programmer's Guide 19, 8.3.3.4 "Parse Error Offset", p. 8-7 and 8-8). With answers: 0 after a statement
/// which Oracle parses and which ends well, whatever the program put there; `parse-offset` of an answer after an error,
/// which the description needs where the program looks at SQLERRD(5), and which contradicts a statement without an error.
/// After a statement which the guide does not say Oracle parses ("Statements parsed by Pro*COBOL, such as CONNECT, FETCH,
/// and COMMIT", 10.2, 8-20) the point USQ076, refused by default and at `measured`, 0 at `unguaranteed`; a program which
/// only gives SQLERRD(5) a value does not meet it. The same with MODE=ANSI.
#[test]
fn sqlerrd5_parse_error_offset_8_3_3_4_usq076() {
    let ansi = || Some(OracleOptions::of(&[&["MODE=ANSI".to_string(), "DECLARE_SECTION=NO".to_string()][..]]).unwrap());
    let get = "MOVE 7 TO SQLERRD(5). SQL{SELECT NAME INTO :NAME FROM CUST}. DISPLAY SQLCODE SQLERRD(5).";
    for oracle in [Some(OracleOptions::default()), ansi()] {
        // 0 after a statement without a parse error.
        let (out, result, _) = outcome_with(&answer("SELECT NAME ...", "rows = [['A']]"), &source(get), oracle.clone());
        assert_eq!((out.as_str(), result), ("+0000000000+0000000000\n", Ok(0)));
        // The offset of the answer after an error: ORA-00942 at the tenth character.
        let (out, result, _) = outcome_with(&answer("SELECT NAME ...", "sqlcode = -942\nparse-offset = 9"), &source(get), oracle.clone());
        assert_eq!((out.as_str(), result), ("-0000000942+0000000009\n", Ok(0)));
        // An error without it, where the program looks at SQLERRD(5).
        let (_, result, _) = outcome_with(&answer("SELECT NAME ...", "sqlcode = -942"), &source(get), oracle.clone());
        let e = result.unwrap_err();
        assert!(e.contains("the description of the input needs `parse-offset` for SELECT NAME INTO :NAME FROM CUST") && e.contains("8.3.3.4, p. 8-7"), "{e}");
        // A parse error offset after a statement which ended well is no answer.
        let (_, result, _) = outcome_with(&answer("SELECT NAME ...", "rows = [['A']]\nparse-offset = 3"), &source(get), oracle.clone());
        let e = result.unwrap_err();
        assert!(e.contains("the answer gives parse-offset 3, but the statement ends without an error, after which SQLERRD(5) is 0"), "{e}");
    }
    // Without a look at SQLERRD(5) an error needs no `parse-offset`.
    let (out, result, _) = outcome_for(&answer("SELECT NAME ...", "sqlcode = -942"), &source("MOVE 7 TO SQLERRD(5). SQL{SELECT NAME INTO :NAME FROM CUST}. DISPLAY SQLCODE."), true);
    assert_eq!((out.as_str(), result), ("-0000000942\n", Ok(0)));
    // Statements which Oracle may not parse: USQ076.
    let fetch = format!("other-sql = {{ sqlcode = 0 }}\n{}", answer("OPEN C1", "rows = [['A']]"));
    for (statement, which) in [("SQL{FETCH C1 INTO :NAME}.", "FETCH C1 INTO :NAME"), ("SQL{CLOSE C1}.", "CLOSE C1"), ("SQL{COMMIT}.", "COMMIT")] {
        let program = source(&format!("SQL{{DECLARE C1 CURSOR FOR SELECT NAME FROM CUST}}. SQL{{OPEN C1}}. MOVE 7 TO SQLERRD(5). {statement} DISPLAY SQLERRD(5)."));
        for level in [None, Some("measured")] {
            let run = || outcome_for(&fetch, &program, true);
            let (_, result, _) = match level {
                Some(level) => with_unspecified(level, run),
                None => run(),
            };
            let e = result.unwrap_err();
            let place = format!("not supported: the program looks at SQLERRD(5) after {which}, of which the guide does not say whether Oracle parses it");
            assert!(e.contains(&place) && e.contains("10.2, 8-20") && e.contains(&unspecified_text("USQ076", level)), "{statement} {level:?}: {e}");
        }
        let (out, result, _) = with_unspecified("USQ076=unguaranteed", || outcome_for(&fetch, &program, true));
        assert_eq!((out.as_str(), result), ("+0000000000\n", Ok(0)), "{statement}");
    }
    // Refused, SQLERRD(5) is not known after the statement: the program goes on, and ends where it looks at it.
    let program = source("SQL{COMMIT}. DISPLAY 'AFTER'. DISPLAY SQLERRD(5). DISPLAY 'NOT REACHED'.");
    let (out, result, _) = outcome_for(&fetch, &program, true);
    let e = result.unwrap_err();
    assert_eq!(out, "AFTER\n", "{e}");
    assert!(e.contains("not supported: the program looks at SQLERRD(5) after COMMIT") && e.contains(&unspecified_text("USQ076", None)), "{e}");
    // OPEN is parsed: 0. Only giving SQLERRD(5) a value is no look at it: FETCH leaves it as it is.
    let program = source("SQL{DECLARE C1 CURSOR FOR SELECT NAME FROM CUST}. MOVE 7 TO SQLERRD(5). SQL{OPEN C1}. DISPLAY SQLERRD(5).");
    let (out, result, _) = outcome_for(&fetch, &program, true);
    assert_eq!((out.as_str(), result), ("+0000000000\n", Ok(0)));
    let program = source("SQL{DECLARE C1 CURSOR FOR SELECT NAME FROM CUST}. SQL{OPEN C1}. MOVE 7 TO SQLERRD(5). SQL{FETCH C1 INTO :NAME}. DISPLAY NAME.");
    let (out, result, _) = outcome_for(&fetch, &program, true);
    assert_eq!((out.as_str(), result), ("A    \n", Ok(0)));
}

/// SQLERRD(5) not known after a statement (USQ076, Pro*COBOL Programmer's Guide 19, 8.3.3.4, p. 8-7), looked at through the
/// SQLCA as a whole: MOVE SQLCA, then the copy.
#[test]
fn sqlerrd5_through_the_sqlca_8_3_3_4_usq076() {
    let fetch = "other-sql = { sqlcode = 0 }\n";
    // Also through the SQLCA as a whole, without the name SQLERRD: MOVE SQLCA and a look at the copy end the program
    // (the interpreter moves what is not known on and ends at the DISPLAY of the copy).
    let program = source("SQL{COMMIT}. DISPLAY 'BEFORE'. MOVE SQLCA TO SAVE-SQLCA. DISPLAY SAVE-SQLCA.")
        .replace("PROCEDURE DIVISION.", "01 SAVE-SQLCA PIC X(136).\nPROCEDURE DIVISION.");
    for level in [None, Some("measured")] {
        let run = || outcome_for(fetch, &program, true);
        let (out, result, _) = match level {
            Some(level) => with_unspecified(level, run),
            None => run(),
        };
        let e = result.unwrap_err();
        assert_eq!(out, "BEFORE\n", "{level:?}: {e}");
        assert!(e.contains("not supported: the program looks at SQLERRD(5) after COMMIT") && e.contains(&unspecified_text("USQ076", level)), "{level:?}: {e}");
    }
    let (_, result, _) = with_unspecified("USQ076=unguaranteed", || outcome_for(fetch, &program, true));
    assert_eq!(result, Ok(0));
}

/// A program of Pro*COBOL with the file OUTF, whose record OUTR has 10 bytes, and `procedure`.
fn program_with_a_file(folder: &Path, procedure: &str) -> String {
    let procedure = procedure.replace("SQL{", "EXEC SQL ").replace('}', " END-EXEC");
    format!(
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n\
         SELECT OUTF ASSIGN TO '{}/f' FILE STATUS OUTS.\nDATA DIVISION.\nFILE SECTION.\nFD OUTF.\n01 OUTR PIC X(10).\n\
         WORKING-STORAGE SECTION.\n{SQLCA}\n{DATA}\n01 OUTS PIC XX.\nPROCEDURE DIVISION.\n{procedure}\nSTOP RUN.\n",
        folder.display()
    )
}

/// A statement for a file uses only the storage of its file (`cobaltite_ir::unknown::places`): after a statement which
/// leaves SQLERRD(5) not known (USQ076, Pro*COBOL Programmer's Guide 19, 8.3.3.4, p. 8-7; 10.2, 8-20) or SQLERRD(3)
/// (USQ035, Pro*COBOL Programmer's Guide 23, 7-6, 8-9), OPEN, WRITE and CLOSE of a file go on, and the program ends only
/// where it looks at what is not known: also where a statement for a file reads it, as WRITE ... ADVANCING SQLERRD(5)
/// LINES, at the default level and `measured`.
#[test]
fn file_statements_after_sqlerrd5_not_known_8_3_3_4_usq076() {
    let folder = std::env::temp_dir().join(format!("cobaltite-sql-{}-file-after-unknown", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let toml = format!("other-files = 'environment'\nother-sql = {{ sqlcode = 0 }}\n{}", answer("SELECT NAME ...", "rows = [['A']]"));
    // CONNECT, then OPEN of a file, a SELECT, and only then a look at SQLERRD(5), which the SELECT set.
    let program = program_with_a_file(
        &folder,
        "SQL{CONNECT :NAME IDENTIFIED BY :Q}. OPEN OUTPUT OUTF. MOVE 'X' TO OUTR. WRITE OUTR. CLOSE OUTF. DISPLAY OUTS.
         SQL{SELECT NAME INTO :NAME FROM CUST}. DISPLAY SQLERRD(5).",
    );
    let (out, result, _) = outcome_for(&toml, &program, true);
    assert_eq!((out.as_str(), result), ("00\n+0000000000\n", Ok(0)));
    // Without the SELECT the look at SQLERRD(5) after the file statements ends the program there.
    let program = program_with_a_file(&folder, "SQL{CONNECT :NAME IDENTIFIED BY :Q}. OPEN OUTPUT OUTF. CLOSE OUTF. DISPLAY OUTS. DISPLAY SQLERRD(5).");
    // A statement for a file which reads SQLERRD(5) ends the program there.
    let advancing = program_with_a_file(
        &folder,
        "SQL{CONNECT :NAME IDENTIFIED BY :Q}. OPEN OUTPUT OUTF. DISPLAY OUTS. MOVE 'X' TO OUTR.
         WRITE OUTR AFTER ADVANCING SQLERRD(5) LINES. DISPLAY 'NOT REACHED'.",
    );
    for level in [None, Some("measured")] {
        for program in [&program, &advancing] {
            let run = || outcome_for(&toml, program, true);
            let (out, result, _) = match level {
                Some(level) => with_unspecified(level, run),
                None => run(),
            };
            let e = result.unwrap_err();
            assert_eq!(out, "00\n", "{level:?}: {e}");
            assert!(e.contains("not supported: the program looks at SQLERRD(5) after CONNECT") && e.contains(&unspecified_text("USQ076", level)), "{level:?}: {e}");
        }
    }
    // SQLERRD(3) after SQL-02112 of SELECT INTO host tables (USQ035): the same.
    let too_many = format!("other-files = 'environment'\n{}", answer("SELECT A ...", "sqlcode = -2112\nsqlstate = \"21000\""));
    let program = program_with_a_file(&folder, "SQL{SELECT A INTO :TAB FROM T}. OPEN OUTPUT OUTF. CLOSE OUTF. DISPLAY OUTS. DISPLAY SQLERRD(3).");
    let (out, result, _) = outcome_for(&too_many, &program, true);
    let e = result.unwrap_err();
    assert_eq!(out, "00\n", "{e}");
    assert!(e.contains("SQLERRD(3) after SQL-02112 of SELECT INTO host tables") && e.contains(&unspecified_text("USQ035", None)), "{e}");
    std::fs::remove_dir_all(&folder).unwrap();
}

/// Each statement for a file goes on while the parameter W, which the description of the input does not have, is not
/// known, as none of them reads it (`cobaltite_ir::unknown::places`): WRITE, READ and REWRITE of a sequential file; WRITE,
/// READ by the RELATIVE KEY, START, READ NEXT and DELETE of a relative one; the same and REWRITE of an indexed one; WRITE
/// and READ with RECORD VARYING DEPENDING ON; SORT with USING and GIVING, and with RELEASE and RETURN, which puts a record
/// which is known into an area whose bytes were not; and a line of a report. WRITE, REWRITE and RELEASE ... FROM put
/// what is known into a record which had bytes of W, before they write it, in `run` and in Java.
#[test]
fn file_statements_go_on_while_a_parameter_is_not_known() {
    let folder = std::env::temp_dir().join(format!("cobaltite-sql-{}-files-not-known", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let f = folder.display();
    let source = format!(
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n\
         SELECT SQF ASSIGN TO '{f}/s' FILE STATUS SS.\nSELECT SQG ASSIGN TO '{f}/g' FILE STATUS GS.\n\
         SELECT RF ASSIGN TO '{f}/r' ORGANIZATION RELATIVE ACCESS DYNAMIC RELATIVE KEY RK FILE STATUS RS.\n\
         SELECT XF ASSIGN TO '{f}/x' ORGANIZATION INDEXED ACCESS DYNAMIC RECORD KEY XK FILE STATUS XS.\n\
         SELECT VF ASSIGN TO '{f}/v' FILE STATUS VS.\nSELECT SF ASSIGN TO '{f}/w'.\nSELECT PF ASSIGN TO '{f}/p'.\n\
         DATA DIVISION.\nFILE SECTION.\nFD SQF.\n01 SQR PIC XX.\nFD SQG.\n01 GR PIC XX.\nFD RF.\n01 RR PIC XX.\n\
         FD XF.\n01 XR. 05 XK PIC XX. 05 XV PIC XX.\nFD VF RECORD VARYING FROM 1 TO 6 DEPENDING ON VL.\n01 VR PIC X(6).\n\
         SD SF.\n01 SR. 05 SK PIC XX.\nFD PF REPORT IS RP.\nWORKING-STORAGE SECTION.\n\
         01 SS PIC XX. 01 GS PIC XX. 01 RS PIC XX. 01 XS PIC XX. 01 VS PIC XX.\n\
         01 RK PIC 9(4). 01 VL PIC 9. 01 KN PIC XX VALUE 'EF'. 01 K PIC XX VALUE 'LN'.\n\
         LINKAGE SECTION.\n01 W PIC X(10).\nREPORT SECTION.\nRD RP.\n01 D TYPE DE LINE PLUS 1.\n03 COLUMN 1 PIC XX SOURCE K.\n\
         PROCEDURE DIVISION USING W.\nM.\n\
         OPEN OUTPUT SQF. MOVE 'CD' TO SQR. WRITE SQR. MOVE W TO SQR. WRITE SQR FROM KN. CLOSE SQF.\n\
         OPEN I-O SQF. READ SQF. MOVE W TO SQR. REWRITE SQR FROM 'ab'. CLOSE SQF. DISPLAY SS.\n\
         OPEN OUTPUT RF. MOVE 1 TO RK. MOVE 'R1' TO RR. WRITE RR. MOVE 2 TO RK. MOVE 'R2' TO RR. WRITE RR. CLOSE RF.\n\
         OPEN I-O RF. MOVE 2 TO RK. READ RF. DISPLAY RR. MOVE 1 TO RK. START RF KEY = RK. READ RF NEXT. DISPLAY RR RK.\n\
         DELETE RF. DISPLAY RS. CLOSE RF.\n\
         OPEN OUTPUT XF. MOVE 'K1V1' TO XR. WRITE XR. MOVE 'K2V2' TO XR. WRITE XR. CLOSE XF.\n\
         OPEN I-O XF. MOVE 'K2' TO XK. READ XF. DISPLAY XR. MOVE 'K1' TO XK. START XF KEY = XK. READ XF NEXT.\n\
         MOVE 'v1' TO XV. REWRITE XR. DELETE XF. DISPLAY XR XS. CLOSE XF.\n\
         OPEN OUTPUT VF. MOVE 3 TO VL. MOVE 'abc' TO VR. WRITE VR. CLOSE VF.\n\
         OPEN INPUT VF. MOVE 0 TO VL. READ VF. DISPLAY VL VR(1:3). CLOSE VF.\n\
         SORT SF ON ASCENDING KEY SK USING SQF GIVING SQG. OPEN INPUT SQG. READ SQG. DISPLAY GR. CLOSE SQG.\n\
         SORT SF ON DESCENDING KEY SK INPUT PROCEDURE IP OUTPUT PROCEDURE OP.\n\
         OPEN OUTPUT PF. INITIATE RP. GENERATE D. TERMINATE RP. CLOSE PF. DISPLAY 'END'. STOP RUN.\n\
         IP. MOVE 'A1' TO SK. RELEASE SR. MOVE W TO SR. RELEASE SR FROM KN.\n\
         OP. MOVE W TO SR. RETURN SF AT END DISPLAY 'NONE' END-RETURN. DISPLAY SR. RETURN SF AT END DISPLAY 'NONE' END-RETURN. DISPLAY SR.\n"
    );
    let (out, result, _) = outcome("other-files = 'environment'", &source);
    assert_eq!((out.as_str(), result), ("00\nR2\nR10001\n00\nK2V2\nK1v100\n3abc\nEF\nEF\nA1\nEND\n", Ok(0)));
    // The parameter itself is still not known.
    let (_, result, _) = outcome("other-files = 'environment'", &source.replace("DISPLAY 'END'.", "DISPLAY W."));
    assert_eq!(result.unwrap_err(), "W is used, but what is in it is not known, as it comes from the parameter W, which the description of the input does not have");
    std::fs::remove_dir_all(&folder).unwrap();
}

/// A statement for a file which reads storage that is not known ends the program there: after CONNECT, which leaves
/// SQLERRD(5) not known (USQ076, Pro*COBOL Programmer's Guide 19, 8.3.3.4, p. 8-7; 10.2, 8-20), its bytes as the RELATIVE
/// KEY of WRITE with random access, as the item of RECORD VARYING DEPENDING ON of WRITE, and, with the rules of Micro
/// Focus, as the item of ASSIGN TO DYNAMIC of OPEN (HRLHLHPDF209), at the default level and `measured`.
#[test]
fn file_statements_reading_sqlerrd5_not_known_end_there_8_3_3_4_usq076() {
    let folder = std::env::temp_dir().join(format!("cobaltite-sql-{}-file-reads-unknown", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let f = folder.display();
    let program = |select: &str, fd: &str, procedure: &str| {
        format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n{select}\n\
             DATA DIVISION.\nFILE SECTION.\n{fd}\nWORKING-STORAGE SECTION.\n{SQLCA}\n\
             01 SQLCA-N REDEFINES SQLCA. 05 FILLER PIC X(92). 05 ERRD5 PIC 9(9) COMP-5.\n\
             01 SQLCA-X REDEFINES SQLCA. 05 FILLER PIC X(92). 05 ERRD5-X PIC X(4).\n{DATA}\n01 FS PIC XX.\n\
             PROCEDURE DIVISION.\nEXEC SQL CONNECT :NAME IDENTIFIED BY :Q END-EXEC. DISPLAY 'BEFORE'.\n{procedure}\nDISPLAY 'NOT REACHED'.\n"
        )
    };
    let cases = [
        (
            false,
            program(
                &format!("SELECT RF ASSIGN TO '{f}/r' ORGANIZATION RELATIVE ACCESS RANDOM RELATIVE KEY ERRD5 FILE STATUS FS."),
                "FD RF.\n01 RR PIC XX.",
                "OPEN OUTPUT RF. DISPLAY FS. MOVE 'R1' TO RR. WRITE RR.",
            ),
            "BEFORE\n00\n",
            "ERRD5 ",
        ),
        (
            false,
            program(
                &format!("SELECT VF ASSIGN TO '{f}/v' FILE STATUS FS."),
                "FD VF RECORD VARYING FROM 1 TO 6 DEPENDING ON ERRD5.\n01 VR PIC X(6).",
                "OPEN OUTPUT VF. DISPLAY FS. MOVE 'abc' TO VR. WRITE VR.",
            ),
            "BEFORE\n00\n",
            "ERRD5 ",
        ),
        (true, program("SELECT DF ASSIGN TO DYNAMIC ERRD5-X FILE STATUS FS.", "FD DF.\n01 DR PIC XX.", "OPEN OUTPUT DF."), "BEFORE\n", "ERRD5-X "),
    ];
    let toml = "other-files = 'environment'\nother-sql = { sqlcode = 0 }";
    for (mf, source, shown, item) in &cases {
        for level in [None, Some("measured")] {
            let run = || {
                MICRO_FOCUS.with(|m| m.set(*mf));
                let out = outcome_for(toml, source, true);
                MICRO_FOCUS.with(|m| m.set(false));
                out
            };
            let (out, result, _) = match level {
                Some(level) => with_unspecified(level, run),
                None => run(),
            };
            let e = result.unwrap_err();
            assert_eq!(out, *shown, "{item} {level:?}: {e}");
            assert!(e.starts_with(item), "{item} {level:?}: {e}");
            assert!(e.contains("not supported: the program looks at SQLERRD(5) after CONNECT") && e.contains(&unspecified_text("USQ076", level)), "{item} {level:?}: {e}");
        }
    }
    std::fs::remove_dir_all(&folder).unwrap();
}

/// A binary item of more than 8 bytes is no host variable of Pro*COBOL: INTEGER "is a signed, 2-byte, 4-byte, or 8-byte binary
/// number" (Programmer's Guide 10.2, 4-5). Micro Focus has them with 19 to 38 digits, X(9) to X(16) and BINARY (n).
#[test]
fn binary_items_of_more_than_8_bytes_refused_4_5() {
    for (picture, bytes) in [("S9(19) COMP", 9), ("S9(38) COMP-5", 16), ("X(9) COMP-X", 9), ("S9(4) COMP-5(16)", 16)] {
        for sql in ["SELECT A INTO :N FROM T", "INSERT INTO T VALUES (:N)"] {
            let source = format!(
                "IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{SQLCA}\n01 N PIC {picture}.\n\
                 PROCEDURE DIVISION.\nDISPLAY 'BEFORE'. EXEC SQL {sql} END-EXEC. STOP RUN.\n"
            );
            let errors = with_micro_focus_lowered(&source);
            assert!(errors.iter().any(|e| e.contains(&format!("a binary item of {bytes} bytes, as the INTEGER datatype")) && e.contains("4-5")), "{picture}: {errors:?}");
        }
    }
}

/// As [`binary_items_of_more_than_8_bytes_refused_4_5`], in a group which is named as the host variable, and with EXEC SQL VAR:
/// INTEGER and UNSIGNED ("a binary number of 2 or 4 bytes", Programmer's Guide to the Oracle Precompilers 1.8, chapter 3) are
/// refused, and RAW, which takes the bytes as they are, is not.
#[test]
fn binary_items_of_more_than_8_bytes_in_groups_and_with_var_4_5() {
    let source = |data: &str, into: &str| {
        format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{SQLCA}\n{data}\n\
             PROCEDURE DIVISION.\nDISPLAY 'BEFORE'. EXEC SQL SELECT {into} FROM T END-EXEC. STOP RUN.\n"
        )
    };
    let n = "01 N PIC S9(38) COMP-5.";
    for (data, into, why) in [
        ("01 G. 05 K PIC S9(4) COMP-5. 05 N PIC S9(19) COMP-5.".to_string(), "A, B INTO :G", "a binary item of 9 bytes, as the INTEGER datatype"),
        (format!("{n} EXEC SQL VAR N IS INTEGER END-EXEC."), "A INTO :N", "a binary item of 16 bytes, as the INTEGER datatype"),
        (format!("{n} EXEC SQL VAR N IS UNSIGNED END-EXEC."), "A INTO :N", "a binary item of 16 bytes, as VAR gives it UNSIGNED"),
    ] {
        let errors = with_micro_focus_lowered(&source(&data, into));
        assert!(errors.iter().any(|e| e.contains(why)), "{data}: {errors:?}");
    }
    MICRO_FOCUS.with(|m| m.set(true));
    let raw = lowered_with(&source(&format!("{n} EXEC SQL VAR N IS RAW(16) END-EXEC."), "A INTO :N"), Some(OracleOptions::default())).map(|_| ());
    MICRO_FOCUS.with(|m| m.set(false));
    assert_eq!(raw, Ok(()));
}

/// A binary item of more than 8 bytes is no host variable of OpenESQL either: BIGINT, its largest integer, "is an 8-byte integer
/// SQL data type", with PIC S9(18) COMP-5, PIC X(8) COMP-5 or PIC X(8) COMP-X (BKDBDBDTYPS008 of Enterprise Developer 7.0 and 8.0,
/// the same in 2.2 Update 2 to 11.0). Those of 8 bytes are taken.
#[test]
fn binary_items_of_more_than_8_bytes_refused_by_open_esql_bkdbdbdtyps008() {
    let lowered = |data: &str, sql: &str| {
        let source = format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{OPEN_ESQL_SQLCA}\n{data}\n\
             PROCEDURE DIVISION.\nDISPLAY 'BEFORE'. EXEC SQL {sql} END-EXEC. STOP RUN.\n"
        );
        MICRO_FOCUS.with(|m| m.set(true));
        let out = open_esql(|| lowered_with(&source, None).map(|_| ()));
        MICRO_FOCUS.with(|m| m.set(false));
        out
    };
    for (picture, bytes) in [("S9(19) COMP", 9), ("S9(38) COMP-5", 16), ("X(9) COMP-X", 9), ("X(16) COMP-5", 16)] {
        for sql in ["SELECT A INTO :N FROM T", "INSERT INTO T VALUES (:N)"] {
            let errors = lowered(&format!("01 N PIC {picture}."), sql).unwrap_err();
            assert!(errors.iter().any(|e| e.contains(&format!("a binary item of {bytes} bytes, as the largest integer of OpenESQL, BIGINT, has 8 bytes (BKDBDBDTYPS008"))), "{picture}: {errors:?}");
        }
    }
    let errors = lowered("01 G. 05 K PIC S9(4) COMP-5. 05 N PIC X(9) COMP-X.", "SELECT A, B INTO :G FROM T").unwrap_err();
    assert!(errors.iter().any(|e| e.contains("a binary item of 9 bytes, as the largest integer of OpenESQL")), "{errors:?}");
    for picture in ["S9(18) COMP-5", "X(8) COMP-5", "X(8) COMP-X"] {
        assert_eq!(lowered(&format!("01 N PIC {picture}."), "SELECT A INTO :N FROM T"), Ok(()), "{picture}");
    }
}

/// The errors of lowering `source` as Pro*COBOL with the rules of Micro Focus.
fn with_micro_focus_lowered(source: &str) -> Vec<String> {
    MICRO_FOCUS.with(|m| m.set(true));
    let errors = lowered_with(source, Some(OracleOptions::default())).map(|_| ()).unwrap_err();
    MICRO_FOCUS.with(|m| m.set(false));
    errors
}

/// Oracle dynamic SQL Method 4: a buffer of FLOAT (4) is COMP-1 or COMP-2 of the program (Table
/// 11-2 on 11-12), "the length of COMP-1 numbers on your system" (10.2, 11-14): hexadecimal with
/// the rules of IBM, binary with those of Micro Focus.
#[test]
fn oracle_method_4_float() {
    let expected = "   -0.75\n          3\n[XYZ       ]\n          4\n";
    let (out, result, _) = outcome_with(METHOD_4_BUFFERS, &method_4_buffers("COMP", "COMP", true), Some(OracleOptions::default()));
    assert_eq!((out.as_str(), result), (expected, Ok(0)));
    let (out, result, _) = with_micro_focus(&|| outcome_with(METHOD_4_BUFFERS, &method_4_buffers("COMP-5", "COMP-5", true), Some(OracleOptions::default())));
    assert_eq!((out.as_str(), result), (expected, Ok(0)));
}

/// Pro*COBOL: host variables of COMP-1 and COMP-2 are FLOAT (Table 11-2 on 11-12 of the
/// Programmer's Guide 10.2), the program's own floating point (11-14). With the rules of IBM that
/// is hexadecimal, and the number sent has 18 digits, also from COMP-1 (a MOVE to fixed point takes
/// only 9 from COMP-1, 18 from COMP-2); with those of Micro Focus it is binary, and the number sent
/// is what DISPLAY shows of it. 0.1 is not exact in either, so the digits tell which one was read.
/// A binary one which holds no number (an infinity) is refused.
#[test]
fn comp_1_and_comp_2_host_variables() {
    let source = format!(
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{SQLCA}\n\
         01 F1 COMP-1. 01 F2 COMP-2. 01 F2-X REDEFINES F2 PIC X(8). 01 F3 COMP-2.\nPROCEDURE DIVISION.\n\
         EXEC SQL SELECT A, B, C INTO :F1, :F2, :F3 FROM T END-EXEC.\n\
         EXEC SQL UPDATE T SET A = :F1, B = :F2, C = :F3 END-EXEC.\nDISPLAY SQLCODE.\n"
    );
    let toml = "other-sql = { sqlcode = 0 }\n[[sql]]\nstatement = 'SELECT A, B, C INTO ... FROM T'\nrows = [[0.1, 0.1, -2.5]]\n";
    let sent = |f1: &str, f2: &str| vec![(":F1".to_string(), Some(f1.to_string())), (":F2".to_string(), Some(f2.to_string())), (":F3".to_string(), Some("-2.5".to_string()))];
    // IBM: X'4019999A' and X'401999999999999A', the nearest to 0.1 with 6 and 14 hexadecimal digits.
    let (out, result, d) = outcome_with(toml, &source, Some(OracleOptions::default()));
    assert_eq!((out.as_str(), result), ("+0000000000\n", Ok(0)));
    assert_eq!(d.statements()[1].values, sent("0.10000002384185791", "0.100000000000000006"));
    // Micro Focus: float and double, shown with 8 and 16 digits.
    let (out, result, d) = with_micro_focus(&|| outcome_with(toml, &source, Some(OracleOptions::default())));
    assert_eq!((out.as_str(), result), ("+0000000000\n", Ok(0)));
    assert_eq!(d.statements()[1].values, sent("0.1", "0.09999999999999999"));
    // X'000000000000F07F' is an infinity as a double, lowest byte first.
    let infinite = source.replace("EXEC SQL UPDATE", "MOVE X'000000000000F07F' TO F2-X.\nEXEC SQL UPDATE");
    let (out, result, _) = with_micro_focus(&|| outcome_with(toml, &infinite, Some(OracleOptions::default())));
    assert_eq!(result, Err("this is not a valid number".to_string()), "{out}");
}

/// SQLADR, SQLPRC, SQLPR2 and SQLNUL of Pro*COBOL (G 11-10, 11-14, 11-15): precision and scale
/// in the low and next-higher bytes of the length, the high bit of the datatype code and the NULL
/// status, and the exceptions of SQLPR2.
#[test]
fn oracle_sqlda_routines() {
    let data = "01 LEN PIC S9(9) COMP. 01 PRECISION PIC S9(9) COMP. 01 SCALE PIC S9(9) COMP.
        01 TYP PIC S9(4) COMP-5. 01 NULL-STATUS PIC S9(9) COMP.
        01 BUF. 05 BUF-B PIC X(8). 01 ADDR PIC S9(9) COMP.";
    let program = |procedure: &str| {
        let procedure = procedure.replace("SQL{", "EXEC SQL ").replace('}', " END-EXEC");
        format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{SQLCA}\n{data}\nPROCEDURE DIVISION.\n{procedure}\n")
    };
    let procedure = r#"
MOVE 1794 TO LEN.
CALL "SQLPRC" USING LEN PRECISION SCALE.
DISPLAY PRECISION SCALE.
MOVE 1533 TO LEN.
CALL "SQLPRC" USING LEN PRECISION SCALE.
DISPLAY PRECISION SCALE.
MOVE 32385 TO LEN.
CALL "SQLPRC" USING LEN PRECISION SCALE.
DISPLAY PRECISION SCALE.
CALL "SQLPR2" USING LEN PRECISION SCALE.
DISPLAY PRECISION SCALE.
MOVE -32766 TO TYP.
CALL "SQLNUL" USING TYP TYP NULL-STATUS.
DISPLAY TYP NULL-STATUS.
MOVE 2 TO TYP.
CALL "SQLNUL" USING TYP TYP NULL-STATUS.
DISPLAY TYP NULL-STATUS.
CALL "SQLADR" USING BUF ADDR.
IF ADDR = 0 DISPLAY "NO ADDRESS" ELSE DISPLAY "ADDRESS".
"#;
    let (out, result, _) = outcome_with("", &program(procedure), Some(OracleOptions::default()));
    assert_eq!(result, Ok(0), "{out}");
    // 1794 = 7 * 256 + 2: precision 7, scale 2. 1533 = 5 * 256 + 253: precision 5, scale -3.
    // 32385 = 126 * 256 + 129: FLOAT or DOUBLE PRECISION (Table 11-4 on 11-15): SQLPRC gives zero,
    // SQLPR2 gives 126 and -127. -32766 has the high bit set: VARCHAR2 (1) which allows NULL.
    let expected = "+000000007+000000002\n\
        +000000005-000000003\n\
        +000000000+000000000\n\
        +000000126-000000127\n\
        +00002+000000001\n\
        +00002+000000000\n\
        ADDRESS\n";
    assert_eq!(out, expected);
}

/// Pro*COBOL: EXEC SQL VAR equivalences a host variable to an external datatype, which changes
/// how it is converted (G 4-34 to 4-38, E-66), and ARRAYLEN gives the dimension of a host table
/// (G 6-12, 6-13).
#[test]
fn var_and_arraylen_of_pro_cobol() {
    let program = |declarations: &str, procedure: &str| {
        let procedure = procedure.replace("SQL{", "EXEC SQL ").replace('}', " END-EXEC");
        format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{SQLCA}\n{declarations}\nPROCEDURE DIVISION.\n{procedure}\n")
    };
    let run = |toml: &str, declarations: &str, procedure: &str| {
        let (out, result, _) = outcome_for(toml, &program(declarations, procedure), true);
        (out, result)
    };
    // CHARF keeps trailing blanks on input, VARCHAR2 strips them (G 4-23).
    let decl = "01 VC PIC X(5) VALUE \"AB   \".
        EXEC SQL VAR VC IS CHARF END-EXEC.
        01 VV PIC X(5) VALUE \"AB   \".
        EXEC SQL VAR VV IS VARCHAR2 END-EXEC.";
    let toml = "[[sql]]\nstatement = \"UPDATE T SET A = :VC\"\nwith = { VC = \"AB   \" }\nsqlcode = 0\n\
        [[sql]]\nstatement = \"UPDATE T SET A = :VV\"\nwith = { VV = \"AB\" }\nsqlcode = 0\n";
    assert_eq!(run(toml, decl, "SQL{UPDATE T SET A = :VC}. SQL{UPDATE T SET A = :VV}. DISPLAY SQLCODE."), ("+0000000000\n".to_string(), Ok(0)));
    // RAW sends the bytes as they are, not as the number which they hold (G 4-6).
    let decl = "01 RN PIC S9(4) COMP VALUE 8257. EXEC SQL VAR RN IS RAW(2) END-EXEC.";
    let toml = "[[sql]]\nstatement = \"UPDATE T SET A = :RN\"\nwith = { RN = \" A\" }\nsqlcode = 0\n";
    assert_eq!(run(toml, decl, "SQL{UPDATE T SET A = :RN}. DISPLAY SQLCODE."), ("+0000000000\n".to_string(), Ok(0)));
    // STRING writes a LOW-VALUE after the text, which input stops at (G 4-7).
    let decl = "01 VS PIC X(6). EXEC SQL VAR VS IS STRING(6) END-EXEC.";
    let toml = "[[sql]]\nstatement = \"SELECT X INTO :VS FROM T\"\nrows = [[\"ABC\"]]\n\
        [[sql]]\nstatement = \"UPDATE T SET A = :VS\"\nwith = { VS = \"ABC\" }\nsqlcode = 0\n";
    assert_eq!(run(toml, decl, "SQL{SELECT X INTO :VS FROM T}. SQL{UPDATE T SET A = :VS}. DISPLAY SQLCODE."), ("+0000000000\n".to_string(), Ok(0)));
    // RAW with bytes from the description.
    let decl = "01 VB PIC X(4). EXEC SQL VAR VB IS RAW(4) END-EXEC.";
    let toml = "[[sql]]\nstatement = \"SELECT X INTO :VB FROM T\"\nrows = [[{ hex = \"41424344\" }]]\n\
        [[sql]]\nstatement = \"UPDATE T SET A = :VB\"\nwith = { VB = \"ABCD\" }\nsqlcode = 0\n";
    assert_eq!(run(toml, decl, "SQL{SELECT X INTO :VB FROM T}. SQL{UPDATE T SET A = :VB}. DISPLAY SQLCODE."), ("+0000000000\n".to_string(), Ok(0)));
    // The scale of DISPLAY rounds the value to it (G 4-34).
    let decl = "01 SAL PIC S9(6)V99 DISPLAY SIGN LEADING SEPARATE. EXEC SQL VAR SAL IS DISPLAY(8,2) END-EXEC.";
    let toml = "[[sql]]\nstatement = \"SELECT X INTO :SAL FROM T\"\nrows = [[3.456]]\n";
    let procedure = "SQL{SELECT X INTO :SAL FROM T}. IF SAL = 3.46 DISPLAY 'ROUND' END-IF. DISPLAY SQLCODE.";
    assert_eq!(run(toml, decl, procedure), ("ROUND\n+0000000000\n".to_string(), Ok(0)));
    // VARNUM and NUMBER are in the internal format of Oracle, with a length byte for VARNUM
    // (Table 4-13 on 4-38; 8.0.5, 4-13, 4-19), DATE in 7 bytes (Table 4-3 on 4-4).
    let decl = "01 VN PIC X(22). EXEC SQL VAR VN IS VARNUM END-EXEC.
        01 NB PIC X(21) VALUE ALL 'Z'. EXEC SQL VAR NB IS NUMBER END-EXEC.
        01 DT PIC X(7). EXEC SQL VAR DT IS DATE END-EXEC.";
    let toml = "[[sql]]\nstatement = \"SELECT A, B, C INTO :VN, :NB, :DT FROM T\"\nrows = [[-2767, 1234567, '1994-10-17 13:23:12']]\n\
        [[sql]]\nstatement = \"UPDATE T SET A = :VN, C = :DT\"\nwith = { VN = -2767, DT = '1994-10-17 13:23:12' }\nsqlcode = 0\n";
    let procedure = "SQL{SELECT A, B, C INTO :VN, :NB, :DT FROM T}.
        IF VN(1:5) = X'043D4A2266' DISPLAY 'VARNUM' END-IF.
        IF NB(1:5) = X'C402182E44' AND NB(6:1) = 'Z' DISPLAY 'NUMBER' END-IF.
        IF DT = X'77C20A110E180D' DISPLAY 'DATE' END-IF.
        SQL{UPDATE T SET A = :VN, C = :DT}. DISPLAY SQLCODE.";
    assert_eq!(run(toml, decl, procedure), ("VARNUM\nNUMBER\nDATE\n+0000000000\n".to_string(), Ok(0)));

    // With ANSI dynamic SQL, TYPE and LENGTH can be those of the external datatype of VAR
    // (Table 11-2 on 11-12), which is RAW here instead of the character string of PIC X.
    let ansi_options = {
        let given = vec!["DYNAMIC=ANSI".to_string()];
        Some(OracleOptions::of(&[&given]).unwrap())
    };
    let decl = "01 V-RAW PIC X(4) VALUE \"ABCD\". EXEC SQL VAR V-RAW IS RAW(4) END-EXEC.
        01 TYP PIC S9(9) COMP VALUE 23. 01 LEN PIC S9(9) COMP VALUE 4.";
    let procedure = "SQL{ALLOCATE DESCRIPTOR 'in'}. SQL{PREPARE s FROM 'INSERT INTO T VALUES (?)'}.
        SQL{SET DESCRIPTOR 'in' COUNT = 1}.
        SQL{SET DESCRIPTOR 'in' VALUE 1 TYPE = :TYP, LENGTH = :LEN, DATA = :V-RAW}.
        SQL{EXECUTE s USING DESCRIPTOR 'in'}. DISPLAY SQLCODE.";
    // RAW goes to the database as the hexadecimal characters of its bytes.
    let toml = "other-sql = { sqlcode = 0 }\n[[sql]]\nstatement = \"INSERT INTO T VALUES (?)\"\nwith = { '?1' = '41424344' }\nsqlcode = 0\n";
    let (out, result, _) = outcome_with(toml, &program(decl, procedure), ansi_options);
    assert_eq!((out.as_str(), result), ("+0000000000\n", Ok(0)));

    // LONG VARCHAR: a group whose first item is the length and the second the text (G 4-35).
    let decl = "01 VL. 05 VL-LEN PIC S9(9) COMP. 05 VL-TXT PIC X(5).
        EXEC SQL VAR VL IS LONG VARCHAR(5) END-EXEC.";
    let toml = "[[sql]]\nstatement = \"SELECT X INTO :VL FROM T\"\nrows = [[\"AB\"]]\n\
        [[sql]]\nstatement = \"UPDATE T SET A = :VL\"\nwith = { VL = \"AB\" }\nsqlcode = 0\n";
    let procedure = "SQL{SELECT X INTO :VL FROM T}. IF VL-LEN = 2 DISPLAY 'LEN2' END-IF. SQL{UPDATE T SET A = :VL}. DISPLAY SQLCODE.";
    assert_eq!(run(toml, decl, procedure), ("LEN2\n+0000000000\n".to_string(), Ok(0)));

    // ARRAYLEN: only the dimension which the host variable holds of the table is used (G 6-12).
    let decl = "01 DIM PIC S9(9) COMP. 01 TBL PIC X(2) OCCURS 5.
        EXEC SQL ARRAYLEN TBL (DIM) END-EXEC.";
    let toml = "[[sql]]\nstatement = \"INSERT INTO T1 (A) VALUES (:TBL)\"\nwith = { 'TBL(1)' = 'AA', 'TBL(2)' = 'BB' }\nsqlcode = 0\n";
    let procedure = "MOVE 2 TO DIM. MOVE 'AA' TO TBL(1). MOVE 'BB' TO TBL(2). MOVE 'CC' TO TBL(3). MOVE 'DD' TO TBL(4). MOVE 'EE' TO TBL(5).
        SQL{INSERT INTO T1 (A) VALUES (:TBL)}. DISPLAY SQLCODE SQLERRD(3).";
    assert_eq!(run(toml, decl, procedure), ("+0000000000+0000000002\n".to_string(), Ok(0)));
    // And as many elements go to a block of PL/SQL (G 6-12).
    let toml = "[[sql]]\nstatement = \"EXECUTE BEGIN :DIM := median(:TBL, :DIM); END;\"\nwith = { 'TBL(1)' = 'AA', 'TBL(2)' = 'BB', DIM = 2 }\nsqlcode = 0\n";
    let procedure = "MOVE 2 TO DIM. MOVE 'AA' TO TBL(1). MOVE 'BB' TO TBL(2). MOVE 'CC' TO TBL(3).
        SQL{EXECUTE BEGIN :DIM := median(:TBL, :DIM); END;}. DISPLAY SQLCODE.";
    let (out, result, d) = outcome_for(toml, &program(decl, procedure), true);
    assert_eq!((out.as_str(), result), ("+0000000000\n", Ok(0)));
    let names: Vec<_> = d.statements()[0].values.iter().map(|(n, _)| n.as_str()).collect();
    assert_eq!(names, [":DIM", ":TBL(1)", ":TBL(2)"]);

    // What the manual does not allow is refused.
    let refused = |declarations: &str, expected: &str| {
        let errors = lowered_for(&program(declarations, "DISPLAY 'X'."), true).map(|p| p[0].to_string()).unwrap_err();
        assert!(errors.iter().any(|e| e.contains(expected)), "{errors:?}");
    };
    refused("01 DIM2 PIC S9(4) COMP. 01 TBL PIC X OCCURS 2. EXEC SQL ARRAYLEN TBL (DIM2) END-EXEC.", "as the dimension of ARRAYLEN has to be a 4-byte integer host variable");
    refused("01 DIM PIC S9(9) COMP. 01 ONE PIC X. EXEC SQL ARRAYLEN ONE (DIM) END-EXEC.", "as ARRAYLEN is for a host table");
    // With ARRAYLEN ... EXECUTE for one host table of EXECUTE ... USING, each one needs it (G 6-13).
    let tables = "01 DIM PIC S9(9) COMP VALUE 3. 01 II PIC S9(9) COMP. 01 INTTAB PIC S9(9) COMP OCCURS 3. 01 INTTAB2 PIC S9(9) COMP OCCURS 3.
        EXEC SQL ARRAYLEN INTTAB (DIM) EXECUTE END-EXEC.";
    let execute = |using: &str| lowered_for(&program(tables, &format!("SQL{{EXECUTE S1 USING {using}}}.")), true).map(|_| ()).map_err(|e| e.join("\n"));
    assert_eq!(execute(":INTTAB, :II, :INTTAB"), Ok(()));
    let error = execute(":INTTAB, :INTTAB2, :INTTAB").unwrap_err();
    assert!(error.contains("INTTAB2 is a host table without ARRAYLEN ... EXECUTE"), "{error}");
    // Without it the block is executed once for each element (6-13), and a scalar beside the
    // tables, which "simple host variables are treated as host tables of dimension one" (7-10)
    // would make one time, is refused.
    assert_eq!(execute(":INTTAB2, :INTTAB2"), Ok(()));
    let error = execute(":INTTAB2, :II").unwrap_err();
    assert!(error.contains("as only some of its host variables are tables"), "{error}");
    refused("01 TINY PIC X(2). EXEC SQL VAR TINY IS VARCHAR(2) END-EXEC.", "as VARCHAR needs at least 3");
    let errors = lowered_for(&program("01 TINY PIC X(2). EXEC SQL VAR TINY IS VARCHAR(2) END-EXEC.", "DISPLAY 'X'."), false).map(|p| p[0].to_string()).unwrap_err();
    assert!(errors.iter().any(|e| e.contains("as VAR is of Pro*COBOL")), "{errors:?}");
    // With DECLARE_SECTION=YES the VAR itself has to be in a Declare Section (G 4-34).
    let decl = "EXEC SQL BEGIN DECLARE SECTION END-EXEC.
        01 W PIC X(5).
        EXEC SQL END DECLARE SECTION END-EXEC.
        EXEC SQL VAR W IS CHARF END-EXEC.";
    let options = {
        let given = vec!["DECLARE_SECTION=YES".to_string()];
        Some(OracleOptions::of(&[&given]).unwrap())
    };
    let errors = lowered_with(&program(decl, "DISPLAY 'X'."), options).map(|p| p[0].to_string()).unwrap_err();
    assert!(errors.iter().any(|e| e.contains("EXEC SQL VAR has to be in a Declare Section")), "{errors:?}");
}

/// Pro*COBOL: a group of two items at level 49 is a VARCHAR only with VARCHAR=YES, as the
/// default is VARCHAR=NO and it is then two host variables (G 4-21, 14-31); and indicators
/// which are groups, or fewer than the items, or one elementary table for a table of groups
/// (G 4-20, 7-15).
#[test]
fn groups_and_indicators_of_pro_cobol() {
    let program = |declarations: &str, procedure: &str| {
        let procedure = procedure.replace("SQL{", "EXEC SQL ").replace('}', " END-EXEC");
        format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{SQLCA}\n{declarations}\nPROCEDURE DIVISION.\n{procedure}\n")
    };
    let options = |given: &[&str]| {
        let given: Vec<String> = given.iter().map(|s| s.to_string()).collect();
        Some(OracleOptions::of(&[&given]).unwrap())
    };
    let run = |toml: &str, declarations: &str, procedure: &str| {
        let (out, result, _) = outcome_for(toml, &program(declarations, procedure), true);
        (out, result)
    };
    let decl = "01 V. 49 V-LEN PIC S9(4) COMP. 49 V-TEXT PIC X(5).";
    // With the default VARCHAR=NO, :V is two host variables.
    let toml = "[[sql]]\nstatement = \"SELECT A, B INTO :V FROM T\"\nrows = [[2, \"ab\"]]\n";
    let procedure = "SQL{SELECT A, B INTO :V FROM T}. DISPLAY V-LEN V-TEXT SQLCODE.";
    assert_eq!(run(toml, decl, procedure), ("+0002ab   +0000000000\n".to_string(), Ok(0)));
    // With VARCHAR=YES it is a VARCHAR.
    let toml = "[[sql]]\nstatement = \"SELECT A INTO :V FROM T\"\nrows = [[\"ab\"]]\n";
    let procedure = "SQL{SELECT A INTO :V FROM T}. DISPLAY V-LEN '[' V-TEXT ']' SQLCODE.";
    let (out, result, _) = outcome_with(toml, &program(decl, procedure), options(&["VARCHAR=YES"]));
    assert_eq!((out.as_str(), result), ("+0002[ab   ]+0000000000\n", Ok(0)));
    // A VARCHAR of PIC N or PIC G is refused (G 4-21).
    let decl_n = "01 V. 49 V-LEN PIC S9(4) COMP. 49 V-TEXT PIC N(5).";
    let errors = lowered_with(&program(decl_n, "SQL{SELECT A INTO :V FROM T}."), options(&["VARCHAR=YES"])).map(|p| p[0].to_string()).unwrap_err();
    assert!(errors.iter().any(|e| e.contains("as a VARCHAR of PIC N or PIC G")), "{errors:?}");
    let decl_g = "01 V. 49 V-LEN PIC S9(4) COMP. 49 V-TEXT PIC G(5).";
    let errors = lowered_with(&program(decl_g, "SQL{SELECT A INTO :V FROM T}."), options(&["VARCHAR=YES"])).map(|p| p[0].to_string()).unwrap_err();
    assert!(errors.iter().any(|e| e.contains("as a VARCHAR of PIC N or PIC G")), "{errors:?}");

    // An indicator group for a group, and fewer indicators than items (G 4-20).
    let decl = "01 DEP. 05 DH PIC X(2). 05 DM PIC X(2).
        01 DEP-IND. 05 DH-IND PIC S9(4) COMP. 05 DM-IND PIC S9(4) COMP.
        01 G3. 05 G3A PIC X(2). 05 G3B PIC X(2). 05 G3C PIC X(2).
        01 G3-IND. 05 G3IA PIC S9(4) COMP. 05 G3IB PIC S9(4) COMP.";
    let toml = "[[sql]]\nstatement = \"SELECT A, B INTO :DEP:DEP-IND FROM T\"\nrows = [[\"AB\", { null = true }]]\n\
        [[sql]]\nstatement = \"SELECT A, B, C INTO :G3:G3-IND FROM T\"\nrows = [[\"a1\", { null = true }, \"c3\"]]\n";
    let procedure = "MOVE SPACES TO DM G3B.
        SQL{SELECT A, B INTO :DEP:DEP-IND FROM T}. DISPLAY '[' DH ']' '[' DM ']' DH-IND DM-IND.
        SQL{SELECT A, B, C INTO :G3:G3-IND FROM T}. DISPLAY '[' G3A ']' '[' G3B ']' '[' G3C ']' G3IA G3IB.";
    assert_eq!(run(toml, decl, procedure), ("[AB][  ]+0000-0001\n[a1][  ][c3]+0000-0001\n".to_string(), Ok(0)));

    // One elementary indicator table for a table of groups (G 7-15).
    let decl = "01 EG OCCURS 2 TIMES. 05 EGA PIC X(2). 05 EGB PIC X(2).
        01 EG-IND PIC S9(4) COMP OCCURS 2 TIMES.";
    let toml = "[[sql]]\nstatement = \"SELECT A, B INTO :EG:EG-IND FROM T\"\nrows = [[\"x1\", \"y1\"], [\"x2\", \"y2\"]]\n";
    let procedure = "SQL{SELECT A, B INTO :EG:EG-IND FROM T}. DISPLAY EGA(1) EGB(1) EG-IND(1) EGA(2) EGB(2) EG-IND(2) SQLCODE.";
    assert_eq!(run(toml, decl, procedure), ("x1y1+0000x2y2+0000+0000000000\n".to_string(), Ok(0)));

    // An indicator group table with fewer indicators than the group items.
    let decl = "01 GT OCCURS 2 TIMES. 05 GA PIC X(2). 05 GB PIC X(2). 05 GC PIC X(2).
        01 GIT OCCURS 2 TIMES. 10 GIT-A PIC S9(4) COMP. 10 GIT-B PIC S9(4) COMP.";
    let toml = "[[sql]]\nstatement = \"SELECT A, B, C INTO :GT:GIT FROM T\"\nrows = [[\"a1\", { null = true }, \"c1\"], [\"a2\", \"b2\", \"c2\"]]\n";
    let procedure = "MOVE SPACES TO GB(1).
        SQL{SELECT A, B, C INTO :GT:GIT FROM T}. DISPLAY GA(1) GB(1) GC(1) GIT-A(1) GIT-B(1) GA(2) GB(2) GC(2) GIT-A(2) GIT-B(2) SQLCODE.";
    assert_eq!(run(toml, decl, procedure), ("a1  c1+0000-0001a2b2c2+0000+0000+0000000000\n".to_string(), Ok(0)));
}

/// Pro*COBOL: a WHENEVER holds to the end of the source file, also for the SQL statements of the
/// program units after it (G 8-15, E-69). The action is put at the statement, so its paragraph is
/// one of the program with the statement.
#[test]
fn whenever_across_programs() {
    let text = "IDENTIFICATION DIVISION. PROGRAM-ID. M. DATA DIVISION. WORKING-STORAGE SECTION.
        01 SQLCA GLOBAL. 05 SQLCODE PIC S9(9) COMP.
        PROCEDURE DIVISION.
        SQL{WHENEVER SQLERROR GOTO ERR}.
        CALL 'I'. DISPLAY 'BACK'. STOP RUN.
        ERR. DISPLAY 'ERR-M'. STOP RUN.
        IDENTIFICATION DIVISION. PROGRAM-ID. I. PROCEDURE DIVISION.
        SQL{DELETE FROM T1}. DISPLAY 'I GOES ON'.
        GOBACK.
        ERR. DISPLAY 'ERR-I'. GOBACK.
        END PROGRAM I. END PROGRAM M.";
    let text = text.replace("SQL{", "EXEC SQL ").replace('}', " END-EXEC");
    let toml = answer("DELETE FROM T1", "sqlcode = -1");
    let (out, result, _) = outcome_for(&toml, &text, true);
    assert_eq!((out.as_str(), result), ("ERR-I\nBACK\n", Ok(0)));

    // Another WHENEVER for the same outcome replaces it, also across the program units.
    let reset = "IDENTIFICATION DIVISION. PROGRAM-ID. M. DATA DIVISION. WORKING-STORAGE SECTION.
        01 SQLCA GLOBAL. 05 SQLCODE PIC S9(9) COMP.
        PROCEDURE DIVISION.
        EXEC SQL WHENEVER SQLERROR GOTO ERR END-EXEC.
        CALL 'I'. DISPLAY 'BACK'. STOP RUN.
        ERR. DISPLAY 'ERR-M'. STOP RUN.
        IDENTIFICATION DIVISION. PROGRAM-ID. I. PROCEDURE DIVISION.
        EXEC SQL WHENEVER SQLERROR CONTINUE END-EXEC.
        EXEC SQL DELETE FROM T1 END-EXEC. DISPLAY 'I GOES ON'.
        GOBACK.
        ERR. DISPLAY 'ERR-I'. GOBACK.
        END PROGRAM I. END PROGRAM M.";
    let (out, result, _) = outcome_for(&toml, reset, true);
    assert_eq!((out.as_str(), result), ("I GOES ON\nBACK\n", Ok(0)));
}

/// The options DBMS (14-13, 7-4), SELECT_ERROR (14-27), PICX (14-25, 4-23, 4-37), ASSUME_SQLCODE (14-9,
/// Table 8-6 on 8-29) and COMMON_PARSER (11.2, 14-13, 14-33) of Pro*COBOL.
#[test]
fn more_precompiler_options() {
    let options = |given: &[&str]| {
        let given: Vec<String> = given.iter().map(|s| s.to_string()).collect();
        Some(OracleOptions::of(&[&given]).unwrap())
    };
    let run = |given: &[&str], toml: &str, procedure: &str| {
        let (out, result, _) = outcome_with(toml, &source(procedure), options(given));
        (out, result)
    };
    let ok = |out: &str| (out.to_string(), Ok(0));

    // DBMS=V7 or V8: a truncation without an indicator is no error (7-4); with NATIVE and MODE=ORACLE
    // the manual does not agree with itself. A host table without an indicator table is refused.
    let long = answer("SELECT NAME ...", "rows = [['ABCDEFG']]");
    let get = "SQL{SELECT NAME INTO :NAME FROM CUST}. DISPLAY NAME SQLWARN0.";
    assert_eq!(run(&["DBMS=V7"], &long, get), ok("ABCDEW\n"));
    assert_eq!(run(&["DBMS=V8"], &long, get), ok("ABCDEW\n"));
    assert!(run(&[], &long, get).1.unwrap_err().contains("page 4-20"));
    let table = answer("SELECT A ...", "rows = [['ABCD']]\nsqlcode = 100");
    let text = run(&["DBMS=V7"], &table, "SQL{SELECT A INTO :NAMES FROM T}.").1.unwrap_err();
    assert!(text.contains("ORA-01406"), "{text}");

    // SELECT_ERROR=NO: more rows than a SELECT ... INTO holds are no error; with ORDER BY these are the
    // first ones, without it which ones is not known (14-27).
    let two = answer("SELECT NAME ...", "rows = [['A'], ['B']]");
    let ordered = "SQL{SELECT NAME INTO :NAME FROM CUST ORDER BY NAME}. DISPLAY NAME SQLERRD(3).";
    assert_eq!(run(&["SELECT_ERROR=NO"], &two, ordered), ok("A    +0000000001\n"));
    let text = run(&["SELECT_ERROR=NO"], &two, "SQL{SELECT NAME INTO :NAME FROM CUST}.").1.unwrap_err();
    assert!(text.contains("without ORDER BY a random row is selected"), "{text}");
    let text = run(&[], &two, ordered).1.unwrap_err();
    assert!(text.contains("has 2 rows, but this statement gets one"), "{text}");
    let three = answer("SELECT A ...", "rows = [['a'], ['b'], ['c']]");
    let tab = "SQL{SELECT A INTO :TAB FROM T ORDER BY A}. DISPLAY T(1) T(2).";
    assert_eq!(run(&["SELECT_ERROR=NO"], &three, tab), ok("ab\n"));
    // SQL-02112 of SELECT INTO host tables: SQLERRD(3) is "undefined" after an error, but has the rows
    // before the row of an error "during a table operation", and the manuals do not tell whether this is
    // one (Pro*COBOL Programmer's Guide 23, 7-6, 8-9; Precompilers 1.8, chapter 8): looking at it ends the run.
    let too_many = answer("SELECT A ...", "sqlcode = -2112\nsqlstate = \"21000\"");
    assert_eq!(run(&[], &too_many, "SQL{SELECT A INTO :TAB FROM T}."), ok(""));
    let text = run(&[], &too_many, "SQL{SELECT A INTO :TAB FROM T}. DISPLAY SQLERRD(3).").1.unwrap_err();
    assert!(text.contains("SQLERRD(3) after SQL-02112 of SELECT INTO host tables"), "{text}");
    assert!(text.contains(&unspecified_text("USQ035", None)), "{text}");
    // Without tables it is the SQLERRD(3) of the statement before, as after other errors.
    let one = answer("SELECT NAME ...", "sqlcode = -2112\nsqlstate = \"21000\"");
    assert_eq!(run(&[], &one, "SQL{SELECT NAME INTO :NAME FROM CUST}. DISPLAY SQLERRD(3)."), ok("+0000000000\n"));

    // PICX=VARCHAR2: VAR ... IS CHAR is VARCHAR2, which strips trailing blanks (4-37, 4-23).
    let with_var = |given: &[&str]| {
        let text = source("SQL{UPDATE T SET A = :VC}.").replace("01 C PIC", "01 VC PIC X(5) VALUE \"AB   \".\nEXEC SQL VAR VC IS CHAR END-EXEC.\n01 C PIC");
        let (_, result, d) = outcome_with(&answer("UPDATE T SET A = :VC", "sqlcode = 0"), &text, options(given));
        assert_eq!(result, Ok(0));
        d.statements()[0].values[0].1.clone()
    };
    assert_eq!(with_var(&[]), Some("AB   ".to_string()));
    assert_eq!(with_var(&["PICX=VARCHAR2"]), Some("AB".to_string()));

    // ASSUME_SQLCODE=YES with MODE=ANSI: SQLCODE outside the Declare Section is a status variable as
    // well (Table 8-6), and it has to be declared.
    let ansi = |_: &[&str], data: &str, procedure: &str| {
        let procedure = procedure.replace("SQL{", "EXEC SQL ").replace('}', " END-EXEC");
        let text = format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{data}\nPROCEDURE DIVISION.\n{procedure}\n");
        ((), text)
    };
    let section = |inside: &str, outside: &str| format!("EXEC SQL BEGIN DECLARE SECTION END-EXEC.\n{inside}\nEXEC SQL END DECLARE SECTION END-EXEC.\n{outside}");
    let (code, state, hosts) = ("01 SQLCODE PIC S9(9) COMP.", "01 SQLSTATE PIC X(5).", "01 NAME PIC X(5).");
    let get = "SQL{SELECT NAME INTO :NAME FROM CUST}. DISPLAY SQLCODE SQLSTATE.";
    let data = section(&format!("{state} {hosts}"), code);
    let (_, text) = ansi(&["MODE=ANSI", "ASSUME_SQLCODE=YES"], &data, get);
    let (out, result, _) = outcome_with(&answer("SELECT NAME ...", "rows = []"), &text, options(&["MODE=ANSI", "ASSUME_SQLCODE=YES"]));
    assert_eq!((out.as_str(), result), ("+00000010002000\n", Ok(0)));
    let (_, text) = ansi(&["MODE=ANSI"], &section(&format!("{state} {hosts}"), ""), "SQL{SELECT NAME INTO :NAME FROM CUST}. DISPLAY SQLSTATE.");
    let errors = lowered_with(&text, options(&["MODE=ANSI", "ASSUME_SQLCODE=YES"])).unwrap_err().join("\n");
    assert!(errors.contains("which has to be declared when ASSUME_SQLCODE=YES"), "{errors}");
    let errors = lowered_with(&text, options(&["MODE=ANSI", "ASSUME_SQLCODE=YES", "DECLARE_SECTION=NO"])).unwrap_err().join("\n");
    assert!(errors.contains("ASSUME_SQLCODE=YES with DECLARE_SECTION=NO"), "{errors}");

    // COMMON_PARSER=YES: no host variable without its colon (11.2, 14-33).
    let errors = lowered_with(&source("SQL{SELECT NAME INTO NAME FROM CUST}."), options(&["COMMON_PARSER=YES"])).unwrap_err().join("\n");
    assert!(errors.contains("with COMMON_PARSER=YES Pro*COBOL does not support variables without a colon"), "{errors}");
}

/// Pro*COBOL: the flags SQLWARN2 to SQLWARN4 which an answer sets, and SQLWARN0 with them; WHENEVER
/// SQLWARNING when SQLWARN0 is set, also with SQLCODE 0 (G 8-8, 8-9, 8-11); a text cut for PIC N,
/// in characters (4-30); and a number too large for its host variable (4-31, Table 8-4 on 8-24).
#[test]
fn warnings_of_pro_cobol() {
    let program = |data: &str, procedure: &str| {
        let procedure = procedure.replace("SQL{", "EXEC SQL ").replace('}', " END-EXEC");
        format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n\
             01 SQLCA. 05 SQLCODE PIC S9(9) COMP. 05 SQLERRD PIC S9(9) COMP OCCURS 6. 05 SQLWARN. 10 SQLWARN0 PIC X.
             10 SQLWARN1 PIC X. 10 SQLWARN2 PIC X. 10 SQLWARN3 PIC X. 10 SQLWARN4 PIC X. 10 SQLWARN5 PIC X. 10 SQLWARN6 PIC X.
             10 SQLWARN7 PIC X.\n{data}\nPROCEDURE DIVISION.\n{procedure}\n"
        )
    };
    let run = |toml: &str, data: &str, procedure: &str| {
        let (out, result, _) = outcome_for(toml, &program(data, procedure), true);
        (out, result)
    };
    let data = "01 NAME PIC X(5). 01 I PIC S9(4) COMP. 01 N PIC S9(4) COMP.";
    let show = "DISPLAY '[' SQLWARN ']'.";
    let warned = answer("SELECT NAME ...", "rows = [['A']]\nsqlwarn = [2, 4]");
    let get = format!("SQL{{SELECT NAME INTO :NAME FROM CUST}}. {show}");
    assert_eq!(run(&warned, data, &get), ("[W W W   ]\n".to_string(), Ok(0)));
    let plain = answer("SELECT NAME ...", "rows = [['A']]");
    assert_eq!(run(&plain, data, &get), ("[        ]\n".to_string(), Ok(0)));
    // WHENEVER SQLWARNING: with a flag, or with a text cut, though SQLCODE is 0.
    let whenever = "SQL{WHENEVER SQLWARNING GOTO WARNED}. SQL{SELECT NAME INTO :NAME:I FROM CUST}. DISPLAY 'NO'. STOP RUN. WARNED. DISPLAY 'WARNED ' SQLCODE.";
    assert_eq!(run(&warned, data, whenever), ("WARNED +000000000\n".to_string(), Ok(0)));
    let long = answer("SELECT NAME ...", "rows = [['ABCDEFG']]");
    assert_eq!(run(&long, data, whenever), ("WARNED +000000000\n".to_string(), Ok(0)));
    assert_eq!(run(&plain, data, whenever), ("NO\n".to_string(), Ok(0)));
    // Only 2, 3 and 4; and only for Pro*COBOL.
    assert!(Description::parse("format = 1\n[[sql]]\nstatement = 'SELECT 1'\nsqlcode = 0\nsqlwarn = [1]\n", "in.toml", Path::new("")).is_err());
    let (_, result, _) = outcome(&warned, &source("SQL{SELECT NAME INTO :NAME FROM CUST}."));
    assert!(result.unwrap_err().contains("is for Pro*COBOL"));

    // PIC N counts in characters, also in the indicator (4-30).
    let national = "01 NN PIC N(3). 01 I PIC S9(4) COMP.";
    let toml = answer("SELECT NAME ...", "rows = [['ABCDE']]");
    assert_eq!(run(&toml, national, "SQL{SELECT NAME INTO :NN:I FROM CUST}. DISPLAY I SQLWARN1."), ("+0005W\n".to_string(), Ok(0)));
    // What PIC N sends are its characters, not its bytes.
    let toml = answer("UPDATE T SET A = :NN", "with = { NN = 'AB' }\nsqlcode = 0");
    assert_eq!(run(&toml, national, "MOVE 'AB' TO NN. SQL{UPDATE T SET A = :NN}. DISPLAY SQLCODE."), ("+000000000\n".to_string(), Ok(0)));

    // A number too large for its host variable is an error of Oracle, which the answer can give.
    let toml = answer("SELECT N ...", "rows = [[123456]]");
    let text = run(&toml, data, "SQL{SELECT N INTO :N FROM T}.").1.unwrap_err();
    assert!(text.contains("ORA-01438 or ORA-01455"), "{text}");
}

/// Pro*COBOL: with NESTED=YES the SQLCA of EXEC SQL INCLUDE is GLOBAL, so a nested program without
/// one of its own has it (G 2-17, 14-23); with MODE=ORACLE the SQLCA has to be in the scope of the
/// statements (2-7, 2-20); EXEC SQL INCLUDE SQLCA.ANX gives one which is EXTERNAL (2-20).
#[test]
fn included_sqlca_of_pro_cobol() {
    let folder = std::env::temp_dir().join(format!("cobaltite-sqlca-test-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join("SQLCA.cpy"), include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/../cobaltite-copybooks/builtin/oracle/SQLCA.cpy"))).unwrap();
    std::fs::write(folder.join("SQLCA.ANX"), include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/../cobaltite-copybooks/builtin/oracle/SQLCA.ANX"))).unwrap();
    let lowered = |source: &str, given: &[&str]| {
        let config = ParserConfig { format: SourceFormat::FREE, preprocessing: true, copybook_paths: vec![folder.clone()], ..Default::default() };
        let results = CobolParser::new(config).unwrap().parse_string(source);
        assert!(results.valid, "{:?}\n{source}", results.errors);
        let given: Vec<String> = given.iter().map(|s| s.to_string()).collect();
        let oracle = OracleOptions::of(&[&given]).unwrap();
        let mut rules = (*cobaltite_semantics::Rules::of(Default::default())).clone();
        rules.run.shown = Some(cobaltite_rules::Shown::Readable);
        let options = cobaltite_semantics::Options { rules: rules.into(), pro_cobol: true, oracle, ..Default::default() };
        let model = cobaltite_semantics::analyze(&results.tree.unwrap(), options);
        cobaltite_ir::lower(&model, cobaltite_ir::Options { utf8: true, coverage: false }).map(|_| model).map_err(|e| e.into_iter().map(|e| e.text).collect::<Vec<_>>())
    };
    let text = |include: &str| {
        format!(
            "IDENTIFICATION DIVISION. PROGRAM-ID. M. DATA DIVISION. WORKING-STORAGE SECTION.
            EXEC SQL INCLUDE {include} END-EXEC.
            PROCEDURE DIVISION. CALL 'N'. DISPLAY SQLCODE. STOP RUN.
            IDENTIFICATION DIVISION. PROGRAM-ID. N. PROCEDURE DIVISION.
            EXEC SQL DELETE FROM T1 END-EXEC. GOBACK.
            END PROGRAM N. END PROGRAM M."
        )
    };
    let model = lowered(&text("SQLCA"), &[]).unwrap();
    let (out, result, _) = ran(&[model], true, Some(&description(&answer("DELETE FROM T1", "sqlcode = -1"))));
    assert_eq!((out.as_str(), result), ("-000000001\n", Ok(0)));
    let errors = lowered(&text("SQLCA"), &["NESTED=NO"]).unwrap_err().join("\n");
    assert!(errors.contains("without the SQLCA in their scope"), "{errors}");
    // An SQLCODE of its own is not the SQLCA.
    let own = text("SQLCA").replace("EXEC SQL INCLUDE SQLCA END-EXEC.", "01 SQLCODE PIC S9(9) COMP GLOBAL.");
    let errors = lowered(&own, &[]).unwrap_err().join("\n");
    assert!(errors.contains("an SQLCODE of its own is not one"), "{errors}");
    let programs = cobaltite_ir::lower(&lowered(&text("SQLCA.ANX"), &[]).unwrap(), cobaltite_ir::Options { utf8: true, coverage: false }).unwrap();
    assert!(programs[0].externals.iter().any(|e| e.name == "SQLCA"), "{:?}", programs[0].externals);
}

/// ANSI dynamic SQL of Pro*COBOL: TYPE VARCHAR (9), RAW (23) and the like for the DATA of an item of
/// PIC X(n), whose bytes have the format of that type (G 4-6 to 4-8, Table 11-2 on 11-12), as EXEC
/// SQL VAR would give them (4-34).
#[test]
fn ansi_types_of_bytes() {
    let data = "01 SQLCA. 05 SQLCODE PIC S9(9) COMP.
        01 DYN PIC X(40) VALUE \"UPDATE T SET A = :A\".
        01 T9 PIC S9(9) COMP VALUE 9. 01 T23 PIC S9(9) COMP VALUE 23.
        01 VC PIC X(6). 01 VO PIC X(6). 01 RW PIC X(3) VALUE \"AB \".";
    let program = |procedure: &str| {
        let procedure = procedure.replace("SQL{", "EXEC SQL ").replace('}', " END-EXEC");
        format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{data}\nPROCEDURE DIVISION.\n{procedure}\n")
    };
    let options = Some(OracleOptions::of(&[&["DYNAMIC=ANSI".to_string()]]).unwrap());
    let run = |toml: &str, procedure: &str| {
        let (out, result, _) = outcome_with(toml, &program(procedure), options);
        (out, result)
    };
    // VARCHAR: two bytes of length, then the text.
    let set = |ty: &str, host: &str| format!("SQL{{ALLOCATE DESCRIPTOR 'in'}}. SQL{{PREPARE s FROM :DYN}}. SQL{{SET DESCRIPTOR 'in' COUNT = 1}}.
        SQL{{SET DESCRIPTOR 'in' VALUE 1 TYPE = :{ty}, REF DATA = :{host}}}. SQL{{EXECUTE s USING DESCRIPTOR 'in'}}. DISPLAY SQLCODE.");
    // What the EXECUTE sends, as the description records it.
    let sent = |procedure: &str| {
        let (_, result, d) = outcome_with("other-sql = { sqlcode = 0 }", &program(procedure), options);
        assert_eq!(result, Ok(0));
        d.statements().iter().rev().find(|s| s.text.starts_with("EXECUTE")).unwrap().values.clone()
    };
    assert_eq!(sent(&format!("MOVE X\"00024142\" TO VC(1:4). {}", set("T9", "VC"))), [("A".to_string(), Some("AB".to_string()))]);
    // RAW: the bytes as hexadecimal characters, with the blank (20).
    assert_eq!(sent(&set("T23", "RW")), [("A".to_string(), Some("414220".to_string()))]);
    // FETCH into VARCHAR.
    let toml = "other-sql = { sqlcode = 0 }\n[[sql]]\nstatement = 'SELECT X FROM T'\nrows = [['abc']]\n";
    let fetch = "MOVE 'SELECT X FROM T' TO DYN. SQL{ALLOCATE DESCRIPTOR 'out'}. SQL{PREPARE s FROM :DYN}. SQL{DECLARE c CURSOR FOR s}.
        SQL{OPEN c}. SQL{SET DESCRIPTOR 'out' COUNT = 1}. SQL{SET DESCRIPTOR 'out' VALUE 1 TYPE = :T9, REF DATA = :VO}.
        SQL{FETCH c INTO DESCRIPTOR 'out'}. DISPLAY '[' VO(3:3) ']' SQLCODE.";
    assert_eq!(run(toml, fetch), ("[abc]+000000000\n".to_string(), Ok(0)));
    // NUMBER (2) for a PIC X(n): its bytes are the internal format of Oracle (Table 11-2 on 11-12,
    // 4-7), as with EXEC SQL VAR ... IS NUMBER: 7 is C1 08.
    let toml = "other-sql = { sqlcode = 0 }\n[[sql]]\nstatement = 'SELECT X FROM T'\nrows = [[7]]\n";
    let number = "01 T2 PIC S9(9) COMP VALUE 2. 01 NB PIC X(2).";
    let fetch = "MOVE 'SELECT X FROM T' TO DYN. SQL{ALLOCATE DESCRIPTOR 'out'}. SQL{PREPARE s FROM :DYN}. SQL{DECLARE c CURSOR FOR s}.
        SQL{OPEN c}. SQL{SET DESCRIPTOR 'out' COUNT = 1}. SQL{SET DESCRIPTOR 'out' VALUE 1 TYPE = :T2, REF DATA = :NB}.
        SQL{FETCH c INTO DESCRIPTOR 'out'}. IF NB = X\"C108\" DISPLAY 'C108' END-IF.".replace("SQL{", "EXEC SQL ").replace('}', " END-EXEC");
    let program = format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{data}\n{number}\nPROCEDURE DIVISION.\n{fetch}\n");
    let (out, result, _) = outcome_with(toml, &program, options);
    assert_eq!((out.as_str(), result), ("C108\n", Ok(0)));
}

/// ANSI dynamic SQL of Pro*COBOL: the length field of the DATA of a PIC X(n) of TYPE VARCHAR (9), VARRAW (15),
/// LONG VARCHAR (94) and LONG VARRAW (95) is in the order of the bytes of the machine, as SQLLIB reads and writes it:
/// "Oracle libraries expect binary numbers to be stored in Little Endian format (machine format)" (Pro*COBOL
/// Programmer's Guide 19c, F.1.2, GUID-5EBBE48C), as with EXEC SQL VAR
/// (`var_length_fields_in_the_order_of_the_machine_guid_5ebbe48c`). With the rules of IBM the high-order byte
/// first, with those of Micro Focus the lowest first; DATA and REF DATA, sent and fetched, by FETCH and by GET
/// DESCRIPTOR. Without a rule for the byte order only the DATA of those types is refused, when the run gives the TYPE.
#[test]
fn ansi_dynamic_length_fields_in_the_order_of_the_machine_guid_5ebbe48c() {
    let data = "01 SQLCA. 05 SQLCODE PIC S9(9) COMP.
        01 DYN PIC X(40) VALUE \"UPDATE T SET A = :A\".
        01 T9 PIC S9(9) COMP VALUE 9. 01 T15 PIC S9(9) COMP VALUE 15. 01 T94 PIC S9(9) COMP VALUE 94.
        01 T95 PIC S9(9) COMP VALUE 95. 01 T23 PIC S9(9) COMP VALUE 23.
        01 VC PIC X(8). 01 VO PIC X(8). 01 RW PIC X(3) VALUE \"AB \".";
    let program = |procedure: &str| {
        let procedure = procedure.replace("SQL{", "EXEC SQL ").replace('}', " END-EXEC");
        format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{data}\nPROCEDURE DIVISION.\n{procedure}\n")
    };
    let options = || Some(OracleOptions::of(&[&["DYNAMIC=ANSI".to_string()]]).unwrap());
    // What the EXECUTE sends after `bytes` were moved to VC, with TYPE `ty` and DATA (`by` "") or REF DATA.
    // A refusal gives what was displayed and the error.
    let sent = |bytes: &str, ty: &str, by: &str| -> Result<Vec<(String, Option<String>)>, (String, String)> {
        let procedure = format!(
            "MOVE X\"{bytes}\" TO VC(1:{}). SQL{{ALLOCATE DESCRIPTOR 'in'}}. SQL{{PREPARE s FROM :DYN}}. SQL{{SET DESCRIPTOR 'in' COUNT = 1}}.
            SQL{{SET DESCRIPTOR 'in' VALUE 1 TYPE = :{ty}, {by} DATA = :VC}}. SQL{{EXECUTE s USING DESCRIPTOR 'in'}}. DISPLAY SQLCODE.",
            bytes.len() / 2
        );
        let (out, result, d) = outcome_with("other-sql = { sqlcode = 0 }", &program(&procedure), options());
        match result {
            Ok(_) => Ok(d.statements().iter().rev().find(|s| s.text.starts_with("EXECUTE")).unwrap().values.clone()),
            Err(e) => Err((out, e)),
        }
    };
    let value = |v: &str| Ok(vec![("A".to_string(), Some(v.to_string()))]);
    // IBM, big-endian.
    for by in ["", "REF"] {
        assert_eq!(sent("00024142", "T9", by), value("AB"));
        assert_eq!(sent("00024142", "T15", by), value("4142"));
        assert_eq!(sent("000000024142", "T94", by), value("AB"));
        assert_eq!(sent("000000024142", "T95", by), value("4142"));
    }
    // Micro Focus, little-endian: the same values with the lowest byte first.
    let mf = |bytes: &'static str, ty: &'static str, by: &'static str| {
        MICRO_FOCUS.with(|m| m.set(true));
        let out = sent(bytes, ty, by);
        MICRO_FOCUS.with(|m| m.set(false));
        out
    };
    for by in ["", "REF"] {
        assert_eq!(mf("02004142", "T9", by), value("AB"));
        assert_eq!(mf("02004142", "T15", by), value("4142"));
        assert_eq!(mf("020000004142", "T94", by), value("AB"));
        assert_eq!(mf("020000004142", "T95", by), value("4142"));
        // There the high-order byte first is another length: X"0002" is 512, more than VC holds.
        let (out, wrong) = mf("00024142", "T9", by).unwrap_err();
        assert!(out.is_empty() && wrong.contains("512"), "{out}{wrong}");
    }
    // FETCH into the descriptor, by REF DATA and by GET DESCRIPTOR ... = DATA: the length field written in the
    // order of the machine. The cursor is opened twice.
    let toml = "other-sql = { sqlcode = 0 }\n[[sql]]\nstatement = 'SELECT X FROM T'\nrows = [['abc']]\nrepeat = true\n";
    let fetch = |ty: &str, length: &str| {
        let shown = format!("IF VO(1:{n}) = X\"{length}\" DISPLAY 'LENGTH' END-IF. DISPLAY '[' VO({at}:3) ']'.", n = length.len() / 2, at = length.len() / 2 + 1);
        let open = "MOVE 'SELECT X FROM T' TO DYN. SQL{ALLOCATE DESCRIPTOR 'out'}. SQL{PREPARE s FROM :DYN}. SQL{DECLARE c CURSOR FOR s}.
            SQL{OPEN c}. SQL{SET DESCRIPTOR 'out' COUNT = 1}.";
        // REF DATA: FETCH puts the value into VO. DATA: the descriptor keeps it (VC, of length 0, is only what SET
        // takes), and GET DESCRIPTOR puts it into VO.
        format!(
            "{open} SQL{{SET DESCRIPTOR 'out' VALUE 1 TYPE = :{ty}, REF DATA = :VO}}. SQL{{FETCH c INTO DESCRIPTOR 'out'}}. {shown}
            SQL{{CLOSE c}}. MOVE SPACES TO VO. MOVE LOW-VALUES TO VC. SQL{{OPEN c}}. SQL{{SET DESCRIPTOR 'out' VALUE 1 TYPE = :{ty}, DATA = :VC}}.
            SQL{{FETCH c INTO DESCRIPTOR 'out'}}. SQL{{GET DESCRIPTOR 'out' VALUE 1 :VO = DATA}}. {shown}"
        )
    };
    let expected = "LENGTH\n[abc]\nLENGTH\n[abc]\n";
    for (ty, ibm, micro_focus) in [("T9", "0003", "0300"), ("T94", "00000003", "03000000")] {
        let (out, result, _) = outcome_with(toml, &program(&fetch(ty, ibm)), options());
        assert_eq!((out.as_str(), result), (expected, Ok(0)), "{ty}");
        let (out, result, _) = with_micro_focus(&|| outcome_with(toml, &program(&fetch(ty, micro_focus)), options()));
        assert_eq!((out.as_str(), result), (expected, Ok(0)), "{ty}");
    }
    // RAW (23) has no length field: the same with both orders.
    let raw = "SQL{ALLOCATE DESCRIPTOR 'in'}. SQL{PREPARE s FROM :DYN}. SQL{SET DESCRIPTOR 'in' COUNT = 1}.
        SQL{SET DESCRIPTOR 'in' VALUE 1 TYPE = :T23, REF DATA = :RW}. SQL{EXECUTE s USING DESCRIPTOR 'in'}. DISPLAY SQLCODE.";
    let (out, result, _) = with_micro_focus(&|| outcome_with("other-sql = { sqlcode = 0 }", &program(raw), options()));
    assert_eq!((out.as_str(), result), ("+000000000\n", Ok(0)));
    // Without a rule for the byte order nothing is executed: no program is lowered (run.byte-order is not one of the
    // rules a program can do without).
    NO_BYTE_ORDER.with(|n| n.set(true));
    let errors = lowered_with(&program(raw), options()).map(|_| ()).unwrap_err();
    NO_BYTE_ORDER.with(|n| n.set(false));
    assert!(errors.iter().any(|e| e.contains("there is no rule for run.byte-order")), "{errors:?}");
}

/// The points of ANSI dynamic SQL which no manual settles (docs/unspecified-behaviour.md,
/// `unspecified/sql.toml`), refused at their places with the code of the point, in the interpreter
/// and in Java alike. Pro*COBOL Programmer's Guide 10.2: 10-11 (USQ037, VALUE outside 1 to COUNT),
/// 10-12 and 10-19 (USQ038, RETURNED_LENGTH of a fixed-length character type, by GET DESCRIPTOR and
/// by REF RETURNED_LENGTH of a FETCH), Table 10-1 on 10-3 (USQ039, ANSI type codes with no COBOL
/// datatype, for a host variable and for one of EXEC SQL VAR), 10-18 (USQ041, bind variables other
/// than COUNT), 10-15 (USQ043, DESCRIBE INPUT of a statement with RETURNING ... INTO).
#[test]
fn ansi_points_no_manual_settles() {
    let data = "01 SQLCA. 05 SQLCODE PIC S9(9) COMP.
        01 DYN PIC X(60) VALUE \"UPDATE T SET A = :A\".
        01 T2 PIC S9(9) COMP VALUE 2. 01 T96 PIC S9(9) COMP VALUE 96. 01 L6 PIC S9(9) COMP VALUE 6.
        01 VC PIC X(6) VALUE \"ABC\". 01 VS PIC X(6) VALUE \"ABC\". EXEC SQL VAR VS IS STRING(6) END-EXEC.
        01 VO PIC X(6). 01 RL PIC S9(4) COMP.";
    let program = |procedure: &str| {
        let procedure = procedure.replace("SQL{", "EXEC SQL ").replace('}', " END-EXEC");
        format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{data}\nPROCEDURE DIVISION.\n{procedure}\n")
    };
    let refused = |options: &[&str], toml: &str, procedure: &str, place: &str, code: &str| {
        let given: Vec<String> = options.iter().map(|s| s.to_string()).collect();
        let (out, result, _) = outcome_with(toml, &program(procedure), Some(OracleOptions::of(&[&given]).unwrap()));
        let failed = result.expect_err(&out);
        assert!(failed.contains(place) && failed.contains(&unspecified_text(code, None)), "{code}: {failed}");
    };
    let ansi = ["DYNAMIC=ANSI"];
    let other = "other-sql = { sqlcode = 0 }";
    let set = "SQL{ALLOCATE DESCRIPTOR 'in'}. SQL{PREPARE s FROM :DYN}.";
    refused(&ansi, other, &format!("{set} SQL{{SET DESCRIPTOR 'in' COUNT = 1}}. SQL{{SET DESCRIPTOR 'in' VALUE 2 TYPE = :T96}}."), "as the manual does not tell what happens when it is not from 1 to COUNT", "USQ037");
    refused(&ansi, other, &format!("{set} SQL{{SET DESCRIPTOR 'in' COUNT = 2}}. SQL{{EXECUTE s USING DESCRIPTOR 'in'}}."), "has 1 bind variables, but the descriptor", "USQ041");
    let typed = ["DYNAMIC=ANSI", "TYPE_CODE=ANSI"];
    let numeric = "the manual does not say which COBOL datatype the ANSI type 2 of Table 10-1 on page 10-3 is for";
    for host in ["VC", "VS"] {
        let procedure = format!("{set} SQL{{SET DESCRIPTOR 'in' COUNT = 1}}. SQL{{SET DESCRIPTOR 'in' VALUE 1 TYPE = :T2, LENGTH = :L6, REF DATA = :{host}}}. SQL{{EXECUTE s USING DESCRIPTOR 'in'}}.");
        refused(&typed, other, &procedure, numeric, "USQ039");
    }
    let returning = "MOVE 'INSERT INTO T VALUES (:A) RETURNING B INTO :B' TO DYN.";
    refused(&ansi, other, &format!("{returning} {set} SQL{{DESCRIBE INPUT s USING DESCRIPTOR 'in'}}."), "which has RETURNING ... INTO: the manual does not say whether its bind variables are those of the input descriptor", "USQ043");
    // CHARACTER (96) is a fixed-length character type, whose RETURNED_LENGTH is undefined.
    let query = "other-sql = { sqlcode = 0 }\n[[sql]]\nstatement = 'SELECT X FROM T'\nrows = [['abc']]\n";
    let fetch = |more: &str, after: &str| {
        format!("MOVE 'SELECT X FROM T' TO DYN. SQL{{ALLOCATE DESCRIPTOR 'out'}}. SQL{{PREPARE s FROM :DYN}}. SQL{{DECLARE c CURSOR FOR s}}.
        SQL{{OPEN c}}. SQL{{SET DESCRIPTOR 'out' COUNT = 1}}. SQL{{SET DESCRIPTOR 'out' VALUE 1 TYPE = :T96, LENGTH = :L6, REF DATA = :VO{more}}}.
        SQL{{FETCH c INTO DESCRIPTOR 'out'}}. {after}")
    };
    let undefined = "as it is undefined for fixed-length character types, and not told for others";
    refused(&ansi, query, &fetch("", "SQL{GET DESCRIPTOR 'out' VALUE 1 :RL = RETURNED_LENGTH}."), undefined, "USQ038");
    refused(&ansi, query, &fetch(", REF RETURNED_LENGTH = :RL", ""), undefined, "USQ038");
}

/// ANSI descriptor items without DATA of TYPE RAW (23), with the Oracle code and with its negative
/// under TYPE_CODE=ANSI (Pro*COBOL Programmer's Guide 10.2, Table 10-1 on 10-3), keep the bytes of
/// a RAW, as the TYPE is "the external type of your host variable" (10-12) and a RAW takes no
/// conversion (Table 4-9 on 4-31): one of LENGTH 1 keeps the first byte, with the INDICATOR 2 and
/// SQLWARN1 (10-12), and GET DESCRIPTOR DATA gives them to host variables of EXEC SQL VAR ... IS RAW
/// (10-4). What GET gives from a RAW item to another host variable, or from another TYPE to a RAW
/// host variable, the manual does not say: the point USQ071, refused before anything is got, at the
/// default level and at `unguaranteed` (T0525).
#[test]
fn ansi_raw_items_without_data_10_12_4_31() {
    let data = "01 SQLCA. 05 SQLCODE PIC S9(9) COMP. 05 SQLERRD PIC S9(9) COMP OCCURS 6. 05 SQLWARN. 10 SQLWARN0 PIC X.
        10 SQLWARN1 PIC X. 10 SQLWARN2 PIC X. 10 SQLWARN3 PIC X. 10 SQLWARN4 PIC X. 10 SQLWARN5 PIC X. 10 SQLWARN6 PIC X.
        10 SQLWARN7 PIC X.
        01 DYN PIC X(40) VALUE \"SELECT A, B FROM T\".
        01 T23 PIC S9(9) COMP VALUE 23. 01 TM23 PIC S9(9) COMP VALUE -23. 01 T96 PIC S9(9) COMP VALUE 96. 01 T1 PIC S9(9) COMP VALUE 1.
        01 L1 PIC S9(9) COMP VALUE 1. 01 L2 PIC S9(9) COMP VALUE 2. 01 L4 PIC S9(9) COMP VALUE 4.
        01 RW PIC X(2). EXEC SQL VAR RW IS RAW(2) END-EXEC.
        01 R1 PIC X(1). EXEC SQL VAR R1 IS RAW(1) END-EXEC.
        01 XC PIC X(4). 01 IND PIC S9(4) COMP VALUE 7. 01 B1 PIC 999. 01 B2 PIC 999. 01 C PIC 999. 01 SHOWN PIC -(4)9.";
    let program = |procedure: &str| {
        let procedure = procedure.replace("SQL{", "EXEC SQL ").replace('}', " END-EXEC");
        format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{data}\nPROCEDURE DIVISION.\n{procedure}\n")
    };
    let toml = "other-sql = { sqlcode = 0 }\n[[sql]]\nstatement = 'SELECT A, B FROM T'\nrows = [[{ hex = '0102' }, { hex = '090A' }]]\n";
    let fetched = |t: &str, t2: &str, l2: &str| {
        format!(
            "SQL{{ALLOCATE DESCRIPTOR 'out'}}. SQL{{PREPARE s FROM :DYN}}. SQL{{DECLARE c CURSOR FOR s}}. SQL{{OPEN c}}.
            SQL{{SET DESCRIPTOR 'out' COUNT = 2}}. SQL{{SET DESCRIPTOR 'out' VALUE 1 TYPE = :{t}, LENGTH = :L2}}.
            SQL{{SET DESCRIPTOR 'out' VALUE 2 TYPE = :{t2}, LENGTH = :{l2}}}. SQL{{FETCH c INTO DESCRIPTOR 'out'}}. DISPLAY 'WARN ' SQLWARN1."
        )
    };
    let got = "SQL{GET DESCRIPTOR 'out' VALUE 1 :RW = DATA}. SQL{GET DESCRIPTOR 'out' VALUE 2 :R1 = DATA, :IND = INDICATOR}.
        COMPUTE B1 = FUNCTION ORD(RW(1:1)) - 1. COMPUTE B2 = FUNCTION ORD(RW(2:1)) - 1. COMPUTE C = FUNCTION ORD(R1) - 1.
        MOVE IND TO SHOWN. DISPLAY B1 ' ' B2 ' ' C SHOWN.";
    for (options, t, code, t2) in [(&["DYNAMIC=ANSI"][..], "T23", "23", "T96"), (&["DYNAMIC=ANSI", "TYPE_CODE=ANSI"][..], "TM23", "-23", "T1")] {
        let given: Vec<String> = options.iter().map(|s| s.to_string()).collect();
        let o = || Some(OracleOptions::of(&[&given]).unwrap());
        let (out, result, _) = outcome_with(toml, &program(&format!("{} {got}", fetched(t, t, "L1"))), o());
        assert_eq!((out.as_str(), result), ("WARN W\n001 002 009    2\n", Ok(0)), "{options:?}");
        // A RAW item into PIC X, and one of CHARF (CHARACTER with TYPE_CODE=ANSI) into a RAW host
        // variable: USQ071, before the INDICATOR asked first is got.
        for level in [None, Some("unguaranteed")] {
            let cases = [
                (fetched(t, t, "L1"), "SQL{GET DESCRIPTOR 'out' VALUE 1 :IND = INDICATOR, :XC = DATA}. DISPLAY IND.", "WARN W\n", format!("VALUE 1 DATA into :XC, as the item has TYPE {code}, a RAW type"), "and :XC is no host variable of EXEC SQL VAR"),
                (fetched(t, t2, "L4"), "SQL{GET DESCRIPTOR 'out' VALUE 2 :IND = INDICATOR, :RW = DATA}. DISPLAY IND.", "WARN  \n", "VALUE 2 DATA into :RW, as the item has TYPE ".to_string(), "no RAW type, and :RW is a host variable of EXEC SQL VAR"),
            ];
            for (fetch, get, before, place, why) in cases {
                let run = || outcome_with(toml, &program(&format!("{fetch} {get}")), o());
                let (out, result, _) = match level {
                    Some(level) => with_unspecified(level, run),
                    None => run(),
                };
                let failed = result.expect_err(&out);
                assert_eq!(out, before, "{options:?} {level:?}: nothing got before the refusal");
                assert!(failed.contains(&place) && failed.contains(why) && failed.contains("10-12") && failed.contains(&unspecified_text("USQ071", level)), "{options:?} {level:?}: {failed}");
            }
        }
    }
}

/// ANSI dynamic SQL of Pro*COBOL as Sample Program 12 does it, with DYNAMIC=ANSI only (Pro*COBOL
/// Programmer's Guide 10.2, 10-22 to 10-25; the same in the guides of 8.1.5 to 26): TYPE 1, VARCHAR2,
/// for a PIC X(80), whatever MODE is, as "you must set the type to be the external type of your host
/// variable" (10-12; Table 11-2 on 11-12 tells only which COBOL type goes with a code); and before the
/// FETCH only TYPE and LENGTH, so that the FETCH keeps each value in the item and GET DESCRIPTOR DATA
/// copies it into its host variable (10-4, 10-5), a number as characters.
#[test]
fn ansi_dynamic_sql_of_sample_12() {
    let data = "01 SQLCA. 05 SQLCODE PIC S9(9) COMP.
        01 DYN PIC X(40) VALUE \"SELECT ENAME, SAL FROM EMP\".
        01 SDSC PIC X(6) VALUE \"SELDSC\". 01 SELCNT PIC S9(9) COMP. 01 SEL-INDEX PIC S9(9) COMP.
        01 SELDATA PIC X(80). 01 SELTYP PIC S9(4) COMP. 01 SELLEN PIC S9(4) COMP. 01 SELIND PIC S9(4) COMP.";
    let procedure = "SQL{ALLOCATE DESCRIPTOR :SDSC}. SQL{PREPARE S1 FROM :DYN}. SQL{DECLARE C1 CURSOR FOR S1}. SQL{OPEN C1}.
        SQL{DESCRIBE OUTPUT S1 USING DESCRIPTOR :SDSC}. SQL{GET DESCRIPTOR :SDSC :SELCNT = COUNT}.
        PERFORM VARYING SEL-INDEX FROM 1 BY 1 UNTIL SEL-INDEX > SELCNT
          SQL{GET DESCRIPTOR :SDSC VALUE :SEL-INDEX :SELTYP = TYPE, :SELLEN = LENGTH}
          IF SELTYP = 2 MOVE 10 TO SELLEN END-IF
          MOVE 1 TO SELTYP
          SQL{SET DESCRIPTOR :SDSC VALUE :SEL-INDEX TYPE = :SELTYP, LENGTH = :SELLEN}
        END-PERFORM.
        SQL{FETCH C1 INTO DESCRIPTOR :SDSC}.
        PERFORM VARYING SEL-INDEX FROM 1 BY 1 UNTIL SEL-INDEX > SELCNT
          MOVE SPACES TO SELDATA
          SQL{GET DESCRIPTOR :SDSC VALUE :SEL-INDEX :SELDATA = DATA, :SELIND = INDICATOR, :SELLEN = LENGTH}
          DISPLAY '[' SELDATA(1:SELLEN) ']' SELIND
        END-PERFORM."
        .replace("SQL{", "EXEC SQL ")
        .replace('}', " END-EXEC");
    let program = format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{data}\nPROCEDURE DIVISION.\n{procedure}\n");
    let toml = "other-sql = { sqlcode = 0 }\n\
        [[sql]]\nstatement = 'SELECT ENAME, SAL FROM EMP'\nrows = [['SMITH', 800]]\n\
        [[sql]]\nstatement = 'DESCRIBE OUTPUT S1 ...'\ncolumns = [{ name = 'ENAME', oracle-type = 1, oracle-length = 10, nullable = 1 }, { name = 'SAL', oracle-type = 2, oracle-length = 22, precision = 7, scale = 2, nullable = 1 }]\n";
    let options = Some(OracleOptions::of(&[&["DYNAMIC=ANSI".to_string()]]).unwrap());
    let (out, result, _) = outcome_with(toml, &program, options);
    assert_eq!(result, Ok(0), "{out}");
    assert_eq!(out, "[SMITH     ]+0000\n[800       ]+0000\n");
}

/// Pro*COBOL: SQL-CURSOR, SQL-CONTEXT, SQL-ROWID, SQL-BLOB, SQL-CLOB, SQL-NCLOB and SQL-BFILE
/// are the pseudotypes of host variables (G Table 4-6 on 4-12, 4-25, 6-23, 12-6, 13-5).
/// SQL-CONTEXT is as long as the S9(9) COMP items which the manual passes for one (12-5, 12-6,
/// where it also says that CONTEXT FREE puts a null pointer in it); the others are handles, as
/// long as an address, to the memory which ALLOCATE gives (E-7, E-37).
#[test]
fn pseudotypes_of_pro_cobol_are_host_variables() {
    let program = |declarations: &str, procedure: &str| {
        let procedure = procedure.replace("SQL{", "EXEC SQL ").replace('}', " END-EXEC");
        format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{SQLCA}\n{declarations}\nPROCEDURE DIVISION.\n{procedure}\n")
    };
    let decl = "01 CUR-VAR SQL-CURSOR. 01 MY-CTX SQL-CONTEXT. 01 MY-ROWID SQL-ROWID.
        01 A-BLOB SQL-BLOB. 01 A-CLOB SQL-CLOB. 01 MY-NCLOB SQL-NCLOB. 01 A-BFILE SQL-BFILE.";
    let procedure = "MOVE 5 TO MY-CTX. DISPLAY MY-CTX. SQL{ALLOCATE :MY-ROWID}. SQL{ALLOCATE :A-BLOB}. SQL{ALLOCATE :A-CLOB}.
        SQL{ALLOCATE :MY-NCLOB}. SQL{ALLOCATE :A-BFILE}.
        SQL{INSERT INTO T VALUES (:CUR-VAR, :MY-ROWID, :A-BLOB, :A-CLOB, :MY-NCLOB, :A-BFILE)}. DISPLAY SQLCODE.";
    let (out, result, _) = outcome_for("other-sql = { sqlcode = 0 }", &program(decl, procedure), true);
    assert_eq!((out.as_str(), result), ("+000000005\n+0000000000\n", Ok(0)));
}

/// The handles of Pro*COBOL: ALLOCATE and FREE of cursor variables and locators, the runtime
/// contexts of CONTEXT ALLOCATE, USE and FREE, each with its own cursors, and ENABLE THREADS
/// (G 12-5 to 12-7, 14-29, E-7, E-14, E-15, E-27, E-37).
#[test]
fn handles_of_pro_cobol() {
    let program = |procedure: &str| {
        let procedure = procedure.replace("SQL{", "EXEC SQL ").replace('}', " END-EXEC");
        let decl = "01 CUR-VAR SQL-CURSOR. 01 CTX1 SQL-CONTEXT. 01 CTX2 SQL-CONTEXT. 01 A-BLOB SQL-BLOB. 01 NAME PIC X(5). 01 N PIC S9(9) COMP.
            01 LOCS. 05 BLOBS SQL-BLOB OCCURS 3.";
        format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{SQLCA}\n{decl}\nPROCEDURE DIVISION.\n{procedure}\n")
    };
    let options = |given: &[&str]| {
        let given: Vec<String> = given.iter().map(|s| s.to_string()).collect();
        Some(OracleOptions::of(&[&given]).unwrap())
    };
    let run = |given: &[&str], toml: &str, procedure: &str| {
        let (out, result, _) = outcome_with(toml, &program(procedure), options(given));
        (out, result)
    };
    let why = |given: &[&str], procedure: &str| lowered_with(&program(procedure), options(given)).unwrap_err().join("\n");
    let ok = |out: &str| (out.to_string(), Ok(0));
    // CONTEXT FREE puts a null pointer into it.
    let contexts = "SQL{CONTEXT ALLOCATE :CTX1}. SQL{CONTEXT ALLOCATE :CTX2}. DISPLAY CTX1. DISPLAY CTX2.
        SQL{CONTEXT FREE :CTX1}. DISPLAY CTX1. DISPLAY SQLCODE.";
    assert_eq!(run(&[], "", contexts), ok("+000000001\n+000000002\n+000000000\n+0000000000\n"));
    // Each context has its own cursors: C1 is opened in both, and not in the default one.
    let toml = answer("SELECT NAME FROM CUST", "rows = [['A']]\nrepeat = true");
    let declare = "SQL{DECLARE C1 CURSOR FOR SELECT NAME FROM CUST}.";
    let both = format!(
        "{declare} SQL{{CONTEXT ALLOCATE :CTX1}}. SQL{{CONTEXT ALLOCATE :CTX2}}.
        SQL{{CONTEXT USE :CTX1}}. SQL{{OPEN C1}}. SQL{{CONTEXT USE :CTX2}}. SQL{{OPEN C1}}. SQL{{FETCH C1 INTO :NAME}}. DISPLAY NAME.
        SQL{{CONTEXT USE DEFAULT}}. SQL{{FETCH C1 INTO :NAME}}."
    );
    let (out, result) = run(&[], &toml, &both);
    // In the default context C1 was not opened: the point USQ077 (`statements_on_a_closed_cursor_usq077_5_11_e_10`).
    let not_open = "not supported: FETCH C1 INTO :NAME, as the cursor C1 is not open: it was not opened, or its OPEN failed: a program cannot fetch from a closed cursor (Pro*COBOL Programmer's Guide 10.2, 5-11, E-10), and no page says what such a statement gives";
    assert_eq!((out.as_str(), result.unwrap_err()), ("A    \n", format!("{not_open}{}", unspecified_text("USQ077", None))));
    // A context which is not allocated, or no more.
    let freed = "SQL{CONTEXT ALLOCATE :CTX1}. SQL{CONTEXT FREE :CTX1}. SQL{CONTEXT USE :CTX1}. SQL{DELETE FROM T}.";
    assert!(run(&[], "other-sql = { sqlcode = 0 }", freed).1.unwrap_err().contains("the runtime context in :CTX1 of CONTEXT USE is not allocated"));
    assert!(run(&[], "", "SQL{CONTEXT FREE :CTX1}.").1.unwrap_err().contains("as :CTX1 is not allocated"));
    // ALLOCATE and FREE of a cursor variable and a locator; FREE once more is not known.
    let handles = "SQL{ALLOCATE :CUR-VAR}. SQL{ALLOCATE :A-BLOB}. SQL{FREE :A-BLOB}. SQL{FREE :CUR-VAR}. DISPLAY SQLCODE.";
    assert_eq!(run(&[], "", handles), ok("+0000000000\n"));
    assert!(run(&[], "", "SQL{ALLOCATE :CUR-VAR}. SQL{FREE :CUR-VAR}. SQL{FREE :CUR-VAR}.").1.unwrap_err().contains("as :CUR-VAR is not allocated"));
    // A table of locators, as far as FOR says, or all of it.
    assert_eq!(run(&[], "", "MOVE 2 TO N. SQL{FOR :N ALLOCATE :BLOBS}. SQL{FOR :N FREE :BLOBS}. DISPLAY SQLCODE."), ok("+0000000000\n"));
    assert!(run(&[], "", "MOVE 2 TO N. SQL{FOR :N ALLOCATE :BLOBS}. SQL{FREE :BLOBS}.").1.unwrap_err().contains("as :BLOBS(3) is not allocated"));
    assert!(why(&[], "SQL{ALLOCATE :N}.").contains("ALLOCATE :N needs a host variable of type SQL-CURSOR, SQL-ROWID"));
    assert!(why(&[], "SQL{CONTEXT ALLOCATE :CUR-VAR}.").contains("needs a host variable of type SQL-CONTEXT"));
    assert!(why(&[], "SQL{CONTEXT USE :N}.").contains("needs a host variable of type SQL-CONTEXT"));
    // No other statement takes a runtime context, which has no external datatype (Table 4-6 on 4-12).
    assert!(why(&[], "SQL{DELETE FROM T WHERE K = :CTX1}.").contains("with :CTX1, as a runtime context has no external datatype"));
    // ENABLE THREADS needs THREADS=YES, and then each statement a context of its own.
    assert!(why(&[], "SQL{ENABLE THREADS}.").contains("ENABLE THREADS needs the precompiler option THREADS=YES"));
    let threads = "SQL{ENABLE THREADS}. SQL{CONTEXT ALLOCATE :CTX1}. SQL{CONTEXT USE :CTX1}. SQL{DELETE FROM T}. DISPLAY SQLCODE.";
    assert_eq!(run(&["THREADS=YES"], "other-sql = { sqlcode = 0 }", threads), ok("+0000000000\n"));
    let outside = "SQL{ENABLE THREADS}. SQL{DELETE FROM T}.";
    assert!(why(&["THREADS=YES"], outside).contains("DELETE FROM T is not after a CONTEXT USE of a runtime context"));
    let default = "SQL{ENABLE THREADS}. SQL{CONTEXT USE DEFAULT}. SQL{DELETE FROM T}.";
    assert!(why(&["THREADS=YES"], default).contains("DELETE FROM T is not after a CONTEXT USE of a runtime context"));
    let twice = "SQL{ENABLE THREADS}. SQL{ENABLE THREADS}.";
    assert!(run(&["THREADS=YES"], "", twice).1.unwrap_err().contains("for the second time"));
    let late = "SQL{CONTEXT ALLOCATE :CTX1}. SQL{ENABLE THREADS}.";
    assert!(run(&["THREADS=YES"], "", late).1.unwrap_err().contains("after another executable SQL statement"));
    // Cursor variables and LOBs have tests of their own.
    assert!(run(&[], "", "SQL{ALLOCATE :A-BLOB}. SQL{LOB TRIM :A-BLOB TO :N}.").1.unwrap_err().contains("the empty one which ALLOCATE gave"));
}

/// Pro*COBOL: a block of PL/SQL opens a cursor variable, whose rows its answer gives in `opens`,
/// and the program fetches from it and closes it (G 6-23 to 6-27).
#[test]
fn cursor_variables_of_pro_cobol() {
    let program = |procedure: &str| {
        let procedure = procedure.replace("SQL{", "EXEC SQL ").replace('}', " END-EXEC");
        let decl = "01 CUR-VAR SQL-CURSOR. 01 DEPT PIC S9(4) COMP. 01 NAME PIC X(5). 01 NAMES. 05 NM PIC X(5) OCCURS 2.";
        format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{SQLCA}\n{decl}\nPROCEDURE DIVISION.\n{procedure}\n")
    };
    let options = || Some(OracleOptions::of(&[&Vec::<String>::new()]).unwrap());
    let run = |toml: &str, procedure: &str| {
        let (out, result, _) = outcome_with(toml, &program(procedure), options());
        (out, result)
    };
    let why = |procedure: &str| lowered_with(&program(procedure), options()).unwrap_err().join("\n");
    let ok = |out: &str| (out.to_string(), Ok(0));
    let block = answer("EXECUTE BEGIN demo_cur_pkg.open_emp_cur(...", "sqlcode = 0\n[sql.opens]\n'CUR-VAR' = [['ADAMS'], ['BLAKE'], ['CLARK']]");
    let open = "SQL{ALLOCATE :CUR-VAR}. MOVE 30 TO DEPT. SQL{EXECUTE BEGIN demo_cur_pkg.open_emp_cur(:CUR-VAR, :DEPT); END;}.";
    // One row at a time, NOT FOUND after the last, and SQLERRD(3) counts them.
    let rows = format!("{open} PERFORM 4 TIMES SQL{{FETCH :CUR-VAR INTO :NAME}} DISPLAY NAME SQLCODE SQLERRD(3) END-PERFORM. SQL{{CLOSE :CUR-VAR}}. DISPLAY SQLCODE.");
    let shown = "ADAMS+0000000000+0000000001\nBLAKE+0000000000+0000000002\nCLARK+0000000000+0000000003\nCLARK+0000001403+0000000003\n+0000000000\n";
    assert_eq!(run(&block, &rows), ok(shown));
    // Into a table, as far as there are rows.
    let table = format!("{open} SQL{{FETCH :CUR-VAR INTO :NM}}. DISPLAY NM(1) NM(2) SQLCODE SQLERRD(3). SQL{{FETCH :CUR-VAR INTO :NM}}. DISPLAY NM(1) NM(2) SQLCODE SQLERRD(3).");
    assert_eq!(run(&block, &table), ok("ADAMSBLAKE+0000000000+0000000002\nCLARKBLAKE+0000001403+0000000003\n"));
    // Not allocated, not open, closed, freed, or after COMMIT, which may have closed it.
    assert!(run("", "SQL{FETCH :CUR-VAR INTO :NAME}.").1.unwrap_err().contains("the cursor variable :CUR-VAR is not allocated"));
    assert!(run("", "SQL{ALLOCATE :CUR-VAR}. SQL{FETCH :CUR-VAR INTO :NAME}.").1.unwrap_err().contains("the cursor variable :CUR-VAR is not open"));
    assert!(run(&block, &format!("{open} SQL{{CLOSE :CUR-VAR}}. SQL{{FETCH :CUR-VAR INTO :NAME}}.")).1.unwrap_err().contains("is not open"));
    assert!(run(&block, &format!("{open} SQL{{FREE :CUR-VAR}}. SQL{{FETCH :CUR-VAR INTO :NAME}}.")).1.unwrap_err().contains("is not allocated"));
    let committed = format!("{open} SQL{{COMMIT}}. SQL{{FETCH :CUR-VAR INTO :NAME}}.");
    assert!(run(&format!("other-sql = {{ sqlcode = 0 }}\n{block}"), &committed).1.unwrap_err().contains("still open after COMMIT depends on the database"));
    let not_cursor = answer("EXECUTE BEGIN demo_cur_pkg.open_emp_cur(...", "sqlcode = 0\n[sql.opens]\n'NAME' = [['A']]");
    let named = "SQL{EXECUTE BEGIN demo_cur_pkg.open_emp_cur(:NAME); END;}.";
    assert!(run(&not_cursor, named).1.unwrap_err().contains("which is not a cursor variable"));
    // What the precompiler finds.
    assert!(why("SQL{FETCH :NAME INTO :NAME}.").contains("needs a host variable of type SQL-CURSOR"));
    let dynamic = "SQL{PREPARE S1 FROM 'BEGIN OPEN :C FOR SELECT ENAME FROM EMP; END;'}. SQL{EXECUTE S1 USING :CUR-VAR}.";
    assert!(why(dynamic).contains("cursor variables are not supported in dynamic SQL"));
}

/// LOB WRITE takes the bytes of its buffer, a VARCHAR as far as its length, in the character set
/// of NLS_LANG (Pro*COBOL Programmer's Guide 12.2, 4-33; 10.2, 13-17), and AMOUNT counts
/// characters: X'82A0' of JA16SJIS is one, あ, which READ gives back as the same bytes.
#[test]
fn lob_write_from_a_varchar_in_the_bytes_of_nls_lang_4_33() {
    let decl = "01 A-CLOB SQL-CLOB. 01 BUF PIC X(5). 01 VBUF PIC X(12) VARYING. 01 AMT PIC S9(9) COMP. 01 LEN PIC S9(9) COMP.";
    let procedure = "EXEC SQL ALLOCATE :A-CLOB END-EXEC. EXEC SQL SELECT C INTO :A-CLOB FROM T FOR UPDATE END-EXEC.
        MOVE 0 TO LEN. EXEC SQL LOB TRIM :A-CLOB TO :LEN END-EXEC.
        MOVE X'82A0' TO VBUF-ARR. MOVE 2 TO VBUF-LEN. MOVE 1 TO AMT. EXEC SQL LOB WRITE :AMT FROM :VBUF INTO :A-CLOB END-EXEC.
        EXEC SQL LOB DESCRIBE :A-CLOB GET LENGTH INTO :LEN END-EXEC. DISPLAY LEN.
        MOVE 5 TO AMT. EXEC SQL LOB READ :AMT FROM :A-CLOB INTO :BUF END-EXEC. IF BUF = X'82A0202020' DISPLAY 'READ X82A0' END-IF.";
    let program = format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{SQLCA}\n{decl}\nPROCEDURE DIVISION.\n{procedure}\n");
    let toml = format!("environment = {{ NLS_LANG = \"JAPANESE_JAPAN.JA16SJIS\" }}\n{}", answer("SELECT C INTO ...", "rows = [['HELLO']]"));
    let (out, result, _) = outcome_with(&toml, &program, Some(OracleOptions::of(&[&Vec::<String>::new()]).unwrap()));
    assert_eq!((out.as_str(), result), ("+000000001\nREAD X82A0\n", Ok(0)));
}

#[test]
fn lobs_of_pro_cobol() {
    let program = |procedure: &str| {
        let procedure = procedure.replace("SQL{", "EXEC SQL ").replace('}', " END-EXEC");
        let decl = "01 A-CLOB SQL-CLOB. 01 B-CLOB SQL-CLOB. 01 A-BLOB SQL-BLOB. 01 A-BFILE SQL-BFILE.
            01 CTX1 SQL-CONTEXT. 01 CTX2 SQL-CONTEXT.
            01 BUF PIC X(5). 01 VBUF PIC X(12) VARYING. 01 DIR PIC X(10) VARYING. 01 FNAME PIC X(20) VARYING. 01 D3 PIC X(3) VARYING.
            01 AMT PIC S9(9) COMP. 01 OFF PIC S9(9) COMP. 01 LEN PIC S9(9) COMP. 01 ISO PIC S9(9) COMP. 01 TMP PIC S9(9) COMP. 01 D-IND PIC S9(4) COMP.";
        format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{SQLCA}\n{decl}\nPROCEDURE DIVISION.\n{procedure}\n")
    };
    let options = || Some(OracleOptions::of(&[&Vec::<String>::new()]).unwrap());
    let run = |toml: &str, procedure: &str| {
        let (out, result, _) = outcome_with(toml, &program(procedure), options());
        (out, result)
    };
    let why = |procedure: &str| lowered_with(&program(procedure), options()).unwrap_err().join("\n");
    let ok = |out: &str| (out.to_string(), Ok(0));
    let clob = answer("SELECT C INTO ...", "rows = [['HELLO WORLD']]\nrepeat = true");
    let select = "SQL{ALLOCATE :A-CLOB}. SQL{SELECT C INTO :A-CLOB FROM T FOR UPDATE}.";
    // READ by polling: the piece which reaches the end gives NOT FOUND, with its length.
    let polling = format!("{select} MOVE 0 TO AMT. PERFORM UNTIL SQLCODE NOT = 0 SQL{{LOB READ :AMT FROM :A-CLOB INTO :BUF}} DISPLAY BUF AMT SQLCODE END-PERFORM.");
    assert_eq!(run(&clob, &polling), ok("HELLO+000000005+0000000000\n WORL+000000005+0000000000\nD    +000000001+0000001403\n"));
    // WRITE at an offset, TRIM, DESCRIBE, and READ in one piece into a VARCHAR.
    let changes = format!(
        "{select} MOVE 'ABC' TO BUF. MOVE 3 TO AMT. MOVE 2 TO OFF. SQL{{LOB WRITE :AMT FROM :BUF INTO :A-CLOB AT :OFF}}.
        MOVE 4 TO LEN. SQL{{LOB TRIM :A-CLOB TO :LEN}}. SQL{{LOB DESCRIBE :A-CLOB GET LENGTH, ISOPEN INTO :LEN, :ISO}}. DISPLAY LEN ISO SQLERRD(3).
        MOVE 12 TO AMT. SQL{{LOB READ :AMT FROM :A-CLOB INTO :VBUF}}. DISPLAY VBUF-ARR(1:VBUF-LEN) AMT SQLCODE."
    );
    assert_eq!(run(&clob, &changes), ok("+000000004+000000000+0000000002\nHABC+000000004+0000000000\n"));
    // A temporary LOB: APPEND, ERASE, COPY after its end, and WRITE by polling.
    let temporary = format!(
        "{select} SQL{{ALLOCATE :B-CLOB}}. SQL{{LOB CREATE TEMPORARY :B-CLOB}}. SQL{{LOB APPEND :A-CLOB TO :B-CLOB}}.
        MOVE 2 TO AMT. MOVE 3 TO OFF. SQL{{LOB ERASE :AMT FROM :B-CLOB AT :OFF}}. DISPLAY AMT.
        MOVE 3 TO AMT. MOVE 14 TO OFF. SQL{{LOB COPY :AMT FROM :A-CLOB TO :B-CLOB AT :OFF}}.
        MOVE 12 TO AMT. MOVE 5 TO OFF. SQL{{LOB READ :AMT FROM :B-CLOB AT :OFF INTO :VBUF}}. DISPLAY '[' VBUF-ARR(1:VBUF-LEN) ']'.
        SQL{{LOB DESCRIBE :B-CLOB GET ISTEMPORARY INTO :ISO}}. DISPLAY ISO.
        MOVE 0 TO TMP. SQL{{LOB TRIM :B-CLOB TO :TMP}}. MOVE 7 TO AMT. MOVE 3 TO LEN. MOVE 'ABC' TO BUF. SQL{{LOB WRITE FIRST :AMT FROM :BUF WITH LENGTH :LEN INTO :B-CLOB}}.
        MOVE 'DEF' TO BUF. SQL{{LOB WRITE NEXT :AMT FROM :BUF WITH LENGTH :LEN INTO :B-CLOB}}.
        MOVE 'G' TO BUF. MOVE 1 TO LEN. SQL{{LOB WRITE LAST :AMT FROM :BUF WITH LENGTH :LEN INTO :B-CLOB}}. DISPLAY AMT.
        MOVE 12 TO AMT. SQL{{LOB READ :AMT FROM :B-CLOB INTO :VBUF}}. DISPLAY VBUF-ARR(1:VBUF-LEN).
        SQL{{LOB FREE TEMPORARY :B-CLOB}}. SQL{{FREE :B-CLOB}}. DISPLAY SQLCODE."
    );
    assert_eq!(run(&clob, &temporary), ok("+000000002\n[O WORLD  HEL]\n+000000001\n+000000007\nABCDEFG\n+0000000000\n"));
    // A BFILE of the description: FILE SET, OPEN, DESCRIBE with a text which is cut, and LOAD
    // into a BLOB after its end, which INSERT then gives to the database in hexadecimal.
    let files = "[[bfiles]]\ndirectory = 'LOB_DIR'\nfilename = 'a.txt'\ncontent = 'FILE DATA'\n";
    let blob = answer("SELECT B INTO ...", "rows = [[{ hex = '0102' }]]");
    let insert = answer("INSERT INTO T2 VALUES (:A-BLOB)", "with = { \":A-BLOB\" = '01020044415441' }\nsqlcode = 0");
    let bfile = "MOVE 'LOB_DIR' TO DIR-ARR. MOVE 7 TO DIR-LEN. MOVE 'a.txt' TO FNAME-ARR. MOVE 5 TO FNAME-LEN.
        SQL{ALLOCATE :A-BFILE}. SQL{LOB FILE SET :A-BFILE DIRECTORY = :DIR, FILENAME = :FNAME}. SQL{LOB OPEN :A-BFILE READ ONLY}.
        SQL{LOB DESCRIBE :A-BFILE GET DIRECTORY, FILEEXISTS, ISOPEN, LENGTH INTO :D3:D-IND, :TMP, :ISO, :LEN}. DISPLAY D3-ARR D-IND TMP ISO LEN.
        SQL{ALLOCATE :A-BLOB}. SQL{SELECT B INTO :A-BLOB FROM T FOR UPDATE}. MOVE 4 TO AMT. MOVE 6 TO OFF. MOVE 4 TO LEN.
        SQL{LOB LOAD :AMT FROM FILE :A-BFILE AT :OFF INTO :A-BLOB AT :LEN}. SQL{INSERT INTO T2 VALUES (:A-BLOB)}.
        SQL{LOB CLOSE :A-BFILE}. SQL{LOB DESCRIBE :A-BFILE GET ISOPEN INTO :ISO}. DISPLAY ISO SQLCODE.";
    assert_eq!(run(&format!("{files}{blob}{insert}"), bfile), ok("LOB+0007+000000001+000000001+000000009\n+000000000+0000000000\n"));
    let closed = "MOVE 'LOB_DIR' TO DIR-ARR. MOVE 7 TO DIR-LEN. MOVE 'a.txt' TO FNAME-ARR. MOVE 5 TO FNAME-LEN. MOVE 4 TO AMT.
        SQL{ALLOCATE :A-BFILE}. SQL{LOB FILE SET :A-BFILE DIRECTORY = :DIR, FILENAME = :FNAME}. SQL{LOB READ :AMT FROM :A-BFILE INTO :BUF}.";
    assert!(run(files, closed).1.unwrap_err().contains("as :A-BFILE did not open its BFILE"));
    // What the manual calls an error, without telling which.
    let unlocked = "SQL{ALLOCATE :A-CLOB}. SQL{SELECT C INTO :A-CLOB FROM T}. MOVE 1 TO LEN. SQL{LOB TRIM :A-CLOB TO :LEN}.";
    assert!(run(&clob, unlocked).1.unwrap_err().contains("is not locked"));
    let committed = format!("{select} SQL{{COMMIT}}. MOVE 1 TO AMT. SQL{{LOB READ :AMT FROM :A-CLOB INTO :BUF}}.");
    assert!(run(&format!("other-sql = {{ sqlcode = 0 }}\n{clob}"), &committed).1.unwrap_err().contains("the transaction in which it was got ended"));
    let open = format!("{select} SQL{{LOB OPEN :A-CLOB READ WRITE}}. SQL{{COMMIT}}.");
    assert!(run(&format!("other-sql = {{ sqlcode = 0 }}\n{clob}"), &open).1.unwrap_err().contains("as a LOB is open"));
    let read_only = format!("{select} SQL{{LOB OPEN :A-CLOB}}. MOVE 1 TO AMT. SQL{{LOB WRITE :AMT FROM :BUF INTO :A-CLOB}}.");
    assert!(run(&clob, &read_only).1.unwrap_err().contains("is open READ ONLY"));
    let buffered = format!("{select} SQL{{LOB ENABLE BUFFERING :A-CLOB}}. SQL{{SELECT C INTO :A-CLOB FROM T FOR UPDATE}}.");
    assert!(run(&clob, &buffered).1.unwrap_err().contains("buffering is enabled for :A-CLOB, which it sets"));
    let chunk = format!("{select} SQL{{LOB DESCRIBE :A-CLOB GET CHUNKSIZE INTO :LEN}}.");
    assert!(run(&clob, &chunk).1.unwrap_err().contains("CHUNKSIZE is what the database chooses"));
    // What the precompiler finds.
    assert!(why("SQL{LOB READ :AMT FROM :A-CLOB INTO :LEN}.").contains(":LEN is not a text"));
    assert!(why("SQL{LOB WRITE APPEND :AMT FROM :BUF INTO :A-CLOB AT :OFF}.").contains("has an offset with APPEND"));
    lob_points_no_manual_settles(&run, &clob, files, closed, select);
}

/// The points of LOB statements which no manual settles (docs/unspecified-behaviour.md,
/// `unspecified/sql.toml`): refused with the code of the point by default, and the level which
/// `--unspecified` asks travels with the statement to run time (`Sql::unspecified`), in the
/// interpreter and in Java alike. `measured` has no source for what SQLLIB decides (scope SQL),
/// and takes what Oracle Database Free 23.26.4 does for what the database answers (ORACLE: USQ006
/// to USQ008, T0380); `unguaranteed` has no recorded choice. Pro*COBOL Programmer's Guide 10.2: 13-5 (USQ004),
/// 13-14 (USQ006, USQ007), 13-14 and 13-16 (USQ008), 13-17 (USQ001, USQ002), 13-20 (USQ003).
fn lob_points_no_manual_settles(run: &dyn Fn(&str, &str) -> (String, Result<i32, String>), clob: &str, files: &str, closed: &str, select: &str) {
    let refused = |toml: &str, procedure: &str, code: &str, argument: Option<&str>| {
        let failed = match argument {
            Some(a) => with_unspecified(a, || run(toml, procedure)).1.unwrap_err(),
            None => run(toml, procedure).1.unwrap_err(),
        };
        assert!(failed.ends_with(&unspecified_text(code, argument)), "{code} {argument:?}: {failed}");
    };
    let allocated = "SQL{ALLOCATE :A-CLOB}. MOVE 0 TO LEN. SQL{LOB TRIM :A-CLOB TO :LEN}.";
    refused("", allocated, "USQ004", None);
    refused("", allocated, "USQ004", Some("USQ=measured"));
    refused("", allocated, "USQ004", Some("unguaranteed"));
    // USQ006 to USQ008 (13-14, 13-16): refused by default and with unguaranteed; `measured` does what
    // Oracle Database Free 23.26.4 does (apps/cobaltite-cli/tests/oracle.rs,
    // `lob_points_measured_usq006_usq007_usq008`), with the notice of the point.
    let ok = |out: &str| (out.to_string(), Ok::<i32, String>(0));
    let measured = |toml: &str, procedure: &str, code: &str| {
        let (out, result) = with_unspecified(&format!("{code}=measured"), || run(toml, procedure));
        let reached: Vec<String> = cobaltite_interp::reached().reached.iter().map(|r| r.notice.code.clone()).collect();
        assert_eq!(reached, [code], "{code}: {out} {result:?}");
        (out, result)
    };
    let both = format!("{select} SQL{{LOB OPEN :A-CLOB READ WRITE}}. SQL{{LOB OPEN :A-CLOB READ WRITE}}.");
    refused(clob, &both, "USQ007", None);
    refused(clob, &both, "USQ007", Some("USQ007=unguaranteed"));
    // ORA-22293, whatever the two modes; the LOB stays open, and one CLOSE closes it.
    let shown = "DISPLAY SQLCODE ' ' SQLSTATE ' ' SQLERRMC(1:SQLERRML).";
    let after = format!("{shown} SQL{{LOB DESCRIBE :A-CLOB GET ISOPEN INTO :ISO}}. DISPLAY ISO. SQL{{LOB CLOSE :A-CLOB}}. SQL{{LOB DESCRIBE :A-CLOB GET ISOPEN INTO :ISO}}. DISPLAY ISO SQLCODE.");
    let opened = "-0000022293 99999 ORA-22293: LOB already opened in the same transaction\n+000000001\n+000000000+0000000000\n";
    assert_eq!(measured(clob, &format!("{both} {after}"), "USQ007"), ok(opened));
    let modes = format!("{select} SQL{{LOB OPEN :A-CLOB READ ONLY}}. SQL{{LOB OPEN :A-CLOB READ WRITE}}. {after}");
    assert_eq!(measured(clob, &modes, "USQ007"), ok(opened));
    let set = "MOVE 'LOB_DIR' TO DIR-ARR. MOVE 7 TO DIR-LEN. MOVE 'a.txt' TO FNAME-ARR. MOVE 5 TO FNAME-LEN.
        SQL{ALLOCATE :A-BFILE}. SQL{LOB FILE SET :A-BFILE DIRECTORY = :DIR, FILENAME = :FNAME}.";
    let twice = format!("{set} SQL{{LOB OPEN :A-BFILE READ ONLY}}. SQL{{LOB OPEN :A-BFILE READ ONLY}}.");
    refused(files, &twice, "USQ006", None);
    refused(files, &twice, "USQ006", Some("USQ006=unguaranteed"));
    // No error; the BFILE stays open, READ reads it, and one CLOSE closes it.
    let read_twice = format!(
        "{twice} DISPLAY SQLCODE. MOVE SPACES TO BUF. MOVE 4 TO AMT. SQL{{LOB READ :AMT FROM :A-BFILE INTO :BUF}}. DISPLAY BUF AMT.
        SQL{{LOB CLOSE :A-BFILE}}. SQL{{LOB DESCRIBE :A-BFILE GET ISOPEN INTO :ISO}}. DISPLAY ISO SQLCODE."
    );
    assert_eq!(measured(files, &read_twice, "USQ006"), ok("+0000000000\nFILE +000000004\n+000000000+0000000000\n"));
    refused(files, closed, "USQ008", None);
    refused(files, closed, "USQ008", Some("USQ008=unguaranteed"));
    // ORA-22289 of FILEREAD, and the amount and the buffer stay as they were.
    let read_closed = format!("MOVE 'XXXXX' TO BUF. {closed} {shown} DISPLAY BUF AMT.");
    assert_eq!(
        measured(files, &read_closed, "USQ008"),
        ok("-0000022289 99999 ORA-22289: cannot perform FILEREAD operation on an unopened file or LO\nXXXXX+000000004\n")
    );
    // ORA-22289 of LOADFROMFILE, also with nothing left to load, from after the end of the file.
    let load = |from: u32| format!("{set} SQL{{ALLOCATE :A-BLOB}}. SQL{{SELECT B INTO :A-BLOB FROM T FOR UPDATE}}. MOVE 4 TO AMT. MOVE {from} TO OFF. MOVE 1 TO LEN.
        SQL{{LOB LOAD :AMT FROM FILE :A-BFILE AT :OFF INTO :A-BLOB AT :LEN}}. {shown}");
    let blob = format!("{files}{}", answer("SELECT B INTO ...", "rows = [[{ hex = '0102' }]]"));
    refused(&blob, &load(1), "USQ008", None);
    assert_eq!(measured(&blob, &load(1), "USQ008"), ok("-0000022289 99999 ORA-22289: cannot perform LOADFROMFILE operation on an unopened file o\n"));
    // Measured on Oracle Database Free 23.26.4 too: after the end of an unopened BFILE, LOADFROMFILE
    // and READ (FILEREAD) give ORA-22289, where an open one loads nothing or gives NOT FOUND.
    let nothing = load(20).replace(shown, "DISPLAY SQLCODE SQLSTATE.");
    refused(&blob, &nothing, "USQ008", None);
    assert_eq!(measured(&blob, &nothing, "USQ008"), ok("-000002228999999\n"));
    let after_end = format!("{set} MOVE 4 TO AMT. MOVE 20 TO OFF. SQL{{LOB READ :AMT FROM :A-BFILE AT :OFF INTO :BUF}}. DISPLAY SQLCODE AMT.");
    refused(files, &after_end, "USQ008", None);
    assert_eq!(measured(files, &after_end, "USQ008"), ok("-0000022289+000000004\n"));
    // A statement which is not done gives no notice.
    let unasked = |toml: &str, procedure: &str| {
        let ended = with_unspecified("USQ008=measured", || run(toml, procedure));
        assert!(cobaltite_interp::reached().reached.is_empty(), "{procedure}");
        ended
    };
    // LOAD of an amount of 0 is no place of USQ008: ORA-21560 comes first, opened or not (T0471).
    let none = load(1).replace("MOVE 4 TO AMT", "MOVE 0 TO AMT");
    assert_eq!(unasked(&blob, &none), ok("-0000021560 72000 ORA-21560: argument at position 3 is null, invalid, or out of range\n"));
    lob_errors_of_dbms_lob(run, files, &blob, &none, set, shown);
    lob_amount_zero(run, files, &blob, &none, clob, select, shown);
    lob_read_only_and_unlocked(run, &blob, clob, select, shown);
    lob_open_read_write_without_transaction(run, clob, select, shown);
    lob_after_the_end_of_the_source(run, &blob, clob, select, shown);
    // Nor a file which is not in `bfiles`.
    let elsewhere = files.replace("a.txt", "b.txt");
    assert!(unasked(&elsewhere, closed).1.unwrap_err().contains("is not in `bfiles` of the description of the input"));
    // The texts were measured with NLS_LANG in AMERICAN: in another language they are not known, and
    // the place refuses at measured too; USQ006 has no text.
    let japanese = format!("environment = {{ NLS_LANG = \"JAPANESE_JAPAN.AL32UTF8\" }}\n{files}");
    let failed = with_unspecified("USQ008=measured", || run(&japanese, closed)).1.unwrap_err();
    assert!(failed.ends_with("(USQ008: Oracle Database Free 23.26.4 gave \"ORA-22289: cannot perform FILEREAD operation on an unopened file or LOB\" with NLS_LANG in AMERICAN; its text in JAPANESE, which NLS_LANG asks for, was not measured)"), "{failed}");
    assert!(cobaltite_interp::reached().reached.is_empty());
    let japanese_clob = format!("environment = {{ NLS_LANG = \"JAPANESE_JAPAN.AL32UTF8\" }}\n{clob}");
    let failed = with_unspecified("USQ007=measured", || run(&japanese_clob, &both)).1.unwrap_err();
    assert!(failed.contains("(USQ007: Oracle Database Free 23.26.4 gave \"ORA-22293: LOB already opened in the same transaction\" with NLS_LANG in AMERICAN; its text in JAPANESE"), "{failed}");
    let japanese_files = format!("environment = {{ NLS_LANG = \"JAPANESE_JAPAN.AL32UTF8\" }}\n{files}");
    assert_eq!(measured(&japanese_files, &read_twice, "USQ006"), ok("+0000000000\nFILE +000000004\n+000000000+0000000000\n"));
    let piece = "MOVE 7 TO AMT. MOVE 3 TO LEN. MOVE 'ABC' TO BUF. MOVE 1 TO OFF.";
    let first = format!("{select} {piece} SQL{{LOB WRITE FIRST :AMT FROM :BUF WITH LENGTH :LEN INTO :A-CLOB}}.");
    refused(clob, &format!("{first} SQL{{LOB WRITE FIRST :AMT FROM :BUF WITH LENGTH :LEN INTO :A-CLOB}}."), "USQ001", None);
    refused(clob, &format!("{select} {piece} SQL{{LOB WRITE NEXT :AMT FROM :BUF WITH LENGTH :LEN INTO :A-CLOB}}."), "USQ002", None);
    refused(clob, &format!("{first} SQL{{LOB WRITE NEXT :AMT FROM :BUF WITH LENGTH :LEN INTO :A-CLOB AT :OFF}}."), "USQ003", None);
    // 13-11: DISABLE BUFFERING does not flush what was written through the buffers (USQ005).
    let buffered = format!("{select} SQL{{LOB ENABLE BUFFERING :A-CLOB}}. MOVE 'ABC' TO BUF. MOVE 3 TO AMT. SQL{{LOB WRITE APPEND :AMT FROM :BUF INTO :A-CLOB}}. SQL{{LOB DISABLE BUFFERING :A-CLOB}}.");
    refused(clob, &buffered, "USQ005", None);
}

/// The errors which DBMS_LOB documents for the equivalents of FILE CLOSE ALL and LOAD FROM FILE
/// (Pro*COBOL Programmer's Guide 10.2, 13-4, Table 13-1: "a functional equivalent to the PL/SQL
/// interface"; PL/SQL Packages and Types Reference 19, DBMS_LOB: FILECLOSEALL GUID-027FBE8C,
/// LOADFROMFILE GUID-25F5EE35, Rules and Limits GUID-4D20E628, Exceptions GUID-35960696), with the
/// texts which Oracle Database Free 23.26.4 gave with NLS_LANG in AMERICAN (T0380, T0471;
/// apps/cobaltite-cli/tests/oracle.rs, `lob_points_measured_usq006_usq007_usq008`). No point of
/// the registry: the same at every level.
fn lob_errors_of_dbms_lob(run: &dyn Fn(&str, &str) -> (String, Result<i32, String>), files: &str, blob: &str, none: &str, set: &str, shown: &str) {
    let ok = |out: &str| (out.to_string(), Ok::<i32, String>(0));
    // LOAD of an amount of 0: ORA-21560, from a BFILE which is not open, also by default (where
    // USQ008 refuses one which is not open), and from one which is open; nothing is loaded.
    let zero = "-0000021560 72000 ORA-21560: argument at position 3 is null, invalid, or out of range\n";
    assert_eq!(run(blob, none), ok(zero));
    let opened = format!("{} SQL{{LOB DESCRIBE :A-BLOB GET LENGTH INTO :LEN}}. DISPLAY LEN.", none.replacen("SQL{ALLOCATE :A-BLOB}", "SQL{LOB OPEN :A-BFILE READ ONLY}. SQL{ALLOCATE :A-BLOB}", 1));
    assert_eq!(run(blob, &opened), ok(&format!("{zero}+000000002\n")));
    // FILE CLOSE ALL in a session in which no BFILE was opened: ORA-22289 of FILECLOSEALL; with one
    // open it closes it, and after that no error, though none is open (measured on Oracle Database
    // Free 23.26.4: also after an OPEN and a CLOSE). A new session, which CONNECT begins, has none.
    let unopened = "-0000022289 99999 ORA-22289: cannot perform FILECLOSEALL operation on an unopened file o\n";
    assert_eq!(run(files, &format!("SQL{{LOB FILE CLOSE ALL}}. {shown}")), ok(unopened));
    let all = format!(
        "{set} SQL{{LOB OPEN :A-BFILE READ ONLY}}. SQL{{LOB FILE CLOSE ALL}}. DISPLAY SQLCODE.
        SQL{{LOB DESCRIBE :A-BFILE GET ISOPEN INTO :ISO}}. DISPLAY ISO. SQL{{LOB FILE CLOSE ALL}}. DISPLAY SQLCODE."
    );
    assert_eq!(run(files, &all), ok("+0000000000\n+000000000\n+0000000000\n"));
    let other = format!("other-sql = {{ sqlcode = 0 }}\n{files}");
    let again = format!(
        "{set} SQL{{LOB OPEN :A-BFILE READ ONLY}}. SQL{{LOB CLOSE :A-BFILE}}. SQL{{LOB FILE CLOSE ALL}}. DISPLAY SQLCODE.
        SQL{{CONNECT :DIR IDENTIFIED BY :FNAME}}. SQL{{LOB FILE CLOSE ALL}}. {shown}"
    );
    assert_eq!(run(&other, &again), ok(&format!("+0000000000\n{unopened}")));
    // REQUEST BEGIN may replace the connection (26, 5.10): after a BFILE was opened, whether its session
    // goes on is not known, and FILE CLOSE ALL is refused before it is done; without one it is ORA-22289.
    let begun = format!("{set} SQL{{LOB OPEN :A-BFILE READ ONLY}}. SQL{{LOB CLOSE :A-BFILE}}. SQL{{REQUEST BEGIN}}. SQL{{LOB FILE CLOSE ALL}}. DISPLAY 'NOT REFUSED'.");
    let (out, result) = run(&other, &begun);
    assert_eq!(out, "");
    assert!(result.as_ref().is_err_and(|e| e.contains("as REQUEST BEGIN may have replaced the connection (Pro*COBOL Programmer's Guide 26, 5.10) in whose session a BFILE was opened")), "{result:?}");
    assert_eq!(run(&other, &format!("SQL{{REQUEST BEGIN}}. SQL{{LOB FILE CLOSE ALL}}. {shown}")), ok(unopened));
    // The texts were measured with NLS_LANG in AMERICAN: in another language each statement is
    // refused before it is done, and before the program shows anything after it.
    let japanese = |toml: &str| format!("environment = {{ NLS_LANG = \"JAPANESE_JAPAN.AL32UTF8\" }}\n{toml}");
    let refused = |toml: &str, procedure: &str, code: &str, message: &str| {
        let (out, result) = run(&japanese(toml), procedure);
        let failed = result.unwrap_err();
        assert_eq!(out, "", "{failed}");
        let why = format!(", as the database gives ORA-{code} for it (PL/SQL Packages and Types Reference 19, DBMS_LOB; Pro*COBOL Programmer's Guide 10.2, 13-4): Oracle Database Free 23.26.4 gave \"{message}\" with NLS_LANG in AMERICAN; its text in JAPANESE, which NLS_LANG asks for, was not measured");
        assert!(failed.contains(&why), "{failed}");
    };
    refused(files, "SQL{LOB FILE CLOSE ALL}. DISPLAY 'NOT REFUSED'.", "22289", "ORA-22289: cannot perform FILECLOSEALL operation on an unopened file or LOB");
    refused(blob, &none.replace(shown, "DISPLAY 'NOT REFUSED'."), "21560", "ORA-21560: argument at position 3 is null, invalid, or out of range");
}

/// COPY and LOAD FROM FILE of an amount of 0 (T0481): DBMS_LOB.COPY and LOADFROMFILE, their
/// equivalents (Pro*COBOL Programmer's Guide 10.2, 13-4, Table 13-1), raise INVALID_ARGVAL, ORA-21560,
/// for an amount below 1 (PL/SQL Packages and Types Reference 19, DBMS_LOB: COPY GUID-092C14BA,
/// LOADFROMFILE GUID-25F5EE35, Rules and Limits GUID-4D20E628), and on Oracle Database Free 23.26.4
/// did so before ORA-22920 of a row not locked, ORA-22294 of a LOB opened READ ONLY and ORA-22289 of
/// a file which does not exist (apps/cobaltite-cli/tests/oracle.rs, `lob_points_measured_usq006_usq007_usq008`).
/// Then FILE CLOSE ALL after COMMIT or ROLLBACK ... RELEASE, which logs off (3-11, 3-12), and before CONNECT:
/// refused.
fn lob_amount_zero(run: &dyn Fn(&str, &str) -> (String, Result<i32, String>), files: &str, blob: &str, none: &str, clob: &str, select: &str, shown: &str) {
    let ok = |out: &str| (out.to_string(), Ok::<i32, String>(0));
    let zero = "-0000021560 72000 ORA-21560: argument at position 3 is null, invalid, or out of range\n";
    let refused = |toml: &str, procedure: &str, why: &str| {
        let (out, result) = run(toml, procedure);
        let failed = result.unwrap_err();
        assert_eq!(out, "", "{failed}");
        assert!(failed.contains(why), "{why}: {failed}");
    };
    // LOAD of an amount of 0: also into a LOB opened READ ONLY, into a row not locked, and of a file
    // which is not in `bfiles`, that is, which does not exist.
    assert_eq!(run(blob, &none.replace("FOR UPDATE}.", "FOR UPDATE}. SQL{LOB OPEN :A-BLOB READ ONLY}.")), ok(zero));
    assert_eq!(run(blob, &none.replace(" FOR UPDATE}", "}")), ok(zero));
    assert_eq!(run(&blob.replace("filename = 'a.txt'", "filename = 'b.txt'"), none), ok(zero));
    // COPY of an amount of 0: the same, and the target is as it was.
    let copy = |amount: u32, between: &str| {
        format!(
            "{select} SQL{{ALLOCATE :B-CLOB}}. SQL{{SELECT C INTO :B-CLOB FROM T FOR UPDATE}}. {between} MOVE {amount} TO AMT.
            SQL{{LOB COPY :AMT FROM :A-CLOB TO :B-CLOB}}. {shown} SQL{{LOB DESCRIBE :B-CLOB GET LENGTH INTO :LEN}}. DISPLAY LEN."
        )
    };
    let unchanged = format!("{zero}+000000011\n");
    assert_eq!(run(clob, &copy(0, "")), ok(&unchanged));
    assert_eq!(run(clob, &copy(0, "SQL{LOB OPEN :B-CLOB READ ONLY}.")), ok(&unchanged));
    assert_eq!(run(clob, &copy(0, "").replace("INTO :B-CLOB FROM T FOR UPDATE", "INTO :B-CLOB FROM T")), ok(&unchanged));
    // Of more than 0 into a LOB opened READ ONLY or a row not locked: refused by default, the points USQ060 and USQ061
    // (`lob_read_only_and_unlocked`, T0508).
    refused(clob, &copy(2, "SQL{LOB OPEN :B-CLOB READ ONLY}."), "is open READ ONLY");
    refused(clob, &copy(2, "").replace("INTO :B-CLOB FROM T FOR UPDATE", "INTO :B-CLOB FROM T"), "is not locked");
    // The empty LOB which ALLOCATE gave is still the point USQ004, with an amount of 0 too, at each level.
    let allocated_copy = format!("{select} SQL{{ALLOCATE :B-CLOB}}. MOVE 0 TO AMT. SQL{{LOB COPY :AMT FROM :A-CLOB TO :B-CLOB}}. DISPLAY 'NOT REFUSED'.");
    let allocated_load = none.replace(" SQL{SELECT B INTO :A-BLOB FROM T FOR UPDATE}.", "").replace(shown, "DISPLAY 'NOT REFUSED'.");
    for argument in [None, Some("USQ=unguaranteed")] {
        for (toml, procedure) in [(clob, &allocated_copy), (blob, &allocated_load)] {
            let (out, result) = match argument {
                Some(a) => with_unspecified(a, || run(toml, procedure)),
                None => run(toml, procedure),
            };
            let failed = result.unwrap_err();
            assert_eq!(out, "", "{failed}");
            assert!(failed.ends_with(&unspecified_text("USQ004", argument)), "{argument:?}: {failed}");
        }
    }
    // The text was measured with NLS_LANG in AMERICAN: in another language COPY is refused before it is done.
    let japanese = format!("environment = {{ NLS_LANG = \"JAPANESE_JAPAN.AL32UTF8\" }}\n{clob}");
    let why = "as the database gives ORA-21560 for it (PL/SQL Packages and Types Reference 19, DBMS_LOB; Pro*COBOL Programmer's Guide 10.2, 13-4): Oracle Database Free 23.26.4 gave \"ORA-21560: argument at position 3 is null, invalid, or out of range\" with NLS_LANG in AMERICAN";
    refused(&japanese, &copy(0, "").replace(shown, "DISPLAY 'NOT REFUSED'."), why);
    // FILE CLOSE ALL after RELEASE, with a BFILE opened before or not, and before CONNECT: refused, USQ067
    // (`statements_after_release_3_11_3_12`); after
    // CONNECT the new session has none open (ORA-22289).
    let other = format!("other-sql = {{ sqlcode = 0 }}\n{files}");
    let set = "MOVE 'LOB_DIR' TO DIR-ARR. MOVE 7 TO DIR-LEN. MOVE 'a.txt' TO FNAME-ARR. MOVE 5 TO FNAME-LEN.
        SQL{ALLOCATE :A-BFILE}. SQL{LOB FILE SET :A-BFILE DIRECTORY = :DIR, FILENAME = :FNAME}.";
    let logged_off = "as COMMIT or ROLLBACK ... RELEASE logged off the database (Pro*COBOL Programmer's Guide 10.2, 3-11, 3-12) and no CONNECT followed";
    refused(&other, &format!("{set} SQL{{LOB OPEN :A-BFILE READ ONLY}}. SQL{{COMMIT WORK RELEASE}}. SQL{{LOB FILE CLOSE ALL}}. DISPLAY 'NOT REFUSED'."), logged_off);
    refused(&other, "SQL{ROLLBACK WORK RELEASE}. SQL{LOB FILE CLOSE ALL}. DISPLAY 'NOT REFUSED'.", logged_off);
    let unopened = "-0000022289 99999 ORA-22289: cannot perform FILECLOSEALL operation on an unopened file o\n";
    let again = format!("{set} SQL{{LOB OPEN :A-BFILE READ ONLY}}. SQL{{COMMIT WORK RELEASE}}. SQL{{CONNECT :DIR IDENTIFIED BY :FNAME}}. SQL{{LOB FILE CLOSE ALL}}. {shown}");
    assert_eq!(run(&other, &again), ok(unopened));
}

/// COPY and LOAD FROM FILE of more than 0 into a LOB opened READ ONLY or into a row which is not locked
/// (T0508): errors which the manual does not name (Pro*COBOL Programmer's Guide 10.2, 13-5, 13-15), nor
/// DBMS_LOB, the equivalent (13-4; PL/SQL Packages and Types Reference 19, DBMS_LOB, OPEN GUID-28A86576
/// "an error is returned", Operational Notes GUID-04F68159 "you must lock the row"). The points USQ060
/// and USQ061: refused by default and with unguaranteed; `measured` takes ORA-22294 and ORA-22920, which
/// Oracle Database Free 23.26.4 gave (apps/cobaltite-cli/tests/oracle.rs, `lob_points_measured_usq060_usq061`),
/// the mode before the lock and after ORA-22289 of a BFILE which is not open, for COPY also from an offset after
/// the end of the source, before ORA-22994 (13-10 says only that reaching its end is no error;
/// `lob_after_the_end_of_the_source`). USQ062: a temporary LOB opened READ ONLY,
/// ORA-24823, before ORA-22289. A row which another statement of the session's transaction may have
/// locked is refused at every level.
fn lob_read_only_and_unlocked(run: &dyn Fn(&str, &str) -> (String, Result<i32, String>), blob: &str, clob: &str, select: &str, shown: &str) {
    let ok = |out: &str| (out.to_string(), Ok::<i32, String>(0));
    let refused = |toml: &str, procedure: &str, code: &str, argument: Option<&str>| {
        let (out, result) = match argument {
            Some(a) => with_unspecified(a, || run(toml, procedure)),
            None => run(toml, procedure),
        };
        let failed = result.unwrap_err();
        assert_eq!(out, "", "{failed}");
        assert!(failed.ends_with(&unspecified_text(code, argument)), "{code} {argument:?}: {failed}");
        failed
    };
    let measured = |toml: &str, procedure: &str, argument: &str, code: &str| {
        let (out, result) = with_unspecified(argument, || run(toml, procedure));
        let reached: Vec<String> = cobaltite_interp::reached().reached.iter().map(|r| r.notice.code.clone()).collect();
        assert_eq!(reached, [code], "{argument}: {out} {result:?}");
        (out, result)
    };
    let everywhere = |toml: &str, procedure: &str, why: &str| {
        for argument in [None, Some("USQ=measured"), Some("USQ=unguaranteed")] {
            let (out, result) = match argument {
                Some(a) => with_unspecified(a, || run(toml, procedure)),
                None => run(toml, procedure),
            };
            let failed = result.unwrap_err();
            assert_eq!(out, "", "{failed}");
            assert!(failed.contains(why), "{argument:?}: {failed}");
            assert!(!failed.contains("USQ060") && !failed.contains("USQ061"), "{argument:?}: {failed}");
        }
    };
    // COPY of 2 into the CLOB of :B-CLOB, of a row locked by FOR UPDATE or not, with what comes between.
    // The source is got without FOR UPDATE, which may lock the row of :B-CLOB too (below).
    let copy = |locked: bool, between: &str, from: u32| {
        let lock = if locked { " FOR UPDATE" } else { "" };
        let source = select.replace(" FOR UPDATE", "");
        format!(
            "{source} SQL{{ALLOCATE :B-CLOB}}. SQL{{SELECT C INTO :B-CLOB FROM T{lock}}}. {between} MOVE 2 TO AMT. MOVE {from} TO OFF.
            SQL{{LOB COPY :AMT FROM :A-CLOB AT :OFF TO :B-CLOB}}. {shown} SQL{{LOB DESCRIBE :B-CLOB GET LENGTH, ISOPEN INTO :LEN, :ISO}}. DISPLAY LEN ISO."
        )
    };
    let read_only = "SQL{LOB OPEN :B-CLOB READ ONLY}.";
    let read_only_written = "-0000022294 99999 ORA-22294: cannot update a LOB opened in read-only mode\n";
    let not_locked = "-0000022920 99999 ORA-22920: row containing the LOB value is not locked prior to update\n";
    // USQ060: the LOB stays open and as it was.
    let into_read_only = copy(true, read_only, 1);
    refused(clob, &into_read_only, "USQ060", None);
    refused(clob, &into_read_only, "USQ060", Some("USQ060=unguaranteed"));
    assert_eq!(measured(clob, &into_read_only, "USQ060=measured", "USQ060"), ok(&format!("{read_only_written}+000000011+000000001\n")));
    // USQ061: as it was.
    let unlocked = copy(false, "", 1);
    refused(clob, &unlocked, "USQ061", None);
    refused(clob, &unlocked, "USQ061", Some("USQ061=unguaranteed"));
    assert_eq!(measured(clob, &unlocked, "USQ061=measured", "USQ061"), ok(&format!("{not_locked}+000000011+000000000\n")));
    // Both: the mode first, by default and at measured.
    let both = copy(false, read_only, 1);
    refused(clob, &both, "USQ060", None);
    assert_eq!(measured(clob, &both, "USQ=measured", "USQ060"), ok(&format!("{read_only_written}+000000011+000000001\n")));
    // Another statement of the transaction which may have locked the row, before or after the LOB was got:
    // the database looks at the lock of the row, so it is refused at every level; not after COMMIT ended it.
    let other = format!("other-sql = {{ sqlcode = 0 }}\n{clob}");
    let maybe = "by the statement which got it, but another statement of the transaction may have locked it, and the database looks at the lock of the row when the LOB is written";
    let locked_before = unlocked.replacen("SQL{SELECT C INTO :A-CLOB FROM T}", "SQL{SELECT C INTO :A-CLOB FROM T FOR UPDATE}", 1);
    assert_ne!(locked_before, unlocked);
    everywhere(&other, &locked_before.replace(shown, "DISPLAY 'NOT REFUSED'."), maybe);
    everywhere(&other, &copy(false, "SQL{UPDATE T SET K = 1}.", 1).replace(shown, "DISPLAY 'NOT REFUSED'."), maybe);
    let committed = format!("SQL{{UPDATE T SET K = 1}}. SQL{{COMMIT}}. {unlocked}");
    assert_eq!(measured(&other, &committed, "USQ061=measured", "USQ061"), ok(&format!("{not_locked}+000000011+000000000\n")));
    // Opened READ ONLY, the lock does not matter.
    let both_maybe = copy(false, read_only, 1).replacen("SQL{SELECT C INTO :A-CLOB FROM T}", "SQL{SELECT C INTO :A-CLOB FROM T FOR UPDATE}", 1);
    assert_eq!(measured(&other, &both_maybe, "USQ060=measured", "USQ060"), ok(&format!("{read_only_written}+000000011+000000001\n")));
    // ROLLBACK ends it too; ROLLBACK TO a savepoint does not.
    let rolled_back = format!("SQL{{UPDATE T SET K = 1}}. SQL{{ROLLBACK}}. {unlocked}");
    assert_eq!(measured(&other, &rolled_back, "USQ061=measured", "USQ061"), ok(&format!("{not_locked}+000000011+000000000\n")));
    // REQUEST BEGIN keeps the transaction unless the connection cannot be used (26, 5.10): still refused (T0523);
    // REQUEST END rolls it back.
    everywhere(&other, &format!("SQL{{UPDATE T SET K = 1}}. SQL{{REQUEST BEGIN}}. {}", unlocked.replace(shown, "DISPLAY 'NOT REFUSED'.")), maybe);
    let ended = format!("SQL{{UPDATE T SET K = 1}}. SQL{{REQUEST END}}. {unlocked}");
    assert_eq!(measured(&other, &ended, "USQ061=measured", "USQ061"), ok(&format!("{not_locked}+000000011+000000000\n")));
    let to_savepoint = format!("SQL{{SAVEPOINT S1}}. SQL{{UPDATE T SET K = 1}}. SQL{{ROLLBACK TO SAVEPOINT S1}}. {}", unlocked.replace(shown, "DISPLAY 'NOT REFUSED'."));
    everywhere(&other, &to_savepoint, maybe);
    // Each runtime context has its own connection (12-6): COMMIT in another one does not end it.
    let contexts = format!(
        "SQL{{CONTEXT ALLOCATE :CTX1}}. SQL{{CONTEXT ALLOCATE :CTX2}}. SQL{{CONTEXT USE :CTX1}}. SQL{{UPDATE T SET K = 1}}.
        SQL{{CONTEXT USE :CTX2}}. SQL{{COMMIT}}. SQL{{CONTEXT USE :CTX1}}. {}",
        unlocked.replace(shown, "DISPLAY 'NOT REFUSED'.")
    );
    everywhere(&other, &contexts, maybe);
    // COPY from the offset 20, after the end of the source: the same points, which come before ORA-22994 (13-10 says
    // only that reaching the end of the source is no error; `lob_after_the_end_of_the_source`).
    refused(clob, &copy(true, read_only, 20), "USQ060", None);
    assert_eq!(measured(clob, &copy(true, read_only, 20), "USQ060=measured", "USQ060"), ok(&format!("{read_only_written}+000000011+000000001\n")));
    refused(clob, &copy(false, "", 20), "USQ061", None);
    assert_eq!(measured(clob, &copy(false, "", 20), "USQ061=measured", "USQ061"), ok(&format!("{not_locked}+000000011+000000000\n")));
    // USQ062: a temporary LOB opened READ ONLY; ORA-24823, and it stays open and empty.
    let temporary = format!("{select} SQL{{ALLOCATE :B-CLOB}}. SQL{{LOB CREATE TEMPORARY :B-CLOB}}. {read_only} MOVE 2 TO AMT. SQL{{LOB COPY :AMT FROM :A-CLOB TO :B-CLOB}}. {shown} SQL{{LOB DESCRIBE :B-CLOB GET LENGTH, ISOPEN INTO :LEN, :ISO}}. DISPLAY LEN ISO.");
    let temporary_written = "-0000024823 99999 ORA-24823: The write operation is not allowed for read-only LOB\n";
    refused(clob, &temporary, "USQ062", None);
    refused(clob, &temporary, "USQ062", Some("USQ062=unguaranteed"));
    assert_eq!(measured(clob, &temporary, "USQ062=measured", "USQ062"), ok(&format!("{temporary_written}+000000000+000000001\n")));
    // LOAD of 2 from the BFILE, opened or not, into the BLOB of :A-BLOB.
    let load = |opened: bool, locked: bool, between: &str, from: u32| {
        let open = if opened { "SQL{LOB OPEN :A-BFILE READ ONLY}." } else { "" };
        let lock = if locked { " FOR UPDATE" } else { "" };
        format!(
            "MOVE 'LOB_DIR' TO DIR-ARR. MOVE 7 TO DIR-LEN. MOVE 'a.txt' TO FNAME-ARR. MOVE 5 TO FNAME-LEN.
            SQL{{ALLOCATE :A-BFILE}}. SQL{{LOB FILE SET :A-BFILE DIRECTORY = :DIR, FILENAME = :FNAME}}. {open}
            SQL{{ALLOCATE :A-BLOB}}. SQL{{SELECT B INTO :A-BLOB FROM T{lock}}}. {between} MOVE 2 TO AMT. MOVE {from} TO OFF.
            SQL{{LOB LOAD :AMT FROM FILE :A-BFILE AT :OFF INTO :A-BLOB}}. {shown} SQL{{LOB DESCRIBE :A-BLOB GET LENGTH INTO :LEN}}. DISPLAY LEN."
        )
    };
    let blob_read_only = "SQL{LOB OPEN :A-BLOB READ ONLY}.";
    let loaded_read_only = load(true, true, blob_read_only, 1);
    refused(blob, &loaded_read_only, "USQ060", None);
    assert_eq!(measured(blob, &loaded_read_only, "USQ060=measured", "USQ060"), ok(&format!("{read_only_written}+000000002\n")));
    let loaded_unlocked = load(true, false, "", 1);
    refused(blob, &loaded_unlocked, "USQ061", None);
    assert_eq!(measured(blob, &loaded_unlocked, "USQ061=measured", "USQ061"), ok(&format!("{not_locked}+000000002\n")));
    assert_eq!(measured(blob, &load(true, false, blob_read_only, 1), "USQ=measured", "USQ060"), ok(&format!("{read_only_written}+000000002\n")));
    // A BFILE which is not open: ORA-22289 of USQ008 comes first, into a LOB opened READ ONLY or a row not
    // locked, also while USQ060 and USQ061 are refused.
    let unopened = "-0000022289 99999 ORA-22289: cannot perform LOADFROMFILE operation on an unopened file o\n+000000002\n";
    assert_eq!(measured(blob, &load(false, true, blob_read_only, 1), "USQ008=measured", "USQ008"), ok(unopened));
    assert_eq!(measured(blob, &load(false, false, "", 1), "USQ008=measured", "USQ008"), ok(unopened));
    // LOAD from the offset 20, after the end of the file: ORA-22994 comes before the lock and the mode
    // (`lob_after_the_end_of_the_source`).
    // USQ062 into a temporary BLOB, also from a BFILE which is not open, as ORA-24823 came before ORA-22289.
    let temporary_load = |opened: bool| load(opened, true, "SQL{LOB CREATE TEMPORARY :A-BLOB}. SQL{LOB OPEN :A-BLOB READ ONLY}.", 1);
    refused(blob, &temporary_load(true), "USQ062", None);
    let temporary_loaded = format!("{temporary_written}+000000000\n");
    assert_eq!(measured(blob, &temporary_load(true), "USQ062=measured", "USQ062"), ok(&temporary_loaded));
    assert_eq!(measured(blob, &temporary_load(false), "USQ=measured", "USQ062"), ok(&temporary_loaded));
    // The texts were measured with NLS_LANG in AMERICAN: in another language the place refuses at measured too.
    let japanese = format!("environment = {{ NLS_LANG = \"JAPANESE_JAPAN.AL32UTF8\" }}\n{clob}");
    for (procedure, code, message) in [(&into_read_only, "USQ060", read_only_written), (&unlocked, "USQ061", not_locked)] {
        let (out, result) = with_unspecified(&format!("{code}=measured"), || run(&japanese, procedure));
        let failed = result.unwrap_err();
        assert_eq!(out, "", "{failed}");
        let text = &message[18..message.len() - 1];
        assert!(failed.ends_with(&format!("({code}: Oracle Database Free 23.26.4 gave \"{text}\" with NLS_LANG in AMERICAN; its text in JAPANESE, which NLS_LANG asks for, was not measured)")), "{failed}");
        assert!(cobaltite_interp::reached().reached.is_empty());
    }
    // ERASE, TRIM and WRITE into a LOB opened READ ONLY, which were not measured, stay refused at every level.
    let trimmed = format!("{select} SQL{{LOB OPEN :A-CLOB READ ONLY}}. MOVE 1 TO LEN. SQL{{LOB TRIM :A-CLOB TO :LEN}}. DISPLAY 'NOT REFUSED'.");
    everywhere(clob, &trimmed, "as the LOB of :A-CLOB is open READ ONLY: the manual says that this is an error, but not which (Pro*COBOL Programmer's Guide 10.2, 13-15)");
}

/// OPEN READ WRITE of a LOB of a table whose row the statement which got it did not lock (T0523): the
/// database gives ORA-22292 when it is opened so "before a transaction was started" (Database Error Messages
/// 19, 84-11; 10.2, 14-43), the same at every level, as no point stands for it. Measured on Oracle Database
/// Free 23.26.4 (apps/cobaltite-cli/tests/oracle.rs, `lob_open_read_write_without_transaction_84_11`): also
/// after SAVEPOINT and when the LOB is open READ ONLY already, before ORA-22293 (USQ007); a temporary LOB opens
/// READ WRITE without a transaction. After a statement which may lock rows, whether the transaction locked
/// one only the database knows: refused at every level; COMMIT ends that transaction.
fn lob_open_read_write_without_transaction(run: &dyn Fn(&str, &str) -> (String, Result<i32, String>), clob: &str, select: &str, shown: &str) {
    let ok = |out: &str| (out.to_string(), Ok::<i32, String>(0));
    let unlocked = select.replace(" FOR UPDATE", "");
    assert_ne!(unlocked, select);
    let other = format!("other-sql = {{ sqlcode = 0 }}\n{clob}");
    let opened = |before: &str, between: &str| {
        format!("{before} {unlocked} {between} SQL{{LOB OPEN :A-CLOB READ WRITE}}. {shown} SQL{{LOB DESCRIBE :A-CLOB GET ISOPEN INTO :ISO}}. DISPLAY ISO.")
    };
    let no_transaction = "-0000022292 99999 ORA-22292: cannot open a LOB in read/write mode without a transaction\n";
    let at_each_level = |toml: &str, procedure: &str, expected: (String, Result<i32, String>)| {
        assert_eq!(run(toml, procedure), expected, "default");
        for argument in ["USQ=measured", "USQ=unguaranteed"] {
            assert_eq!(with_unspecified(argument, || run(toml, procedure)), expected, "{argument}");
            assert!(cobaltite_interp::reached().reached.is_empty(), "{argument}");
        }
    };
    // With no transaction, and after SAVEPOINT, which locks no row: ORA-22292, and the LOB is not open.
    at_each_level(&other, &opened("", ""), ok(&format!("{no_transaction}+000000000\n")));
    at_each_level(&other, &opened("SQL{SAVEPOINT S1}.", ""), ok(&format!("{no_transaction}+000000000\n")));
    // Opened READ ONLY already: ORA-22292 before ORA-22293 of USQ007, and it stays open.
    at_each_level(&other, &opened("", "SQL{LOB OPEN :A-CLOB READ ONLY}."), ok(&format!("{no_transaction}+000000001\n")));
    // After an UPDATE and COMMIT, which ended its transaction: ORA-22292.
    at_each_level(&other, &opened("SQL{UPDATE T SET K = 1}. SQL{COMMIT}.", ""), ok(&format!("{no_transaction}+000000000\n")));
    // Locked by FOR UPDATE: opened; a temporary LOB too, with no transaction.
    let locked = format!("{select} SQL{{LOB OPEN :A-CLOB READ WRITE}}. DISPLAY SQLCODE. SQL{{LOB DESCRIBE :A-CLOB GET ISOPEN INTO :ISO}}. DISPLAY ISO.");
    assert_eq!(run(clob, &locked), ok("+0000000000\n+000000001\n"));
    let temporary = format!("SQL{{ALLOCATE :B-CLOB}}. SQL{{LOB CREATE TEMPORARY :B-CLOB}}. SQL{{LOB OPEN :B-CLOB READ WRITE}}. DISPLAY SQLCODE. SQL{{LOB DESCRIBE :B-CLOB GET ISOPEN INTO :ISO}}. DISPLAY ISO.");
    assert_eq!(run(clob, &temporary), ok("+0000000000\n+000000001\n"));
    // After an UPDATE, which may have locked a row, and before COMMIT: refused at every level, before it is done.
    let maybe = "as the row of the LOB of :A-CLOB is not locked by the statement which got it, and the database opens a LOB READ WRITE only in a transaction which changed or locked a row (Database Error Messages 19, 84-11; measured on Oracle Database Free 23.26.4): another statement of the transaction may have, but whether it did only the database knows";
    let updated = opened("SQL{UPDATE T SET K = 1}.", "").replace(shown, "DISPLAY 'NOT REFUSED'.");
    for argument in [None, Some("USQ=measured"), Some("USQ=unguaranteed")] {
        let (out, result) = match argument {
            Some(a) => with_unspecified(a, || run(&other, &updated)),
            None => run(&other, &updated),
        };
        let failed = result.unwrap_err();
        assert_eq!(out, "", "{failed}");
        assert!(failed.contains(maybe), "{argument:?}: {failed}");
    }
    // REQUEST BEGIN replaces the connection only when it cannot be used (Pro*COBOL Programmer's Guide 26, 5.10): else the
    // transaction of the UPDATE goes on, so it is refused at every level; REQUEST END rolls it back: ORA-22292.
    let begun = opened("SQL{UPDATE T SET K = 1}. SQL{REQUEST BEGIN}.", "").replace(shown, "DISPLAY 'NOT REFUSED'.");
    for argument in [None, Some("USQ=measured"), Some("USQ=unguaranteed")] {
        let (out, result) = match argument {
            Some(a) => with_unspecified(a, || run(&other, &begun)),
            None => run(&other, &begun),
        };
        let failed = result.unwrap_err();
        assert_eq!(out, "", "{failed}");
        assert!(failed.contains(maybe), "{argument:?}: {failed}");
    }
    at_each_level(&other, &opened("SQL{UPDATE T SET K = 1}. SQL{REQUEST END}.", ""), ok(&format!("{no_transaction}+000000000\n")));
    // The text was measured with NLS_LANG in AMERICAN: in another language OPEN is refused before it is done.
    let japanese = format!("environment = {{ NLS_LANG = \"JAPANESE_JAPAN.AL32UTF8\" }}\n{other}");
    let (out, result) = run(&japanese, &opened("", "").replace(shown, "DISPLAY 'NOT REFUSED'."));
    let failed = result.unwrap_err();
    assert_eq!(out, "", "{failed}");
    assert!(failed.contains("as the database gives ORA-22292 for it (Database Error Messages 19, 84-11): Oracle Database Free 23.26.4 gave \"ORA-22292: cannot open a LOB in read/write mode without a transaction\" with NLS_LANG in AMERICAN; its text in JAPANESE"), "{failed}");
}

/// COPY and LOAD FROM FILE from an offset after the end of the source (T0524): ORA-22994, which the Database Error
/// Messages give when "the source offset for a LOB COPY or LOB LOADFROMFILE is beyond the end of the source LOB"
/// (19, 84-38); the guide says only that reaching the end while copying or loading is no error (10.2, 13-10,
/// 13-14). The same at every level, as no point stands for it. Measured on Oracle Database Free 23.26.4
/// (apps/cobaltite-cli/tests/oracle.rs, `lob_copy_and_load_after_the_end_84_38`): COPY gives it after ORA-22294
/// and ORA-22920 of the target (USQ060, USQ061), and takes the offset 1 of an empty source, copying nothing and
/// writing no fillers after the end of the target; LOAD gives it also from the offset 1 of an empty file, after
/// ORA-24823 (USQ062) and ORA-22289 (USQ008), before ORA-22294 and ORA-22920. The target stays as it was.
fn lob_after_the_end_of_the_source(run: &dyn Fn(&str, &str) -> (String, Result<i32, String>), blob: &str, clob: &str, select: &str, shown: &str) {
    let ok = |out: &str| (out.to_string(), Ok::<i32, String>(0));
    let beyond = "-0000022994 99999 ORA-22994: source offset is beyond the end of the source LOB\n";
    let at_each_level = |toml: &str, procedure: &str, expected: (String, Result<i32, String>)| {
        assert_eq!(run(toml, procedure), expected, "default");
        for argument in ["USQ=measured", "USQ=unguaranteed"] {
            assert_eq!(with_unspecified(argument, || run(toml, procedure)), expected, "{argument}");
            assert!(cobaltite_interp::reached().reached.is_empty(), "{argument}");
        }
    };
    // COPY of 2 from the offset `from` of :A-CLOB, HELLO WORLD or empty, into :B-CLOB, HELLO WORLD of a row locked, at its
    // offset 20, after its end.
    let copy = |from: u32, shown: &str| {
        format!(
            "{select} SQL{{ALLOCATE :B-CLOB}}. SQL{{SELECT C INTO :B-CLOB FROM T FOR UPDATE}}. MOVE 2 TO AMT. MOVE {from} TO OFF. MOVE 20 TO LEN.
            SQL{{LOB COPY :AMT FROM :A-CLOB AT :OFF TO :B-CLOB AT :LEN}}. {shown} SQL{{LOB DESCRIBE :B-CLOB GET LENGTH INTO :LEN}}. DISPLAY LEN."
        )
    };
    at_each_level(clob, &copy(12, shown), ok(&format!("{beyond}+000000011\n")));
    at_each_level(clob, &copy(20, shown), ok(&format!("{beyond}+000000011\n")));
    // From the last character: it is copied, with fillers before it.
    assert_eq!(run(clob, &copy(11, "DISPLAY SQLCODE.")), ok("+0000000000\n+000000020\n"));
    // An empty source: from its offset 1 nothing is copied, and no fillers are written; from its offset 2 ORA-22994.
    let empty = format!("{}{clob}", answer("SELECT C INTO :A-CLOB FROM E", "rows = [['']]\nrepeat = true"));
    let from_empty = |from: u32, shown: &str| copy(from, shown).replacen("FROM T FOR UPDATE", "FROM E", 1);
    assert_ne!(from_empty(1, ""), copy(1, ""));
    at_each_level(&empty, &from_empty(1, "DISPLAY SQLCODE."), ok("+0000000000\n+000000011\n"));
    at_each_level(&empty, &from_empty(2, shown), ok(&format!("{beyond}+000000011\n")));
    // LOAD of 2 from the offset `from` of the BFILE, FILE DATA, opened or not, into the BLOB of :A-BLOB, 0102.
    let load = |opened: bool, from: u32, between: &str| {
        let open = if opened { "SQL{LOB OPEN :A-BFILE READ ONLY}." } else { "" };
        format!(
            "MOVE 'LOB_DIR' TO DIR-ARR. MOVE 7 TO DIR-LEN. MOVE 'a.txt' TO FNAME-ARR. MOVE 5 TO FNAME-LEN.
            SQL{{ALLOCATE :A-BFILE}}. SQL{{LOB FILE SET :A-BFILE DIRECTORY = :DIR, FILENAME = :FNAME}}. {open}
            SQL{{ALLOCATE :A-BLOB}}. SQL{{SELECT B INTO :A-BLOB FROM T FOR UPDATE}}. {between} MOVE 2 TO AMT. MOVE {from} TO OFF.
            SQL{{LOB LOAD :AMT FROM FILE :A-BFILE AT :OFF INTO :A-BLOB}}. {shown} SQL{{LOB DESCRIBE :A-BLOB GET LENGTH INTO :LEN}}. DISPLAY LEN."
        )
    };
    let loaded_beyond = ok(&format!("{beyond}+000000002\n"));
    at_each_level(blob, &load(true, 10, ""), loaded_beyond.clone());
    at_each_level(blob, &load(true, 20, ""), loaded_beyond.clone());
    // Before a LOB opened READ ONLY and a row not locked, so not USQ060 or USQ061.
    at_each_level(blob, &load(true, 20, "SQL{LOB OPEN :A-BLOB READ ONLY}."), loaded_beyond.clone());
    at_each_level(blob, &load(true, 20, "").replace(" FOR UPDATE}", "}"), loaded_beyond.clone());
    // An empty file: also from its offset 1.
    let empty_file = blob.replace("content = 'FILE DATA'", "content = ''");
    assert_ne!(empty_file, blob);
    at_each_level(&empty_file, &load(true, 1, ""), loaded_beyond);
    // After a BFILE which is not open (USQ008) and a temporary LOB opened READ ONLY (USQ062): those points.
    let reached = |toml: &str, procedure: &str, code: &str| {
        let failed = run(toml, procedure).1.unwrap_err();
        assert!(failed.ends_with(&unspecified_text(code, None)), "{code}: {failed}");
    };
    reached(blob, &load(false, 20, ""), "USQ008");
    reached(blob, &load(true, 20, "SQL{LOB CREATE TEMPORARY :A-BLOB}. SQL{LOB OPEN :A-BLOB READ ONLY}."), "USQ062");
    // The text was measured with NLS_LANG in AMERICAN: in another language the statement is refused before it is done.
    let japanese = format!("environment = {{ NLS_LANG = \"JAPANESE_JAPAN.AL32UTF8\" }}\n{clob}");
    let (out, result) = run(&japanese, &copy(12, "DISPLAY 'NOT REFUSED'."));
    let failed = result.unwrap_err();
    assert_eq!(out, "", "{failed}");
    assert!(failed.contains("as the database gives ORA-22994 for it (Database Error Messages 19, 84-38): Oracle Database Free 23.26.4 gave \"ORA-22994: source offset is beyond the end of the source LOB\" with NLS_LANG in AMERICAN; its text in JAPANESE"), "{failed}");
}

/// T0508: a dynamic statement of which only part of the text is known may have locked the row (an UPDATE
/// does, PL/SQL Packages and Types Reference 19, DBMS_LOB, Operational Notes GUID-04F68159), so COPY into
/// a LOB which the statement that got it did not lock (Pro*COBOL Programmer's Guide 10.2, 13-5) is refused
/// at every level, not taken as USQ061 at measured.
#[test]
fn lob_lock_after_a_text_known_in_part_13_5() {
    let program = |procedure: &str| {
        let procedure = procedure.replace("SQL{", "EXEC SQL ").replace('}', " END-EXEC");
        format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{SQLCA}\n01 Q PIC X(60). 01 A-CLOB SQL-CLOB. 01 B-CLOB SQL-CLOB. 01 AMT PIC S9(9) COMP.
LINKAGE SECTION.\n01 W PIC X(10).\nPROCEDURE DIVISION USING W.\n{procedure}\n"
        )
    };
    let options = || Some(OracleOptions::of(&[&Vec::<String>::new()]).unwrap());
    let toml = format!("other-sql = {{ sqlcode = 0 }}\n{}", answer("SELECT C INTO ...", "rows = [['HELLO WORLD']]\nrepeat = true"));
    let copy = "SQL{ALLOCATE :A-CLOB}. SQL{SELECT C INTO :A-CLOB FROM T}. SQL{ALLOCATE :B-CLOB}. SQL{SELECT C INTO :B-CLOB FROM T}.
        MOVE 2 TO AMT. SQL{LOB COPY :AMT FROM :A-CLOB TO :B-CLOB}. DISPLAY 'NOT REFUSED'.";
    let partial = format!("MOVE 'UPDATE T SET K = ' TO Q. MOVE W TO Q(18:10). SQL{{EXECUTE IMMEDIATE :Q}}. {copy}");
    let maybe = "by the statement which got it, but another statement of the transaction may have locked it";
    for argument in ["USQ=refuse", "USQ061=measured", "USQ=unguaranteed"] {
        let (out, result, _) = with_unspecified(argument, || outcome_with(&toml, &program(&partial), options()));
        let failed = result.unwrap_err();
        assert_eq!(out, "", "{argument}: {failed}");
        assert!(failed.contains(maybe) && !failed.contains("USQ061"), "{argument}: {failed}");
    }
    // Without it, USQ061 at measured.
    let (out, result, _) = with_unspecified("USQ061=measured", || outcome_with(&toml, &program(copy), options()));
    assert_eq!((out.as_str(), result), ("NOT REFUSED\n", Ok(0)));
}

/// Pro*COBOL: CALL "SQLGLM" gives the full message of the last error (G 8-9, 8-10), and
/// CALL "SQLGLS" the text, length and function code of the most recently parsed SQL statement
/// (G 8-16, 8-17).
#[test]
fn sqllib_diagnostics_of_pro_cobol() {
    let program = |declarations: &str, procedure: &str| {
        let procedure = procedure.replace("SQL{", "EXEC SQL ").replace('}', " END-EXEC.");
        format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{SQLCA}\n{declarations}\nPROCEDURE DIVISION.\n{procedure}")
    };
    let run = |toml: &str, declarations: &str, procedure: &str| {
        let (out, result, _) = outcome_for(toml, &program(declarations, procedure), true);
        (out, result)
    };
    let message = "0123456789".repeat(8);
    let toml = format!("other-sql = {{ sqlcode = -942, message = \"{message}\" }}\n");
    let decl = "01 MSG PIC X(100).
        01 MAX-SIZE PIC S9(9) COMP VALUE 100.
        01 MSG-LEN PIC S9(9) COMP.
        01 STMT PIC X(80).
        01 STMT-LEN PIC S9(9) COMP VALUE 80.
        01 FC PIC S9(9) COMP.";
    let procedure = "SQL{DELETE FROM T}.
        CALL \"SQLGLM\" USING MSG MAX-SIZE MSG-LEN.
        DISPLAY MSG-LEN '[' MSG(1:80) ']' SQLERRML SQLERRMC(1:70).
        MOVE 10 TO MAX-SIZE.
        CALL \"SQLGLM\" USING MSG MAX-SIZE MSG-LEN.
        DISPLAY MSG-LEN '[' MSG(1:10) ']'.
        CALL \"SQLGLS\" USING STMT STMT-LEN FC.
        DISPLAY STMT-LEN '[' STMT(1:13) ']' FC.";
    let n9 = |n: i32| format!("+{n:09}");
    let expected = format!("{}[{message}]+00070{}\n{}[0123456789]\n{}[DELETE FROM T]{}\n", n9(80), &message[..70], n9(10), n9(13), n9(9));
    assert_eq!(run(&toml, decl, procedure), (expected, Ok(0)));

    // After PREPARE, SQLGLS gives the text which was prepared (G 8-16).
    let toml = "other-sql = { sqlcode = 0 }\n";
    let procedure = "SQL{PREPARE S1 FROM 'SELECT NAME FROM CUST'}.
        CALL \"SQLGLS\" USING STMT STMT-LEN FC.
        DISPLAY STMT-LEN '[' STMT(1:21) ']' FC.";
    assert_eq!(run(toml, decl, procedure), (format!("{}[SELECT NAME FROM CUST]{}\n", n9(21), n9(4)), Ok(0)));

    // Before any SQL statement, STMLEN is 0 (G 8-17).
    let procedure = "CALL \"SQLGLS\" USING STMT STMT-LEN FC. DISPLAY STMT-LEN FC.";
    assert_eq!(run("", decl, procedure), (format!("{}{}\n", n9(0), n9(0)), Ok(0)));
}

/// Pro*COBOL: SQLERRMC "can store up to 70 characters" of the message and SQLERRML "holds the
/// length of the message text stored in SQLERRMC" (Pro*COBOL Programmer's Guide 19, 8.3.4.4,
/// 8-11), and CALL "SQLGLM" gives MSG-TEXT and MSG-LENGTH (10.2, 8-9, 8-10): all in bytes of the
/// character set of the client, that of NLS_LANG (12.2, 4-33), cut before a character.
#[test]
fn sqlerrmc_and_sqlglm_in_bytes_of_nls_lang() {
    let program = |procedure: &str| {
        let procedure = procedure.replace("SQL{", "EXEC SQL ").replace('}', " END-EXEC.");
        let decl = "01 MSG PIC X(100). 01 MAX-SIZE PIC S9(9) COMP VALUE 100. 01 MSG-LEN PIC S9(9) COMP.";
        format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{SQLCA}\n{decl}\nPROCEDURE DIVISION.\n{procedure}")
    };
    // A and 40 times あ: 81 bytes of JA16SJIS, 121 of UTF-8.
    let message = format!("A{}", "\u{3042}".repeat(40));
    let toml = |more: &str| format!("{more}other-sql = {{ sqlcode = -1, message = \"{message}\" }}\n");
    let japanese = "environment = { NLS_LANG = \"JAPANESE_JAPAN.JA16SJIS\" }\n";
    let procedure = "SQL{DELETE FROM T}.
        IF SQLERRML = 69 AND SQLERRMC(1:3) = X'4182A0' AND SQLERRMC(66:5) = X'82A082A020' DISPLAY 'SQLERRMC 69' END-IF.
        CALL \"SQLGLM\" USING MSG MAX-SIZE MSG-LEN.
        IF MSG-LEN = 81 AND MSG(80:3) = X'82A020' DISPLAY 'SQLGLM 81' END-IF.
        MOVE 10 TO MAX-SIZE.
        CALL \"SQLGLM\" USING MSG MAX-SIZE MSG-LEN.
        IF MSG-LEN = 9 AND MSG(1:10) = X'4182A082A082A082A020' DISPLAY 'SQLGLM 9' END-IF.";
    let (out, result, _) = outcome_for(&toml(japanese), &program(procedure), true);
    assert_eq!((out.as_str(), result), ("SQLERRMC 69\nSQLGLM 81\nSQLGLM 9\n", Ok(0)));
    // In AL32UTF8 the same message has 3 bytes a character: 1 + 23 * 3 = 70.
    let utf8 = "environment = { NLS_LANG = \"AMERICAN_AMERICA.AL32UTF8\" }\n";
    let (out, result, _) = outcome_for(&toml(utf8), &program("SQL{DELETE FROM T}. IF SQLERRML = 70 DISPLAY 'UTF-8 70' END-IF."), true);
    assert_eq!((out.as_str(), result), ("UTF-8 70\n", Ok(0)));
    // Without NLS_LANG the bytes of the message are not known.
    let (_, result, _) = outcome_for(&toml(""), &program("SQL{DELETE FROM T}."), true);
    let error = result.unwrap_err();
    assert!(error.starts_with("the description of the input does not tell NLS_LANG, the character set in which Pro*COBOL gives the text of host variables and of messages"), "{error}");
}

/// Pro*COBOL: CALL "SQLROWIDGET" USING context rowid puts into an allocated universal ROWID the
/// ROWID of the last row inserted, updated or selected in the runtime context (G 10.2, 4-27), which
/// `rowid` of the answer of that statement gives. The default context is in
/// `sqlrowidget_in_the_default_context_of_pro_cobol`.
#[test]
fn sqlrowidget_of_pro_cobol() {
    let program = |procedure: &str| {
        let procedure = procedure.replace("SQL{", "EXEC SQL ").replace('}', " END-EXEC.");
        let decl = "01 MY-ROWID SQL-ROWID. 01 CTX SQL-CONTEXT. 01 OTHER SQL-CONTEXT. 01 K PIC 9(4) VALUE 1. 01 PTR POINTER.";
        format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{SQLCA}\n{decl}\nPROCEDURE DIVISION.\n{procedure}")
    };
    let run = |toml: &str, procedure: &str| {
        let (out, result, _) = outcome_for(toml, &program(procedure), true);
        (out, result)
    };
    let toml = "other-sql = { sqlcode = 0 }
        [[sql]]
        statement = \"INSERT INTO T VALUES (:K)\"
        sqlcode = 0
        rowid = \"AAAR3sAAEAAAACXAAA\"
        [[sql]]
        statement = \"UPDATE T SET K = 2 WHERE ROWID = :MY-ROWID\"
        with = { 'MY-ROWID' = \"AAAR3sAAEAAAACXAAA\" }
        sqlcode = 0
        [[sql]]
        statement = \"SELECT K INTO :K FROM T WHERE K = 2\"
        rows = [[2]]
        rowid = \"AAAR3sAAEAAAACXAAB\"
        [[sql]]
        statement = \"DELETE FROM T WHERE ROWID = :MY-ROWID\"
        with = { 'MY-ROWID' = \"AAAR3sAAEAAAACXAAB\" }
        sqlcode = 0\n";
    let toml = toml.lines().map(str::trim).collect::<Vec<_>>().join("\n");
    // That of each context, which the statements of another one do not change.
    let procedure = "SQL{ALLOCATE :MY-ROWID}. SQL{CONTEXT ALLOCATE :CTX}. SQL{CONTEXT ALLOCATE :OTHER}.
        SQL{CONTEXT USE :CTX}. SQL{INSERT INTO T VALUES (:K)}.
        SQL{CONTEXT USE :OTHER}. SQL{SELECT K INTO :K FROM T WHERE K = 2}.
        SQL{CONTEXT USE DEFAULT}. SQL{COMMIT}.
        CALL \"SQLROWIDGET\" USING CTX MY-ROWID.
        SQL{CONTEXT USE :CTX}. SQL{UPDATE T SET K = 2 WHERE ROWID = :MY-ROWID}. DISPLAY 'UPDATED'.
        SQL{CONTEXT USE DEFAULT}.
        CALL \"SQLROWIDGET\" USING OTHER MY-ROWID.
        SQL{CONTEXT USE :OTHER}. SQL{DELETE FROM T WHERE ROWID = :MY-ROWID}. DISPLAY 'DELETED'.";
    assert_eq!(run(&toml, procedure), ("UPDATED\nDELETED\n".to_string(), Ok(0)));
    // An answer without `rowid`, a statement which found no row, and none before: the manual does
    // not tell what it gives then.
    let after = |first: &str| format!("SQL{{ALLOCATE :MY-ROWID}}. SQL{{CONTEXT ALLOCATE :CTX}}. SQL{{CONTEXT USE :CTX}}. {first} CALL \"SQLROWIDGET\" USING CTX MY-ROWID.");
    let failed = |toml: &str, first: &str| run(toml, &after(first)).1.unwrap_err();
    let plain = "other-sql = { sqlcode = 0 }";
    assert!(failed(plain, "SQL{UPDATE T SET K = 3}.").contains("after UPDATE T SET K = 3, whose answer in the description of the input has no `rowid`"));
    assert!(failed("other-sql = { sqlcode = 1403 }", "SQL{UPDATE T SET K = 3}.").contains("after UPDATE T SET K = 3, which found no row"));
    assert!(failed(plain, "SQL{COMMIT}.").contains("before any row was inserted, updated or selected in the runtime context"));
    // Both have to be allocated (4-27); a context which was freed holds 0 (E-15).
    let not_allocated = run(plain, "SQL{CONTEXT ALLOCATE :CTX}. CALL \"SQLROWIDGET\" USING CTX MY-ROWID.").1.unwrap_err();
    assert!(not_allocated.contains("with a universal ROWID which is not allocated"), "{not_allocated}");
    let freed = run(plain, "SQL{ALLOCATE :MY-ROWID}. SQL{CONTEXT ALLOCATE :CTX}. SQL{CONTEXT FREE :CTX}. CALL \"SQLROWIDGET\" USING CTX MY-ROWID.").1.unwrap_err();
    assert!(freed.contains("with a runtime context which is not allocated"), "{freed}");
    // Not a pointer.
    let pointer = run(plain, "SQL{ALLOCATE :MY-ROWID}. CALL \"SQLROWIDGET\" USING PTR MY-ROWID.").1.unwrap_err();
    assert!(pointer.contains("with other than an item of SQL-CONTEXT for the runtime context"), "{pointer}");
}

/// Pro*COBOL: CALL "SQLROWIDGET" in the default runtime context. "To use the default context, pass
/// the figurative constant NULL as the first parameter", and "If your compiler does not allow using
/// the figurative constant NULL in a CALL statement" BY VALUE an item of S9(9) COMP VALUE 0 (G 10.2,
/// 4-27; 26ai, 4.8.1). GnuCOBOL takes NULL as a null address (cobc 3.2, measured). Micro Focus and
/// IBM allow no NULL there (HRLHLHPDF804; Enterprise COBOL 6.4 Language Reference, CALL statement),
/// so their programs pass 0 BY VALUE, or OMITTED, which passes the null address that NULL stands
/// for: "equivalent to passing a null address" (HRLHLHPDF804), and for IBM the program which is
/// called finds the address of the parameter NULL ("Testing for OMITTED arguments", Enterprise COBOL
/// 6.4 Programming Guide, p. 567). An item of SQL-CONTEXT which holds 0 BY REFERENCE is no context
/// which is allocated (E-15), and the guide passes nothing but 0 BY VALUE.
#[test]
fn sqlrowidget_in_the_default_context_of_pro_cobol() {
    let program = |procedure: &str| {
        let procedure = procedure.replace("SQL{", "EXEC SQL ").replace('}', " END-EXEC.");
        let decl = "01 MY-ROWID SQL-ROWID. 01 CTX SQL-CONTEXT. 01 K PIC 9(4) VALUE 1.
            01 NULL-CONTEXT PIC S9(9) COMP VALUE ZERO. 01 ONE PIC S9(9) COMP VALUE 1.";
        format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{SQLCA}\n{decl}\nPROCEDURE DIVISION.\n{procedure}")
    };
    let micro_focus = |f: &dyn Fn() -> (String, Result<i32, String>)| {
        MICRO_FOCUS.with(|m| m.set(true));
        let out = f();
        MICRO_FOCUS.with(|m| m.set(false));
        out
    };
    let run = |toml: &str, procedure: &str| {
        let (out, result, _) = outcome_for(toml, &program(procedure), true);
        (out, result)
    };
    let toml = "other-sql = { sqlcode = 0 }
        [[sql]]
        statement = \"INSERT INTO T VALUES (:K)\"
        sqlcode = 0
        rowid = \"AAAR3sAAEAAAACXAAA\"
        [[sql]]
        statement = \"UPDATE T SET K = 2 WHERE ROWID = :MY-ROWID\"
        with = { 'MY-ROWID' = \"AAAR3sAAEAAAACXAAA\" }
        sqlcode = 0\n";
    let toml = toml.lines().map(str::trim).collect::<Vec<_>>().join("\n");
    // That of the default context, which those of another one do not change.
    let procedure = |call: &str| {
        format!(
            "SQL{{ALLOCATE :MY-ROWID}}. SQL{{INSERT INTO T VALUES (:K)}}.
            SQL{{CONTEXT ALLOCATE :CTX}}. SQL{{CONTEXT USE :CTX}}. SQL{{COMMIT}}. SQL{{CONTEXT USE DEFAULT}}.
            {call}
            SQL{{UPDATE T SET K = 2 WHERE ROWID = :MY-ROWID}}. DISPLAY 'UPDATED'."
        )
    };
    let by_value = "CALL \"SQLROWIDGET\" USING BY VALUE NULL-CONTEXT BY REFERENCE MY-ROWID.";
    let updated = ("UPDATED\n".to_string(), Ok(0));
    assert_eq!(run(&toml, &procedure(by_value)), updated);
    assert_eq!(micro_focus(&|| run(&toml, &procedure(by_value))), updated);
    let omitted = "CALL \"SQLROWIDGET\" USING OMITTED MY-ROWID.";
    assert_eq!(micro_focus(&|| run(&toml, &procedure(omitted))), updated);
    assert_eq!(run(&toml, &procedure(omitted)), updated);
    // The form of the guide, with GnuCOBOL, whose handles of Pro*COBOL start null as its pointers.
    let gnucobol = |f: &dyn Fn() -> (String, Result<i32, String>)| {
        GNUCOBOL.with(|g| g.set(true));
        let out = f();
        GNUCOBOL.with(|g| g.set(false));
        out
    };
    assert_eq!(gnucobol(&|| run(&toml, &procedure("CALL \"SQLROWIDGET\" USING NULL MY-ROWID."))), updated);
    assert_eq!(gnucobol(&|| run(&toml, &procedure(by_value))), updated);
    // Only 0 BY VALUE; 0 in an item of SQL-CONTEXT BY REFERENCE is a context which was freed.
    let one = micro_focus(&|| run(&toml, &procedure("CALL \"SQLROWIDGET\" USING BY VALUE ONE BY REFERENCE MY-ROWID."))).1.unwrap_err();
    assert!(one.contains("with a runtime context BY VALUE which is not 0"), "{one}");
    let freed = run(&toml, &procedure("SQL{CONTEXT FREE :CTX}. CALL \"SQLROWIDGET\" USING CTX MY-ROWID.")).1.unwrap_err();
    assert!(freed.contains("with a runtime context which is not allocated"), "{freed}");
    // The universal ROWID cannot be OMITTED.
    let no_rowid = micro_focus(&|| run(&toml, &procedure("CALL \"SQLROWIDGET\" USING OMITTED OMITTED."))).1.unwrap_err();
    assert!(no_rowid.contains("needs a universal ROWID, not a null address"), "{no_rowid}");
    // NULL itself is refused where the compiler does not allow it.
    let with_null = program(&procedure("CALL \"SQLROWIDGET\" USING NULL MY-ROWID."));
    let ibm = lowered_for(&with_null, true).unwrap_err().join("\n");
    assert!(ibm.contains("NULL cannot be an argument of CALL: the literal BY CONTENT cannot be NULL"), "{ibm}");
    MICRO_FOCUS.with(|m| m.set(true));
    let mf = lowered_for(&with_null, true);
    MICRO_FOCUS.with(|m| m.set(false));
    let mf = mf.unwrap_err().join("\n");
    assert!(mf.contains("NULL cannot be an argument of CALL, as the literals of BY REFERENCE, BY CONTENT and BY VALUE cannot be figurative constants"), "{mf}");
}

/// Pro*COBOL: a host variable which EXEC SQL VAR makes a ROWID holds the text of the ROWID which
/// a statement gets, filled with spaces, and sends that text back without them (G 10.2, 4-7, 4-34).
#[test]
fn var_rowid_of_pro_cobol() {
    let decl = "01 RID PIC X(30). EXEC SQL VAR RID IS ROWID END-EXEC.";
    let procedure = "EXEC SQL SELECT ROWID INTO :RID FROM T WHERE K = 2 END-EXEC.
        EXEC SQL UPDATE T SET V = 'X' WHERE ROWID = :RID END-EXEC. DISPLAY SQLCODE.";
    let source = format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{SQLCA}\n{decl}\nPROCEDURE DIVISION.\n{procedure}");
    let toml = "[[sql]]\nstatement = \"SELECT ROWID INTO :RID FROM T WHERE K = 2\"\nrows = [[\"AAASGeAAYAAAA1uAAB\"]]\n\
        [[sql]]\nstatement = \"UPDATE T SET V = 'X' WHERE ROWID = :RID\"\nwith = { RID = \"AAASGeAAYAAAA1uAAB\" }\nsqlcode = 0\n";
    let (out, result, _) = outcome_for(toml, &source, true);
    assert_eq!((out, result), ("+0000000000\n".to_string(), Ok(0)));
}

/// Pro*COBOL: the text of a ROWID which a host variable of EXEC SQL VAR ... IS ROWID holds is
/// ASCII (G 10.2, 4-7; SQL Language Reference 23, "ROWID Pseudocolumn"): a byte which is not is
/// refused, named (T0288 review).
#[test]
fn var_rowid_of_pro_cobol_is_ascii_4_7() {
    let decl = "01 RID PIC X(30). EXEC SQL VAR RID IS ROWID END-EXEC.";
    let procedure = "MOVE X'41428241' TO RID. EXEC SQL UPDATE T SET V = 'X' WHERE ROWID = :RID END-EXEC. DISPLAY SQLCODE.";
    let source = format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{SQLCA}\n{decl}\nPROCEDURE DIVISION.\n{procedure}");
    let (_, result, _) = outcome_for("other-sql = { sqlcode = 0 }\n", &source, true);
    let e = format!("{result:?}");
    assert!(e.contains("not supported: RID of ROWID has the bytes X'41428241"), "{e}");
}

/// Pro*COBOL: a block of PL/SQL of dynamic SQL Method 2 takes its host variables in USING, and
/// gives its output host variables back through them (G 9-22).
#[test]
fn dynamic_plsql_of_pro_cobol() {
    let program = |declarations: &str, procedure: &str| {
        let procedure = procedure.replace("SQL{", "EXEC SQL ").replace('}', " END-EXEC.");
        format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{SQLCA}\n{declarations}\nPROCEDURE DIVISION.\n{procedure}")
    };
    let run = |toml: &str, declarations: &str, procedure: &str| {
        let (out, result, _) = outcome_for(toml, &program(declarations, procedure), true);
        (out, result)
    };
    let decl = "01 IN-N PIC S9(4) COMP VALUE 5. 01 OUT-N PIC S9(4) COMP.";
    let toml = "other-sql = { sqlcode = 0 }\n[[sql]]\nstatement = \"BEGIN :OUT-N := :IN-N + 1; END;\"\nwith = { 'IN-N' = 5 }\nsqlcode = 0\n[sql.sets]\n'OUT-N' = 6\n";
    let procedure = "SQL{PREPARE S1 FROM 'BEGIN :OUT-N := :IN-N + 1; END;'}. SQL{EXECUTE S1 USING :IN-N, :OUT-N}.
        IF OUT-N = 6 DISPLAY 'SET' END-IF. DISPLAY SQLCODE.";
    assert_eq!(run(toml, decl, procedure), ("SET\n+0000000000\n".to_string(), Ok(0)));
    // The name of a placeholder of the block sets the host variable of USING which stands for it.
    let decl = "01 R PIC S9(4) COMP. 01 P PIC S9(4) COMP VALUE 5.";
    let toml = "other-sql = { sqlcode = 0 }\n[[sql]]\nstatement = \"BEGIN :V1 := :V2 + 1; END;\"\nwith = { P = 5 }\nsqlcode = 0\n[sql.sets]\n'V1' = 6\n";
    let procedure = "SQL{PREPARE S1 FROM 'BEGIN :V1 := :V2 + 1; END;'}. SQL{EXECUTE S1 USING :R, :P}.
        IF R = 6 DISPLAY 'MAPPED' END-IF. DISPLAY SQLCODE.";
    assert_eq!(run(toml, decl, procedure), ("MAPPED\n+0000000000\n".to_string(), Ok(0)));
    // A locator which the block sets, as an OUT parameter, holds the LOB of the answer (13-7).
    let decl = "01 C SQL-CLOB. 01 AMT PIC S9(9) COMP. 01 BUF PIC X(5).";
    let toml = "other-sql = { sqlcode = 0 }\n[[sql]]\nstatement = \"BEGIN GET_DOC(:D); END;\"\nsqlcode = 0\n[sql.sets]\n'D' = 'HELLO'\n";
    let procedure = "SQL{ALLOCATE :C}. SQL{PREPARE S1 FROM 'BEGIN GET_DOC(:D); END;'}. SQL{EXECUTE S1 USING :C}.
        MOVE 5 TO AMT. SQL{LOB READ :AMT FROM :C INTO :BUF}. DISPLAY BUF AMT.";
    assert_eq!(run(toml, decl, procedure), ("HELLO+000000005\n".to_string(), Ok(0)));
}

/// The ORACA of Pro*COBOL (Pro*COBOL Programmer's Guide 19, 8.4.1, Figure 8-3 on 8-20).
const ORACA: &str = "01 ORACA. 05 ORACAID PIC X(8). 05 ORACABC PIC S9(9) COMP. 05 ORACCHF PIC S9(9) COMP.
    05 ORADBGF PIC S9(9) COMP. 05 ORAHCHF PIC S9(9) COMP. 05 ORASTXTF PIC S9(9) COMP.
    05 ORASTXT. 49 ORASTXTL PIC S9(4) COMP. 49 ORASTXTC PIC X(70).
    05 ORASFNM. 49 ORASFNML PIC S9(4) COMP. 49 ORASFNMC PIC X(70). 05 ORASLNR PIC S9(9) COMP.
    05 ORAHOC PIC S9(9) COMP. 05 ORAMOC PIC S9(9) COMP. 05 ORACOC PIC S9(9) COMP.
    05 ORANOR PIC S9(9) COMP. 05 ORANPR PIC S9(9) COMP. 05 ORANEX PIC S9(9) COMP.";

/// Pro*COBOL with ORACA=YES: the ORACA is filled after the statements, as ORASTXTF tells, and
/// COMMIT and ROLLBACK leave its statistics of the cursor cache not known (G 8-17 to 8-21). Inline
/// the option holds for the statements after it in the source (G 14-6).
#[test]
fn oraca_of_pro_cobol() {
    let program = |oraca: &str, option: &str, procedure: &str| {
        let procedure = procedure.replace("SQL{", "EXEC SQL ").replace('}', " END-EXEC.");
        format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{SQLCA}\n{oraca}\n{option}\n\
            01 N PIC 9 VALUE 0.\nPROCEDURE DIVISION.\nMOVE SPACES TO ORASTXTC. MOVE 0 TO ORASTXTL ORASLNR.\n{procedure}\n")
    };
    let inline = "EXEC ORACLE OPTION (ORACA=YES) END-EXEC.";
    let run = |toml: &str, source: &str, options: OracleOptions| {
        let (out, result, _) = outcome_with(toml, source, Some(options));
        (out, result)
    };
    let line_of = |source: &str, text: &str| source.lines().position(|l| l.contains(text)).unwrap() + 1;
    let shown = "DISPLAY ORASTXTL '[' ORASTXTC(1:21) ']' ORASLNR.";
    let error = "other-sql = { sqlcode = -942 }\n";
    let ok = "other-sql = { sqlcode = 0 }\n";
    let default = OracleOptions::default();

    // On SQLERROR only: the text as it is written, its length, and the line of EXEC SQL.
    let source = program(ORACA, inline, &format!("MOVE 1 TO ORASTXTF.\nSQL{{DELETE FROM T}}\n{shown}"));
    let line = line_of(&source, "DELETE FROM T");
    assert_eq!(run(error, &source, default), (format!("+0013[DELETE FROM T        ]+{line:09}\n"), Ok(0)));
    assert_eq!(run(ok, &source, default), ("+0000[                     ]+000000000\n".to_string(), Ok(0)));
    // ORA, an abbreviation of ORACA, is ORACA ("You can abbreviate the names of options unless the
    // abbreviation is ambiguous", Programmer's Guide 26, 14.3).
    // So are ORACA=TRUE and ORACA=1: "Some options take Boolean values, which you can represent with the
    // strings YES or NO, TRUE or FALSE, or with the integer literals 1 or 0" (26, 14.3).
    for yes in ["ORA=YES", "ORACA=TRUE", "ORACA=1"] {
        let source = program(ORACA, &format!("EXEC ORACLE OPTION ({yes}) END-EXEC."), &format!("MOVE 1 TO ORASTXTF.\nSQL{{DELETE FROM T}}\n{shown}"));
        let line = line_of(&source, "DELETE FROM T");
        assert_eq!(run(error, &source, default), (format!("+0013[DELETE FROM T        ]+{line:09}\n"), Ok(0)), "{yes}");
    }
    // Always: the text which PREPARE has Oracle parse. CONNECT is not saved (8-20).
    let procedure = format!("MOVE 3 TO ORASTXTF.\nSQL{{PREPARE S FROM 'SELECT NAME FROM CUST'}}\nSQL{{CONNECT :N}}\n{shown}");
    let source = program(ORACA, inline, &procedure);
    let line = line_of(&source, "PREPARE S");
    assert_eq!(run(ok, &source, default), (format!("+0021[SELECT NAME FROM CUST]+{line:09}\n"), Ok(0)));
    // An error of EXECUTE saves the text of the prepared statement (9-11).
    let failing = format!("{ok}{}", answer("DELETE FROM T", "sqlcode = -942"));
    let source = program(ORACA, inline, &format!("MOVE 1 TO ORASTXTF.\nSQL{{PREPARE S FROM 'DELETE FROM T'}}\nSQL{{EXECUTE S}}\n{shown}"));
    let line = line_of(&source, "EXECUTE S");
    assert_eq!(run(&failing, &source, default), (format!("+0013[DELETE FROM T        ]+{line:09}\n"), Ok(0)));
    // The same with ORACA=YES of the command line.
    let source = program(ORACA, "", &procedure);
    let line = line_of(&source, "PREPARE S");
    assert_eq!(run(ok, &source, OracleOptions { oraca: true, ..default }).0, format!("+0021[SELECT NAME FROM CUST]+{line:09}\n"));
    // Only after the option in the source, and up to ORACA=NO.
    let procedure = format!("MOVE 3 TO ORASTXTF.\nSQL{{DELETE FROM A}}\n{shown}\n{inline}\nSQL{{DELETE FROM B}}\n{shown}\n\
        EXEC ORACLE OPTION (ORACA=NO) END-EXEC.\nSQL{{DELETE FROM C}}\n{shown}");
    let source = program(ORACA, "", &procedure);
    let line = line_of(&source, "DELETE FROM B");
    let b = format!("+0013[DELETE FROM B        ]+{line:09}\n");
    assert_eq!(run(ok, &source, default), (format!("+0000[                     ]+000000000\n{b}{b}"), Ok(0)));

    // What the statistics of the cursor cache are after COMMIT is not known.
    let source = program(ORACA, inline, "SQL{COMMIT}\nDISPLAY ORAHOC.");
    let why = run(ok, &source, default).1.unwrap_err();
    assert!(why.contains("the statistics of the cursor cache in the ORACA, which COMMIT and ROLLBACK set"), "{why}");
    // Whether Oracle parses CLOSE, the Guide does not say.
    let rows = format!("{ok}{}", answer("SELECT A FROM T", "rows = []"));
    let procedure = "MOVE 3 TO ORASTXTF.\nSQL{DECLARE K CURSOR FOR SELECT A FROM T}\nSQL{OPEN K}\nSQL{CLOSE K}\nDISPLAY ORASTXTC.";
    let why = run(&rows, &program(ORACA, inline, procedure), default).1.unwrap_err();
    assert!(why.contains("the ORACA after CLOSE K, as the Pro*COBOL Programmer's Guide 10.2 does not say whether Oracle parses it"), "{why}");
    assert!(why.contains(&unspecified_text("USQ028", None)), "{why}");
    // OPEN of a declared cursor saves the text of the query, and CLOSE leaves the length.
    let procedure = "MOVE 3 TO ORASTXTF.\nSQL{DECLARE K CURSOR FOR SELECT A FROM T}\nSQL{OPEN K}\nDISPLAY ORASTXTC(1:15).";
    assert_eq!(run(&rows, &program(ORACA, inline, procedure), default), ("SELECT A FROM T\n".to_string(), Ok(0)));
    let why = run(ok, &program(ORACA, inline, "MOVE 4 TO ORASTXTF.\nSQL{DELETE FROM T}"), default).1.unwrap_err();
    assert_eq!(why, "ORASTXTF is 4, and the Pro*COBOL Programmer's Guide 10.2 only tells what 0 to 3 do (8-19)");

    // ORACA=YES needs the ORACA (14-24).
    let source = program("01 ORASTXTF PIC 9. 01 ORASTXTC PIC X. 01 ORASTXTL PIC 9. 01 ORASLNR PIC 9.", inline, "SQL{DELETE FROM T}");
    let errors = lowered_with(&source, Some(default)).unwrap_err();
    assert!(errors.iter().any(|e| e.contains("ORACA=YES needs the ORACA in the scope of the SQL statements")), "{errors:?}");
}

/// OpenESQL, the precompiler of Micro Focus, is not one which can be chosen: what the grammar
/// takes only of it (埋め込み SQL 文 of Visual COBOL 11.0) is refused, with the reason.
#[test]
fn what_is_only_of_open_esql_is_refused() {
    let of = |statement: &str, what: &str| {
        refused(&format!("SQL{{{statement}}}."), &format!("not supported: {statement}, as {what} is of OpenESQL"));
    };
    of("EXECSP P :N", "EXECSP");
    of("QUERY ODBC TABLES", "QUERY ODBC");
    of("BEGIN TRAN", "BEGIN TRAN");
    of("SYNCPOINT", "SYNCPOINT");
    of("SET AUTOCOMMIT ON", "SET AUTOCOMMIT");
    of("SET :NAME = CURRENT CONNECTION", "SET of a host variable to CURRENT CONNECTION, CURRENT DATABASE or OPTION");
    of(":N = CALL P(X = :C)", "the result of CALL before it");
    of("CALL P(:N OUT)", "a parameter of CALL with a name or a direction");
    of("FOR :N AT DB1 INSERT INTO T VALUES (:NUMS)", "AT after FOR");
    of("FOR :N SELECT A INTO :NUMS FROM T", "FOR before SELECT, CALL or EXECUTE IMMEDIATE");
    of("INTO :N DELETE FROM T OUTPUT DELETED.A", "INTO before INSERT, UPDATE or DELETE");
    of("DELETE FROM T OUTPUT DELETED.A", "OUTPUT of SQL Server");
    of("GET HDBC INTO :N", "GET HDBC, GET HENV and GET CONNECTION");
    of("CONNECT WITH PROMPT", "WITH PROMPT and RETURNING of CONNECT");
    of("DESCRIBE CURSOR C1 INTO :SQLDA", "DESCRIBE CURSOR");
    of("DECLARE C1 KEYSET CURSOR FOR SELECT A FROM T", "how the cursor scrolls, or its concurrency");
    of("DECLARE C1 CURSOR FOR CALL P", "a cursor of a stored procedure, of QUERY ODBC or of OUTPUT");
    // GUID-F76DC9CA-C828-4E5F-AB0D-74D3E6675862 of Visual COBOL 11.0.
    of("DECLARE C1 CURSOR FOR SELECT A FROM T; SELECT B FROM T", "a cursor of several queries separated by \";\"");
    of("WHENEVER SQLERROR PERFORM P", "PERFORM without DO in WHENEVER");
}

/// CONNECT with AT after the user and the password, by a database name and by a host variable, and USING:
/// `CONNECT { :user IDENTIFIED BY :password | :user_password } [AT { db_name | :host_variable }] [USING
/// :connect_string]` is of Pro*COBOL (Pro*COBOL Programmer's Guide 19c, E.9 CONNECT, GUID-8E024106; 10.2, E-12,
/// 3-4), not the AT after FOR of OpenESQL (`what_is_only_of_open_esql_is_refused`): it runs, and the statements at
/// that database after it are at the connection it made (T0558).
#[test]
fn connect_at_a_database_using_guid_8e024106() {
    let toml = "other-sql = { sqlcode = 0 }\n";
    let procedure = "MOVE 'SCOTT' TO NAME. MOVE 'DB2' TO Q. SQL{DECLARE DB1 DATABASE}
        SQL{CONNECT :NAME IDENTIFIED BY :NAME AT DB1 USING :NAME} DISPLAY SQLCODE.
        SQL{CONNECT :NAME IDENTIFIED BY :NAME AT :Q USING :NAME} DISPLAY SQLCODE.
        SQL{AT DB1 UPDATE T SET A = 1} DISPLAY SQLCODE. SQL{AT :Q UPDATE T SET A = 1} DISPLAY SQLCODE.";
    let (out, result, d) = outcome_for(toml, &source(procedure), true);
    assert_eq!((out.as_str(), result), ("+0000000000\n".repeat(4).as_str(), Ok(0)), "{procedure}");
    let texts: Vec<&str> = d.statements().iter().map(|s| s.text.as_str()).collect();
    assert!(texts.contains(&"CONNECT :NAME IDENTIFIED BY :NAME AT DB1 USING :NAME") && texts.contains(&"CONNECT :NAME IDENTIFIED BY :NAME AT :Q USING :NAME"), "{texts:?}");
}

/// CONNECT has AT before it or after the user and the password (Pro*COBOL Programmer's Guide 19c, E.9 CONNECT,
/// GUID-8E024106; 10.2, 3-4, E-12), not both: refused before the program runs, as Pro*COBOL and as the default.
#[test]
fn connect_with_two_ats_is_refused_guid_8e024106() {
    let statement = "CONNECT :NAME IDENTIFIED BY :NAME AT DB2 USING :NAME";
    let why = "as CONNECT has AT either before it or after the user and the password, not both (Pro*COBOL Programmer's Guide 19c, E.9 CONNECT, GUID-8E024106; 10.2, 3-4, E-12)";
    let expected = format!("not supported: {statement}, {why}");
    let procedure = format!("DISPLAY 'BEFORE'. SQL{{DECLARE DB1 DATABASE}} SQL{{DECLARE DB2 DATABASE}} SQL{{AT DB1 {statement}}} DISPLAY SQLCODE.");
    // The lowering refuses it, which `run`, compiled programs and Java share: nothing runs or is shown.
    let errors = lowered_for(&source(&procedure), true).map(|p| p.len()).unwrap_err();
    assert!(errors.iter().any(|e| e.contains(&expected)), "{errors:?}");
    refused(&procedure, &expected);
}

/// That of OpenESQL, without its values (SQLCA データ構造体, HRDBRHESQL15 of Visual COBOL 11.0).
const OPEN_ESQL_SQLCA: &str = "01 SQLCA. 05 SQLCAID PIC X(8). 05 SQLCABC PIC S9(9) COMP-5. 05 SQLCODE PIC S9(9) COMP-5.
    05 SQLERRM. 49 SQLERRML PIC S9(4) COMP-5. 49 SQLERRMC PIC X(70). 05 SQLERRP PIC X(8). 05 SQLERRD PIC S9(9) COMP-5 OCCURS 6.
    05 SQLWARN. 10 SQLWARN0 PIC X. 10 SQLWARN1 PIC X. 10 SQLWARN2 PIC X. 10 SQLWARN3 PIC X. 10 SQLWARN4 PIC X.
    10 SQLWARN5 PIC X. 10 SQLWARN6 PIC X. 10 SQLWARN7 PIC X. 05 SQLEXT. 10 SQLWARN8 PIC X. 10 SQLWARN9 PIC X.
    10 SQLWARN10 PIC X. 05 SQLSTATE PIC X(5).";

#[track_caller]
fn check_open_esql(toml: &str, procedure: &str, expected: &str) {
    let source = source(procedure).replace(SQLCA, OPEN_ESQL_SQLCA);
    let (out, result, _) = open_esql(|| outcome(toml, &source));
    assert_eq!((out.as_str(), result), (expected, Ok(0)), "{procedure}");
}

/// With `sql = "openesql"` the statements of OpenESQL are executed with the answers of the
/// description, as the others are (埋め込み SQL 文 of Visual COBOL 11.0).
#[test]
fn statements_of_open_esql() {
    let others = "other-sql = { sqlcode = 0 }\n";
    // Those which only tell the database something get what `other-sql` says.
    for statement in ["BEGIN TRAN", "BEGIN TRANSACTION T1", "SYNCPOINT", "RESET CONNECTION", "SET AUTOCOMMIT OFF", "SET CONCURRENCY LOCKCC",
        "SET SCROLLOPTION STATIC", "SET TRANSACTION ISOLATION READ COMMITTED", "SET OPTION QUERYTIME 5", "BIND CONNECTION TO :N",
        "UNBIND CONNECTION :N", "COMMIT TRAN", "ROLLBACK TRAN", "SAVE TRANSACTION S1", "CONNECT TO 'DSN1' AS DB1 WITH NO PROMPT"]
    {
        check_open_esql(others, &format!("SQL{{{statement}}} DISPLAY SQLCODE."), "+0000000000\n");
    }
    // What they give back is a row of the answer.
    let toml = answer("SET :NAME = CURRENT CONNECTION", "rows = [[\"DB1\"]]")
        + &answer("GET HDBC INTO :N", "rows = [[7]]")
        + &answer(":NAME = CALL P(X = :N)", "rows = [[\"R42\"]]")
        + &answer("EXECSP P :N OUTPUT", "sqlcode = 0\nsets = { N = 3 }")
        + &answer("CONNECT DSN 'D' RETURNING :Q", "rows = [[\"DSN=D\"]]")
        + &answer("INTO :NAME DELETE FROM T OUTPUT DELETED.A", "rows = [[\"OLD\"]]");
    let procedure = "SQL{SET :NAME = CURRENT CONNECTION} DISPLAY NAME. SQL{GET HDBC INTO :N} DISPLAY N.
        SQL{:NAME = CALL P(X = :N)} DISPLAY NAME. SQL{EXECSP P :N OUTPUT} DISPLAY N. SQL{CONNECT DSN 'D' RETURNING :Q} DISPLAY Q(1:5).
        SQL{INTO :NAME DELETE FROM T OUTPUT DELETED.A} DISPLAY NAME.";
    check_open_esql(&toml, procedure, "DB1  \n+0007\nR42  \n+0003\nDSN=D\nOLD  \n");
    // WHENEVER ... PERFORM performs the paragraph and goes on; SQLWARNING is SQLCODE +1, and
    // another positive one is none of the conditions (WHENEVER, HRDBRHESQL12).
    let toml = answer("DELETE FROM T", "sqlcode = -1\nsqlstate = \"42000\"") + &answer("UPDATE T SET A = 1", "sqlcode = 5\nsqlstate = \"01000\"")
        + &answer("UPDATE T SET A = 2", "sqlcode = 1\nsqlstate = \"01000\"");
    let procedure = "SQL{WHENEVER SQLERROR PERFORM ERR} SQL{WHENEVER SQLWARNING PERFORM WARN} SQL{DELETE FROM T} DISPLAY \"ON\".
        SQL{UPDATE T SET A = 1} SQL{UPDATE T SET A = 2} STOP RUN. ERR. DISPLAY \"ERROR\". WARN. DISPLAY \"WARNING\".";
    check_open_esql(&toml, procedure, "ERROR\nON\nWARNING\n");
    // SELECT INTO which finds more rows keeps the first, with +1, 21000 and SQLWARN4 (SELECT INTO,
    // CHECKSINGLETON).
    let toml = answer("SELECT A INTO :NAME FROM T", "rows = [[\"A1\"], [\"A2\"]]");
    let procedure = "SQL{SELECT A INTO :NAME FROM T} DISPLAY NAME SQLCODE SQLSTATE SQLWARN0 SQLWARN4.";
    check_open_esql(&toml, procedure, "A1   +000000000121000WW\n");
}

/// A cursor of a stored procedure, and FETCH into tables, which tells "the number of rows actually
/// fetched" by it in SQLERRD(3), not a running total (DECLARE CURSOR, FETCH HRDBRHESQL0I of Visual
/// COBOL 11.0). FOR :host_integer is "the maximum number of host array elements processed", so a
/// larger one is the size of the tables; no more rows is 100. Some rows, but fewer than the elements,
/// is the point USQ089, refused before the host variables get anything, at the default and at
/// unguaranteed; an answer of the description tells it with its sqlcode, and needs one.
#[test]
fn cursors_of_open_esql() {
    let toml = answer("CALL P(:N)", "rows = [[\"A\"], [\"B\"], [\"C\"], [\"D\"], [\"E\"]]");
    let procedure = "SQL{DECLARE C1 FORWARD READ ONLY CURSOR FOR CALL P(:N)} MOVE 1 TO N. SQL{OPEN C1} MOVE 2 TO I.
        SQL{FOR :I FETCH C1 INTO :NAMES} DISPLAY SQLERRD(3) NAMES(1) NAMES(2).
        MOVE 9 TO I. SQL{FOR :I FETCH C1 INTO :NAMES} DISPLAY SQLCODE SQLERRD(3) NAMES(1) NAMES(3).
        SQL{FOR :I FETCH C1 INTO :NAMES} DISPLAY SQLCODE SQLERRD(3) NAMES(1).";
    check_open_esql(&toml, procedure, "+0000000002A  B  \n+0000000000+0000000003C  E  \n+0000000100+0000000000C  \n");
    let fewer = "SQL{DECLARE C1 FORWARD READ ONLY CURSOR FOR CALL P(:N)} MOVE 1 TO N. SQL{OPEN C1}
        SQL{FETCH C1 INTO :NAMES} DISPLAY SQLERRD(3) NAMES(1). SQL{FETCH C1 INTO :NAMES} DISPLAY 'NOT HERE'.";
    for level in [None, Some("USQ089=unguaranteed")] {
        let source = source(fewer).replace(SQLCA, OPEN_ESQL_SQLCA);
        let run = || open_esql(|| outcome(&toml, &source));
        let (out, result, _) = match level {
            Some(l) => with_unspecified(l, run),
            None => run(),
        };
        assert_eq!(out, "+0000000003A  \n");
        let failed = result.unwrap_err();
        assert!(failed.starts_with("not supported: a FETCH into host tables of 3 elements which gets fewer rows, 2, as the page of FETCH of OpenESQL gives 100") && failed.ends_with(&unspecified_text("USQ089", level)), "{failed}");
    }
    // With answers: the rows of each FETCH; fewer than the elements with the sqlcode of the answer.
    let answered = format!(
        "{toml}{}{}{}{}",
        answer("FETCH C1 ...", "rows = [[\"A\"], [\"B\"], [\"C\"]]"),
        answer("FETCH C1 ...", "rows = [[\"D\"], [\"E\"], [\"F\"]]"),
        answer("FETCH C1 ...", "rows = [[\"G\"]]\nsqlcode = 100"),
        answer("FETCH C1 ...", "rows = [[\"H\"]]"),
    );
    let rounds = "SQL{DECLARE C1 FORWARD READ ONLY CURSOR FOR CALL P(:N)} MOVE 1 TO N. SQL{OPEN C1}
        PERFORM 3 TIMES SQL{FETCH C1 INTO :NAMES} DISPLAY SQLCODE SQLERRD(3) NAMES(1) END-PERFORM.";
    check_open_esql(&answered, rounds, "+0000000000+0000000003A  \n+0000000000+0000000003D  \n+0000000100+0000000001G  \n");
    let source = source(&format!("{rounds} SQL{{FETCH C1 INTO :NAMES}} DISPLAY 'NOT HERE'.")).replace(SQLCA, OPEN_ESQL_SQLCA);
    let (out, result, _) = open_esql(|| outcome(&answered, &source));
    assert_eq!(out, "+0000000000+0000000003A  \n+0000000000+0000000003D  \n+0000000100+0000000001G  \n");
    let failed = result.unwrap_err();
    assert!(failed.ends_with("needs `sqlcode`, as there are less rows than in the tables, and no page of OpenESQL gives the SQLCODE then (USQ089)"), "{failed}");
}

/// A stored procedure which gives several result sets: FETCH gives 100 at the end of each, also again,
/// until GET NEXT RESULT SET makes the next one available, with 0; after the last it gives 100 and 02000
/// (GET NEXT RESULT SET, GUID-B5756FC8, and ストアド プロシージャおよび結果セットの操作, BKDBDBESQLS017, of
/// Visual COBOL 11.0). The answer of OPEN has the result sets after the first in `result-sets`.
#[test]
fn result_sets_of_open_esql() {
    let toml = answer("CALL P(:N)", "rows = [[\"A\"], [\"B\"]]\nresult-sets = [[[\"C\"]], []]");
    let procedure = "SQL{DECLARE C1 CURSOR FOR CALL P(:N)} MOVE 1 TO N. SQL{OPEN C1}
        PERFORM 3 TIMES SQL{FETCH C1 INTO :NAME} DISPLAY SQLCODE \" \" NAME END-PERFORM.
        SQL{FETCH C1 INTO :NAME} DISPLAY SQLCODE.
        SQL{GET NEXT RESULT SET FOR C1} DISPLAY SQLCODE.
        PERFORM 2 TIMES SQL{FETCH C1 INTO :NAME} DISPLAY SQLCODE \" \" NAME END-PERFORM.
        SQL{GET NEXT RESULT SET FOR C1} DISPLAY SQLCODE. SQL{FETCH C1 INTO :NAME} DISPLAY SQLCODE.
        SQL{GET NEXT RESULT SET FOR C1} DISPLAY SQLCODE SQLSTATE. SQL{CLOSE C1}.";
    let expected = "+0000000000 A    \n+0000000000 B    \n+0000000100 B    \n+0000000100\n+0000000000\n+0000000000 C    \n\
        +0000000100 C    \n+0000000000\n+0000000100\n+000000010002000\n";
    check_open_esql(&toml, procedure, expected);
    // Without another result set, the first GET NEXT RESULT SET gives 100.
    let toml = answer("CALL P(:N)", "rows = [[\"A\"]]");
    let procedure = "SQL{DECLARE C1 CURSOR FOR CALL P(:N)} MOVE 1 TO N. SQL{OPEN C1} SQL{GET NEXT RESULT SET FOR C1} DISPLAY SQLCODE SQLSTATE.";
    check_open_esql(&toml, procedure, "+000000010002000\n");
}

/// A cursor of several queries, each followed by ";", gives a result set for each: FETCH reads the
/// first, and GET NEXT RESULT SET makes the next one available (OpenESQL カーソルおよび結果セットの操作,
/// GUID-F76DC9CA-C828-4E5F-AB0D-74D3E6675862, and DECLARE CURSOR, HRDBRHESQL08, of Visual COBOL 11.0).
/// They are one statement of the description, whose answer of OPEN has the result sets after the
/// first in `result-sets`.
#[test]
fn cursor_of_several_queries_of_open_esql() {
    let toml = answer("SELECT NAME FROM T WHERE N = :N; SELECT NAME FROM U;", "rows = [[\"A\"]]\nresult-sets = [[[\"C\"]]]");
    let procedure = "SQL{DECLARE C1 CURSOR FOR SELECT NAME FROM T WHERE N = :N; SELECT NAME FROM U;} MOVE 1 TO N. SQL{OPEN C1}
        SQL{FETCH C1 INTO :NAME} DISPLAY SQLCODE \" \" NAME. SQL{FETCH C1 INTO :NAME} DISPLAY SQLCODE.
        SQL{GET NEXT RESULT SET FOR C1} DISPLAY SQLCODE. SQL{FETCH C1 INTO :NAME} DISPLAY SQLCODE \" \" NAME.
        SQL{GET NEXT RESULT SET FOR C1} DISPLAY SQLCODE. SQL{CLOSE C1}.";
    check_open_esql(&toml, procedure, "+0000000000 A    \n+0000000100\n+0000000000\n+0000000000 C    \n+0000000100\n");
}

/// CALL with tables calls the procedure as if once for each of their rows, all of them, or as many as FOR
/// says; one argument which is a table makes all others tables (ストアド プロシージャおよび結果セットの操作,
/// BKDBDBESQLS017 of Visual COBOL 11.0). As for INSERT with tables, it is one answer: `with` gives the
/// elements, and `sets` the elements of the rows which it is for.
#[test]
fn call_with_tables_of_open_esql() {
    let toml = answer("FOR :I CALL P(:NUMS, :NAMES)", "with = { \"NUMS(1)\" = 4, \"NUMS(2)\" = 5 }\nsqlcode = 0\nsets = { \"NAMES(1)\" = \"D4\", \"NAMES(2)\" = \"D5\" }")
        + &answer("CALL P(:NUMS, :NAMES)", "sqlcode = 0\nsets = { \"NAMES(3)\" = \"D6\" }");
    let procedure = "MOVE 4 TO NUMS(1). MOVE 5 TO NUMS(2). MOVE 6 TO NUMS(3). MOVE ALL \"-\" TO NAMES(1) NAMES(2) NAMES(3). MOVE 2 TO I.
        SQL{FOR :I CALL P(:NUMS, :NAMES)} DISPLAY SQLCODE \" \" NAMES(1) NAMES(2) NAMES(3).
        SQL{CALL P(:NUMS, :NAMES)} DISPLAY NAMES(3).";
    check_open_esql(&toml, procedure, "+0000000000 D4 D5 ---\nD6 \n");
    // Beyond the rows which FOR says is no element which it sets.
    let toml = answer("FOR :I CALL P(:NUMS, :NAMES)", "sqlcode = 0\nsets = { \"NAMES(3)\" = \"D6\" }");
    let source = source("MOVE 2 TO I. SQL{FOR :I CALL P(:NUMS, :NAMES)}.").replace(SQLCA, OPEN_ESQL_SQLCA);
    let failed = open_esql(|| outcome(&toml, &source)).1.unwrap_err();
    assert!(failed.contains("as the CALL is for the rows 1 to 2"), "{failed}");
}

/// The point USQ090: a host table in USING of OPEN of OpenESQL. Host arrays are for the input of INSERT,
/// UPDATE and DELETE, INTO of SELECT and FETCH, and "multiple CALL, EXECUTE, INSERT, or UPDATE operations"
/// (ホスト配列, BKDBDBHOSTU002 of Visual COBOL 11.0); OPEN has no FOR, and its page does not say what a table
/// does there (OPEN, xth1742952515813 of 12.0, HRDBRHESQL0L of 11.0). Refused when the program is lowered,
/// before anything runs, at the default and at unguaranteed, with a database through ODBC as without.
#[test]
fn host_tables_in_open_of_open_esql_usq090() {
    let procedure = "DISPLAY 'BEFORE'. MOVE 'SELECT NAME FROM T WHERE K = ?' TO Q. SQL{PREPARE S1 FROM :Q} SQL{DECLARE C1 CURSOR FOR S1} SQL{OPEN C1 USING :NUMS}.";
    let source = source(procedure).replace(SQLCA, OPEN_ESQL_SQLCA);
    for level in [None, Some("USQ090=unguaranteed")] {
        let lower = || open_esql(|| lowered(&source)).map(|_| ()).unwrap_err();
        let errors = match level {
            Some(l) => with_unspecified(l, lower),
            None => lower(),
        };
        let why = "as no page of OpenESQL says what a host table in USING of OPEN does";
        assert!(errors.iter().any(|e| e.contains(why) && e.ends_with(&unspecified_text("USQ090", level))), "{errors:?}");
    }
    // A scalar in USING is opened as the page says (xth1742952515813).
    let toml = format!("other-sql = {{ sqlcode = 0 }}\n{}", answer("SELECT NAME FROM T ...", "rows = [['B']]"));
    check_open_esql(&toml, "MOVE 'SELECT NAME FROM T WHERE K = ?' TO Q. SQL{PREPARE S1 FROM :Q} SQL{DECLARE C1 CURSOR FOR S1} SQL{OPEN C1 USING :N} SQL{FETCH C1 INTO :NAME} DISPLAY NAME.", "B    \n");
}

/// SQL TYPE IS VARBINARY(n) makes NAME-LEN PIC S9(4) COMP-5, NAME-VAL PIC X(n) and NAME-TEXT REDEFINES NAME-VAL (VARBINARY
/// SQL 型, GUID-B5BE97B5 of Visual COBOL 11.0, poo1742952542995 of 12.0), LONG-VARBINARY(n) NAME-LEN PIC S9(9) COMP-5 and
/// NAME-VAL PIC X(n) (GUID-03F56450, pbd1742952543102). As a host variable it gets the bytes as they are, the rest of the data
/// "padded with null (x"00") bytes" (Variable-length Binary Strings, tvg1742952540748 of 12.0, GUID-F8175EF7 of 11.0), and
/// their number in the length item, "the valid length" of the data (可変長文字列, of the same form); it sends the bytes which
/// the length item tells. More bytes in an answer than the data holds is an error of the description.
#[test]
fn varbinary_host_variables_of_open_esql_tvg1742952540748() {
    let data = "01 VB SQL TYPE IS VARBINARY(6). 01 LVB SQL TYPE IS LONG-VARBINARY(5). 01 DT PIC";
    let toml = format!("other-sql = {{ sqlcode = 0 }}\n{}", answer("SELECT A, B INTO :VB, :LVB FROM T", "rows = [['ABC', 'XY']]"));
    let procedure = "MOVE ALL 'Q' TO VB-VAL LVB-VAL. SQL{SELECT A, B INTO :VB, :LVB FROM T} MOVE VB-LEN TO C. DISPLAY C ' ' VB-TEXT(1:3).
        MOVE LVB-LEN TO C. DISPLAY C ' ' LVB-VAL(1:2).
        IF VB-VAL(4:3) = LOW-VALUES AND LVB-VAL(3:3) = LOW-VALUES DISPLAY 'ZEROS' END-IF.
        MOVE 2 TO VB-LEN. MOVE 'PQRS' TO VB-VAL. SQL{UPDATE T SET A = :VB}.";
    let program = source(procedure).replace(SQLCA, OPEN_ESQL_SQLCA).replace("01 DT PIC", data);
    let (out, result, d) = open_esql(|| outcome(&toml, &program));
    assert_eq!((out.as_str(), result), ("    3 ABC\n    2 XY\nZEROS\n", Ok(0)));
    assert_eq!(d.statements()[1].values, [(":VB".to_string(), Some("PQ".to_string()))]);
    let toml = answer("SELECT A INTO :VB FROM T", "rows = [['ABCDEFG']]");
    let longer = source("SQL{SELECT A INTO :VB FROM T} DISPLAY 'AFTER'.").replace(SQLCA, OPEN_ESQL_SQLCA).replace("01 DT PIC", data);
    let (out, result, _) = open_esql(|| outcome(&toml, &longer));
    assert_eq!((out.as_str(), result), ("", Err("the 7 bytes for :VB are more than the 6 of its data".to_string())));
}

/// MFSQLMESSAGETEXT, an item of its own, gets the whole message whenever SQLCODE is not 0, beyond the 70
/// bytes of SQLERRMC, and stays as it is otherwise; it has to be PIC X(n) (BKDBDBESQLS015 of Visual COBOL
/// 11.0).
#[test]
fn message_text_of_open_esql() {
    let long = "E".repeat(90);
    let toml = answer("DELETE FROM T", &format!("sqlcode = -1\nsqlstate = \"42000\"\nmessage = \"{long}\""))
        + &answer("UPDATE T SET A = 1", "sqlcode = 0");
    let procedure = "MOVE ALL 'X' TO MFSQLMESSAGETEXT. SQL{UPDATE T SET A = 1} DISPLAY MFSQLMESSAGETEXT(1:3).
        SQL{DELETE FROM T} DISPLAY MFSQLMESSAGETEXT(81:12) '|' SQLERRML.";
    let with = |declared: &str| source(procedure).replace(SQLCA, &format!("{OPEN_ESQL_SQLCA}\n{declared}"));
    let (out, result, _) = open_esql(|| outcome(&toml, &with("01 MFSQLMESSAGETEXT PIC X(100).")));
    assert_eq!((out.as_str(), result), ("XXX\nEEEEEEEEEE  |+00070\n", Ok(0)));
    let errors = open_esql(|| lowered_for(&with("01 MFSQLMESSAGETEXT PIC 9(4)."), false)).map(|_| ()).unwrap_err();
    assert!(errors.iter().any(|e| e.contains("MFSQLMESSAGETEXT which is not PIC X(n)")), "{errors:?}");
}

/// What `sql = "openesql"` still refuses: what the pages leave open, and what an answer cannot
/// give.
#[test]
fn what_open_esql_still_refuses() {
    let of = |procedure: &str, why: &str| {
        let errors = open_esql(|| lowered(&source(procedure))).map(|p| p[0].to_string()).unwrap_err();
        assert!(errors.iter().any(|e| e.contains(why)), "{errors:?}");
    };
    of("SQL{DECLARE C1 CURSOR FOR CALL P} SQL{AT DB1 GET NEXT RESULT SET FOR C1}.", "without it the statement is at the database of the DECLARE of the cursor");
    of("SQL{QUERY ODBC TABLES}.", "only for a cursor");
    of("SQL{DELETE FROM T OUTPUT DELETED.A}.", "where the rows of OUTPUT go only for INTO and a cursor");
    of("SQL{CALL P(:NUMS, :N)}.", "one argument which is a table makes all others tables of as many elements");
    of("SQL{:N = CALL P(:NUMS)}.", "it has tables");
    of("SQL{FOR :N EXECUTE IMMEDIATE :Q}.", "the pages do not tell what FOR does there");
    of("SQL{FOR :N EXECUTE IMMEDIATE :Q}.", &unspecified_text("USQ044", None));
    of("SQL{CONNECT WITH PROMPT}.", "WITH PROMPT asks for what the connection needs in a dialog");
    of("SQL{DESCRIBE CURSOR C1 INTO :SQLDA}.", "the SQLDA of OpenESQL is not executed");
    of("SQL{DECLARE C1 DATASET CURSOR FOR SELECT A FROM T}.", "DATASET is only for the OpenESQL Managed Runtime");
    of("SQL{DECLARE C1 KEYSET CURSOR FOR SELECT A FROM T} SQL{OPEN C1} SQL{FETCH PREVIOUS C1 INTO :NAME}.", "does not tell whether they are the same");
    of("SQL{DECLARE C1 KEYSET CURSOR FOR SELECT A FROM T} SQL{OPEN C1} SQL{FETCH PREVIOUS C1 INTO :NAME}.", &unspecified_text("USQ046", None));
    // SQLERRD(1) and SQLERRD(2) are "SQL server error number" and "SQL server severity" (iaf1742952518103 of
    // Visual COBOL 12.0, rhesql15 of Server Express 5.1 WP2); no page says what of the diagnostics they get.
    of("SQL{DELETE FROM T} DISPLAY SQLERRD(1).", "SQLERRD(1) or SQLERRD(2)");
    of("SQL{DELETE FROM T} DISPLAY SQLERRD(2).", "SQLERRD(1) or SQLERRD(2)");
}

/// The statement prefixes of OpenESQL of Enterprise Developer (SQL Statement Prefixes for DIALECT
/// Directive, omn1742951800388 of HCOSS, pul1742952785439 of HCOPG, Enterprise Developer 12.0),
/// which go with DIALECT, whose default NONE "Supports only the [NOPLAN] statement prefix"
/// (tko1742951800123). [NOPLAN] runs as the statement without it, which is what goes to the
/// database; [MAINFRAME] and [NODIALECT] "cause compilation errors" with NONE (yke1742951800539),
/// so they are refused before the program runs, in either division; with TARGETDB=POSTGRESQL no
/// page gives a prefix for NONE (ogr1742952786371, pul1742952785439), so [NOPLAN] is refused too;
/// and so is any prefix without OpenESQL.
#[test]
fn statement_prefixes_of_open_esql_omn1742951800388() {
    let toml = "other-sql = { sqlcode = 0 }";
    let run = |procedure: &str| open_esql(|| outcome(toml, &source(procedure).replace(SQLCA, OPEN_ESQL_SQLCA)));
    let (out, result, d) = run("SQL{[NOPLAN] DELETE FROM T WHERE A = 1} DISPLAY SQLCODE. SQL{[NOPLAN] [NOPLAN] COMMIT} DISPLAY SQLCODE.");
    assert_eq!((out.as_str(), result), ("+0000000000\n+0000000000\n", Ok(0)));
    assert_eq!(d.statements()[0].text, "DELETE FROM T WHERE A = 1");
    assert_eq!(d.statements()[1].text, "COMMIT");
    let refused = |procedure: &str, data: &str, why: &str| {
        let source = source(procedure).replace(SQLCA, &format!("{OPEN_ESQL_SQLCA}\n{data}"));
        let errors = open_esql(|| lowered(&source)).map(|_| ()).unwrap_err();
        assert!(errors.iter().any(|e| e.contains(why)), "{procedure}: {errors:?}");
    };
    let mainframe = "not supported: [MAINFRAME] DELETE FROM T, as [MAINFRAME] causes a compilation error with DIALECT=NONE (yke1742951800539)";
    refused("SQL{[MAINFRAME] DELETE FROM T}.", "", mainframe);
    refused("SQL{[NODIALECT] DELETE FROM T}.", "", "as [NODIALECT] causes a compilation error with DIALECT=NONE (yke1742951800539), and DIALECT, an option of Enterprise Developer only, is NONE here (tko1742951800123)");
    refused("SQL{[NOPLAN][MAINFRAME] DELETE FROM T}.", "", "not supported: [NOPLAN][MAINFRAME] DELETE FROM T, as [MAINFRAME] causes");
    // In the working-storage section, as DECLARE CURSOR may be.
    refused("DISPLAY 'A'.", "EXEC SQL [NODIALECT] DECLARE C9 CURSOR FOR SELECT A FROM T END-EXEC.", "not supported: [NODIALECT] DECLARE C9 CURSOR FOR SELECT A FROM T, as [NODIALECT] causes");
    // INCLUDE, which the preprocessor expands only right after EXEC SQL: with a prefix its member
    // would be left out, and no page gives a prefix for it (omn1742951800388), in either division.
    let include = "as the pages give statement prefixes for the SQL statements whose plan or conversion they change, and nothing of INCLUDE";
    refused("DISPLAY 'A'.", "EXEC SQL [NOPLAN] INCLUDE MYREC END-EXEC.", &format!("not supported: [NOPLAN] INCLUDE MYREC, {include}"));
    refused("SQL{[NOPLAN] INCLUDE SQLCA}.", "", &format!("not supported: [NOPLAN] INCLUDE SQLCA, {include}"));
    // TARGETDB=POSTGRESQL, and the same without it.
    let targeted = format!("$SET SQL(TARGETDB=POSTGRESQL)\n{}", source("SQL{[NOPLAN] DELETE FROM T}.").replace(SQLCA, OPEN_ESQL_SQLCA));
    MICRO_FOCUS.with(|m| m.set(true));
    let errors = lowered(&targeted).map(|_| ()).unwrap_err();
    MICRO_FOCUS.with(|m| m.set(false));
    assert!(errors.iter().any(|e| e.contains("not supported: [NOPLAN] DELETE FROM T, as with TARGETDB=POSTGRESQL the DIALECT page of HCOPG lists no statement prefix for NONE")), "{errors:?}");
    assert_eq!(with_sql_directive("SQL(TARGETDB=DB2)", toml, "SQL{[NOPLAN] DELETE FROM T} DISPLAY SQLCODE."), ("+0000000000\n".into(), Ok(0)));
    // Without OpenESQL: Db2 and Pro*COBOL.
    let without = "not supported: [NOPLAN] DELETE FROM T, as statement prefixes are of OpenESQL of Enterprise Developer, with its DIALECT directive (omn1742951800388)";
    let errors = lowered(&source("SQL{[NOPLAN] DELETE FROM T}.")).map(|_| ()).unwrap_err();
    assert!(errors.iter().any(|e| e.contains(without)), "{errors:?}");
    let errors = lowered_for(&source("SQL{[NOPLAN] DELETE FROM T}."), true).map(|_| ()).unwrap_err();
    assert!(errors.iter().any(|e| e.contains(without)), "{errors:?}");
}

/// The SQL directive of Micro Focus in the source chooses OpenESQL, as DBMAN=ODBC is its default
/// (HRDBRHSQLO0H of Visual COBOL 11.0), and its options change what SELECT INTO and COMMIT give
/// (HRDBRHSQLO0B, HRDBRHSQLO05, GUID-A6D23CA1, GUID-773F494B).
#[test]
fn sql_directive_of_micro_focus() {
    let with = |directive: &str, toml: &str, procedure: &str| {
        let source = format!("$SET {directive}\n{}", source(procedure).replace(SQLCA, OPEN_ESQL_SQLCA));
        MICRO_FOCUS.with(|m| m.set(true));
        let out = outcome(toml, &source);
        MICRO_FOCUS.with(|m| m.set(false));
        (out.0, out.1)
    };
    let two = answer("SELECT A INTO :NAME FROM T", "rows = [[\"A1\"], [\"A2\"]]");
    let shown = "SQL{SELECT A INTO :NAME FROM T} DISPLAY NAME SQLCODE SQLSTATE SQLWARN0 SQLWARN4.";
    assert_eq!(with("SQL", &two, shown), ("A1   +000000000121000WW\n".into(), Ok(0)));
    assert_eq!(with("SQL(DBMAN=ODBC NOCHECKSINGLETON)", &two, shown), ("A1   +000000000000000  \n".into(), Ok(0)));
    // These change nothing here: tuning, traces, one thread, and what is only for compiling (HRDBRHSQLO11,
    // HRDBRHSQLO0Y, HRDBRHSQLO0D, HRDBRHSQLO13, HRDBRHSQLO0E, GUID-BF902075, HRDBRHSQLO0T, HRDBRHSQLO14,
    // HRDBRHSQLO09, HRDBRHSQLO0L, HRDBRHSQLO0G, HRDBRHSQLO0W, HRDBRHSQLO06).
    let nothing = "SQL(STMTCACHE=5 PREFETCH=4 CONNECTIONPOOL=DRIVER THREAD=ISOLATE CTRACE HSFTRACE SMFTRACE ODBCTRACE=NEVER \
                   TRACELEVEL=2 CHECK FIPSFLAG DB=DSN1 PASS=U.P NOAUTOCOMMIT)";
    assert_eq!(with(nothing, &two, shown), ("A1   +000000000121000WW\n".into(), Ok(0)));
    for (directive, code) in [("SQL(CHECKSINGLETON)", "-811"), ("SQL(ANSI92ENTRY)", "-1")] {
        let failed = with(directive, &two, shown).1.unwrap_err();
        assert!(failed.contains(&format!("gives {code}, 21000 and SQLWARN4")), "{directive}: {failed}");
    }
    // A statement of OpenESQL needs no `sql = "openesql"` then.
    let others = "other-sql = { sqlcode = 0 }\n";
    assert_eq!(with("SQL", others, "SQL{SET AUTOCOMMIT OFF} DISPLAY SQLCODE."), ("+0000000000\n".into(), Ok(0)));
    // CLOSE_ON_COMMIT=NO keeps the cursor open after COMMIT; by default it is closed then, and a FETCH
    // needs an answer.
    let rows = format!("{others}{}", answer("SELECT A FROM T", "rows = [[\"A1\"], [\"A2\"]]"));
    let procedure = "SQL{DECLARE C1 CURSOR FOR SELECT A FROM T} SQL{OPEN C1} SQL{FETCH C1 INTO :NAME} DISPLAY NAME.
        SQL{COMMIT} SQL{FETCH C1 INTO :NAME} DISPLAY NAME.";
    assert_eq!(with("SQL(CLOSE_ON_COMMIT=NO)", &rows, procedure), ("A1   \nA2   \n".into(), Ok(0)));
    let failed = with("SQL", &rows, procedure).1.unwrap_err();
    assert!(failed.contains("is still open after COMMIT"), "{failed}");
    let procedure = procedure.replace("SQL{COMMIT}", "SQL{ROLLBACK}");
    assert_eq!(with("SQL(CLOSE_ON_ROLLBACK=NO)", &rows, &procedure), ("A1   \nA2   \n".into(), Ok(0)));
    // ANSI92ENTRY closes the cursors without WITH HOLD when a transaction ends, whatever CLOSE_ON_ROLLBACK says.
    let failed = with("SQL(CLOSE_ON_ROLLBACK=NO ANSI92ENTRY)", &rows, &procedure).1.unwrap_err();
    assert!(failed.contains("is still open after ROLLBACK"), "{failed}");
    // What is refused, with the reason.
    for (directive, why) in [("SQL(DBMAN=JDBC)", "JVM COBOL"), ("SQL(NOSUCHOPTION)", "an option which OpenESQL does not have")] {
        let source = format!("$SET {directive}\n{}", source("SQL{COMMIT} DISPLAY SQLCODE.").replace(SQLCA, OPEN_ESQL_SQLCA));
        MICRO_FOCUS.with(|m| m.set(true));
        let errors = lowered_with(&source, None).map(|_| ()).unwrap_err();
        MICRO_FOCUS.with(|m| m.set(false));
        assert!(errors.iter().any(|e| e.contains(why)), "{directive}: {errors:?}");
    }
}

/// `$SET SQL(...)` before the procedure, with the rules of Micro Focus.
fn with_sql_directive(directive: &str, toml: &str, procedure: &str) -> (String, Result<i32, String>) {
    let source = format!("$SET {directive}\n{}", source(procedure).replace(SQLCA, OPEN_ESQL_SQLCA));
    MICRO_FOCUS.with(|m| m.set(true));
    let out = outcome(toml, &source);
    MICRO_FOCUS.with(|m| m.set(false));
    (out.0, out.1)
}

/// OPEN of a cursor which is open: without ANSI92ENTRY, NOCHECKDUPCURSOR (the default) closes it and opens
/// it again, and CHECKDUPCURSOR gives -19516 and 24000; with ANSI92ENTRY the page does not tell, so it stays
/// refused (HRDBRHSQLO0A of Visual COBOL 11.0).
#[test]
fn checkdupcursor_of_open_esql() {
    let rows = answer("SELECT A FROM T", "rows = [[\"A1\"], [\"A2\"]]") + &answer("SELECT A FROM T", "rows = [[\"B1\"]]");
    let procedure = "SQL{DECLARE C1 CURSOR FOR SELECT A FROM T} SQL{OPEN C1} SQL{FETCH C1 INTO :NAME} DISPLAY NAME.
        SQL{OPEN C1} DISPLAY SQLCODE SQLSTATE. SQL{FETCH C1 INTO :NAME} DISPLAY NAME.";
    let again = ("A1   \n+000000000000000\nB1   \n".to_string(), Ok(0));
    assert_eq!(with_sql_directive("SQL", &rows, procedure), again);
    assert_eq!(with_sql_directive("SQL(NOCHECKDUPCURSOR)", &rows, procedure), again);
    let checked = "SQL{DECLARE C1 CURSOR FOR SELECT A FROM T} SQL{OPEN C1} SQL{OPEN C1} DISPLAY SQLCODE SQLSTATE.";
    assert_eq!(with_sql_directive("SQL(CHECKDUPCURSOR)", &rows, checked), ("-000001951624000\n".into(), Ok(0)));
    for directive in ["SQL(ANSI92ENTRY)", "SQL(ANSI92ENTRY CHECKDUPCURSOR)"] {
        let failed = with_sql_directive(directive, &rows, checked).1.unwrap_err();
        assert!(failed.contains("is open already, and what happens then is not supported"), "{directive}: {failed}");
    }
}

/// OPEN of a cursor which is open with ANSI92ENTRY, of which the page does not tell (HRDBRHSQLO0A of
/// Visual COBOL 11.0), is refused before the answer for it is taken, in Java as in the interpreter:
/// the second answer, whose `sets` would be refused, is not looked at.
#[test]
fn open_again_with_ansi92entry_before_its_answer_hrdbrhsqlo0a() {
    let rows = answer("SELECT A FROM T", "rows = [[\"A1\"]]") + &answer("SELECT A FROM T", "rows = [[\"B1\"]]\nsets = { \"NAME\" = \"X\" }");
    let procedure = "SQL{DECLARE C1 CURSOR FOR SELECT A FROM T} SQL{OPEN C1} DISPLAY SQLCODE. SQL{OPEN C1}.";
    let (out, result) = with_sql_directive("SQL(ANSI92ENTRY)", &rows, procedure);
    assert_eq!(out, "+0000000000\n");
    let failed = result.unwrap_err();
    assert!(failed.contains("the cursor C1 is open already, and what happens then is not supported"), "{failed}");
}

/// BEHAVIOR chooses the database cursor of one which is not declared SCROLL, KEYSET, DYNAMIC, STATIC or
/// FORWARD: OPTIMIZED and MAINFRAME, the default, make it read only unless it is FOR UPDATE, ANSI updatable
/// unless it is FOR READ ONLY; a read only one is FORWARD, an updatable one KEYSET or DYNAMIC, which scroll
/// (HRDBRHSQLO08, GUID-F656FCDD, GUID-0B03FC41). The primitive directives change that after BEHAVIOR and
/// TARGETDB (RHDBRHSQLO09F008, BKDBDBESQL08F001, BKDBDBESQL08F004, BKDBDBESQL08F006); those for prefetching,
/// concurrency and isolation change nothing here (BKDBDBESQL08F002, BKDBDBESQL08F003, BKDBDBESQL08F005,
/// GUID-C30B590B). UNOPTIMIZED: see `behavior_unoptimized_guid_643be97c_a6d23ca1_773f494b`. Refused: BEHAVIOR without
/// TARGETDB of DB2, ORACLE or MSSQLSERVER before it (COBES0201, GUID-34A47026), and UPD_CURSOR=DYNAMIC with
/// TARGETDB=ORACLE (COBES0208, GUID-BE5DA735).
#[test]
fn behavior_of_open_esql() {
    let lowered = |directive: &str, procedure: &str| {
        let source = format!("$SET {directive}\n{}", source(procedure).replace(SQLCA, OPEN_ESQL_SQLCA));
        MICRO_FOCUS.with(|m| m.set(true));
        let out = lowered_with(&source, None).map(|_| ());
        MICRO_FOCUS.with(|m| m.set(false));
        out
    };
    let scrolling = |query: &str| {
        let toml = answer(query, "rows = [[\"A1\"], [\"A2\"]]");
        let procedure = format!("SQL{{DECLARE C1 CURSOR FOR {query}}} SQL{{OPEN C1}} SQL{{FETCH LAST C1 INTO :NAME}} DISPLAY NAME.
            SQL{{FETCH PRIOR C1 INTO :NAME}} DISPLAY NAME.");
        (toml, procedure)
    };
    let (update, read_only, neither) = ("SELECT A FROM T FOR UPDATE OF A", "SELECT A FROM T FOR READ ONLY", "SELECT A FROM T");
    let scrolls = |directive: &str, query: &str| {
        let (toml, procedure) = scrolling(query);
        assert_eq!(with_sql_directive(directive, &toml, &procedure), ("A2   \nA1   \n".into(), Ok(0)), "{directive}: {query}");
    };
    let forward = |directive: &str, query: &str| {
        let errors = lowered(directive, &scrolling(query).1).unwrap_err();
        assert!(errors.iter().any(|e| e.contains("the cursor C1 only goes forward")), "{directive}: {query}: {errors:?}");
    };
    for directive in ["SQL", "SQL(TARGETDB=DB2 BEHAVIOR=OPTIMIZED)", "SQL(TARGETDB=DB2 BEHAVIOR=MAINFRAME)"] {
        scrolls(directive, update);
        forward(directive, neither);
        forward(directive, read_only);
    }
    scrolls("SQL(TARGETDB=DB2 BEHAVIOR=ANSI)", update);
    scrolls("SQL(TARGETDB=DB2 BEHAVIOR=ANSI)", neither);
    forward("SQL(TARGETDB=DB2 BEHAVIOR=ANSI)", read_only);
    // READ ONLY of OpenESQL in DECLARE makes it read only.
    let errors = lowered("SQL(TARGETDB=DB2 BEHAVIOR=ANSI)", "SQL{DECLARE C1 READ ONLY CURSOR FOR SELECT A FROM T} SQL{OPEN C1} SQL{FETCH LAST C1 INTO :NAME}.").unwrap_err();
    assert!(errors.iter().any(|e| e.contains("the cursor C1 only goes forward")), "{errors:?}");
    // The primitive directives.
    forward("SQL(TARGETDB=ORACLE BEHAVIOR=OPTIMIZED UPD_CURSOR=FORWARD)", update);
    scrolls("SQL(TARGETDB=ORACLE BEHAVIOR=OPTIMIZED DEF_CURSOR=UPD)", neither);
    scrolls("SQL(TARGETDB=DB2 BEHAVIOR=ANSI RO_CURSOR=STATIC)", read_only);
    forward("SQL(TARGETDB=DB2 BEHAVIOR=ANSI DEF_CURSOR=RO)", neither);
    scrolls("SQL(TARGETDB=DB2 BEHAVIOR=OPTIMIZED UPD_CURSOR=DYNAMIC)", update);
    // BEHAVIOR sets them to its own again.
    scrolls("SQL(TARGETDB=DB2 BEHAVIOR=ANSI DEF_CURSOR=RO)\n$SET SQL(TARGETDB=DB2 BEHAVIOR=ANSI)", neither);
    let others = "SQL(TARGETDB=ORACLE BEHAVIOR=MAINFRAME PF_RO_CURSOR=16 PF_UPD_CURSOR=4K UPD_CONCURRENCY=OPTCC IC_FH_ISOLATION=RR ISOLATION=CR AUTOFETCH NOAUTOFETCH)";
    scrolls(others, update);
    forward(others, neither);
    for (directive, why) in [
        ("SQL(NOTARGETDB DEF_CURSOR=UPD)", "only works after BEHAVIOR and TARGETDB"),
        // BEHAVIOR needs TARGETDB of DB2, ORACLE or MSSQLSERVER before it (COBES0201, GUID-34A47026).
        ("SQL(BEHAVIOR=OPTIMIZED)", "COBES0201, GUID-34A47026"),
        ("SQL(BEHAVIOR=UNOPTIMIZED)", "COBES0201, GUID-34A47026"),
        ("SQL(BEHAVIOR=ANSI TARGETDB=DB2)", "COBES0201, GUID-34A47026"),
        ("SQL(TARGETDB=INFORMIX BEHAVIOR=MAINFRAME)", "COBES0201, GUID-34A47026"),
        ("SQL(TARGETDB=POSTGRESQL)\n$SET SQL(BEHAVIOR=ANSI)", "COBES0201, GUID-34A47026"),
        // UPD_CURSOR=DYNAMIC cannot be given with TARGETDB=ORACLE (COBES0208, GUID-BE5DA735), in either order.
        ("SQL(TARGETDB=ORACLE BEHAVIOR=ANSI UPD_CURSOR=DYNAMIC)", "COBES0208, GUID-BE5DA735"),
        ("SQL(TARGETDB=DB2 BEHAVIOR=ANSI UPD_CURSOR=DYNAMIC)\n$SET SQL(TARGETDB=ORACLE)", "COBES0208, GUID-BE5DA735"),
        ("SQL(TARGETDB=DB2 DEF_CURSOR=UPD BEHAVIOR=ANSI)", "only works after BEHAVIOR and TARGETDB"),
    ] {
        let errors = lowered(directive, "SQL{COMMIT}.").unwrap_err();
        assert!(errors.iter().any(|e| e.contains(why)), "{directive}: {errors:?}");
    }
}

/// BEHAVIOR=UNOPTIMIZED brings back what earlier products did: a cursor which is not declared read only scrolls
/// and is updatable (HRDBRHSQLO08, GUID-643BE97C of Enterprise Developer 2.3), and the cursors stay open after
/// COMMIT and ROLLBACK, as CLOSE_ON_COMMIT and CLOSE_ON_ROLLBACK are then ignored (GUID-A6D23CA1, GUID-773F494B,
/// GUID-F83D3B45). Refused: a FETCH which scrolls a cursor FOR READ ONLY, as no page tells whether it scrolls;
/// the primitive directives, which the tables of HRDBRHSQLO08 have no column of UNOPTIMIZED for; ANSI92ENTRY,
/// which closes the cursors at the end of a transaction (HRDBRHSQLO05); and SET SCROLLOPTION, which then
/// chooses at run time whether the cursors declared after it scroll (HRDBRHESQL0Y).
#[test]
fn behavior_unoptimized_guid_643be97c_a6d23ca1_773f494b() {
    let lowered = |directive: &str, procedure: &str| {
        let source = format!("$SET {directive}\n{}", source(procedure).replace(SQLCA, OPEN_ESQL_SQLCA));
        MICRO_FOCUS.with(|m| m.set(true));
        let out = lowered_with(&source, None).map(|_| ());
        MICRO_FOCUS.with(|m| m.set(false));
        out
    };
    let unoptimized = "SQL(TARGETDB=DB2 BEHAVIOR=UNOPTIMIZED)";
    for query in ["SELECT A FROM T FOR UPDATE OF A", "SELECT A FROM T"] {
        let toml = answer(query, "rows = [[\"A1\"], [\"A2\"]]");
        let procedure = format!("SQL{{DECLARE C1 CURSOR FOR {query}}} SQL{{OPEN C1}} SQL{{FETCH LAST C1 INTO :NAME}} DISPLAY NAME.
            SQL{{FETCH PRIOR C1 INTO :NAME}} DISPLAY NAME.");
        assert_eq!(with_sql_directive(unoptimized, &toml, &procedure), ("A2   \nA1   \n".into(), Ok(0)), "{query}");
        // Another BEHAVIOR after it is that one.
        if query == "SELECT A FROM T" {
            let errors = lowered("SQL(TARGETDB=DB2 BEHAVIOR=UNOPTIMIZED)\n$SET SQL(TARGETDB=DB2 BEHAVIOR=OPTIMIZED)", &procedure).unwrap_err();
            assert!(errors.iter().any(|e| e.contains("the cursor C1 only goes forward")), "{errors:?}");
        }
    }
    let read_only = "SQL{DECLARE C1 CURSOR FOR SELECT A FROM T FOR READ ONLY} SQL{OPEN C1} SQL{FETCH LAST C1 INTO :NAME}.";
    let errors = lowered(unoptimized, read_only).unwrap_err();
    assert!(errors.iter().any(|e| e.contains("the cursor C1 only goes forward") && e.contains("GUID-643BE97C")), "{errors:?}");
    // FETCH NEXT of a cursor FOR READ ONLY is done.
    let toml = answer("SELECT A FROM T FOR READ ONLY", "rows = [[\"A1\"]]");
    let next = "SQL{DECLARE C1 CURSOR FOR SELECT A FROM T FOR READ ONLY} SQL{OPEN C1} SQL{FETCH C1 INTO :NAME} DISPLAY NAME.";
    assert_eq!(with_sql_directive(unoptimized, &toml, next), ("A1   \n".into(), Ok(0)));
    // The cursors stay open after COMMIT and ROLLBACK, whatever CLOSE_ON_COMMIT and CLOSE_ON_ROLLBACK say.
    let rows = format!("other-sql = {{ sqlcode = 0 }}\n{}", answer("SELECT A FROM T", "rows = [[\"A1\"], [\"A2\"]]"));
    for end in ["COMMIT", "ROLLBACK"] {
        let procedure = format!("SQL{{DECLARE C1 CURSOR FOR SELECT A FROM T}} SQL{{OPEN C1}} SQL{{FETCH C1 INTO :NAME}} DISPLAY NAME.
            SQL{{{end}}} SQL{{FETCH C1 INTO :NAME}} DISPLAY NAME.");
        for directive in [unoptimized, "SQL(TARGETDB=DB2 BEHAVIOR=UNOPTIMIZED CLOSE_ON_COMMIT=YES CLOSE_ON_ROLLBACK=YES)"] {
            assert_eq!(with_sql_directive(directive, &rows, &procedure), ("A1   \nA2   \n".into(), Ok(0)), "{directive}: {end}");
        }
        let failed = with_sql_directive("SQL(TARGETDB=DB2 BEHAVIOR=OPTIMIZED)", &rows, &procedure).1.unwrap_err();
        assert!(failed.contains(&format!("is still open after {end}")), "{failed}");
    }
    for (directive, procedure, why) in [
        ("SQL(TARGETDB=DB2 BEHAVIOR=UNOPTIMIZED DEF_CURSOR=UPD)", "SQL{COMMIT}.", "no column for BEHAVIOR=UNOPTIMIZED"),
        ("SQL(TARGETDB=ORACLE BEHAVIOR=UNOPTIMIZED RO_CURSOR=STATIC)", "SQL{COMMIT}.", "no column for BEHAVIOR=UNOPTIMIZED"),
        ("SQL(TARGETDB=DB2 BEHAVIOR=UNOPTIMIZED ANSI92ENTRY)", "SQL{COMMIT}.", "no page tells which one wins"),
        ("SQL(ANSI92ENTRY)\n$SET SQL(TARGETDB=DB2 BEHAVIOR=UNOPTIMIZED)", "SQL{COMMIT}.", "no page tells which one wins"),
        ("SQL(TARGETDB=DB2 BEHAVIOR=UNOPTIMIZED)", "SQL{SET SCROLLOPTION FORWARD}.", "chooses at run time whether the cursors declared after it scroll"),
        ("SQL(TARGETDB=DB2 BEHAVIOR=UNOPTIMIZED)", "SQL{SET CONCURRENCY READONLY}.", "makes the cursors after it read only"),
    ] {
        let errors = lowered(directive, procedure).unwrap_err();
        assert!(errors.iter().any(|e| e.contains(why)), "{directive}: {errors:?}");
    }
    // SET SCROLLOPTION and SET CONCURRENCY need BEHAVIOR=UNOPTIMIZED (依存関係 of HRDBRHESQL0Y and HRDBRHESQL0V);
    // without it they are executed as the other settings are, with what `other-sql` says, and do not choose
    // whether a cursor scrolls here. SET CONCURRENCY other than READONLY only tells how rows are locked.
    let others = "other-sql = { sqlcode = 0 }\n";
    for set in ["SET SCROLLOPTION FORWARD", "SET CONCURRENCY READONLY"] {
        assert_eq!(with_sql_directive("SQL", others, &format!("SQL{{{set}}} DISPLAY SQLCODE.")), ("+0000000000\n".into(), Ok(0)), "{set}");
    }
    assert_eq!(with_sql_directive(unoptimized, others, "SQL{SET CONCURRENCY LOCKCC} DISPLAY SQLCODE."), ("+0000000000\n".into(), Ok(0)));
}

/// AUTOCOMMIT (HRDBRHSQLO06), TRANSACTION=AUTO (GUID-89019343) and ESQLVERSION=2.0, which sets AUTOCOMMIT and
/// CURSORCASE (HRDBRHSQLO0K): each statement is committed after it, until SET AUTOCOMMIT OFF, which overrides the
/// directive, or BEGIN TRANSACTION, whose transaction the next COMMIT or ROLLBACK ends; SET AUTOCOMMIT ON turns it
/// on. Whether that commit closes the cursors which are open no page tells, so a FETCH of one then needs an
/// answer of its own in the description, as after COMMIT; other statements are executed as without it.
#[test]
fn autocommit_hrdbrhsqlo06_guid_89019343_hrdbrhsqlo0k() {
    let rows = format!("other-sql = {{ sqlcode = 0 }}\n{}", answer("SELECT A FROM T", "rows = [[\"A1\"], [\"A2\"]]"));
    let cursor = "SQL{DECLARE C1 CURSOR FOR SELECT A FROM T} SQL{OPEN C1} SQL{FETCH C1 INTO :NAME} DISPLAY NAME.
        SQL{FETCH C1 INTO :NAME} DISPLAY NAME.";
    let fetched = ("A1   \nA2   \n".to_string(), Ok(0));
    for directive in ["SQL(AUTOCOMMIT)", "SQL(TRANSACTION=AUTO)", "SQL(ESQLVERSION=2.0)", "SQL(NOAUTOCOMMIT AUTOCOMMIT)"] {
        let failed = with_sql_directive(directive, &rows, cursor).1.unwrap_err();
        assert!(failed.contains("whether the cursor C1 is still open after the commit of autocommit mode depends on the database"), "{directive}: {failed}");
        // SET AUTOCOMMIT OFF overrides it; BEGIN TRANSACTION starts a transaction.
        for first in ["SET AUTOCOMMIT OFF", "SET AUTOCOMMIT = OFF", "BEGIN TRANSACTION", "BEGIN TRAN T1"] {
            assert_eq!(with_sql_directive(directive, &rows, &format!("SQL{{{first}}} {cursor}")), fetched, "{directive}: {first}");
        }
        // COMMIT ends the transaction, and the connection is in autocommit mode again.
        let again = format!("SQL{{BEGIN TRANSACTION}} SQL{{COMMIT}} {cursor}");
        let failed = with_sql_directive(directive, &rows, &again).1.unwrap_err();
        assert!(failed.contains("after the commit of autocommit mode"), "{directive}: {failed}");
    }
    for directive in ["SQL", "SQL(NOAUTOCOMMIT)", "SQL(AUTOCOMMIT NOAUTOCOMMIT)", "SQL(TRANSACTION=AUTO TRANSACTION=LOCAL)", "SQL(ESQLVERSION=3.0)"] {
        assert_eq!(with_sql_directive(directive, &rows, cursor), fetched, "{directive}");
    }
    // SET AUTOCOMMIT ON turns it on; BEGIN TRANSACTION outside autocommit mode starts nothing of it.
    let failed = with_sql_directive("SQL", &rows, &format!("SQL{{SET AUTOCOMMIT ON}} {cursor}")).1.unwrap_err();
    assert!(failed.contains("after the commit of autocommit mode"), "{failed}");
    assert_eq!(with_sql_directive("SQL", &rows, &format!("SQL{{BEGIN TRANSACTION}} SQL{{COMMIT}} SQL{{SET AUTOCOMMIT OFF}} {cursor}")), fetched);
    // The other statements are executed as without it.
    let toml = answer("INSERT INTO T VALUES (:NAME)", "with = { NAME = \"\" }\nsqlcode = 0");
    let insert = "MOVE SPACES TO NAME. SQL{INSERT INTO T VALUES (:NAME)} DISPLAY SQLCODE.";
    assert_eq!(with_sql_directive("SQL(AUTOCOMMIT)", &toml, insert), ("+0000000000\n".into(), Ok(0)));
    // ESQLVERSION=2.0 sets CURSORCASE too.
    let two = "other-sql = { sqlcode = 0 }\n".to_string() + &answer("SELECT A FROM T", "rows = [[\"A1\"]]") + &answer("SELECT B FROM T", "rows = [[\"B1\"]]");
    let cased = "SQL{SET AUTOCOMMIT OFF} SQL{DECLARE c1 CURSOR FOR SELECT A FROM T} SQL{DECLARE C1 CURSOR FOR SELECT B FROM T}
        SQL{OPEN C1} SQL{OPEN c1} SQL{FETCH c1 INTO :NAME} DISPLAY NAME. SQL{FETCH C1 INTO :NAME} DISPLAY NAME.";
    assert_eq!(with_sql_directive("SQL(ESQLVERSION=2.0)", &two, cased), ("A1   \nB1   \n".into(), Ok(0)));
    // HRDBRHSQLO0K tells what each value sets, not whether a later one takes back what 2.0 set: that is refused.
    let errors = refused_with_directive("SQL(ESQLVERSION=2.0)\n$SET SQL(ESQLVERSION=3.0)", "SQL{COMMIT}.");
    assert!(errors.iter().any(|e| e.contains("does not tell whether another value takes them back")), "{errors:?}");
    let failed = with_sql_directive("SQL(ESQLVERSION=3.0 ESQLVERSION=2.0)", &rows, cursor).1.unwrap_err();
    assert!(failed.contains("after the commit of autocommit mode"), "{failed}");
}

/// SET AUTOCOMMIT is for the connection (HRDBRHSQLO06): each connection which CONNECT makes starts with the mode
/// of the directives, SET CONNECTION and AT choose the connection whose mode a statement has, and DISCONNECT ends
/// one. A connection chosen by a host variable is not followed: once a connection has a mode of its own, CONNECT,
/// SET CONNECTION and DISCONNECT with a host variable are refused, and so are SET AUTOCOMMIT and BEGIN TRANSACTION
/// after one chose the current connection.
#[test]
fn autocommit_per_connection_hrdbrhsqlo06() {
    let rows = format!("other-sql = {{ sqlcode = 0 }}\n{}", answer("SELECT A FROM T", "rows = [[\"A1\"], [\"A2\"]]"));
    let cursor = "SQL{DECLARE C1 CURSOR FOR SELECT A FROM T} SQL{OPEN C1} SQL{FETCH C1 INTO :NAME} DISPLAY NAME.
        SQL{FETCH C1 INTO :NAME} DISPLAY NAME.";
    let fetched = ("A1   \nA2   \n".to_string(), Ok(0));
    let two = "SQL{CONNECT TO 'DSN1' AS A} SQL{CONNECT TO 'DSN1' AS B} SQL{SET AUTOCOMMIT OFF}";
    // B is not in autocommit mode, A still is.
    assert_eq!(with_sql_directive("SQL(AUTOCOMMIT)", &rows, &format!("{two} {cursor}")), fetched);
    for back in ["SQL{SET CONNECTION A}", "SQL{SET CONNECTION B} SQL{DISCONNECT CURRENT} SQL{CONNECT TO 'DSN1' AS B}"] {
        let failed = with_sql_directive("SQL(AUTOCOMMIT)", &rows, &format!("{two} {back} {cursor}")).1.unwrap_err();
        assert!(failed.contains("after the commit of autocommit mode"), "{back}: {failed}");
    }
    // Without a name, and after DISCONNECT ALL, as well.
    let again = "SQL{SET AUTOCOMMIT OFF} SQL{DISCONNECT ALL} SQL{CONNECT TO 'DSN1'}";
    let failed = with_sql_directive("SQL(AUTOCOMMIT)", &rows, &format!("{again} {cursor}")).1.unwrap_err();
    assert!(failed.contains("after the commit of autocommit mode"), "{failed}");
    // CONNECT ... AT A starts the connection A again, in the mode of the directives.
    let at = "SQL{AT A SET AUTOCOMMIT OFF} SQL{DISCONNECT A} SQL{CONNECT :NAME IDENTIFIED BY :Q AT A USING :Q}
        SQL{AT A DECLARE C1 CURSOR FOR SELECT A FROM T} SQL{OPEN C1} SQL{FETCH C1 INTO :NAME} DISPLAY NAME.";
    // The answer of a cursor at a database has AT before its query.
    let at_rows = format!("{rows}{}", answer("AT A SELECT A FROM T", "rows = [[\"A1\"], [\"A2\"]]"));
    let failed = with_sql_directive("SQL(AUTOCOMMIT)", &at_rows, at).1.unwrap_err();
    assert!(failed.contains("after the commit of autocommit mode"), "{failed}");
    // CONNECT ... AT A does not make A the current connection: B stays current, with its mode OFF.
    let current = "SQL{CONNECT TO 'DSN1' AS B} SQL{SET CONNECTION B} SQL{SET AUTOCOMMIT OFF}
        SQL{CONNECT :NAME IDENTIFIED BY :Q AT A USING :Q}";
    assert_eq!(with_sql_directive("SQL(AUTOCOMMIT)", &rows, &format!("{current} {cursor}")), fetched);
    // A connection named by a host variable.
    let host = "MOVE 'B' TO NAME. SQL{SET AUTOCOMMIT OFF} SQL{CONNECT TO 'DSN1' AS :NAME}.";
    let failed = with_sql_directive("SQL(AUTOCOMMIT)", &rows, host).1.unwrap_err();
    assert!(failed.contains("names a connection by a host variable"), "{failed}");
    let host = "MOVE 'B' TO NAME. SQL{CONNECT TO 'DSN1' AS :NAME} SQL{SET AUTOCOMMIT OFF}.";
    let failed = with_sql_directive("SQL(AUTOCOMMIT)", &rows, host).1.unwrap_err();
    assert!(failed.contains("the current connection was chosen by a host variable"), "{failed}");
}

/// A cursor which the commit of autocommit mode may have closed is as one after COMMIT: OPEN of it again, also
/// with CHECKDUPCURSOR, and CLOSE of it go by their answers in the description, as the run time cannot tell
/// whether it is still open (HRDBRHSQLO06, HRDBRHSQLO0A).
#[test]
fn autocommit_reopen_and_close_hrdbrhsqlo06_hrdbrhsqlo0a() {
    let rows = "other-sql = { sqlcode = 0 }\n".to_string() + &answer("SELECT A FROM T", "rows = [[\"A1\"]]") + &answer("SELECT A FROM T", "rows = [[\"B1\"]]");
    let procedure = "SQL{DECLARE C1 CURSOR FOR SELECT A FROM T} SQL{OPEN C1} SQL{OPEN C1} DISPLAY SQLCODE. SQL{CLOSE C1} DISPLAY SQLCODE.";
    assert_eq!(with_sql_directive("SQL(AUTOCOMMIT CHECKDUPCURSOR)", &rows, procedure), ("+0000000000\n+0000000000\n".into(), Ok(0)));
    // Without autocommit mode CHECKDUPCURSOR gives -19516 and 24000 (HRDBRHSQLO0A).
    let checked = "SQL{DECLARE C1 CURSOR FOR SELECT A FROM T} SQL{OPEN C1} SQL{OPEN C1} DISPLAY SQLCODE.";
    assert_eq!(with_sql_directive("SQL(CHECKDUPCURSOR)", &rows, checked), ("-0000019516\n".into(), Ok(0)));
}

/// A date, a time or a timestamp of the database goes into a PIC X host variable as DATE, DATEDELIM, TIME,
/// TIMEDELIM and TSTAMPSEP tell, by default as ISO 8601 has it (GUID-E8BBD698, GUID-33CA5D04, GUID-E47A78EC,
/// GUID-CEFF4D8D, GUID-B051F24F, GUID-297498B4); with DETECTDATE (CLIENT or PICX) one in those forms in a PIC X
/// host variable is sent as ISO 8601 has it, and the answers are for that (HRDBRHSQLO0J). DETECTDATE=SQLTYPE is
/// only for SQLTYPE host variables; DETECTDATE=SERVER is refused, as it asks the database.
#[test]
fn dates_and_times_of_open_esql() {
    let toml = answer(
        "SELECT D, T, S INTO :DT, :TM, :TS FROM X",
        "rows = [[{ date = \"2026-12-07\" }, { time = \"13:05:09\" }, { timestamp = \"2026-12-07 13:05:09.123456\" }]]",
    );
    let procedure = "SQL{SELECT D, T, S INTO :DT, :TM, :TS FROM X} DISPLAY FUNCTION TRIM(DT) \"|\" FUNCTION TRIM(TM) \"|\" FUNCTION TRIM(TS).";
    for (directive, shown) in [
        ("SQL", "2026-12-07|13:05:09|2026-12-07 13:05:09.123456"),
        ("SQL(DATE=ODBC TIME=JIS)", "2026-12-07|13:05:09|2026-12-07 13:05:09.123456"),
        ("SQL(DATE=USA TIME=ISO)", "12/07/2026|13.05.09|2026-12-07 13:05:09.123456"),
        ("SQL(DATE=EUR TIME=EUR)", "07.12.2026|13.05.09|2026-12-07 13:05:09.123456"),
        ("SQL(DATE=ISO DATE=JIS TIME=USA)", "2026-12-07|01:05 PM|2026-12-07 13:05:09.123456"),
        ("SQL(DATE=USA DATEDELIM=- TIME=EUR TIMEDELIM=:)", "12-07-2026|13:05:09|2026-12-07 13:05:09.123456"),
        ("SQL(DATEDELIM=/ TIMEDELIM=.)", "2026/12/07|13.05.09|2026-12-07 13:05:09.123456"),
        ("SQL(TSTAMPSEP='-')", "2026-12-07|13:05:09|2026-12-07-13.05.09.123456"),
        ("SQL(TSTAMPSEP='T')", "2026-12-07|13:05:09|2026-12-07T13:05:09.123456"),
        ("SQL(TSTAMPSEP=\"t\")", "2026-12-07|13:05:09|2026-12-07t13:05:09.123456"),
    ] {
        assert_eq!(with_sql_directive(directive, &toml, procedure), (format!("{shown}\n"), Ok(0)), "{directive}");
    }
    // TIME=USA does not tell how a time before 1 AM is put.
    let midnight = answer("SELECT T INTO :TM FROM X", "rows = [[{ time = \"00:30:00\" }]]");
    let failed = with_sql_directive("SQL(TIME=USA)", &midnight, "SQL{SELECT T INTO :TM FROM X}.").1.unwrap_err();
    assert!(failed.contains("whether a time before 1 AM is put as 12 or as 00"), "{failed}");
    // Only a PIC X host variable gets one.
    let failed = with_sql_directive("SQL", &answer("SELECT D INTO :N FROM X", "rows = [[{ date = \"2026-12-07\" }]]"), "SQL{SELECT D INTO :N FROM X}.").1.unwrap_err();
    assert!(failed.contains("but :N is not one"), "{failed}");
    // They are for OpenESQL.
    let failed = outcome(&toml, &source(procedure)).1.unwrap_err();
    assert!(failed.contains("has a date, a time or a timestamp, which are for OpenESQL"), "{failed}");
    // DETECTDATE: what is sent.
    let sent = |cell: &str| {
        answer("INSERT INTO X VALUES (:DT)", &format!("with = {{ DT = {cell} }}\nsqlcode = 0")) + &answer("INSERT INTO X VALUES (:DT)", "sqlcode = 100")
    };
    let insert = |text: &str| format!("MOVE \"{text}\" TO DT. SQL{{INSERT INTO X VALUES (:DT)}} DISPLAY SQLCODE.");
    let (found, not_found) = ("+0000000000\n", "+0000000100\n");
    let date = sent("{ date = \"2026-12-07\" }");
    for (directive, text, out) in [
        ("SQL(DETECTDATE DATE=EUR)", "07.12.2026", found),
        ("SQL(DETECTDATE=CLIENT DATE=USA DATEDELIM=-)", "12-07-2026", found),
        ("SQL(DETECTDATE=PICX DATE=USA)", "12/07/2026", found),
        ("SQL(DETECTDATE)", "2026-12-07", found),
        ("SQL(DATE=EUR)", "07.12.2026", not_found),
        ("SQL(DETECTDATE NODETECTDATE DATE=EUR)", "07.12.2026", not_found),
        ("SQL(DETECTDATE=SQLTYPE DATE=EUR)", "07.12.2026", not_found),
        ("SQL(DETECTDATE DATE=EUR)", "31.02.2026", not_found),
    ] {
        assert_eq!(with_sql_directive(directive, &date, &insert(text)), (out.to_string(), Ok(0)), "{directive}: {text}");
    }
    let time = sent("{ time = \"13:00:00\" }");
    for (directive, text, out) in [
        ("SQL(DETECTDATE TIME=USA)", "1 PM", found),
        ("SQL(DETECTDATE TIME=USA)", "01:00 pm", found),
        ("SQL(DETECTDATE TIME=USA)", "1PM", not_found),
        ("SQL(DETECTDATE TIME=ISO)", "13.00.00", found),
        ("SQL(DETECTDATE TIME=EUR TIMEDELIM=-)", "13-00-00", found),
    ] {
        assert_eq!(with_sql_directive(directive, &time, &insert(text)), (out.to_string(), Ok(0)), "{directive}: {text}");
    }
    let midnight = sent("{ time = \"00:00:00\" }");
    assert_eq!(with_sql_directive("SQL(DETECTDATE TIME=USA)", &midnight, &insert("00:00 AM")), (found.to_string(), Ok(0)));
    assert_eq!(with_sql_directive("SQL(DETECTDATE TIME=USA)", &midnight, &insert("12:00 AM")), (found.to_string(), Ok(0)));
    let stamp = sent("{ timestamp = \"2026-12-07 13:05:09.123456\" }");
    for (directive, text, out) in [
        ("SQL(DETECTDATE TSTAMPSEP='-')", "2026-12-07-13.05.09.123456", found),
        ("SQL(DETECTDATE TSTAMPSEP='-')", "2026-12-07 13.05.09.123456", found),
        ("SQL(DETECTDATE TSTAMPSEP='-')", "2026-12-07T13:05:09.123456", found),
        ("SQL(DETECTDATE TSTAMPSEP='-')", "2026-12-07-13:05:09.123456", not_found),
        ("SQL(DETECTDATE TSTAMPSEP='/')", "2026-12-07/13:05:09.123456", found),
        ("SQL(DETECTDATE)", "2026-12-07 13:05:09.123456", found),
        ("SQL(TSTAMPSEP='-')", "2026-12-07-13.05.09.123456", not_found),
    ] {
        assert_eq!(with_sql_directive(directive, &stamp, &insert(text)), (out.to_string(), Ok(0)), "{directive}: {text}");
    }
    for (directive, why) in [("SQL(DETECTDATE=SERVER)", "asks the database"), ("SQL(DATEDELIM=AB)", "not one character")] {
        let source = format!("$SET {directive}\n{}", source("SQL{COMMIT}.").replace(SQLCA, OPEN_ESQL_SQLCA));
        MICRO_FOCUS.with(|m| m.set(true));
        let errors = lowered_with(&source, None).map(|_| ()).unwrap_err();
        MICRO_FOCUS.with(|m| m.set(false));
        assert!(errors.iter().any(|e| e.contains(why)), "{directive}: {errors:?}");
    }
}

/// ERRORMAP names an error map, which the description has in `error-maps` with the records of its file: when
/// SQLCODE is not 0 or SQLSTATE not 00000, the first record for them and the message, of which 0 and 00000 are
/// for any and the substring is looked for in the whole message in its case, replaces them, and the message
/// unless it is left out; ~ makes it spaces with a length of 0 (SQL エラー マッピング GUID-7736738D, with its
/// examples; GUID-E6B632EE; SQL Error Mapping of Visual COBOL 12.0, rzl1742952189757, which has the same rules).
#[test]
fn error_maps_of_open_esql() {
    let maps = "[error-maps]\nPgMap = [\"1, 21000, ,-811, 21000\", '0, 00000,\"duplicate\", -803, 22002, Unique constraint violation', \
                \"0, 01004, , 0, 00000, ~\", \"100, 02000, , 1403, 02000\", \"0, 00000, 'a, b', 5, 01ABC, 'x, y '\"]\n";
    let ending = |body: &str| format!("{maps}{}", answer("DELETE FROM T", body));
    let procedure = "SQL{DELETE FROM T} DISPLAY SQLCODE SQLSTATE \"|\" FUNCTION TRIM(SQLERRMC) \"|\". MOVE SQLERRML TO C. DISPLAY C.";
    for (body, shown) in [
        ("sqlcode = 1\nsqlstate = \"21000\"\nmessage = \"more than one row\"", "-000000081121000|more than one row|\n   17"),
        ("sqlcode = -1\nsqlstate = \"23505\"\nmessage = \"ERROR: duplicate key value\"", "-000000080322002|Unique constraint violation|\n   27"),
        ("sqlcode = -1\nsqlstate = \"23505\"\nmessage = \"ERROR: Duplicate key value\"", "-000000000123505|ERROR: Duplicate key value|\n   26"),
        ("sqlcode = 0\nsqlstate = \"01004\"\nmessage = \"data truncated\"", "+000000000000000|"),
        ("sqlcode = 100", "+000000140302000|"),
        ("sqlcode = -2\nsqlstate = \"42000\"\nmessage = \"it has a, b in it\"", "+000000000501ABC|x, y|\n    5"),
        ("sqlcode = -1\nsqlstate = \"42000\"\nmessage = \"syntax\"", "-000000000142000|syntax|\n    6"),
    ] {
        let (out, result) = with_sql_directive("SQL(ERRORMAP=PgMap)", &ending(body), procedure);
        assert_eq!(result, Ok(0), "{body}");
        assert!(out.starts_with(shown), "{body}: {out:?}");
    }
    // ~ leaves the message as spaces, with a length of 0.
    let (out, _) = with_sql_directive("SQL(ERRORMAP=PgMap)", &ending("sqlcode = 0\nsqlstate = \"01004\"\nmessage = \"data truncated\""), procedure);
    assert!(out.ends_with("    0\n") && !out.contains("data truncated"), "{out:?}");
    // WHENEVER looks at the SQLCODE as mapped: the +1 of a SELECT with more rows becomes -811, an error.
    let whenever = "SQL{WHENEVER SQLERROR GO TO E}. SQL{WHENEVER SQLWARNING CONTINUE}. SQL{DELETE FROM T}. DISPLAY 'ON'. STOP RUN. E. DISPLAY 'E'.";
    let more = ending("sqlcode = 1\nsqlstate = \"21000\"\nmessage = \"more than one row\"");
    assert_eq!(with_sql_directive("SQL(ERRORMAP=PgMap)", &more, whenever), ("E\n".into(), Ok(0)));
    assert_eq!(with_sql_directive("SQL", &more, whenever), ("ON\n".into(), Ok(0)));
    // Without ERRORMAP nothing is mapped.
    let (out, _) = with_sql_directive("SQL", &ending("sqlcode = 1\nsqlstate = \"21000\"\nmessage = \"more than one row\""), procedure);
    assert!(out.starts_with("+000000000121000|"), "{out:?}");
    let failed = with_sql_directive("SQL(ERRORMAP=pgmap)", &ending("sqlcode = -1\nsqlstate = \"42000\""), procedure).1.unwrap_err();
    assert!(failed.contains("has no error map pgmap"), "{failed}");
    for (records, why) in [
        ("\"1, 21000\"", "has 2 values, but a record has 5 or 6"),
        ("\"0, 00000, ~, 1, 00000\"", "tells ~ only as what the message becomes"),
        ("\"x, 00000, , 1, 00000\"", "is not an SQLCODE"),
        ("\"0, 0000, , 1, 00000\"", "is not an SQLSTATE of 5 characters"),
        ("\"0, 00000, 'a, 1, 00000\"", "a quote which is not closed"),
    ] {
        let text = format!("format = 1\n[error-maps]\nM = [{records}]\n");
        let failed = Description::parse(&text, "in.toml", Path::new("")).map(|_| ()).unwrap_err().to_string();
        assert!(failed.contains(why), "{records}: {failed}");
    }
}

/// The names of cursors are told apart by case with CURSORCASE, and not with NOCURSORCASE, the default
/// (HRDBRHSQLO0F of Visual COBOL 11.0).
#[test]
fn cursorcase_of_open_esql() {
    let lowered = |directive: &str, procedure: &str| {
        let source = format!("$SET {directive}\n{}", source(procedure).replace(SQLCA, OPEN_ESQL_SQLCA));
        MICRO_FOCUS.with(|m| m.set(true));
        let out = lowered_with(&source, None).map(|_| ());
        MICRO_FOCUS.with(|m| m.set(false));
        out
    };
    let rows = answer("SELECT A FROM T", "rows = [[\"A1\"]]") + &answer("SELECT B FROM T", "rows = [[\"B1\"]]");
    let two = "SQL{DECLARE c1 CURSOR FOR SELECT A FROM T} SQL{DECLARE C1 CURSOR FOR SELECT B FROM T}
        SQL{OPEN C1} SQL{OPEN c1} SQL{FETCH c1 INTO :NAME} DISPLAY NAME. SQL{FETCH C1 INTO :NAME} DISPLAY NAME.";
    assert_eq!(with_sql_directive("SQL(CURSORCASE)", &rows, two), ("A1   \nB1   \n".into(), Ok(0)));
    for directive in ["SQL", "SQL(NOCURSORCASE)"] {
        let errors = lowered(directive, two).unwrap_err();
        assert!(errors.iter().any(|e| e.contains("the cursor C1 is declared twice")), "{directive}: {errors:?}");
    }
    let one = "SQL{DECLARE c1 CURSOR FOR SELECT A FROM T} SQL{OPEN C1} SQL{FETCH c1 INTO :NAME} DISPLAY NAME.";
    assert_eq!(with_sql_directive("SQL", &rows, one), ("A1   \n".into(), Ok(0)));
    let errors = lowered("SQL(CURSORCASE)", one).unwrap_err();
    assert!(errors.iter().any(|e| e.contains("there is no DECLARE for the cursor C1")), "{errors:?}");
}

/// Options of OpenESQL which change nothing that the answers tell apart, and those refused as their pages
/// do not tell what they change.
/// - PICXBINDING (GUID-B62C5427): only the spaces at the end of what a PIC X host variable sends, or an empty
///   text for one of only spaces with TRIMALL, which Oracle keeps as NULL as a database does; ALLOWNULLCHAR
///   goes only with DEFAULT.
/// - TARGETDB (HRDBRHSQLO12): only a FOR READ ONLY which OpenESQL itself adds; MSSQLSERVER is refused, as
///   AUTOFETCH is then on, whose page (HRDBRHSQLO07) is not clear on what it does to an error of OPEN.
///   PGSQL and PGSQLAWS, which Visual COBOL 12.0 adds (qqt1742952490982), are refused, as the rules follow 11.0.
/// - DECDEL (HRDBRHSQLO0I): the decimal point of the text of a number for ODBC.
/// - USER-SQLDA (GUID-80529280): only whether the precompiler takes an SQLDA for a host variable.
/// - ARRAYCHECK (GUID-3970CF2B): only whether the precompiler reports COBES0125 and COBES0112, which it may
///   give wrongly for an indicator table with a host variable which is not a table (GUID-5C18BD3D,
///   HRDBRHSQLE0L); a group then gets the indicators in order, as BKDBDBEDB2S011 has it.
/// - NIST (HRDBRHSQLO0R) and ODBCV3 (HRDBRHSQLO0U, HRDBRHSQLO05) are refused.
#[test]
fn options_of_open_esql_which_change_nothing_here() {
    let toml = answer("SELECT A, B INTO :R:INDS FROM T", "rows = [[12, { null = true }]]");
    let procedure = "SQL{SELECT A, B INTO :R:INDS FROM T}. DISPLAY R-N INDS(1) INDS(2).";
    for directive in ["SQL", "SQL(ARRAYCHECK)", "SQL(NOARRAYCHECK)"] {
        assert_eq!(with_sql_directive(directive, &toml, procedure), ("012+0000-0001\n".into(), Ok(0)), "{directive}");
    }
    let toml = answer("INSERT INTO T VALUES (:NAME)", "with = { NAME = \"\" }\nsqlcode = 0");
    let procedure = "MOVE SPACES TO NAME. SQL{INSERT INTO T VALUES (:NAME)} DISPLAY SQLCODE.";
    for directive in [
        "SQL",
        "SQL(PICXBINDING=TRIMALL TARGETDB=ORACLE)",
        "SQL(PICXBINDING=PAD)",
        "SQL(PICXBINDING=FIXED TARGETDB=DB2)",
        "SQL(PICXBINDING=TRIM PICXBINDING=VARIABLE NOTARGETDB)",
        "SQL(PICXBINDING=DEFAULT ALLOWNULLCHAR)",
        "SQL(DECDEL=COMMA)",
        "SQL(NODECDEL DECDEL=LOCAL DECDEL=PERIOD)",
        "SQL(USER-SQLDA=MAINFRAME)",
        "SQL(USER-SQLDA=ANSI USER-SQLDA=NONE NONIST NOODBCV3)",
    ] {
        assert_eq!(with_sql_directive(directive, &toml, procedure), ("+0000000000\n".into(), Ok(0)), "{directive}");
    }
    for (directive, why) in [
        ("SQL(NIST)", "NIST interpretation of ANSI 92 entry level"),
        ("SQL(ODBCV3)", "may then differ, but not which"),
        ("SQL(TARGETDB=MSSQLSERVER)", "once only on UNIX and once without that"),
        ("SQL(TARGETDB=PGSQL)", "qqt1742952490982"),
        ("SQL(TARGETDB=PGSQLAWS)", "qqt1742952490982"),
        ("SQL(ALLOWNULLCHAR PICXBINDING=PAD)", "ALLOWNULLCHAR goes only with PICXBINDING=DEFAULT"),
        ("SQL(PICXBINDING=VARIABLE ALLOWNULLCHAR)", "ALLOWNULLCHAR goes only with PICXBINDING=DEFAULT"),
    ] {
        let source = format!("$SET {directive}\n{}", source(procedure).replace(SQLCA, OPEN_ESQL_SQLCA));
        MICRO_FOCUS.with(|m| m.set(true));
        let errors = lowered_with(&source, None).map(|_| ()).unwrap_err();
        MICRO_FOCUS.with(|m| m.set(false));
        assert!(errors.iter().any(|e| e.contains(why)), "{directive}: {errors:?}");
    }
}

/// Lowers a program with a directive, for what it refuses.
fn refused_with_directive(directive: &str, procedure: &str) -> Vec<String> {
    let source = format!("$SET {directive}\n{}", source(procedure).replace(SQLCA, OPEN_ESQL_SQLCA));
    MICRO_FOCUS.with(|m| m.set(true));
    let errors = lowered_with(&source, None).map(|_| ()).unwrap_err();
    MICRO_FOCUS.with(|m| m.set(false));
    errors
}

/// The other options of the SQL directive of OpenESQL (SQL コンパイラ指令オプション, HRDBRHSQLO03 of Visual COBOL
/// 11.0): those which change nothing that the answers tell apart, and those refused as their pages do not tell
/// what they change.
/// - ACCESS and BIND (GUID-1C2B755B, GUID-ABD2838D): the statements become stored procedures of SQL Server.
/// - ALLOWSERVERSELECT (GUID-800C6712): which SELECT statements the precompiler passes on as they are.
/// - CONCAT and NOT (HRDBRHSQLO0C, HRDBRHSQLO0S): only the defaults, 33 and 172.
/// - DESCRIBEDTCHAR, DESCRIBEDTREC, DESCRIBEVARCHAR49, DESCRIBEVARCHARPICX (GUID-158F8CE2, GUID-D9FDAD96,
///   GUID-AE7E4012, GUID-56744C9F): type of columns is the SQLTYPE which DESCRIBE puts.
/// - ESQLVERSION (HRDBRHSQLO0K): 1.0 and 3.0 have the same defaults of SET CONCURRENCY and SET SCROLLOPTION
///   (HRDBRHESQL0V, HRDBRHESQL0Y), 3.1 longer messages; 2.0: see `autocommit_hrdbrhsqlo06_guid_89019343_hrdbrhsqlo0k`.
/// - GEN-CC2, GEN-CLASS-VAR, IGNORE-NESTED, JIT, PRE, OPTPER (GUID-0891C8D3, GUID-8D21CEC7, HRDBRHSQLO0O,
///   HRDBRHSQLO16, HRDBRHSQLO0X, GUID-5F42D98C): the code which the precompiler makes.
/// - GEN-INIT-FLAG (HRDBRHSQLO0N): refused; NOGEN-SQLCA, the default. GEN-SQLCA: see `gen_sqlca_of_open_esql_guid_f3afccf2`.
/// - IGNORESCHEMAERRORS (GUID-5F8603A6), with CHECK at compile time; INIT=PROT (HRDBRHSQLO0P); INIT refused, and so are
///   INIT=S and INIT=X, which are values of the INIT of the Db2 preprocessor (pev1742952501134), not of OpenESQL.
/// - JNDI, JNDIENC: only for DBMAN=JDBC (GUID-32A34C25).
/// - MARS, PARAMARRAY, RESULTARRAY (HRDBRHSQLO17, HRDBRHSQLO0V, HRDBRHSQLO10); ODBCVER=20 (GUID-0D50DB78);
///   OPTIMIZECURSORS=YES (GUID-9800783A); OPTION (GUID-B3314EA8); QUALFIX (GUID-A06C691A); SAVE-RETURN-CODE
///   (GUID-9EF40673), as the statements do not change RETURN-CODE; NOSPDISPLAY (GUID-542FD1FD); TRANSACTION=LOCAL
///   (GUID-89019343); USECURLIB (HRDBRHSQLO15); WHERECURRENT (GUID-DC52546D); XAID refused (GUID-61CB4D2C).
#[test]
fn other_options_of_open_esql() {
    let toml = answer("INSERT INTO T VALUES (:NAME)", "with = { NAME = \"\" }\nsqlcode = 0");
    let procedure = "MOVE 7 TO RETURN-CODE. MOVE SPACES TO NAME. SQL{INSERT INTO T VALUES (:NAME)} DISPLAY SQLCODE.
        IF RETURN-CODE = 7 DISPLAY 'KEPT'. MOVE 0 TO RETURN-CODE.";
    for directive in [
        "SQL(ACCESS=P1 BIND=P1 DB=D)",
        "SQL(ALLOWSERVERSELECT)",
        "SQL(NOALLOWSERVERSELECT CONCAT=33 NOT=172)",
        "SQL(DESCRIBEDTCHAR DESCRIBEVARCHAR49)",
        "SQL(DESCRIBEDTREC DESCRIBEVARCHARPICX)",
        "SQL(ESQLVERSION=1.0)",
        "SQL(ESQLVERSION=3.0)",
        "SQL(ESQLVERSION=3.1)",
        "SQL(GEN-CC2 GEN-CLASS-VAR JIT NOPRE NOOPTPER)",
        "SQL(NOGEN-CC2 NOGEN-CLASS-VAR NOJIT PRE OPTPER)",
        "SQL(IGNORE-NESTED=P)",
        "SQL(IGNORE-NESTED NOIGNORENESTED NOIGNORE-NESTED)",
        "SQL(NOGEN-INIT-FLAG NOGEN-SQLCA NOGEN-HV-FROM-GROUP)",
        "SQL(CHECK IGNORESCHEMAERRORS NOIGNORESCHEMAERRORS)",
        "SQL(NOINIT INIT=PROT INIT=P)",
        "SQL(MARS NOMARS PARAMARRAY NOPARAMARRAY RESULTARRAY NORESULTARRAY)",
        "SQL(ODBCVER=20 OPTIMIZECURSORS=YES)",
        "SQL(OPTION=IGNORESCHEMAERRORS OPTION=NOSPDISPLAY OPTION=DESCRIBEDTCHAR OPTION=DESCRIBEVARCHAR49)",
        "SQL(QUALFIX NOQUALFIX SAVE-RETURN-CODE NOSPDISPLAY NOTESTSQLSTATE NOPICXBINARY)",
        "SQL(TRANSACTION=LOCAL USECURLIB=YES USECURLIB=NO USECURLIB=IFNEEDED NOUSECURLIB)",
        "SQL(WHERECURRENT NOWHERECURRENT)",
    ] {
        assert_eq!(with_sql_directive(directive, &toml, procedure), ("+0000000000\nKEPT\n".into(), Ok(0)), "{directive}");
    }
    for (directive, why) in [
        ("SQL(CONCAT=124)", "do not tell what the character then becomes"),
        ("SQL(NOT=94)", "do not tell what the character then becomes"),
        ("SQL(GEN-INIT-FLAG)", "neither the picture nor the values of SQL-INIT-FLAG"),
        ("SQL(INIT)", "connects at the start"),
        ("SQL(INIT=S)", "values of the INIT of the Db2 preprocessor (pev1742952501134)"),
        ("SQL(INIT=X)", "values of the INIT of the Db2 preprocessor (pev1742952501134)"),
        ("SQL(JNDI=ORG.OSJAVA.SJ.SIMPLECONTEXTFACTORY)", "only for DBMAN=JDBC"),
        ("SQL(JNDIENC=ENC)", "only for DBMAN=JDBC"),
        ("SQL(ODBCVER=30)", "as for ODBCV3"),
        ("SQL(ODBCVER=38)", "as for ODBCV3"),
        ("SQL(OPTIMIZECURSORS=NO)", "what Visual COBOL did before 3.0"),
        ("SQL(OPTION=OPTIMIZESPCURSORS)", "only names it"),
        ("SQL(OPTION=SPDISPLAY)", "information messages of SQL Server"),
        ("SQL(SPDISPLAY)", "information messages of SQL Server"),
        ("SQL(OPTION=DESCRIBEVARCHARPIX)", "an option which OpenESQL does not have"),
        ("SQL(NOSAVE-RETURN-CODE)", "what RETURN-CODE then gets"),
        ("SQL(TRANSACTION=GLOBAL)", "distributed transaction manager"),
        ("SQL(TRANSACTION=MIXED)", "distributed transaction manager"),
        ("SQL(XAID=X1)", "Enterprise Server region"),
    ] {
        let errors = refused_with_directive(directive, procedure);
        assert!(errors.iter().any(|e| e.contains(why)), "{directive}: {errors:?}");
    }
}

/// GEN-HV-FROM-GROUP: a group of groups after INTO of FETCH or a singleton SELECT is its elementary items;
/// without it the precompiler gives COBES0103 (GUID-244188B3 of Visual COBOL 11.0).
#[test]
fn gen_hv_from_group_of_open_esql() {
    let toml = answer("SELECT A INTO :DEEP FROM T", "rows = [[\"x\"]]") + &answer("SELECT A FROM T", "rows = [[\"y\"]]");
    let select = "SQL{SELECT A INTO :DEEP FROM T} DISPLAY D.";
    let fetch = "SQL{DECLARE C1 CURSOR FOR SELECT A FROM T} SQL{OPEN C1} SQL{FETCH C1 INTO :DEEP} DISPLAY D.";
    assert_eq!(with_sql_directive("SQL(GEN-HV-FROM-GROUP)", &toml, select), ("x\n".into(), Ok(0)));
    assert_eq!(with_sql_directive("SQL(GEN-HV-FROM-GROUP)", &toml, fetch), ("y\n".into(), Ok(0)));
    for directive in ["SQL", "SQL(GEN-HV-FROM-GROUP NOGEN-HV-FROM-GROUP)"] {
        let errors = refused_with_directive(directive, select);
        assert!(errors.iter().any(|e| e.contains("as it has groups in it")), "{directive}: {errors:?}");
    }
    // Only after INTO of those.
    let errors = refused_with_directive("SQL(GEN-HV-FROM-GROUP)", "SQL{INSERT INTO T VALUES (:DEEP)}.");
    assert!(errors.iter().any(|e| e.contains("as it has groups in it")), "{errors:?}");
    // A table in a group in it, which the page does not tell (USQ047).
    let table_in_group = "01 DEEPT. 05 DEEPT-G. 10 DEEPT-X PIC X OCCURS 2.\n01 DEEP. ";
    let source = format!("$SET SQL(GEN-HV-FROM-GROUP)\n{}", source("SQL{SELECT A INTO :DEEPT FROM T}.").replace(SQLCA, OPEN_ESQL_SQLCA).replace("01 DEEP. ", table_in_group));
    MICRO_FOCUS.with(|m| m.set(true));
    let errors = lowered_with(&source, None).map(|_| ()).unwrap_err();
    MICRO_FOCUS.with(|m| m.set(false));
    assert!(errors.iter().any(|e| e.contains("which the page of GEN-HV-FROM-GROUP does not tell") && e.contains(&unspecified_text("USQ047", None))), "{errors:?}");
}

/// GEN-SQLCA: the program has "an SQLCA equivalent to coding an EXEC SQL INCLUDE SQLCA statement" (GUID-F3AFCCF2
/// of Enterprise Developer 7.0 to 12.0), with the layout and the values of the SQLCA data structure (HRDBRHESQL15 of
/// Visual COBOL 11.0): it displays what it displays with that SQLCA written out, also with other starting bytes
/// (DEFAULTBYTE, INIT-BY-TYPE), and its names can be qualified by the groups around them. Refused where the program
/// declares SQLCA itself, or SQLCODE or SQLSTATE in a group, as more than one definition is the error COBES0003
/// (HRDBRHSQLE01) and STDSQL(YES), which the page calls equivalent, forbids both (Db2 12 SQL Reference SC27-8859-02,
/// "SQL standard language", p. 334-335), and in nested programs, which OpenESQL does not support (COBES0004).
/// NOGEN-SQLCA takes it back. SQLCODE and SQLSTATE of the program's own at level 01 or 77: see
/// `gen_sqlca_own_sqlcode_copied_after_each_statement_bkdbdbesqls015`.
#[test]
fn gen_sqlca_of_open_esql_guid_f3afccf2() {
    const WRITTEN: &str = "01 SQLCA. 05 SQLCAID PIC X(8) VALUE 'SQLCA   '. 05 SQLCABC PIC S9(9) COMP-5 VALUE 136.
    05 SQLCODE PIC S9(9) COMP-5 VALUE 0. 05 SQLERRM. 49 SQLERRML PIC S9(4) COMP-5. 49 SQLERRMC PIC X(70). 05 SQLERRP PIC X(8).
    05 SQLERRD PIC S9(9) COMP-5 OCCURS 6 VALUE 0. 05 SQLWARN. 10 SQLWARN0 PIC X. 10 SQLWARN1 PIC X. 10 SQLWARN2 PIC X.
    10 SQLWARN3 PIC X. 10 SQLWARN4 PIC X. 10 SQLWARN5 PIC X. 10 SQLWARN6 PIC X. 10 SQLWARN7 PIC X. 05 SQLEXT.
    10 SQLWARN8 PIC X. 10 SQLWARN9 PIC X. 10 SQLWARN10 PIC X. 10 SQLWARNA PIC X REDEFINES SQLWARN10. 05 SQLSTATE PIC X(5).";
    let run = |directive: &str, data: &str, toml: &str, procedure: &str| {
        let source = format!("$SET {directive}\n{}", source(procedure).replace(SQLCA, data));
        MICRO_FOCUS.with(|m| m.set(true));
        let out = outcome(toml, &source);
        MICRO_FOCUS.with(|m| m.set(false));
        (out.0, out.1)
    };
    let refused = |directive: &str, data: &str, procedure: &str| {
        let source = format!("$SET {directive}\n{}", source(procedure).replace(SQLCA, data));
        MICRO_FOCUS.with(|m| m.set(true));
        let errors = lowered_with(&source, None).map(|_| ()).unwrap_err();
        MICRO_FOCUS.with(|m| m.set(false));
        errors
    };
    let toml = answer("UPDATE T SET A = 1", "sqlcode = -1\nsqlstate = '42000'\nmessage = 'boom'") + &answer("DELETE FROM T", "sqlcode = 0\nrow-count = 3");
    let procedure = "DISPLAY '[' SQLCAID '|' SQLCABC '|' SQLCODE '|' SQLERRD(3) '|' SQLERRP '|' SQLWARN '|' SQLSTATE '|' SQLERRML ']'.
        SQL{UPDATE T SET A = 1} DISPLAY SQLCODE '|' SQLSTATE '|' SQLERRML '|' SQLERRMC(1:4) '|' SQLWARN0 OF SQLWARN OF SQLCA '|'
        SQLCODE OF SQLCA '|' SQLWARNA OF SQLCA.
        SQL{DELETE FROM T} DISPLAY SQLCODE '|' SQLSTATE '|' SQLERRD(3) '|' SQLERRD OF SQLCA (3). MOVE SQLCA TO Q. DISPLAY Q(1:8).";
    for (generated, written) in [
        ("SQL(GEN-SQLCA)", "SQL"),
        ("SQL(GEN-SQLCA) DEFAULTBYTE\"0\"", "SQL DEFAULTBYTE\"0\""),
        ("SQL(GEN-SQLCA) INIT-BY-TYPE", "SQL INIT-BY-TYPE"),
    ] {
        let (out, result) = run(generated, "", &toml, procedure);
        assert_eq!((&out, &result), (&run(written, WRITTEN, &toml, procedure).0, &Ok(0)), "{generated}");
        assert!(out.starts_with("[SQLCA   |+0000000136|+0000000000|+0000000000|"), "{generated}: {out:?}");
        assert!(out.contains("\n-0000000001|42000|") && out.contains("|boom|"), "{generated}: {out:?}");
        assert!(out.ends_with("\n+0000000000|00000|+0000000003|+0000000003\nSQLCA   \n"), "{generated}: {out:?}");
    }
    // The program declares the SQLCA itself, or SQLCODE or SQLSTATE in a group.
    for (data, name) in [
        (OPEN_ESQL_SQLCA, "SQLCA"),
        ("01 MINE. 05 SQLCODE PIC S9(9) COMP-5.", "SQLCODE itself in a group"),
        ("01 MINE. 05 SQLSTATE PIC X(5).", "SQLSTATE itself in a group"),
    ] {
        let errors = refused("SQL(GEN-SQLCA)", data, "SQL{DELETE FROM T}.");
        assert!(errors.iter().any(|e| e.contains(&format!("declares {name}")) && e.contains("COBES0003") && e.contains("SC27-8859-02")), "{name}: {errors:?}");
    }
    // Or any other name of the SQLCA (HRDBRHESQL15), also in a group of its own: the added SQLCA declares it too, and no page
    // tells which of the two the name then stands for (COBES0003, HRDBRHSQLE01).
    for (data, name) in [
        ("01 SQLERRD PIC S9(9) COMP-5 OCCURS 6.", "SQLERRD"),
        ("01 MINE. 05 SQLWARN0 PIC X.", "SQLWARN0"),
        ("01 SQLERRM PIC X(70).", "SQLERRM"),
        ("01 SQLCABC PIC S9(9) COMP-5.", "SQLCABC"),
        ("01 MINE. 05 SQLEXT. 10 SQLWARNA PIC X.", "SQLEXT"),
    ] {
        let errors = refused("SQL(GEN-SQLCA)", data, "SQL{DELETE FROM T}. DISPLAY SQLERRD(3).");
        assert!(errors.iter().any(|e| e.contains(&format!("declares {name} itself")) && e.contains("HRDBRHESQL15") && e.contains("COBES0003")), "{name}: {errors:?}");
    }
    // EXEC SQL INCLUDE SQLCA with GEN-SQLCA: a second SQLCA (COBES0003), refused as one written out.
    let folder = std::env::temp_dir().join(format!("cobaltite-gen-sqlca-test-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join("SQLCA.cpy"), include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/../cobaltite-copybooks/builtin/openesql/SQLCA.cpy"))).unwrap();
    let included = |directive: &str| {
        let text = format!("$SET {directive}\n{}", source("SQL{DELETE FROM T}. DISPLAY SQLCODE.").replace(SQLCA, "EXEC SQL INCLUDE SQLCA END-EXEC."));
        let config = ParserConfig { format: SourceFormat::FREE, preprocessing: true, copybook_paths: vec![folder.clone()], ..Default::default() };
        let results = CobolParser::new(config).unwrap().parse_string(&text);
        assert!(results.valid, "{:?}\n{text}", results.errors);
        let mut rules = (*cobaltite_semantics::Rules::of(cobaltite_semantics::Dialect::MicroFocus)).clone();
        rules.run.shown = Some(cobaltite_rules::Shown::Readable);
        let model = cobaltite_semantics::analyze(&results.tree.unwrap(), cobaltite_semantics::Options { rules: rules.into(), ..Default::default() });
        cobaltite_ir::lower(&model, cobaltite_ir::Options { utf8: true, coverage: false }).map(|_| ()).map_err(|e| e.into_iter().map(|e| e.text).collect::<Vec<_>>())
    };
    // The copybook is there: without GEN-SQLCA the program is not refused.
    assert_eq!(included("SQL"), Ok(()));
    let errors = included("SQL(GEN-SQLCA)").unwrap_err();
    assert!(errors.iter().any(|e| e.contains("declares SQLCA itself") && e.contains("COBES0003")), "{errors:?}");
    let _ = std::fs::remove_dir_all(&folder);
    let nested ="SQL{DELETE FROM T}. STOP RUN. IDENTIFICATION DIVISION. PROGRAM-ID. Q. PROCEDURE DIVISION. EXIT PROGRAM.
        END PROGRAM Q. END PROGRAM P.";
    let errors = refused("SQL(GEN-SQLCA)", "", nested);
    assert!(errors.iter().any(|e| e.contains("COBES0004")), "{errors:?}");
    // SQLERRD(1) is refused for OpenESQL, as with an SQLCA which is written out.
    let errors = refused("SQL(GEN-SQLCA)", "", "SQL{DELETE FROM T}. DISPLAY SQLERRD(1).");
    assert!(errors.iter().any(|e| e.contains("SQLERRD(1) or SQLERRD(2)")), "{errors:?}");
    // Without it, or with a group which is not around the name, there is no such item.
    for (directive, procedure) in [("SQL(GEN-SQLCA NOGEN-SQLCA)", "DISPLAY SQLCODE."), ("SQL", "DISPLAY SQLCODE."), ("SQL(GEN-SQLCA)", "DISPLAY SQLCODE OF SQLWARN.")] {
        let errors = refused(directive, "", procedure);
        assert!(errors.iter().any(|e| e.contains("SQLCODE")), "{directive} {procedure}: {errors:?}");
    }
}

/// With GEN-SQLCA, a program of OpenESQL in which `procedure` with `data` in place of the SQLCA is refused, or what it
/// displays and how it ends.
fn gen_sqlca_run(data: &str, toml: &str, procedure: &str) -> Result<(String, Result<i32, String>), Vec<String>> {
    let source = format!("$SET SQL(GEN-SQLCA)\n{}", source(procedure).replace(SQLCA, data));
    MICRO_FOCUS.with(|m| m.set(true));
    let lowered = lowered_with(&source, None).map(|_| ());
    let out = lowered.map(|_| outcome(toml, &source));
    MICRO_FOCUS.with(|m| m.set(false));
    out.map(|o| (o.0, o.1))
}

/// GEN-SQLCA with SQLCODE and SQLSTATE of the program's own at level 01 or 77: the names stand for its items, which get
/// the values of the SQLCA's fields after each EXEC SQL statement, while the SQLCA keeps them under other names
/// (BKDBDBESQLS015 of Visual COBOL 11.0: "各 EXEC SQL 文の実行後"; GUID-F3AFCCF2 "ensures that SQLCODE is updated",
/// "equivalent to STDSQL(YES)"; Db2 12 SQL Reference SC27-8859-02, "SQL standard language" (db2z_sqlstandardlanguage),
/// p. 334-335: "Db2 assigns the value in SQLCADE to SQLCODE"). SQLCODE is any of PIC S9(9) BINARY, COMP, COMP-4 and
/// COMP-5 (Db2 12 Application Programming and SQL Guide SC27-8845-02, db2z_definesqlcommunicationcobol, p. 323-324);
/// the SQLCA, at bytes 13 to 16 and 132 to 136 (HRDBRHESQL15), has the same values; the other fields are the SQLCA's.
#[test]
fn gen_sqlca_own_sqlcode_copied_after_each_statement_bkdbdbesqls015() {
    let toml = answer("UPDATE T SET A = 1", "sqlcode = -1\nsqlstate = '42000'\nmessage = 'boom'") + &answer("DELETE FROM T", "sqlcode = 0\nrow-count = 3");
    let procedure = "MOVE 99 TO SQLCODE. MOVE 'XXXXX' TO SQLSTATE. MOVE SQLCODE TO C. MOVE SQLCA(13:4) TO W. MOVE WN TO CD.
        DISPLAY C '|' SQLSTATE '|' CD.
        SQL{UPDATE T SET A = 1} MOVE SQLCODE TO C. MOVE SQLCA(13:4) TO W. MOVE WN TO CD.
        DISPLAY C '|' SQLSTATE '|' CD '|' SQLCA(132:5) '|' SQLERRMC(1:4).
        SQL{DELETE FROM T} MOVE SQLCODE TO C. MOVE SQLCA(13:4) TO W. MOVE WN TO CD. MOVE SQLERRD(3) TO CE.
        DISPLAY C '|' SQLSTATE '|' CD '|' SQLCA(132:5) '|' CE.";
    // SQLSTATE at level 77 or 01.
    for code in [
        "77 SQLSTATE PIC X(5). 01 SQLCODE PIC S9(9) COMP-5.",
        "77 SQLSTATE PIC X(5). 77 SQLCODE PIC S9(9) BINARY.",
        "01 SQLSTATE PIC X(5). 01 SQLCODE PIC S9(9) COMP.",
        "77 SQLSTATE PIC X(5). 77 SQLCODE PICTURE S9(9) COMP-4.",
    ] {
        let data = format!("{code} 01 W PIC X(4). 01 WN REDEFINES W PIC S9(9) COMP-5. 01 CD PIC -(4)9. 01 CE PIC -(4)9.");
        let out = gen_sqlca_run(&data, &toml, procedure);
        let expected = "   99|XXXXX|    0\n   -1|42000|   -1|42000|boom\n    0|00000|    0|00000|    3\n";
        assert_eq!(out, Ok((expected.to_string(), Ok(0))), "{code}");
    }
}

/// GEN-SQLCA with only one of SQLCODE and SQLSTATE of the program's own: the SQLCA defines the other, which the name
/// then stands for ("If SQLCODE or SQLSTATE is not defined in the application, the generated copybook defines them",
/// GUID-F3AFCCF2; Db2 then has no SQLSTATE, but for OpenESQL the page of Micro Focus is the one).
#[test]
fn gen_sqlca_own_sqlcode_sqlstate_defined_by_sqlca_guid_f3afccf2() {
    let toml = answer("UPDATE T SET A = 1", "sqlcode = -1\nsqlstate = '42000'") + &answer("DELETE FROM T", "sqlcode = 100");
    let procedure = "SQL{UPDATE T SET A = 1} MOVE SQLCODE TO C. DISPLAY C '|' SQLSTATE '|' SQLCA(132:5).
        SQL{DELETE FROM T} MOVE SQLCODE TO C. DISPLAY C '|' SQLSTATE '|' SQLCA(132:5).";
    let expected = "   -1|42000|42000\n  100|02000|02000\n";
    for data in ["01 SQLCODE PIC S9(9) COMP-5.", "77 SQLSTATE PIC X(5)."] {
        assert_eq!(gen_sqlca_run(data, &toml, procedure), Ok((expected.to_string(), Ok(0))), "{data}");
    }
}

/// GEN-SQLCA with SQLCODE or SQLSTATE of the program's own which is not as Db2 wants them with STDSQL(YES): SQLCODE PIC
/// S9(9) BINARY, COMP, COMP-4 or COMP-5, SQLSTATE PIC X(5) (Db2 12 Application Programming and SQL Guide SC27-8845-02,
/// "Defining the SQL communications area, SQLSTATE, and SQLCODE in COBOL" (db2z_definesqlcommunicationcobol), p.
/// 323-324), as no page of Micro Focus tells: refused. So is one declared twice (COBES0003, HRDBRHSQLE01), and a field of
/// the SQLCA whose name the program's own item has, as SQLCODE OF SQLCA, which then has a name that no page of Micro Focus
/// names (SQLCADE with STDSQL(YES), Db2 12 SQL Reference SC27-8859-02, "SQL standard language", p. 334-335).
#[test]
fn gen_sqlca_own_sqlcode_picture_refused_db2z_definesqlcommunicationcobol() {
    for data in [
        "01 SQLCODE PIC S9(4) COMP-5.",
        "01 SQLCODE PIC S9(9).",
        "01 SQLCODE PIC 9(9) COMP.",
        "01 SQLCODE PIC S9(7)V99 COMP.",
        "01 SQLCODE PIC S9(9) COMP-3.",
        "01 SQLCODE PIC S9(18) COMP-5.",
        "01 SQLCODE. 05 S PIC S9(9) COMP-5.",
        "01 SQLSTATE PIC X(6).",
        "01 SQLSTATE PIC 9(5).",
        "01 SQLSTATE. 05 S PIC X(5).",
        "01 SQLSTATE PIC X(5) OCCURS 2.",
        "01 SQLCODE PIC S9(9) COMP-5 OCCURS 2.",
    ] {
        let errors = gen_sqlca_run(data, "", "SQL{DELETE FROM T}.").unwrap_err();
        assert!(errors.iter().any(|e| e.contains("which is not PIC") && e.contains("SC27-8845-02")), "{data}: {errors:?}");
    }
    let errors = gen_sqlca_run("01 SQLCODE PIC S9(9) COMP-5. 77 SQLCODE PIC S9(9) COMP-5.", "", "SQL{DELETE FROM T}.").unwrap_err();
    assert!(errors.iter().any(|e| e.contains("SQLCODE more than once") && e.contains("COBES0003")), "{errors:?}");
    for (data, procedure) in [
        ("01 SQLCODE PIC S9(9) COMP-5.", "SQL{DELETE FROM T}. DISPLAY SQLCODE OF SQLCA."),
        ("77 SQLSTATE PIC X(5).", "SQL{DELETE FROM T}. DISPLAY SQLSTATE OF SQLCA."),
    ] {
        let errors = gen_sqlca_run(data, "", procedure).unwrap_err();
        assert!(errors.iter().any(|e| e.contains("of the SQLCA which GEN-SQLCA adds, in a program which declares") && e.contains("SQLCADE")), "{procedure}: {errors:?}");
    }
}

/// GEN-SQLCA with SQLCODE and SQLSTATE of the program's own: after a statement of which only part of the text is known,
/// what they have is not known either, as with those of the SQLCA (see `text_known_in_part`); an own one of the LINKAGE
/// SECTION is refused, as Db2 has the SQLCA of STDSQL(YES) in the WORKING-STORAGE SECTION (Db2 12 Application
/// Programming and SQL Guide SC27-8845-02, db2z_definesqlcommunicationcobol, p. 323-324) and no page of Micro Focus
/// tells (BKDBDBESQLS015).
#[test]
fn gen_sqlca_own_sqlcode_not_known_and_linkage_bkdbdbesqls015() {
    let program = |storage: &str, linkage: &str, procedure: &str| {
        let procedure = procedure.replace("SQL{", "EXEC SQL ").replace('}', " END-EXEC");
        format!(
            "$SET SQL(GEN-SQLCA)\nIDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{storage}\n01 Q PIC X(60).
LINKAGE SECTION.\n01 W PIC X(10).\n{linkage}\nPROCEDURE DIVISION USING W.\n{procedure}\n"
        )
    };
    let run = |storage: &str, linkage: &str, procedure: &str| {
        MICRO_FOCUS.with(|m| m.set(true));
        let source = program(storage, linkage, procedure);
        let lowered = lowered_with(&source, None).map(|_| ());
        let out = lowered.map(|_| outcome("other-sql = { sqlcode = 0 }", &source));
        MICRO_FOCUS.with(|m| m.set(false));
        out.map(|o| (o.0, o.1))
    };
    let own = "77 SQLSTATE PIC X(5). 01 SQLCODE PIC S9(9) COMP-5.";
    let text = "MOVE 'DELETE FROM T WHERE ' TO Q. MOVE W TO Q(21:10).";
    let executed = "an SQL statement of which only part of the text is known: EXECUTE IMMEDIATE :Q";
    for name in ["SQLCODE", "SQLSTATE"] {
        let (_, result) = run(own, "", &format!("{text} SQL{{EXECUTE IMMEDIATE :Q}}. DISPLAY {name}.")).unwrap();
        assert_eq!(result, Err(format!("{name} is used, but what is in it is not known, as it comes from {executed}")), "{name}");
        // After another statement they are known again.
        let (out, result) = run(own, "", &format!("{text} SQL{{EXECUTE IMMEDIATE :Q}}. SQL{{COMMIT}}. DISPLAY {name}.")).unwrap();
        assert_eq!(result, Ok(0), "{name}: {out}");
    }
    for (storage, linkage) in [("77 SQLSTATE PIC X(5).", "01 SQLCODE PIC S9(9) COMP-5."), ("01 SQLCODE PIC S9(9) COMP-5.", "01 SQLSTATE PIC X(5).")] {
        let errors = run(storage, linkage, "SQL{DELETE FROM T}.").unwrap_err();
        assert!(errors.iter().any(|e| e.contains("outside the WORKING-STORAGE and LOCAL-STORAGE SECTION") && e.contains("SC27-8845-02")), "{linkage}: {errors:?}");
    }
}

/// TESTSQLSTATE: WHENEVER goes by the class of SQLSTATE, 01 for SQLWARNING and any but 00, 01 and 02 for
/// SQLERROR, as its example has it; NOT FOUND, for which it has no code, is refused (GUID-299C4668 of Visual
/// COBOL 11.0).
#[test]
fn testsqlstate_of_open_esql() {
    let procedure = "SQL{WHENEVER SQLERROR GO TO E} SQL{WHENEVER SQLWARNING GO TO W} SQL{DELETE FROM T}. DISPLAY 'ON'. STOP RUN.
        E. DISPLAY 'E'. STOP RUN. W. DISPLAY 'W'.";
    for (body, tested, plain) in [
        ("sqlcode = -1\nsqlstate = \"01ABC\"", "W\n", "E\n"),
        ("sqlcode = 5\nsqlstate = \"42000\"", "E\n", "ON\n"),
        ("sqlcode = 1\nsqlstate = \"00000\"", "ON\n", "W\n"),
        ("sqlcode = 0", "ON\n", "ON\n"),
        ("sqlcode = 100", "ON\n", "ON\n"),
    ] {
        let toml = answer("DELETE FROM T", body);
        assert_eq!(with_sql_directive("SQL(TESTSQLSTATE)", &toml, procedure), (tested.into(), Ok(0)), "{body}");
        assert_eq!(with_sql_directive("SQL", &toml, procedure), (plain.into(), Ok(0)), "{body}");
    }
    let failed = with_sql_directive("SQL(TESTSQLSTATE)", &answer("DELETE FROM T", "sqlcode = -1"), procedure).1.unwrap_err();
    assert!(failed.contains("does not give: add"), "{failed}");
    let not_found = "SQL{WHENEVER NOT FOUND GO TO E} SQL{DELETE FROM T}. STOP RUN. E. DISPLAY 'E'.";
    let errors = refused_with_directive("SQL(TESTSQLSTATE)", not_found);
    assert!(errors.iter().any(|e| e.contains("but not for NOT FOUND")), "{errors:?}");
    let toml = answer("DELETE FROM T", "sqlcode = 100");
    let go_on = "SQL{WHENEVER NOT FOUND CONTINUE} SQL{DELETE FROM T}. DISPLAY 'ON'.";
    assert_eq!(with_sql_directive("SQL(TESTSQLSTATE)", &toml, go_on), ("ON\n".into(), Ok(0)));
}

/// PICXBINARY: a PIC X host variable gets the bytes of a binary column as they are; without it, the default,
/// the page does not tell what it gets, so that is refused, but an item SQL TYPE IS BINARY gets them (GUID-4C913416
/// of Visual COBOL 11.0).
#[test]
fn picxbinary_of_open_esql() {
    let run = |directive: &str, procedure: &str| {
        let toml = answer("SELECT A INTO :NAME FROM T", "rows = [[{ hex = \"4142434445\" }]]") + &answer("SELECT A INTO :BIN FROM T", "rows = [[{ hex = \"4142\" }]]");
        let source = format!("$SET {directive}\n{}", source(procedure).replace(SQLCA, OPEN_ESQL_SQLCA))
            .replace("01 DT PIC", "01 BIN USAGE IS SQL TYPE IS BINARY(2). 01 DT PIC");
        MICRO_FOCUS.with(|m| m.set(true));
        let out = outcome(&toml, &source);
        MICRO_FOCUS.with(|m| m.set(false));
        (out.0, out.1)
    };
    let name = "SQL{SELECT A INTO :NAME FROM T} DISPLAY NAME.";
    assert_eq!(run("SQL(PICXBINARY)", name), ("ABCDE\n".into(), Ok(0)));
    for directive in ["SQL", "SQL(NOPICXBINARY)"] {
        let failed = run(directive, name).1.unwrap_err();
        assert!(failed.contains("without PICXBINARY its page (GUID-4C913416)"), "{directive}: {failed}");
        assert!(failed.ends_with(&unspecified_text("USQ033", None)), "{directive}: {failed}");
        assert_eq!(run(directive, "SQL{SELECT A INTO :BIN FROM T} DISPLAY BIN."), ("AB\n".into(), Ok(0)), "{directive}");
    }
}

/// NOALLOWNULLCHAR, the default, sends a PIC X host variable up to its first NUL; ALLOWNULLCHAR sends it
/// whole (HRDBRHSQLO04 of Visual COBOL 11.0).
#[test]
fn allownullchar_of_open_esql() {
    let toml = answer("INSERT INTO T VALUES (:NAME)", "with = { NAME = \"AB\" }\nsqlcode = 0")
        + &answer("INSERT INTO T VALUES (:NAME)", "with = { NAME = \"AB\\u0000\" }\nsqlcode = 100");
    let procedure = "MOVE \"AB\" TO NAME. MOVE X\"00\" TO NAME(3:1). SQL{INSERT INTO T VALUES (:NAME)} DISPLAY SQLCODE.";
    assert_eq!(with_sql_directive("SQL", &toml, procedure), ("+0000000000\n".into(), Ok(0)));
    assert_eq!(with_sql_directive("SQL(NOALLOWNULLCHAR)", &toml, procedure), ("+0000000000\n".into(), Ok(0)));
    assert_eq!(with_sql_directive("SQL(ALLOWNULLCHAR)", &toml, procedure), ("+0000000100\n".into(), Ok(0)));
}

/// REQUEST BEGIN and REQUEST END of 23.6 (Pro*COBOL Programmer's Guide 26, 5.10): the database
/// answers them; REQUEST END rolls back a transaction which is not committed and REQUEST BEGIN may
/// replace the connection, which only the database knows, so the cursors may be closed after them
/// as after ROLLBACK, and all of them after REQUEST BEGIN.
#[test]
fn request_boundaries_of_pro_cobol() {
    let program = |procedure: &str| {
        let procedure = procedure.replace("SQL{", "EXEC SQL ").replace('}', " END-EXEC");
        let decl = "01 NAME PIC X(5). 01 A-BLOB SQL-BLOB. 01 N PIC S9(9) COMP VALUE 4.";
        format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{SQLCA}\n{decl}\nPROCEDURE DIVISION.\n{procedure}\n")
    };
    let options = || Some(OracleOptions::of(&[&[]]).unwrap());
    let run = |toml: &str, procedure: &str| {
        let (out, result, _) = outcome_with(toml, &program(procedure), options());
        (out, result)
    };
    let ok = |out: &str| (out.to_string(), Ok(0));
    // Examples 5-2 and 5-5: the default connection.
    let both = "SQL{REQUEST BEGIN}. DISPLAY SQLCODE. SQL{REQUEST END}. DISPLAY SQLCODE.";
    assert_eq!(run("other-sql = { sqlcode = 0 }", both), ok("+0000000000\n+0000000000\n"));
    // What the database says, as for any statement: here that the connection is lost.
    let lost = answer("REQUEST BEGIN", "sqlcode = -3113");
    assert_eq!(run(&lost, "SQL{REQUEST BEGIN}. DISPLAY SQLCODE."), ok("-0000003113\n"));
    // A cursor FOR UPDATE may be closed by the rollback of REQUEST END (10.2, 3-12), another one not.
    let rows = |query: &str| "other-sql = { sqlcode = 0 }\n".to_string() + &answer(query, "rows = [['A'], ['B']]");
    let for_update = "SQL{DECLARE C1 CURSOR FOR SELECT NAME FROM CUST FOR UPDATE}. SQL{OPEN C1}. SQL{REQUEST END}. SQL{FETCH C1 INTO :NAME}.";
    let (_, result) = run(&rows("SELECT NAME FROM CUST FOR UPDATE"), for_update);
    assert!(result.unwrap_err().contains("whether the cursor C1 is still open after REQUEST END depends on the database"));
    let plain = "SQL{DECLARE C1 CURSOR FOR SELECT NAME FROM CUST}. SQL{OPEN C1}. SQL{REQUEST END}. SQL{FETCH C1 INTO :NAME}. DISPLAY NAME.";
    assert_eq!(run(&rows("SELECT NAME FROM CUST"), plain), ok("A    \n"));
    // A new connection has none of the cursors of the old one.
    let begun = "SQL{DECLARE C1 CURSOR FOR SELECT NAME FROM CUST}. SQL{OPEN C1}. SQL{REQUEST BEGIN}. SQL{FETCH C1 INTO :NAME}.";
    let (_, result) = run(&rows("SELECT NAME FROM CUST"), begun);
    assert!(result.unwrap_err().contains("whether the cursor C1 is still open after REQUEST BEGIN depends on the database"));
    // ROLLBACK discards an open LOB (10.2, 13-9), so after REQUEST END it is not known whether it is open.
    let lob = "SQL{ALLOCATE :A-BLOB}. SQL{LOB CREATE TEMPORARY :A-BLOB}. SQL{LOB OPEN :A-BLOB READ WRITE}. SQL{REQUEST END}.";
    let (_, result) = run("other-sql = { sqlcode = 0 }", lob);
    assert!(result.unwrap_err().contains("not supported: REQUEST END while a LOB is open"));
}

/// BOOLEAN of 23 (Pro*COBOL Programmer's Guide 23): a PIC 9 gets 1 or 0 from a BOOLEAN column, a PIC X
/// "a true or false value" (5.4, Table 4-3), which is 'TRUE' or 'FALSE' with spaces after it, as a CAST
/// of BOOLEAN to CHAR(n) gives it (SQL Language Reference 23, Boolean Data Type). A host variable of
/// VAR ... IS BOOLEAN gives TRUE for "TRUE", "true" and integers other than 0, FALSE for "FALSE", "false"
/// and 0 (4.1.2.24). An answer writes the values as true and false.
#[test]
fn boolean_of_pro_cobol() {
    let program = |procedure: &str| {
        let procedure = procedure.replace("SQL{", "EXEC SQL ").replace('}', " END-EXEC");
        let decl = "01 BX PIC X(5). 01 B4 PIC X(4). 01 B9 PIC 9(1). 01 BV PIC X(5) VALUE \"true\".
            01 BN PIC S9(4) COMP VALUE 7. 01 BW PIC X(5) VALUE \"maybe\". 01 YN PIC X(3) VALUE \"yes\".";
        format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{SQLCA}\n{decl}\nPROCEDURE DIVISION.\n{procedure}\n")
    };
    let options = || Some(OracleOptions::of(&[&[]]).unwrap());
    let run = |toml: &str, procedure: &str| {
        let (out, result, _) = outcome_with(toml, &program(procedure), options());
        (out, result)
    };
    let why = |procedure: &str| lowered_with(&program(procedure), options()).unwrap_err().join("\n");
    let ok = |out: &str| (out.to_string(), Ok(0));
    let select = |value: &str| answer("SELECT B INTO ... FROM T", &format!("rows = [[{value}]]"));
    // Into a PIC X: TRUE or FALSE, with spaces after it; into a PIC 9: 1 or 0 (5.4).
    assert_eq!(run(&select("true"), "SQL{SELECT B INTO :BX FROM T}. DISPLAY BX \"|\"."), ok("TRUE |\n"));
    assert_eq!(run(&select("false"), "SQL{SELECT B INTO :BX FROM T}. DISPLAY BX \"|\"."), ok("FALSE|\n"));
    assert_eq!(run(&select("true"), "SQL{SELECT B INTO :B9 FROM T}. DISPLAY B9."), ok("1\n"));
    assert_eq!(run(&select("false"), "SQL{SELECT B INTO :B9 FROM T}. DISPLAY B9."), ok("0\n"));
    // FALSE does not fit into 4 bytes: the CAST is an error then.
    let (_, result) = run(&select("false"), "SQL{SELECT B INTO :B4 FROM T}.");
    assert!(result.unwrap_err().contains("B4 has 4 bytes, too few for FALSE"));
    assert_eq!(run(&select("true"), "SQL{SELECT B INTO :B4 FROM T}. DISPLAY B4 \"|\"."), ok("TRUE|\n"));
    // VAR ... IS BOOLEAN: what the host variable gives (4.1.2.24).
    let insert = |name: &str, value: &str| answer(&format!("INSERT INTO T VALUES (:{name})"), &format!("with = {{ {name} = {value} }}\nsqlcode = 0"));
    let var = |name: &str| format!("SQL{{VAR {name} IS BOOLEAN}}. SQL{{INSERT INTO T VALUES (:{name})}}. DISPLAY SQLCODE.");
    assert_eq!(run(&insert("BV", "true"), &var("BV")), ok("+0000000000\n"));
    assert_eq!(run(&insert("BN", "true"), &var("BN")), ok("+0000000000\n"));
    let (_, result) = run(&insert("BV", "false"), &var("BV"));
    assert!(result.unwrap_err().contains("no answer"));
    let (_, result) = run(&insert("BW", "true"), &var("BW"));
    assert!(result.unwrap_err().contains("BW has \"maybe\", which is not TRUE, true, FALSE, false or an integer"));
    // Without VAR the database takes the text, of Table 2-6 of the SQL Language Reference 23.
    let yes = "SQL{INSERT INTO T VALUES (:YN)}. DISPLAY SQLCODE.";
    assert_eq!(run(&insert("YN", "true"), yes), ok("+0000000000\n"));
    // Table 4-2 gives BOOLEAN no length.
    assert!(why("SQL{VAR BX IS BOOLEAN(5)}.").contains("gives BOOLEAN of VAR no length"));
}

/// `[database]` of the description: with `connect` an Oracle Database executes the statements of
/// Pro*COBOL, which needs the cargo feature `oracle` (docs/using/input/databases.md, "A database for Pro*COBOL"); and
/// only them. Without `connect` the answers stand for it, and a statement without one is refused.
#[test]
fn a_database_for_pro_cobol() {
    let toml = "[database]\nkind = \"oracle\"\nconnect = \"//h:1521/X\"";
    let (_, result, _) = outcome_for(toml, &source("SQL{COMMIT}."), false);
    assert!(result.unwrap_err().contains("not supported with a database yet: a database is only for Pro*COBOL: COMMIT"));
    if cfg!(not(feature = "oracle")) {
        let (_, result, _) = outcome_for(toml, &source("SQL{COMMIT}."), true);
        assert!(result.unwrap_err().contains("this was built without Oracle (the cargo feature \"oracle\")"));
    }
    let mock = "[database]\nkind = \"oracle:23\"";
    let (_, result, _) = outcome_for(mock, &source("SQL{COMMIT}."), true);
    assert!(result.as_ref().is_err_and(|e| e.contains("the description of the input has no answer for COMMIT")), "{result:?}");
    let (out, result, _) = outcome_for(&format!("other-sql = {{ sqlcode = 0 }}\n{mock}"), &source("SQL{COMMIT}. DISPLAY SQLCODE."), true);
    assert_eq!((out.as_str(), result), ("+0000000000\n", Ok(0)));
}

/// SQLERRD(3) of Pro*COBOL, `n` rows of an UPDATE before each of `statements`, which displays it after
/// each of them.
fn rows_processed_after(statements: &[&str]) -> String {
    let toml = format!(
        "other-sql = {{ sqlcode = 0 }}\n{}{}{}{}",
        answer("UPDATE T SET A = 1", "sqlcode = 0\nrow-count = 7\nrepeat = true"),
        answer("SELECT NAME FROM T", "rows = [[\"A\"]]\nrepeat = true"),
        answer("COMMIT WORK", "sqlcode = -3114\nsqlstate = \"08003\""),
        answer("EXECUTE BEGIN ...", "sqlcode = 0\nrepeat = true"),
    );
    let each: String = statements.iter().map(|s| format!("SQL{{UPDATE T SET A = 1}}. SQL{{{s}}}. MOVE SQLERRD(3) TO C. DISPLAY C. ")).collect();
    let procedure = format!("SQL{{DECLARE C1 CURSOR FOR SELECT NAME FROM T}}. MOVE \"DELETE FROM T\" TO Q. {each}");
    let (out, result, _) = outcome_for(&toml, &source(&procedure), true);
    assert_eq!(result, Ok(0), "{procedure}");
    out
}

/// "The rows-processed count is zeroed after an OPEN statement and incremented after a FETCH
/// statement" (Pro*COBOL Programmer's Guide 10.2, 8-9; 23, 8-9). After a block of PL/SQL "the
/// rows-processed count, SQLERRD(3), is set to 1, not the actual number of rows fetched" (10.2, 8-9;
/// 23, 8-11), which the guides tell for a block which fetches several rows; 1 for any block is a
/// reading.
#[test]
fn rows_processed_after_open_and_a_block_of_pro_cobol() {
    assert_eq!(rows_processed_after(&["OPEN C1", "FETCH C1 INTO :NAME", "EXECUTE BEGIN NULL; END;"]), "    0\n    1\n    1\n");
}

/// A reading, which the manuals do not tell: CONNECT, COMMIT, ROLLBACK, SAVEPOINT, PREPARE and CLOSE
/// process no rows, and SQLERRD(3) holds "the number of rows processed by the most recently
/// executed SQL statement" (Pro*COBOL Programmer's Guide 10.2, 8-9), so 0. Checked: Pro*COBOL
/// Programmer's Guide 8.0.5, 9.2, 10.2, 12.2 and 23, Pro*C/C++ Programmer's Guide 11.2 (chapter 9),
/// Programmer's Guide to the Oracle Precompilers 1.8 (chapters 4 and 8).
#[test]
fn rows_processed_after_statements_without_rows_a_reading_the_manuals_do_not_tell() {
    let all = ["CONNECT :NAME", "COMMIT", "ROLLBACK", "SAVEPOINT A", "PREPARE S1 FROM :Q", "OPEN C1", "CLOSE C1"];
    assert_eq!(rows_processed_after(&all), "    0\n".repeat(all.len()));
}

/// After a statement which failed SQLERRD(3) is "undefined" (Pro*COBOL Programmer's Guide 10.2,
/// 8-9), and after a definition statement the manuals do not tell it: it keeps the 7 rows of the
/// UPDATE before them, which is a known difference.
#[test]
fn rows_processed_after_a_failure_and_a_definition_stay() {
    assert_eq!(rows_processed_after(&["COMMIT WORK", "CREATE TABLE U (A NUMBER)"]), "    7\n    7\n");
}

/// With `--encoding Shift_JIS` a literal has the bytes which it has in the source, in VALUE, MOVE
/// and comparisons; a character which more than one sequence of bytes is (X'ED40' and X'FA5C' are
/// both U+7E8A), or bytes which are no character, are refused, as which bytes the source has is
/// not known. Without it the source is in UTF-8.
#[test]
fn literals_in_the_encoding_of_the_source() {
    let sjis = |bytes: &[u8]| cobaltite_core::util::decode_bytes_with(bytes, Some("Shift_JIS"));
    // あ日 and the half-width katakana ｱ.
    let literal = sjis(b"\x82\xa0\x93\xfa\xb1");
    let text = format!(
        "IDENTIFICATION DIVISION. PROGRAM-ID. P. DATA DIVISION. WORKING-STORAGE SECTION. 01 W PIC X(6) VALUE '{literal}'. 01 X PIC X(5).
        PROCEDURE DIVISION. IF W = X'82A093FAB120' DISPLAY 'VALUE' END-IF.
        MOVE '{literal}' TO X. IF X = X'82A093FAB1' DISPLAY 'MOVE' END-IF. IF X = '{literal}' DISPLAY 'COMPARED' END-IF. STOP RUN."
    );
    let (out, result, _) = shift_jis(|| outcome("", &text));
    assert_eq!((out.as_str(), result), ("VALUE\nMOVE\nCOMPARED\n", Ok(0)));
    let twice = source(&format!("MOVE '{}' TO NAME.", sjis(b"\xed\x40")));
    let errors = shift_jis(|| lowered(&twice)).map(|p| p.len()).unwrap_err();
    assert!(errors.iter().any(|e| e.contains("not supported: the character \u{7E8A} (U+7E8A) in a literal")), "{errors:?}");
    // NEC row 13 and JIS X 0208: X'8790' and X'81E0' are both U+2252.
    let nec = source(&format!("MOVE '{}' TO NAME.", sjis(b"\x87\x90")));
    let errors = shift_jis(|| lowered(&nec)).map(|p| p.len()).unwrap_err();
    assert!(errors.iter().any(|e| e.contains("not supported: the character \u{2252} (U+2252) in a literal")), "{errors:?}");
    let broken = source(&format!("MOVE '{}' TO NAME.", sjis(b"A\x82")));
    let errors = shift_jis(|| lowered(&broken)).map(|p| p.len()).unwrap_err();
    assert!(errors.iter().any(|e| e.contains("the literal has bytes which are no character of Shift_JIS, the encoding in which the source is read")), "{errors:?}");
    // A file in Shift_JIS read as UTF-8.
    let errors = lowered(&broken).map(|p| p.len()).unwrap_err();
    assert!(errors.iter().any(|e| e.contains("the literal has bytes which are no character of UTF-8, the encoding in which the source is read: --encoding")), "{errors:?}");
}

/// Pro*COBOL sends the text of a statement with the bytes of the source, which a database with the
/// character set of NLS_LANG keeps as they are (Database Globalization Support Guide 19, "Should the
/// NLS_LANG Setting Match the Database Character Set?", GUID-372A5104); Cobaltite has its
/// characters. Of a character which more than one code of Shift_JIS is, X'8790' (NEC row 13) and
/// X'81E0' (JIS X 0208) for U+2252, X'ED40' and X'FA5C' for U+7E8A, the bytes are not known in a
/// text not read from a file, as here, so such a statement is refused there when it is executed
/// (read from a file, with both codes in one statement: `oracle-refused/twocodes2` of
/// cobaltite-cli; with one, `static_text_with_the_codes_of_the_source_guid_372a5104`). Without a
/// database the answers are for its characters, which it is executed with. Bytes which are no
/// character are refused everywhere (T0279 D4).
#[test]
fn statement_text_with_two_codes_guid_372a5104() {
    use cobaltite_ir::Operation;
    let sjis = |bytes: &[u8]| cobaltite_core::util::decode_bytes_with(bytes, Some("Shift_JIS"));
    let not_known = |procedure: &str, encoded: bool| -> Vec<(String, Option<String>)> {
        let lower = || lowered_for(&source(procedure), true).unwrap();
        let programs = if encoded { shift_jis(lower) } else { lower() };
        let sqls = programs[0].blocks.iter().flat_map(|b| &b.operations).filter_map(|(o, _)| match o {
            Operation::Sql(s) => Some((s.text.clone(), s.bytes_not_known.clone())),
            _ => None,
        });
        sqls.collect()
    };
    let why = |c: &str, codes: &str, of: &str| Some(format!("the character {c} (U+{:04X}) of {of} is {codes} of Shift_JIS, and which of them the source has is not known", u32::from(c.chars().next().unwrap())));
    let (nec, ibm, not) = (sjis(b"\x87\x90"), sjis(b"\xed\x40"), sjis(b"\xee\xf9"));
    let insert = |c: &str| format!("INSERT INTO T VALUES ('{c}')");
    for (c, codes) in [(&nec, "X'81E0' and X'8790'"), (&ibm, "X'ED40' and X'FA5C'"), (&not, "X'81CA', X'EEF9' and X'FA54'")] {
        assert_eq!(not_known(&format!("SQL{{{}}}.", insert(c)), true), [(insert(c), why(c, codes, "its text"))]);
    }
    // OPEN sends the query of DECLARE.
    let open = not_known(&format!("SQL{{DECLARE C CURSOR FOR SELECT A FROM T WHERE A = '{nec}'}}. SQL{{OPEN C}}."), true);
    assert!(open.contains(&("OPEN C".into(), why(&nec, "X'81E0' and X'8790'", "the query of C"))), "{open:?}");
    // Bytes which are no character of Shift_JIS are refused wherever it is executed, as in a text
    // of dynamic SQL (T0279 D4), also in DECLARE and the query which OPEN sends.
    let broken = sjis(b"A\x82");
    let bad = "has bytes which are no character of Shift_JIS, the encoding in which the source is read, which Pro*COBOL sends as they are";
    let errors = shift_jis(|| lowered_for(&source(&format!("SQL{{{}}}.", insert(&broken))), true)).map(|p| p.len()).unwrap_err();
    assert!(errors.iter().any(|e| e.contains(&format!("its text {bad}"))), "{errors:?}");
    let open = source(&format!("SQL{{DECLARE C CURSOR FOR SELECT A FROM T WHERE A = '{broken}'}}. SQL{{OPEN C}}."));
    let errors = shift_jis(|| lowered_for(&open, true)).map(|p| p.len()).unwrap_err();
    assert!(errors.iter().any(|e| e.contains(bad)), "{errors:?}");
    // One code, and the source in UTF-8.
    let one = sjis(b"\x82\xa0");
    assert_eq!(not_known(&format!("SQL{{{}}}.", insert(&one)), true), [(insert(&one), None)]);
    assert_eq!(not_known(&format!("SQL{{{}}}.", insert(&nec)), false), [(insert(&nec), None)]);
    // The answers, in the interpreter and in Java alike.
    let toml = format!("environment = {{ NLS_LANG = \"JAPANESE_JAPAN.JA16SJIS\" }}\n{}", answer(&insert(&nec), "sqlcode = 0"));
    let program = source(&format!("SQL{{{}}}. DISPLAY 'SENT'.", insert(&nec)));
    assert_eq!(shift_jis(|| outcome_for(&toml, &program, true)).0, "SENT\n");
}

/// The text of dynamic SQL in a host variable goes to the database with its bytes: Pro*COBOL
/// sends them in the character set of NLS_LANG (Pro*COBOL Programmer's Guide 12.2, 4-33), which a
/// database with that set keeps as they are (Database Globalization Support Guide 19, GUID-372A5104).
/// Cobaltite reads the text as characters, with the code of each character which the set has at
/// more than one, here X'8790' of the NEC row 13 for U+2252, whose code is X'81E0'
/// (`Sql::codes`), and sends it with that code (with Oracle: `dynamic_text_with_its_codes_guid_372a5104`
/// of cobaltite-cli tests/oracle.rs). The answers are for the characters. The interpreter of PL/SQL
/// has the character (`dynamic_text_with_its_codes_by_the_interpreter_guid_372a5104`).
/// Bytes which are no character are refused; two codes of one character in a text only at a database
/// of the set of NLS_LANG, which keeps them apart (JA16SJIS, T0293).
#[test]
fn dynamic_text_with_its_codes_guid_372a5104() {
    let hex = |bytes: &[u8]| format!("X'{}'", bytes.iter().map(|b| format!("{b:02X}")).collect::<String>());
    let japanese = "environment = { NLS_LANG = \"JAPANESE_JAPAN.JA16SJIS\" }\n";
    let immediate = |text: &[u8]| source(&format!("MOVE {} TO Q. SQL{{EXECUTE IMMEDIATE :Q}}. DISPLAY 'SENT'.", hex(text)));
    let insert = |code: &[u8]| [&b"INSERT INTO T VALUES ('"[..], code, b"')"].concat();
    let toml = format!("{japanese}{}", answer("INSERT INTO T VALUES ('\u{2252}')", "sqlcode = 0"));
    for code in [&b"\x87\x90"[..], b"\x81\xe0"] {
        let (out, result, _) = outcome_for(&toml, &immediate(&insert(code)), true);
        assert_eq!((out.as_str(), result), ("SENT\n", Ok(0)), "{}", hex(code));
    }
    // Two codes of one character are kept apart only by a database of the set of NLS_LANG, which
    // refuses it (T0290 review F2); without one the answers are for the characters, as at a
    // database of another set, which converts both to U+2252.
    let toml2 = format!("{japanese}{}", answer("INSERT INTO T VALUES ('\u{2252}\u{2252}')", "sqlcode = 0"));
    let (out, result, _) = outcome_for(&toml2, &immediate(&insert(b"\x87\x90\x81\xe0")), true);
    assert_eq!((out.as_str(), result), ("SENT\n", Ok(0)));
    let (_, result, _) = outcome_for(&toml, &immediate(&insert(b"\x85")), true);
    let none = "Q has a text which is not of JA16SJIS, the character set of NLS_LANG: the bytes X'85' are no character of it";
    assert!(result.as_ref().is_err_and(|e| e.contains(none)), "{result:?}");
}

/// As `dynamic_text_with_its_codes_guid_372a5104`: the interpreter of PL/SQL, here without a
/// database, has the character, which comes back as X'81E0', as from a database of another
/// character set (Pro*COBOL Programmer's Guide 12.2, 4-33; GUID-372A5104).
#[test]
fn dynamic_text_with_its_codes_by_the_interpreter_guid_372a5104() {
    let hex = |bytes: &[u8]| format!("X'{}'", bytes.iter().map(|b| format!("{b:02X}")).collect::<String>());
    let japanese = "environment = { NLS_LANG = \"JAPANESE_JAPAN.JA16SJIS\" }\n";
    let interpreter = format!("{japanese}other-sql = {{ sqlcode = 0 }}\n[database]\nkind = \"oracle:23\"\nplsql = \"interpreter\"\n");
    let block = [&b"BEGIN :A := '"[..], b"\x87\x90", b"'; END;"].concat();
    let program = format!("MOVE {} TO Q. SQL{{PREPARE S FROM :Q}}. SQL{{EXECUTE S USING :NAME}}. IF NAME = X'81E0202020' DISPLAY 'X81E0' END-IF.", hex(&block));
    // PICX=VARCHAR2: a CHARF NAME, which the block gives a value with NLS_LANG in JA16SJIS, is
    // USQ051 (`charf_host_variables_by_the_interpreter_guid_c6e97cc3`, T0391).
    let varchar2 = Some(OracleOptions { picx: cobaltite_rules::oracle::Picx::Varchar2, ..Default::default() });
    let (out, result, _) = outcome_with(&interpreter, &source(&program), varchar2);
    assert_eq!((out.as_str(), result), ("X81E0\n", Ok(0)));
}

/// The model of a program of Pro*COBOL whose procedure division is `procedure` (bytes of
/// Shift_JIS, `SQL{...}` an SQL statement), read from a file in Shift_JIS as `cobaltite run
/// --encoding Shift_JIS` reads it, with the codes the reader recorded (`ParseResults::source_bytes`);
/// or, `as_text`, from its text as an editor gives it, without them.
fn model_of_file(procedure: &[u8], as_text: bool) -> cobaltite_semantics::Model {
    model_of_source(&[program_head("P").as_bytes(), procedure].concat(), as_text)
}

/// The start of a program `name` with the data of these tests, as far as PROCEDURE DIVISION.
fn program_head(name: &str) -> String {
    format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. {name}.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{SQLCA}\n{DATA}\nPROCEDURE DIVISION.\n")
}

/// As [`model_of_file`], of a whole source.
fn model_of_source(source: &[u8], as_text: bool) -> cobaltite_semantics::Model {
    model_of_source_named(source, as_text, "P.cbl")
}

/// As [`model_of_source`], from a file of the name `name`.
fn model_of_source_named(source: &[u8], as_text: bool, name: &str) -> cobaltite_semantics::Model {
    // No byte of the codes here is that of `{` or `}`.
    let mut bytes = Vec::new();
    let mut rest = source;
    while !rest.is_empty() {
        if let Some(after) = rest.strip_prefix(b"SQL{") {
            bytes.extend_from_slice(b"EXEC SQL ");
            rest = after;
        } else if let Some(after) = rest.strip_prefix(b"}") {
            bytes.extend_from_slice(b" END-EXEC");
            rest = after;
        } else {
            bytes.push(rest[0]);
            rest = &rest[1..];
        }
    }
    bytes.push(b'\n');
    let dir = std::env::temp_dir().join(format!("cobaltite-sql-codes-{}-{:?}", std::process::id(), std::thread::current().id()));
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join(name);
    std::fs::write(&file, &bytes).unwrap();
    let parser = CobolParser::new(ParserConfig { format: SourceFormat::FREE, ..Default::default() }).unwrap();
    let results = match as_text {
        false => parser.parse_file(&file).unwrap(),
        true => parser.parse_text(Some(&file), &cobaltite_core::util::read_source_file(&file).unwrap()),
    };
    let _ = std::fs::remove_dir_all(&dir);
    assert!(results.valid, "{:?}", results.errors);
    let mut rules = (*cobaltite_semantics::Rules::of(Default::default())).clone();
    rules.run.shown = Some(cobaltite_rules::Shown::Readable);
    let options = cobaltite_semantics::Options {
        rules: rules.into(),
        pro_cobol: true,
        source_bytes: std::sync::Arc::new(results.source_bytes.clone()),
        ..Default::default()
    };
    cobaltite_semantics::analyze(&results.tree.unwrap(), options)
}

/// The text of a static statement goes to the database with the codes which the source has for its
/// characters (T0279): Pro*COBOL sends the bytes of the source, which a database with the
/// character set of NLS_LANG keeps as they are (Database Globalization Support Guide 19,
/// GUID-372A5104; Pro*COBOL Programmer's Guide 12.2, 4-33). The reader records the code of each
/// character which Shift_JIS has at more than one, here X'8790' (NEC row 13) of U+2252, whose code
/// is X'81E0' (JIS X 0208), and the lowering puts those other than the one which encoding the
/// character gives into `Sql::codes` (for OPEN with those of the query of DECLARE), so that its
/// bytes are known (`Sql::bytes_not_known` is empty) and the statement is not refused at such a
/// database. Two codes of one character in a statement are kept apart only by a database of the
/// set of NLS_LANG, where `bytes_not_known` refuses it; a text not read from a file has no codes.
#[test]
fn static_text_with_the_codes_of_the_source_guid_372a5104() {
    use cobaltite_ir::Operation;
    let lowered = |procedure: &[u8], as_text: bool| -> Vec<(String, Vec<(char, Vec<u8>)>, Option<String>)> {
        let model = shift_jis(|| model_of_file(procedure, as_text));
        let programs = shift_jis(|| cobaltite_ir::lower(&model, cobaltite_ir::Options { utf8: false, coverage: false })).unwrap_or_else(|e| panic!("{:?}", e.iter().map(|e| &e.text).collect::<Vec<_>>()));
        let sqls = programs[0].blocks.iter().flat_map(|b| &b.operations).filter_map(|(o, _)| match o {
            Operation::Sql(s) => Some((s.text.clone(), s.codes.0.clone(), s.bytes_not_known.clone())),
            _ => None,
        });
        sqls.collect()
    };
    let insert = |code: &[u8]| [&b"SQL{INSERT INTO T VALUES ('"[..], code, b"')}."].concat();
    let text = |c: &str| format!("INSERT INTO T VALUES ('{c}')");
    let near = "\u{2252}";
    // X'8790' is kept; X'81E0' is the code which JA16SJIS gives U+2252, so none is needed.
    assert_eq!(lowered(&insert(b"\x87\x90"), false), [(text(near), vec![('\u{2252}', b"\x87\x90".to_vec())], None)]);
    assert_eq!(lowered(&insert(b"\x81\xe0"), false), [(text(near), vec![], None)]);
    // 纊: X'ED40' (NEC-selected IBM extension) is kept, X'FA5C' is the one of the encoder.
    assert_eq!(lowered(&insert(b"\xed\x40\xed\x40"), false)[0].1, [('\u{7E8A}', b"\xED\x40".to_vec())]);
    assert!(lowered(&insert(b"\xfa\x5c"), false)[0].1.is_empty());
    // Two codes of one character in one statement.
    let both = lowered(&insert(b"\x87\x90\x81\xe0"), false);
    assert_eq!(both[0].2.as_deref(), Some("its text has the character \u{2252} (U+2252) both as X'81E0' and as X'8790' of Shift_JIS"));
    // 纊 at both codes: no code for it, as for a text of dynamic SQL, so that elsewhere than at a
    // database of the set of NLS_LANG the character goes; ≒ before it keeps its code (T0279 D1).
    let kou = lowered(&insert(b"\x87\x90\xed\x40\xfa\x5c"), false);
    let why = "its text has the character \u{7E8A} (U+7E8A) both as X'ED40' and as X'FA5C' of Shift_JIS";
    assert_eq!(kou[0].1, [('\u{2252}', b"\x87\x90".to_vec())]);
    assert_eq!(kou[0].2.as_deref(), Some(why));
    let kou = lowered(&insert(b"\xfa\x5c\xed\x40\x87\x90"), false);
    assert_eq!((kou[0].1.clone(), kou[0].2.is_some()), (vec![('\u{2252}', b"\x87\x90".to_vec())], true));
    // OPEN sends the query of DECLARE, with its codes.
    let open = lowered(&[&b"SQL{DECLARE C CURSOR FOR SELECT A FROM T WHERE A = '"[..], b"\x87\x90", b"'}. SQL{OPEN C}."].concat(), false);
    assert!(open.contains(&("OPEN C".into(), vec![('\u{2252}', b"\x87\x90".to_vec())], None)), "{open:?}");
    // The cursor of another program of the source: OPEN takes the query of the DECLARE which the
    // cursor was resolved to (T0279 D3). Two programs which both declare it are refused.
    let declare = |code: &[u8]| [&b"SQL{DECLARE C CURSOR FOR SELECT A FROM T WHERE A = '"[..], code, b"'}."].concat();
    let two = [program_head("P1").as_bytes(), &declare(b"\x87\x90"), b" SQL{OPEN C}.\nEND PROGRAM P1.\n", program_head("P2").as_bytes(), b"SQL{OPEN C}.\nEND PROGRAM P2.\n"].concat();
    let model = shift_jis(|| model_of_source(&two, false));
    let programs = shift_jis(|| cobaltite_ir::lower(&model, cobaltite_ir::Options { utf8: false, coverage: false })).unwrap_or_else(|e| panic!("{:?}", e.iter().map(|e| &e.text).collect::<Vec<_>>()));
    let opened: Vec<_> = programs.iter().flat_map(|p| &p.blocks).flat_map(|b| &b.operations).filter_map(|(o, _)| match o {
        Operation::Sql(s) if s.text == "OPEN C" => Some((s.codes.0.clone(), s.bytes_not_known.clone())),
        _ => None,
    }).collect();
    assert_eq!(opened, [(vec![('\u{2252}', b"\x87\x90".to_vec())], None), (vec![('\u{2252}', b"\x87\x90".to_vec())], None)]);
    let both = [program_head("P1").as_bytes(), &declare(b"\x87\x90"), b"\nEND PROGRAM P1.\n", program_head("P2").as_bytes(), &declare(b"\x81\xe0"), b" SQL{OPEN C}.\nEND PROGRAM P2.\n"].concat();
    let model = shift_jis(|| model_of_source(&both, false));
    let errors = shift_jis(|| cobaltite_ir::lower(&model, cobaltite_ir::Options { utf8: false, coverage: false })).map(|p| p.len()).unwrap_err();
    assert!(errors.iter().any(|e| e.text.contains("the cursor C is declared twice in this source")), "{:?}", errors.iter().map(|e| &e.text).collect::<Vec<_>>());
    // As an editor gives it, the codes are not known.
    let why = "the character \u{2252} (U+2252) of its text is X'81E0' and X'8790' of Shift_JIS, and which of them the source has is not known";
    assert_eq!(lowered(&insert(b"\x87\x90"), true), [(text(near), vec![], Some(why.into()))]);
    // The answers are for the characters, in the interpreter and in Java alike.
    let toml = format!("environment = {{ NLS_LANG = \"JAPANESE_JAPAN.JA16SJIS\" }}\n{}", answer(&text(near), "sqlcode = 0"));
    for code in [&b"\x87\x90"[..], b"\x81\xe0"] {
        let program = [&insert(code)[..], b" DISPLAY 'SENT'."].concat();
        let model = shift_jis(|| model_of_file(&program, false));
        let (out, result, _) = shift_jis(|| ran(&[model], false, Some(&description(&toml))));
        assert_eq!((out.as_str(), result), ("SENT\n", Ok(0)));
    }
    // Two codes of one character: without a database it is executed, as at one of another set.
    let toml = format!("environment = {{ NLS_LANG = \"JAPANESE_JAPAN.JA16SJIS\" }}\n{}", answer(&text("\u{2252}\u{2252}"), "sqlcode = 0"));
    let program = [&insert(b"\x87\x90\x81\xe0")[..], b" DISPLAY 'SENT'."].concat();
    let model = shift_jis(|| model_of_file(&program, false));
    let (out, result, _) = shift_jis(|| ran(&[model], false, Some(&description(&toml))));
    assert_eq!((out.as_str(), result), ("SENT\n", Ok(0)));
}

/// CALL "SQLGLS" puts the text of the last statement into SQLSTM and its length in bytes into
/// STMLEN (Pro*COBOL Programmer's Guide 10.2, 8-16, 8-17): the bytes which Pro*COBOL has for it,
/// those of the source or of the host variable of dynamic SQL (T0300), in the character set of
/// NLS_LANG (12.2, 4-33; Database Globalization Support Guide 19, GUID-50BE1BB8), with the codes
/// of the source (`Sql::codes`, GUID-372A5104): X'8790' of a source in Shift_JIS for ≒ (U+2252)
/// comes back as X'8790', not as X'81E0', the code which JA16SJIS gives the character. It is cut
/// before a character, as MSG-TEXT of SQLGLM. Where those bytes are not known, two codes of one
/// character or a text not read from a file, it is refused.
#[test]
fn sqlgls_gives_the_codes_of_the_source_8_16() {
    let japanese = "environment = { NLS_LANG = \"JAPANESE_JAPAN.JA16SJIS\" }\n";
    let text = |c: &str| format!("INSERT INTO T VALUES ('{c}')");
    let insert = |code: &[u8]| [&b"SQL{INSERT INTO T VALUES ('"[..], code, b"')}."].concat();
    // Q is SQLSTM, N STMLEN and I SQLFC; ≒ is at bytes 24 and 25 of the 27.
    let glance = |limit: u32| {
        format!(
            " MOVE {limit} TO N. CALL \"SQLGLS\" USING Q N I. MOVE N TO C. DISPLAY 'LEN' C ' FC' I.
            IF Q(24:2) = X'8790' DISPLAY 'X8790' END-IF. IF Q(24:2) = X'81E0' DISPLAY 'X81E0' END-IF.
            IF Q(24:2) = SPACES DISPLAY 'CUT' END-IF."
        )
    };
    let static_run = |code: &[u8], limit: u32, toml: &str| {
        let program = [&insert(code)[..], glance(limit).as_bytes()].concat();
        let model = shift_jis(|| model_of_file(&program, false));
        let (out, result, _) = shift_jis(|| ran(&[model], false, Some(&description(toml))));
        (out, result)
    };
    let toml = format!("{japanese}{}", answer(&text("\u{2252}"), "sqlcode = 0"));
    let fc = 3;
    assert_eq!(static_run(b"\x87\x90", 80, &toml), (format!("LEN   27 FC+{fc:04}\nX8790\n"), Ok(0)));
    assert_eq!(static_run(b"\x81\xe0", 80, &toml), (format!("LEN   27 FC+{fc:04}\nX81E0\n"), Ok(0)));
    // Cut before ≒: 23 bytes.
    assert_eq!(static_run(b"\x87\x90", 24, &toml), (format!("LEN   23 FC+{fc:04}\nCUT\n"), Ok(0)));
    // Two codes of one character in the text: which bytes Pro*COBOL has is not kept.
    let toml2 = format!("{japanese}{}", answer(&text("\u{2252}\u{2252}"), "sqlcode = 0"));
    let error = static_run(b"\x87\x90\x81\xe0", 80, &toml2).1.unwrap_err();
    assert!(error.starts_with("CALL \"SQLGLS\" gives what is not known: the bytes of the text of INSERT INTO T VALUES ('\u{2252}\u{2252}'), which Pro*COBOL has, as its text has the character \u{2252} (U+2252) both as X'81E0' and as X'8790' of Shift_JIS"), "{error}");
    // A text not read from a file has no codes.
    let error = shift_jis(|| outcome_for(&toml, &source(&format!("SQL{{{}}}.{}", text("\u{2252}"), glance(80))), true)).1.unwrap_err();
    assert!(error.starts_with("CALL \"SQLGLS\" gives what is not known") && error.contains("which of them the source has is not known"), "{error}");
    // Dynamic SQL: the bytes of the host variable, X'8790' too.
    let hex = |bytes: &[u8]| format!("X'{}'", bytes.iter().map(|b| format!("{b:02X}")).collect::<String>());
    let dynamic = |code: &[u8]| [&b"INSERT INTO T VALUES ('"[..], code, b"')"].concat();
    let immediate = |code: &[u8]| source(&format!("MOVE {} TO Q. SQL{{EXECUTE IMMEDIATE :Q}}. MOVE SPACES TO Q.{}", hex(&dynamic(code)), glance(80)));
    for (code, shown) in [(&b"\x87\x90"[..], "X8790"), (b"\x81\xe0", "X81E0")] {
        let (out, result, _) = outcome_for(&toml, &immediate(code), true);
        assert_eq!((out, result), (format!("LEN   27 FC+{fc:04}\n{shown}\n"), Ok(0)));
    }
    let (_, result, _) = outcome_for(&toml2, &immediate(b"\x87\x90\x81\xe0"), true);
    let error = result.unwrap_err();
    assert!(error.starts_with("CALL \"SQLGLS\" gives what is not known") && error.ends_with("as :Q has the character \u{2252} (U+2252) at more than one code"), "{error}");
    // Only a character inside the bytes which it gives has to be known: the 23 bytes before the
    // first ≒ are, and are given; 25 would take it.
    assert_eq!(static_run(b"\x87\x90\x81\xe0", 23, &toml2), (format!("LEN   23 FC+{fc:04}\nCUT\n"), Ok(0)));
    assert_eq!(static_run(b"\x87\x90\x81\xe0", 24, &toml2), (format!("LEN   23 FC+{fc:04}\nCUT\n"), Ok(0)));
    assert!(static_run(b"\x87\x90\x81\xe0", 25, &toml2).1.unwrap_err().starts_with("CALL \"SQLGLS\" gives what is not known"));
    let (out, result, _) = outcome_for(&toml2, &immediate(b"\x87\x90\x81\xe0").replace("MOVE 80 TO N", "MOVE 23 TO N"), true);
    assert_eq!((out, result), (format!("LEN   23 FC+{fc:04}\nCUT\n"), Ok(0)));
    // A prepared statement keeps the codes of its host variable, and why they are not known, until
    // EXECUTE, and OPEN of its cursor.
    let other = "other-sql = { sqlcode = 0 }\n";
    let prepared = |code: &[u8]| source(&format!("MOVE {} TO Q. SQL{{PREPARE S FROM :Q}}. MOVE SPACES TO Q. SQL{{EXECUTE S}}.{}", hex(&dynamic(code)), glance(80)));
    for (code, shown) in [(&b"\x87\x90"[..], "X8790"), (b"\x81\xe0", "X81E0")] {
        let (out, result, _) = outcome_for(&format!("{other}{toml}"), &prepared(code), true);
        assert_eq!((out, result), (format!("LEN   27 FC+{fc:04}\n{shown}\n"), Ok(0)));
    }
    let (_, result, _) = outcome_for(&format!("{other}{toml2}"), &prepared(b"\x87\x90\x81\xe0"), true);
    let error = result.unwrap_err();
    assert!(error.starts_with("CALL \"SQLGLS\" gives what is not known") && error.ends_with("as :Q has the character \u{2252} (U+2252) at more than one code"), "{error}");
    // OPEN: ≒ at bytes 28 and 29 of the 30 of SELECT A FROM T WHERE A = '≒'; SELECT is 4.
    let select = |code: &[u8]| [&b"SELECT A FROM T WHERE A = '"[..], code, b"'"].concat();
    let opened = source(&format!(
        "MOVE {} TO Q. SQL{{PREPARE S FROM :Q}}. SQL{{DECLARE CU CURSOR FOR S}}. MOVE SPACES TO Q. SQL{{OPEN CU}}.
        MOVE 80 TO N. CALL \"SQLGLS\" USING Q N I. MOVE N TO C. DISPLAY 'LEN' C ' FC' I. IF Q(28:2) = X'8790' DISPLAY 'X8790' END-IF.",
        hex(&select(b"\x87\x90"))
    ));
    let toml3 = format!("{japanese}{other}{}", answer("SELECT A FROM T WHERE A = '\u{2252}'", "rows = []"));
    let (out, result, _) = outcome_for(&toml3, &opened, true);
    assert_eq!((out, result), ("LEN   30 FC+0004\nX8790\n".to_string(), Ok(0)));
    // NLS_LANG not told: a host variable with a text which is not ASCII is refused before, at the
    // statement (`statement_start_in` refuses such a text too, as for host names in the text).
    let ascii = format!("{other}{}", answer(&text("\u{3042}"), "sqlcode = 0"));
    let error = outcome_for(&ascii, &immediate(b"\x82\xa0"), true).1.unwrap_err();
    assert!(error.starts_with("the description of the input does not tell NLS_LANG, the character set in which Pro*COBOL takes the text of host variables") && error.contains("and Q has characters other than ASCII"), "{error}");
}

/// ORASTXTC of the ORACA "holds the text of the current SQL statement. At most, the first 70
/// characters of text are saved", and ORASTXTL "the length of the current SQL statement"
/// (Pro*COBOL Programmer's Guide 19, 8.4.5.8, 8-22; 10.2, 8-20): the bytes which CALL "SQLGLS"
/// gives (T0300), those of the source in the character set of NLS_LANG, so that X'8790' of a
/// source in Shift_JIS for ≒ (U+2252) stays X'8790'; at most 70 of them, cut before a character,
/// as the field has 70 bytes (Figure 8-3 on 8-20); and the number of bytes of the whole text
/// (T0315). Where those bytes are not known the fields are not known, and reading them stops the
/// program.
#[test]
fn orastxtc_holds_the_bytes_which_sqlgls_gives_8_22() {
    let japanese = "environment = { NLS_LANG = \"JAPANESE_JAPAN.JA16SJIS\" }\n";
    let head = format!(
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{SQLCA}\n{DATA}\n{ORACA}\n\
         EXEC ORACLE OPTION (ORACA=YES) END-EXEC.\nPROCEDURE DIVISION.\nMOVE 3 TO ORASTXTF. MOVE SPACES TO ORASTXTC.\n"
    );
    let insert = |a: usize, code: &[u8]| [&b"SQL{INSERT INTO T VALUES ('"[..], "A".repeat(a).as_bytes(), code, b"')}."].concat();
    let text = |c: &str| format!("INSERT INTO T VALUES ('{c}')");
    let run = |toml: &str, procedure: &[u8]| {
        let model = shift_jis(|| model_of_source(&[head.as_bytes(), procedure].concat(), false));
        let (out, result, _) = shift_jis(|| ran(&[model], false, Some(&description(toml))));
        (out, result)
    };
    // ≒ at bytes 24 and 25 of the 27 (in UTF-8 they would be 28).
    let shown = b" MOVE ORASTXTL TO C. DISPLAY 'LEN' C. IF ORASTXTC(24:2) = X'8790' DISPLAY 'X8790' END-IF.
        IF ORASTXTC(24:2) = X'81E0' DISPLAY 'X81E0' END-IF.";
    let toml = format!("{japanese}{}", answer(&text("\u{2252}"), "sqlcode = 0"));
    assert_eq!(run(&toml, &[&insert(0, b"\x87\x90")[..], shown].concat()), ("LEN   27\nX8790\n".to_string(), Ok(0)));
    assert_eq!(run(&toml, &[&insert(0, b"\x81\xe0")[..], shown].concat()), ("LEN   27\nX81E0\n".to_string(), Ok(0)));
    // After 45 A, ≒ is at bytes 69 and 70, which it keeps; after 46 A at 70 and 71, and ORASTXTC
    // is cut before it, at 69 bytes.
    let at = b" MOVE ORASTXTL TO C. DISPLAY 'LEN' C. IF ORASTXTC(69:2) = X'8790' DISPLAY 'X8790' END-IF.
        IF ORASTXTC(70:1) = SPACE DISPLAY 'CUT' ORASTXTC(69:1) END-IF.";
    for (a, expected) in [(45, "LEN   72\nX8790\n"), (46, "LEN   73\nCUTA\n")] {
        let toml = format!("{japanese}{}", answer(&text(&format!("{}\u{2252}", "A".repeat(a))), "sqlcode = 0"));
        assert_eq!(run(&toml, &[&insert(a, b"\x87\x90")[..], at].concat()), (expected.to_string(), Ok(0)), "{a}");
    }
    // Two codes of one character in the text: which bytes Pro*COBOL has is not kept (T0300). The
    // statement runs, and ORASTXTC is not known.
    let toml = format!("{japanese}{}", answer(&text("\u{2252}\u{2252}"), "sqlcode = 0"));
    let (out, result) = run(&toml, &[&insert(0, b"\x87\x90\x81\xe0")[..], b" DISPLAY 'SENT'. DISPLAY ORASTXTC."].concat());
    let error = result.unwrap_err();
    assert_eq!(out, "SENT\n");
    let why = "ORASTXTC of the ORACA holds what is not known: the bytes of the text of INSERT INTO T VALUES ('\u{2252}\u{2252}'), which Pro*COBOL has, \
        as its text has the character \u{2252} (U+2252) both as X'81E0' and as X'8790' of Shift_JIS";
    assert!(error.contains(why), "{error}");
    // Only the characters in the 70 bytes have to be known for ORASTXTC; ORASTXTL, the number of
    // the bytes of all of them, is not known then.
    let toml = format!("{japanese}{}", answer(&text(&format!("{}\u{2252}\u{2252}", "A".repeat(46))), "sqlcode = 0"));
    let (out, result) = run(&toml, &[&insert(46, b"\x87\x90\x81\xe0")[..], b" DISPLAY ORASTXTC(46:24). DISPLAY ORASTXTL."].concat());
    let error = result.unwrap_err();
    assert_eq!(out, format!("{}\n", "A".repeat(24)));
    assert!(error.contains("ORASTXTL of the ORACA counts what is not known: the bytes of the text of INSERT INTO T VALUES ('AAAA"), "{error}");
}

/// ORASFNMC holds the name of the file which has the statement, "At most, the first 70
/// characters", and ORASFNML "the length of the filename stored in ORASFNMC" (Pro*COBOL
/// Programmer's Guide 19, 8.4.5.9, 8-23; the PIC X(70) of Figure 8-3, 8-20): the bytes of its
/// characters in the encoding of the source, as a literal has them, not converted to NLS_LANG
/// (here not told), cut before a character, and their number (T0319). Where a character in the
/// 70 bytes has no code, or more than one, both are not known: the statement runs, and reading
/// them stops the program.
#[test]
fn orasfnmc_holds_the_bytes_of_the_name_of_the_file_8_23() {
    let head = format!(
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{SQLCA}\n{DATA}\n{ORACA}\n\
         EXEC ORACLE OPTION (ORACA=YES) END-EXEC.\nPROCEDURE DIVISION.\nMOVE 3 TO ORASTXTF. MOVE SPACES TO ORASFNMC.\n\
         SQL{{INSERT INTO T VALUES (1)}}. DISPLAY 'SENT'.\n"
    );
    let toml = description(&answer("INSERT INTO T VALUES (1)", "sqlcode = 0"));
    let run = |sjis: bool, name: &str, shown: &str| {
        let source = [head.as_bytes(), shown.as_bytes()].concat();
        let (out, result, _) = match sjis {
            true => shift_jis(|| ran(&[model_of_source_named(&source, false, name)], false, Some(&toml))),
            false => ran(&[model_of_source_named(&source, false, name)], false, Some(&toml)),
        };
        (out, result)
    };
    // 顧客更新 is X'8CDA8B718D589056' in Shift_JIS, 8 bytes, and 12 in UTF-8.
    let shown = " MOVE ORASFNML TO C. DISPLAY 'LEN' C. IF ORASFNMC(1:2) = X'8CDA' DISPLAY 'X8CDA' END-IF.
        IF ORASFNMC(1:3) = X'E9A1A7' DISPLAY 'XE9A1A7' END-IF. IF ORASFNMC(9:8) = '.cbl' DISPLAY 'SJIS-END' END-IF.
        IF ORASFNMC(13:8) = '.cbl' DISPLAY 'UTF8-END' END-IF.";
    let name = "\u{9867}\u{5BA2}\u{66F4}\u{65B0}.cbl";
    assert_eq!(run(true, name, shown), ("SENT\nLEN   12\nX8CDA\nSJIS-END\n".to_string(), Ok(0)));
    assert_eq!(run(false, name, shown), ("SENT\nLEN   16\nXE9A1A7\nUTF8-END\n".to_string(), Ok(0)));
    // After 68 A, 顧 is at bytes 69 and 70, which it keeps; after 69 A at 70 and 71, and ORASFNMC
    // is cut before it, at 69 bytes.
    let at = " MOVE ORASFNML TO C. DISPLAY 'LEN' C. IF ORASFNMC(69:2) = X'8CDA' DISPLAY 'X8CDA' END-IF.
        IF ORASFNMC(70:1) = SPACE DISPLAY 'CUT' ORASFNMC(69:1) END-IF.";
    for (a, expected) in [(68, "SENT\nLEN   70\nX8CDA\n"), (69, "SENT\nLEN   69\nCUTA\n")] {
        let name = format!("{}\u{9867}.cbl", "A".repeat(a));
        assert_eq!(run(true, &name, at), (expected.to_string(), Ok(0)), "{a}");
    }
    // ≒ is X'81E0' and X'8790' of Shift_JIS, é none: which bytes Pro*COBOL has is not known.
    for (c, code) in [('\u{2252}', "2252"), ('\u{E9}', "00E9")] {
        let name = format!("{c}.cbl");
        for reads in [" DISPLAY ORASFNMC.", " DISPLAY ORASFNML."] {
            let (out, result) = run(true, &name, reads);
            let error = match result {
                Err(error) => error,
                Ok(code) => panic!("{name}{reads}: it ends with {code} and shows {out:?}"),
            };
            assert_eq!(out, "SENT\n", "{name}{reads}: {error}");
            let why = format!(
                "ORASFNMC of the ORACA holds what is not known: the bytes of the name of the file {name}, as Shift_JIS, the encoding of the \
                 source, has no code for its character {c} (U+{code}), or more than one"
            );
            assert!(error.contains(&why), "{name}{reads}: {error}");
        }
    }
    // After the 70 bytes it does not matter.
    let name = format!("{}\u{2252}.cbl", "A".repeat(70));
    let shown = " MOVE ORASFNML TO C. DISPLAY 'LEN' C. DISPLAY ORASFNMC(70:1).";
    assert_eq!(run(true, &name, shown), ("SENT\nLEN   70\nA\n".to_string(), Ok(0)));
}

/// Where the bytes of ORASTXTC are not known (Pro*COBOL Programmer's Guide 19, 8.4.5.8, 8-22;
/// T0315), the groups which have it, ORASTXT and the whole ORACA, are not known either: DISPLAY of
/// them stops the program as that of ORASTXTC does, and MOVE of characters takes what is not
/// known on to the target, which then stops the program where it is used.
#[test]
fn oraca_groups_with_orastxtc_not_known_8_22() {
    let head = format!(
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{SQLCA}\n{DATA}\n{ORACA}\n\
         EXEC ORACLE OPTION (ORACA=YES) END-EXEC.\nPROCEDURE DIVISION.\nMOVE 3 TO ORASTXTF.\n\
         SQL{{INSERT INTO T VALUES ('"
    );
    let toml = format!("environment = {{ NLS_LANG = \"JAPANESE_JAPAN.JA16SJIS\" }}\n{}", answer("INSERT INTO T VALUES ('\u{2252}\u{2252}')", "sqlcode = 0"));
    let why = "ORASTXTC of the ORACA holds what is not known: the bytes of the text of INSERT INTO T VALUES ('\u{2252}\u{2252}'), which Pro*COBOL has, \
        as its text has the character \u{2252} (U+2252) both as X'81E0' and as X'8790' of Shift_JIS";
    for reads in [" DISPLAY ORASTXT.", " DISPLAY ORACA.", " MOVE ORASTXT TO Q. DISPLAY Q.", " MOVE ORACA TO Q. DISPLAY Q."] {
        let procedure = [head.as_bytes(), b"\x87\x90\x81\xe0')}. DISPLAY 'SENT'.", reads.as_bytes()].concat();
        let model = shift_jis(|| model_of_source(&procedure, false));
        let (out, result, _) = shift_jis(|| ran(&[model], false, Some(&description(&toml))));
        let error = match result {
            Err(error) => error,
            Ok(code) => panic!("{reads}: it ends with {code} and shows {out:?}"),
        };
        assert_eq!(out, "SENT\n", "{reads}: {error}");
        assert!(error.contains(why), "{reads}: {error}");
    }
}

/// The two refusals of the bytes of the text of the last statement which CALL "SQLGLS" gives and
/// ORASTXTC holds (Pro*COBOL Programmer's Guide 10.2, 8-16, 8-17; 19, 8.4.5.8, 8-22) which a
/// text with only characters of the source can meet: a host variable whose name is not ASCII is in
/// the text which Pro*COBOL has, but not in that which goes to the database (T0301). Without
/// NLS_LANG the character set of those bytes is not known, and US7ASCII, which NLS_LANG not set
/// is, does not have the character (12.2, 4-33): CALL "SQLGLS" is refused, and ORASTXTC is not
/// known (T0300, T0315).
#[test]
fn statement_bytes_with_a_host_name_not_in_nls_lang_8_16_8_22() {
    let named = |procedure: &str| {
        let procedure = procedure.replace("SQL{", "EXEC SQL ").replace('}', " END-EXEC");
        format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{SQLCA}\n{DATA}\n{ORACA}\n\
             01 \u{540D}\u{524D} PIC X VALUE 'A'.\nEXEC ORACLE OPTION (ORACA=YES) END-EXEC.\nPROCEDURE DIVISION.\nMOVE 3 TO ORASTXTF.\n{procedure}\n"
        )
    };
    let statement = "SQL{INSERT INTO T VALUES (:\u{540D}\u{524D})}. DISPLAY 'SENT'.";
    let other = "other-sql = { sqlcode = 0 }\n".to_string();
    let unset = format!("environment = {{ NLS_LANG = false }}\n{other}");
    let not_told = "the description of the input does not tell NLS_LANG, the character set of the bytes of the text of a statement";
    let not_in_set = |what: &str| format!("not supported: the character \u{540D} (U+540D) in the text which {what}, which US7ASCII, the character set of NLS_LANG, does not have");
    for (toml, set) in [(&other, false), (&unset, true)] {
        let (out, result, _) = outcome_for(toml, &named(&format!("{statement} MOVE 80 TO N. CALL \"SQLGLS\" USING Q N I.")), true);
        let error = result.unwrap_err();
        assert_eq!(out, "SENT\n", "{error}");
        match set {
            false => assert!(error.starts_with(not_told) && error.contains("and the text which CALL \"SQLGLS\" gives has characters other than ASCII"), "{error}"),
            true => assert!(error.starts_with(&not_in_set("CALL \"SQLGLS\" gives")), "{error}"),
        }
        let (out, result, _) = outcome_for(toml, &named(&format!("{statement} DISPLAY ORASTXTC.")), true);
        let error = result.unwrap_err();
        assert_eq!(out, "SENT\n", "{error}");
        match set {
            false => assert!(error.contains(not_told) && error.contains("and the text which ORASTXTC of the ORACA holds has characters other than ASCII"), "{error}"),
            true => assert!(error.contains(&not_in_set("ORASTXTC of the ORACA holds")), "{error}"),
        }
    }
}

/// Pro*COBOL does not convert the text of a static statement from the encoding of the source: it
/// sends the bytes of the source, which Oracle takes as those of the character set of NLS_LANG
/// (Database Globalization Support Guide 19, GUID-50BE1BB8; for Pro*C/C++, GUID-302CBDBC), while
/// Cobaltite has the characters. So a text which goes to the database with characters other than
/// ASCII is refused (T0301):
/// - with NLS_LANG UTF8 or AL32UTF8, for any source, also one in UTF-8: "Pro*COBOL does not
///   support source code written with Unicode" (Pro*COBOL Programmer's Guide 19, 4.9,
///   GUID-E8EED541);
/// - with another set which is not that of the source, of which no page tells what happens
///   (docs/evidence/sql.md#procobol-sql-text-not-nls), US7ASCII too;
/// - without NLS_LANG in the description, as the set is not known.
///
/// It runs with JA16SJIS(TILDE) for Shift_JIS and JA16EUC(TILDE) for EUC-JP, and ASCII text runs
/// with any set. The texts are those which go: the static text without its host variables, the
/// query of OPEN, the literal of PREPARE and EXECUTE IMMEDIATE. The text of a host variable of
/// dynamic SQL and the values of host variables are their bytes, read in the set of NLS_LANG
/// (GUID-50BE1BB8, GUID-1AEFC772), not refused for the source.
#[test]
fn static_text_not_converted_to_nls_lang_guid_e8eed541_guid_302cbdbc_guid_50be1bb8() {
    let nls = |set: &str| format!("environment = {{ NLS_LANG = \"{set}\" }}\n");
    let insert = "INSERT INTO T VALUES ('\u{3042}')";
    let program = format!("SQL{{{insert}}}. DISPLAY 'SENT'.");
    let run = |toml: String, procedure: &str| {
        let (out, result, _) = outcome_for(&toml, &source(procedure), true);
        (out, result)
    };
    let sent = || ("SENT\n".to_string(), Ok(0));
    let with_answer = |set: &str| format!("{}{}", nls(set), answer(insert, "sqlcode = 0"));
    let unicode = "Pro*COBOL does not support source code written with Unicode, and with UTF8 the source has to have only ASCII (Pro*COBOL Programmer's Guide 19, 4.9, GUID-E8EED541)";
    let other = "Pro*COBOL does not convert the text, but sends the bytes of the source, which Oracle takes as those of NLS_LANG (Database Globalization Support Guide 19, GUID-50BE1BB8), and no page tells what becomes of characters other than ASCII then (docs/evidence/sql.md, procobol-sql-text-not-nls)";
    let refused_as = |(_, result): (String, Result<i32, String>), why: &str, has: &str| {
        let error = result.unwrap_err();
        assert!(error.starts_with(&format!("not supported: {insert}, as its text has the character \u{3042} (U+3042) from the source, which is in {has}: ")), "{error}");
        assert!(error.contains(why), "{error}");
    };
    // Also with Pro*COBOL 10.2, whose manuals have no such page: what it sends then is not known,
    // so it is refused all the same (design.md, "Refuse what is unknown").
    let none: &[String] = &[];
    let release_10_2 = OracleOptions::of(&[none]).and_then(|o| o.for_release(&[none], 1002)).unwrap();
    let (out, result, _) = outcome_with(&with_answer("AMERICAN_AMERICA.AL32UTF8"), &source(&program), Some(release_10_2));
    refused_as((out, result), unicode, "UTF-8, and NLS_LANG has AL32UTF8");
    // UTF8 and AL32UTF8: refused for a source in UTF-8 and one in Shift_JIS alike (GUID-E8EED541).
    for set in ["AMERICAN_AMERICA.AL32UTF8", "AMERICAN_AMERICA.UTF8"] {
        let short = set.rsplit('.').next().unwrap();
        refused_as(run(with_answer(set), &program), unicode, &format!("UTF-8, and NLS_LANG has {short}"));
        refused_as(shift_jis(|| run(with_answer(set), &program)), unicode, &format!("Shift_JIS, and NLS_LANG has {short}"));
    }
    // Another set than that of the source.
    refused_as(shift_jis(|| run(with_answer("JAPANESE_JAPAN.JA16EUC"), &program)), other, "Shift_JIS, and NLS_LANG has JA16EUC");
    refused_as(encoded("EUC-JP", || run(with_answer("JAPANESE_JAPAN.JA16SJIS"), &program)), other, "EUC-JP, and NLS_LANG has JA16SJIS");
    refused_as(run(with_answer("JAPANESE_JAPAN.JA16SJIS"), &program), other, "UTF-8, and NLS_LANG has JA16SJIS");
    // NLS_LANG not set is US7ASCII.
    let ascii = format!("environment = {{ NLS_LANG = false }}\n{}", answer(insert, "sqlcode = 0"));
    refused_as(shift_jis(|| run(ascii, &program)), other, "Shift_JIS, and NLS_LANG has US7ASCII");
    // Not told: the set is not known, also without a database.
    let error = shift_jis(|| run(answer(insert, "sqlcode = 0"), &program)).1.unwrap_err();
    assert!(error.starts_with("the description of the input does not tell NLS_LANG") && error.contains("and its text has characters other than ASCII"), "{error}");
    // The sets whose bytes are those of the source: it runs.
    for set in ["JAPANESE_JAPAN.JA16SJIS", "JAPANESE_JAPAN.JA16SJISTILDE"] {
        assert_eq!(shift_jis(|| run(with_answer(set), &program)), sent(), "{set}");
    }
    for set in ["JAPANESE_JAPAN.JA16EUC", "JAPANESE_JAPAN.JA16EUCTILDE"] {
        assert_eq!(encoded("EUC-JP", || run(with_answer(set), &program)), sent(), "{set}");
    }
    // ASCII text runs whatever the sets are (GUID-50BE1BB8).
    let plain = "SQL{INSERT INTO T VALUES ('A')}. DISPLAY 'SENT'.";
    for set in ["AMERICAN_AMERICA.AL32UTF8", "JAPANESE_JAPAN.JA16EUC", "AMERICAN_AMERICA.US7ASCII"] {
        let toml = format!("{}{}", nls(set), answer("INSERT INTO T VALUES ('A')", "sqlcode = 0"));
        assert_eq!(shift_jis(|| run(toml, plain)), sent(), "{set}");
    }
    // The query of OPEN, and the literal of PREPARE and EXECUTE IMMEDIATE, go to the database too.
    let utf8 = nls("AMERICAN_AMERICA.AL32UTF8");
    let open = "SQL{DECLARE C CURSOR FOR SELECT A FROM T WHERE A = '\u{3042}'}. SQL{OPEN C}.";
    let error = run(utf8.clone(), open).1.unwrap_err();
    assert!(error.starts_with("not supported: OPEN C, as the query of the cursor C has the character \u{3042} (U+3042)") && error.contains("GUID-E8EED541"), "{error}");
    for dynamic in ["SQL{PREPARE S FROM 'SELECT A FROM T WHERE A = ''\u{3042}'''}.", "SQL{EXECUTE IMMEDIATE 'DELETE FROM T WHERE A = ''\u{3042}'''}."] {
        let error = run(utf8.clone(), dynamic).1.unwrap_err();
        assert!(error.contains("as its text has the character \u{3042} (U+3042) from the source") && error.contains("GUID-E8EED541"), "{dynamic}: {error}");
    }
    // The text of a host variable of dynamic SQL is its bytes, read in the set of NLS_LANG, which
    // Pro*COBOL sends as they are (GUID-50BE1BB8): X'82A0' is あ of JA16SJIS, whatever the source.
    let delete = "DELETE FROM T WHERE A = '\u{3042}'";
    let host = "MOVE SPACES TO Q. STRING 'DELETE FROM T WHERE A = ''' X'82A0' '''' DELIMITED BY SIZE INTO Q. SQL{EXECUTE IMMEDIATE :Q}. DISPLAY 'SENT'.";
    let toml = format!("{}{}", nls("JAPANESE_JAPAN.JA16SJIS"), answer(delete, "sqlcode = 0"));
    assert_eq!(run(toml.clone(), host), sent());
    assert_eq!(encoded("EUC-JP", || run(toml, host)), sent());
    // The values of host variables go as their bytes, labeled as NLS_LANG (GUID-1AEFC772), and the
    // names of host variables do not go: the static text is then ASCII.
    let bound = "DELETE FROM T WHERE A = :NAME";
    let value = format!("{}{}", nls("JAPANESE_JAPAN.JA16SJIS"), answer(bound, "with = { NAME = '\u{3042}' }\nsqlcode = 0"));
    assert_eq!(run(value, &format!("MOVE X'82A0' TO NAME. SQL{{{bound}}}. DISPLAY 'SENT'.")), sent());
}

/// PICX (Pro*COBOL Programmer's Guide 10.2, 4-23, 14-25): with CHARF, the default, a `PIC X` host
/// variable is sent with its trailing blanks, one of only blanks too; with VARCHAR2 without them, so
/// that one of only blanks is empty, which Oracle takes as NULL. Through a database a CHARF is a
/// CHAR of the size of the item (`BindKind::Char`, T0352).
#[test]
fn picx_charf_keeps_trailing_blanks_14_25() {
    let sent = |options: Option<OracleOptions>, procedure: &str| {
        let (_, result, d) = outcome_with("other-sql = { sqlcode = 0 }", &source(procedure), options);
        assert_eq!(result, Ok(0), "{procedure}");
        d.statements()[0].values.clone()
    };
    let charf = Some(OracleOptions::default());
    let varchar2 = Some(OracleOptions { picx: cobaltite_rules::oracle::Picx::Varchar2, ..Default::default() });
    let one = |v: &str| vec![(":NAME".to_string(), Some(v.to_string()))];
    let update = "MOVE 'AB' TO NAME. SQL{UPDATE T SET A = :NAME}.";
    assert_eq!(sent(charf, update), one("AB   "));
    assert_eq!(sent(varchar2, update), one("AB"));
    let blank = "MOVE SPACES TO NAME. SQL{UPDATE T SET A = :NAME}.";
    assert_eq!(sent(charf, blank), one("     "));
    assert_eq!(sent(varchar2, blank), one(""));
}

/// PICX (Pro*COBOL Programmer's Guide 10.2, 14-25) is for every `PIC X`: the elements of a host
/// table go with their trailing blanks with CHARF, the default, and without them with VARCHAR2,
/// as a scalar does (T0352).
#[test]
fn picx_charf_keeps_the_blanks_of_table_elements_14_25() {
    let sent = |options: Option<OracleOptions>| {
        let insert = "MOVE 'a' TO NAMES(1) MOVE 'bb' TO NAMES(2) MOVE 'ccc' TO NAMES(3). SQL{INSERT INTO T VALUES (:NAMES)}.";
        let (_, result, d) = outcome_with("other-sql = { sqlcode = 0, row-count = 3 }", &source(insert), options);
        assert_eq!(result, Ok(0));
        d.statements()[0].values.iter().map(|(_, v)| v.clone().unwrap_or_default()).collect::<Vec<_>>()
    };
    let varchar2 = Some(OracleOptions { picx: cobaltite_rules::oracle::Picx::Varchar2, ..Default::default() });
    assert_eq!(sent(Some(OracleOptions::default())), ["a  ", "bb ", "ccc"]);
    assert_eq!(sent(varchar2), ["a", "bb", "ccc"]);
}

/// The same in a block of PL/SQL with the interpreter of PL/SQL, which keeps the length which was
/// bound in a table of CHAR, as OCI does (Pro*COBOL Programmer's Guide 10.2, 6-11, Table 6-1, 14-25;
/// tests/oracle `hosttab`, T0352).
#[test]
fn picx_charf_keeps_the_blanks_of_table_elements_in_blocks_14_25() {
    let varchar2 = Some(OracleOptions { picx: cobaltite_rules::oracle::Picx::Varchar2, ..Default::default() });
    const INTERPRETER: &str = "[database]\nkind = \"oracle:23\"\nplsql = \"interpreter\"\n";
    let block = "MOVE 'c' TO NAMES(3). SQL{EXECUTE BEGIN :N := LENGTH(:NAMES(3)); END;}. DISPLAY N.";
    let (out, result, _) = outcome_with(INTERPRETER, &source(block), Some(OracleOptions::default()));
    assert_eq!((out.as_str(), result), ("+0003\n", Ok(0)));
    let (out, result, _) = outcome_with(INTERPRETER, &source(block), varchar2);
    assert_eq!((out.as_str(), result), ("+0001\n", Ok(0)));
}

/// The texts of the external datatypes VARCHAR2 (1), LONG (8) and CHARF (96) in an ANSI descriptor
/// (TYPE, Pro*COBOL Programmer's Guide 10.2, 10-3, 10-12) and in the SQLDA of Method 4 (BNDDVTYP,
/// 11-6, Table 11-2 on 11-12): VARCHAR2 strips the trailing blanks, LONG and CHARF keep them
/// (4-23), whatever PICX says; through a database CHARF is a CHAR (T0352).
#[test]
fn descriptor_texts_1_8_96_and_their_blanks_4_23() {
    let ansi_data = "01 DYN-STATEMENT PIC X(40) VALUE \"DELETE FROM T WHERE A = :A\".
        01 TYP PIC S9(9) COMP. 01 LEN PIC S9(9) COMP VALUE 5. 01 DAT PIC X(5).";
    let program = |data: &str, procedure: &str| {
        let procedure = procedure.replace("SQL{", "EXEC SQL ").replace('}', " END-EXEC");
        format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{SQLCA}\n{data}\nPROCEDURE DIVISION.\n{procedure}\n")
    };
    let executed = |d: &Described| {
        let s = d.statements().iter().find(|s| s.text.starts_with("EXECUTE")).expect("an EXECUTE");
        s.values.iter().map(|(_, v)| v.clone().unwrap_or_default()).collect::<Vec<_>>()
    };
    let ansi = |picx: &str, code: i32| {
        let given = vec!["DYNAMIC=ANSI".to_string(), format!("PICX={picx}")];
        let options = OracleOptions::of(&[&given]).unwrap();
        let procedure = format!(
            "MOVE 'AB' TO DAT. MOVE {code} TO TYP. SQL{{ALLOCATE DESCRIPTOR 'in'}}. SQL{{PREPARE s FROM :DYN-STATEMENT}}.
            SQL{{SET DESCRIPTOR 'in' COUNT = 1}}. SQL{{SET DESCRIPTOR 'in' VALUE 1 TYPE = :TYP, LENGTH = :LEN, DATA = :DAT}}.
            SQL{{EXECUTE s USING DESCRIPTOR 'in'}}. SQL{{DEALLOCATE DESCRIPTOR 'in'}}."
        );
        let (out, result, d) = outcome_with("other-sql = { sqlcode = 0 }", &program(ansi_data, &procedure), Some(options));
        assert_eq!(result, Ok(0), "{out}");
        executed(&d)
    };
    for picx in ["CHARF", "VARCHAR2"] {
        assert_eq!(ansi(picx, 1), ["AB"], "{picx}");
        assert_eq!(ansi(picx, 8), ["AB   "], "{picx}");
        assert_eq!(ansi(picx, 96), ["AB   "], "{picx}");
    }
    let sqlda_data = r#"
01 BNDDSC.
   05 SQLDNUM PIC S9(9) COMP.
   05 SQLDFND PIC S9(9) COMP.
   05 BNDDVAR OCCURS 1 TIMES.
      10 BNDDV PIC S9(9) COMP.
      10 BNDDFMT PIC S9(9) COMP.
      10 BNDDVLN PIC S9(9) COMP.
      10 BNDDFMTL PIC S9(4) COMP.
      10 BNDDVTYP PIC S9(4) COMP.
      10 BNDDI PIC S9(9) COMP.
      10 BNDDH-VNAME PIC S9(9) COMP.
      10 BNDDH-MAX-VNAMEL PIC S9(4) COMP.
      10 BNDDH-CUR-VNAMEL PIC S9(4) COMP.
      10 BNDDI-VNAME PIC S9(9) COMP.
      10 BNDDI-MAX-VNAMEL PIC S9(4) COMP.
      10 BNDDI-CUR-VNAMEL PIC S9(4) COMP.
      10 BNDDFCLP PIC S9(9) COMP.
      10 BNDDFCRCP PIC S9(9) COMP.
01 BND-DV PIC X(5).
01 BND-DH-VNAME PIC X(10).
01 DYN-STATEMENT PIC X(80) VALUE "DELETE FROM T WHERE A = :A".
"#;
    let sqlda = |picx: &str, code: i32| {
        let given = vec![format!("PICX={picx}")];
        let options = OracleOptions::of(&[&given]).unwrap();
        let procedure = format!(
            "MOVE 1 TO SQLDNUM IN BNDDSC. MOVE 10 TO BNDDH-MAX-VNAMEL(1).
            CALL \"SQLADR\" USING BND-DV BNDDV(1). CALL \"SQLADR\" USING BND-DH-VNAME BNDDH-VNAME(1).
            SQL{{PREPARE S1 FROM :DYN-STATEMENT}}. SQL{{DESCRIBE BIND VARIABLES FOR S1 INTO BNDDSC}}.
            MOVE {code} TO BNDDVTYP(1). MOVE 'AB' TO BND-DV. MOVE 5 TO BNDDVLN(1).
            SQL{{EXECUTE S1 USING DESCRIPTOR BNDDSC}}."
        );
        let (out, result, d) = outcome_with("other-sql = { sqlcode = 0 }", &program(sqlda_data, &procedure), Some(options));
        assert_eq!(result, Ok(0), "{out}");
        executed(&d)
    };
    for picx in ["CHARF", "VARCHAR2"] {
        assert_eq!(sqlda(picx, 1), ["AB"], "{picx}");
        assert_eq!(sqlda(picx, 8), ["AB   "], "{picx}");
        assert_eq!(sqlda(picx, 96), ["AB   "], "{picx}");
    }
}

/// Pro*COBOL takes the blanks at the end away from what it sends as VARCHAR2, a `PIC X` with
/// PICX=VARCHAR2 (Pro*COBOL Programmer's Guide 10.2, 4-23, 14-25), from its bytes, before the
/// database converts them; CHARF keeps them (4-23). So a first byte of JA16SJIS before the blanks
/// of a `PIC X` is at the end of what is sent, where Oracle drops it (measured through OCI, tests/oracle
/// `sjiscut`, T0335): X'82A082' in PIC X(5) is あ (T0342). Alone it is refused, as a database in the
/// character set of NLS_LANG keeps it (GUID-372A5104). Before the blanks which CHARF sends, of a
/// `PIC X` with PICX=CHARF, the default (T0352), of EXEC SQL VAR ... IS CHARF, and within the length
/// of a VARCHAR (4-23), Oracle makes it one U+FFFD with the first blank at a database in AL32UTF8
/// (tests/oracle `sjiscut`, X'8220' stored as X'EFBFBD'), and so does Cobaltite (T0453); a database
/// in the character set of NLS_LANG keeps the bytes, which `as_they_are` refuses as for X'822041'.
#[test]
fn blanks_go_before_the_characters_are_read_14_25() {
    let japanese = "environment = { NLS_LANG = \"JAPANESE_JAPAN.JA16SJIS\" }\n";
    let delete = |name: &str, text: &str| format!("{japanese}{}", answer(&format!("DELETE FROM T WHERE A = :{name}"), &format!("with = {{ {name} = '{text}' }}\nsqlcode = 0")));
    let program = |declarations: &str, procedure: &str| {
        let procedure = procedure.replace("SQL{", "EXEC SQL ").replace('}', " END-EXEC");
        format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{SQLCA}\n{declarations}\nPROCEDURE DIVISION.\n{procedure}\n")
    };
    let sent = |name: &str, bytes: &str| format!("MOVE X'{bytes}' TO {name}. SQL{{DELETE FROM T WHERE A = :{name}}}. DISPLAY 'SENT'.");
    let varchar2 = Some(OracleOptions { picx: cobaltite_rules::oracle::Picx::Varchar2, ..Default::default() });
    // PIC X with PICX=VARCHAR2: X'82A0822020' goes as X'82A082', whose X'82' at the end Oracle drops.
    assert_eq!(shift_jis(|| outcome_with(&delete("NAME", "\u{3042}"), &source(&sent("NAME", "82A082")), varchar2)).0, "SENT\n");
    assert_eq!(shift_jis(|| outcome_with(&delete("NAME", "A"), &source(&sent("NAME", "4182")), varchar2)).0, "SENT\n");
    // X'8220202020' goes as X'82' alone.
    let (_, result, _) = shift_jis(|| outcome_with(&delete("NAME", ""), &source(&sent("NAME", "82")), varchar2));
    let error = result.unwrap_err();
    assert!(error.contains("NAME has a text which is not of JA16SJIS, the character set of NLS_LANG: the byte X'82' is a first byte of a character alone"), "{error}");
    // With PICX=CHARF, the default, the blanks go (T0352): X'82A0822020' is あ, U+FFFD of X'8220'
    // and a blank (T0453).
    let value = |d: &Described| d.statements()[0].values.clone();
    let one = |name: &str, v: &str| vec![(format!(":{name}"), Some(v.to_string()))];
    let (out, result, d) = shift_jis(|| outcome_for(&delete("NAME", "\u{3042}\u{FFFD} "), &source(&sent("NAME", "82A082")), true));
    assert_eq!((out.as_str(), result), ("SENT\n", Ok(0)));
    assert_eq!(value(&d), one("NAME", "\u{3042}\u{FFFD} "));
    // VARCHAR2 of EXEC SQL VAR strips them as PICX=VARCHAR2 does; CHARF sends them, and so does a
    // VARCHAR, as far as its length goes.
    let decl = "01 VV PIC X(5). EXEC SQL VAR VV IS VARCHAR2 END-EXEC.
        01 VC PIC X(5). EXEC SQL VAR VC IS CHARF END-EXEC.
        01 VY PIC X(5) VARYING.";
    assert_eq!(shift_jis(|| outcome_for(&delete("VV", "\u{3042}"), &program(decl, &sent("VV", "82A082")), true)).0, "SENT\n");
    let (out, result, d) = shift_jis(|| outcome_for(&delete("VC", "\u{3042}\u{FFFD} "), &program(decl, &sent("VC", "82A082")), true));
    assert_eq!((out.as_str(), result), ("SENT\n", Ok(0)));
    assert_eq!(value(&d), one("VC", "\u{3042}\u{FFFD} "));
    let varying = "MOVE X'41822020' TO VY-ARR. MOVE 4 TO VY-LEN. SQL{DELETE FROM T WHERE A = :VY}. DISPLAY 'SENT'.";
    let (out, result, d) = shift_jis(|| outcome_for(&delete("VY", "A\u{FFFD} "), &program(decl, varying), true));
    assert_eq!((out.as_str(), result), ("SENT\n", Ok(0)));
    assert_eq!(value(&d), one("VY", "A\u{FFFD} "));
}

/// The interpreter of PL/SQL (`plsql = "interpreter"`) refuses a text with U+FFFD of JA16SJIS
/// whatever the database (T0249): a CHARF `PIC X` sends its blanks (Pro*COBOL Programmer's Guide
/// 10.2, 4-23), so that X'82A08220' reaches it as あ and the U+FFFD of X'8220', as Oracle converts
/// it (T0453), and the block is refused, naming the bytes; nothing after it is displayed.
#[test]
fn a_first_byte_before_sent_blanks_for_the_interpreter_4_23() {
    let toml = "environment = { NLS_LANG = \"JAPANESE_JAPAN.JA16SJIS\" }\n[database]\nkind = \"oracle:23\"\nplsql = \"interpreter\"\n";
    let program = "DISPLAY 'BEFORE'. MOVE X'82A08220' TO NAME4. \
        SQL{EXECUTE BEGIN IF :NAME4 IS NULL THEN NULL; END IF; END;}. DISPLAY 'AFTER'."
        .replace("SQL{", "EXEC SQL ")
        .replace('}', " END-EXEC");
    let source = format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{SQLCA}\n01 NAME4 PIC X(4).\nPROCEDURE DIVISION.\n{program}\n");
    let (out, result, _) = shift_jis(|| outcome_with(toml, &source, Some(OracleOptions::default())));
    let error = result.unwrap_err();
    assert_eq!(out, "BEFORE\n");
    assert!(
        error.contains("not supported: a text for the interpreter of PL/SQL which is not of the character set of NLS_LANG: it has bytes which are no character of it, in X'82A08220'"),
        "{error}"
    );
}

/// A first byte of JA16SJIS before blanks at the end of a text whose blanks are not known to go
/// is still refused (T0453): the name of a descriptor of ANSI dynamic SQL in a host variable, which
/// SQLLIB keeps itself and no database converts (Pro*COBOL Programmer's Guide 10.2, 10-12), so
/// that nothing tells which bytes of it count. The text of a statement of dynamic SQL in a host
/// variable is refused for such a byte before anything else, with or without blanks after it, as
/// its codes go with it (`decode_coded` of nls.rs, GUID-372A5104), so that whether SQLLIB takes
/// its blanks away (12.2, 9-5 says only to blank-pad it) does not count. Nothing is executed.
#[test]
fn a_first_byte_before_blanks_not_known_to_go_10_12() {
    let japanese = "environment = { NLS_LANG = \"JAPANESE_JAPAN.JA16SJIS\" }\nother-sql = { sqlcode = 0 }\n";
    let data = "01 SQLCA. 05 SQLCODE PIC S9(9) COMP. 01 SQLSTATE PIC X(5).
        EXEC SQL BEGIN DECLARE SECTION END-EXEC.
        01 DYN PIC X(20). 01 DSC PIC X(10).
        EXEC SQL END DECLARE SECTION END-EXEC.";
    let program = |procedure: &str| {
        let procedure = procedure.replace("SQL{", "EXEC SQL ").replace('}', " END-EXEC");
        format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{data}\nPROCEDURE DIVISION.\n{procedure}\n")
    };
    let options = || Some(OracleOptions::of(&[&["DYNAMIC=ANSI".to_string(), "MODE=ANSI".to_string()]]).unwrap());
    let allocate = "DISPLAY 'BEFORE'. MOVE X'4482' TO DSC. SQL{ALLOCATE DESCRIPTOR :DSC}. DISPLAY 'AFTER'.";
    let (out, result, _) = shift_jis(|| outcome_with(japanese, &program(allocate), options()));
    let error = result.unwrap_err();
    assert_eq!(out, "BEFORE\n");
    assert!(
        error.contains("DSC has a text which is not of JA16SJIS, the character set of NLS_LANG: the bytes X'822020202020202020' are a first byte of a character before blanks at the end")
            && error.ends_with("while it is not known whether the blanks of this text go with it"),
        "{error}"
    );
    let prepare = "DISPLAY 'BEFORE'. MOVE 'SELECT A FROM T' TO DYN. MOVE X'82' TO DYN(16:1). SQL{PREPARE S FROM :DYN}. DISPLAY 'AFTER'.";
    let (out, result, _) = shift_jis(|| outcome_with(japanese, &program(prepare), options()));
    let error = result.unwrap_err();
    assert_eq!(out, "BEFORE\n");
    assert!(error.contains("DYN has a text which is not of JA16SJIS, the character set of NLS_LANG: the byte X'82' is a first byte of a character alone"), "{error}");
}

/// WHENEVER ... DO CALL passes the name with the bytes of the source, as CALL does with a literal
/// (Pro*COBOL Programmer's Guide 10.2, 8-13, E-68): ｱ is X'B1' in Shift_JIS, not EF BD B1 of UTF-8;
/// ≒, which X'81E0' and X'8790' both are, is refused.
#[test]
fn whenever_do_call_in_the_encoding_of_the_source() {
    let sjis = |bytes: &[u8]| cobaltite_core::util::decode_bytes_with(bytes, Some("Shift_JIS"));
    let called = |name: &str| {
        let programs = shift_jis(|| lowered_for(&source(&format!("SQL{{WHENEVER SQLERROR DO CALL '{name}'}}. SQL{{COMMIT}}.")), true));
        programs.map(|p| {
            p[0].blocks.iter().filter_map(|b| match &b.end {
                cobaltite_ir::End::Call { program: cobaltite_ir::Operand::Text(t), .. } => Some(t.clone()),
                _ => None,
            }).collect::<Vec<_>>()
        })
    };
    assert_eq!(called(&sjis(b"\xb1")).unwrap(), [b"\xb1".to_vec()]);
    let errors = called(&sjis(b"\x87\x90")).unwrap_err();
    assert!(errors.iter().any(|e| e.contains("not supported: DO CALL \u{2252}, as Shift_JIS has no single sequence of bytes for the character \u{2252} (U+2252)")), "{errors:?}");
}

/// Pro*COBOL takes and gives the text of PIC X host variables in the character set of NLS_LANG,
/// and of PIC N in that of NLS_NCHAR, or of NLS_LANG without it (Pro*COBOL Programmer's Guide
/// 12.2, 4.9.7, 4-33 and 4-34); NLS_LANG which is not set is AMERICAN_AMERICA.US7ASCII (Database
/// Globalization Support Guide 19 and 23, "Choosing a Locale with the NLS_LANG Environment
/// Variable"). The description gives them in `environment`. Here with the bytes of Shift_JIS.
#[test]
fn host_text_in_the_character_set_of_the_client() {
    let sjis = |bytes: &[u8]| cobaltite_core::util::decode_bytes_with(bytes, Some("Shift_JIS"));
    let nls = |value: &str| format!("environment = {{ NLS_LANG = {value} }}\n");
    let japanese = nls("\"JAPANESE_JAPAN.JA16SJIS\"");
    // The bytes of あ日 in NAME are あ日 for the database.
    let sent = format!("MOVE '{}' TO NAME. SQL{{DELETE FROM T WHERE A = :NAME}}. DISPLAY 'SENT'.", sjis(b"\x82\xa0\x93\xfa"));
    let delete = |more: &str| format!("{more}{}", answer("DELETE FROM T WHERE A = :NAME", "with = { NAME = '\u{3042}\u{65E5}' }\nsqlcode = 0"));
    assert_eq!(shift_jis(|| outcome_for(&delete(&japanese), &source(&sent), true)).0, "SENT\n");
    // A row gives the bytes of JA16SJIS; too long, it is cut, and the indicator has its bytes.
    let select = |more: &str, row: &str| format!("{more}{}", answer("SELECT A INTO :NAME:I FROM T", &format!("rows = [['{row}']]")));
    let got = "SQL{SELECT A INTO :NAME:I FROM T}. IF NAME = X'93FA82A020' DISPLAY 'BYTES ' I END-IF.";
    assert_eq!(shift_jis(|| outcome_for(&select(&japanese, "\u{65E5}\u{3042}"), &source(got), true)).0, "BYTES +0000\n");
    let cut = "SQL{SELECT A INTO :NAME:I FROM T}. IF NAME = X'82A093FA20' DISPLAY 'CUT ' I END-IF.";
    assert_eq!(shift_jis(|| outcome_for(&select(&japanese, "\u{3042}\u{65E5}\u{672C}"), &source(cut), true)).0, "CUT +0006\n");
    // 〜 and ～ of a row are both X'8160' of JA16SJIS; X'8160' is 〜 for the database, and ～ with
    // JA16SJISTILDE; X'FA5C' is 纊 (Oracle Free 23.26.4, see nls.rs).
    let wave = "SQL{SELECT A INTO :NAME:I FROM T}. IF NAME = X'8160816020' DISPLAY 'WAVE ' I END-IF.";
    assert_eq!(shift_jis(|| outcome_for(&select(&japanese, "\u{301C}\u{FF5E}"), &source(wave), true)).0, "WAVE +0000\n");
    let to_database = |set: &str, text: &str| format!("{}{}", nls(set), answer("DELETE FROM T WHERE A = :NAME", &format!("with = {{ NAME = '{text}' }}\nsqlcode = 0")));
    let bytes = "MOVE X'8160FA5C' TO NAME. SQL{DELETE FROM T WHERE A = :NAME}. DISPLAY 'SENT'.";
    assert_eq!(shift_jis(|| outcome_for(&to_database("\"JAPANESE_JAPAN.JA16SJIS\"", "\u{301C}\u{7E8A}"), &source(bytes), true)).0, "SENT\n");
    assert_eq!(shift_jis(|| outcome_for(&to_database("\"JAPANESE_JAPAN.JA16SJISTILDE\"", "\u{FF5E}\u{7E8A}"), &source(bytes), true)).0, "SENT\n");
    // ê, which Oracle Free puts as X'EAA5', which is no character of JA16SJIS.
    let (_, result, _) = shift_jis(|| outcome_for(&select(&japanese, "\u{EA}"), &source(got), true));
    assert!(result.as_ref().unwrap_err().contains("not supported: the character \u{EA} (U+00EA) for :NAME, which JA16SJIS"), "{result:?}");
    // Without NLS_LANG in the description, and not set: US7ASCII.
    let (_, result, _) = shift_jis(|| outcome_for(&delete(""), &source(&sent), true));
    let error = result.unwrap_err();
    assert!(error.starts_with("the description of the input does not tell NLS_LANG") && error.contains("AMERICAN_AMERICA.US7ASCII"), "{error}");
    let (_, result, _) = shift_jis(|| outcome_for(&delete(&nls("false")), &source(&sent), true));
    assert!(result.as_ref().unwrap_err().contains("NAME has a text which is not of US7ASCII, the character set of NLS_LANG: the bytes X'82' are no character of it"), "{result:?}");
    // AL32UTF8 does not take the bytes of Shift_JIS, but those of UTF-8.
    let utf8 = nls("\"AMERICAN_AMERICA.AL32UTF8\"");
    let (_, result, _) = shift_jis(|| outcome_for(&delete(&utf8), &source(&sent), true));
    assert!(result.as_ref().unwrap_err().contains("not of AL32UTF8"), "{result:?}");
    let plain = "SQL{SELECT A INTO :NAME FROM T}. DISPLAY NAME.";
    let one = |more: &str| format!("{more}{}", answer("SELECT A INTO :NAME FROM T", "rows = [['\u{3042}']]"));
    assert_eq!(outcome_for(&one(&utf8), &source(plain), true).0, "\u{3042}  \n");
    // ASCII is the same in all, also without NLS_LANG.
    assert_eq!(shift_jis(|| outcome_for(&answer("SELECT A INTO :NAME FROM T", "rows = [['ab']]"), &source(plain), true)).0, "ab   \n");
    // PIC N holds UTF-16 here, which is AL16UTF16.
    let national = &format!("IDENTIFICATION DIVISION. PROGRAM-ID. P. DATA DIVISION. WORKING-STORAGE SECTION. {SQLCA} 01 K PIC N(2).
        PROCEDURE DIVISION. EXEC SQL SELECT A INTO :K FROM T END-EXEC. IF K = N'\u{3042}' DISPLAY 'NATIONAL' END-IF. STOP RUN.");
    let into_k = |more: &str| format!("{more}{}", answer("SELECT A INTO :K FROM T", "rows = [['\u{3042}']]"));
    let both = "environment = { NLS_LANG = \"JAPANESE_JAPAN.JA16SJIS\", NLS_NCHAR = \"AL16UTF16\" }\n";
    assert_eq!(outcome_for(&into_k(both), national, true).0, "NATIONAL\n");
    let without = "environment = { NLS_LANG = \"JAPANESE_JAPAN.JA16SJIS\", NLS_NCHAR = false }\n";
    let (_, result, _) = outcome_for(&into_k(without), national, true);
    assert!(result.as_ref().unwrap_err().contains("not supported: the text of :K, a PIC N host variable, which holds national characters in UTF-16 here (AL16UTF16), while the character set of NLS_NCHAR, or of NLS_LANG without it, is JA16SJIS"), "{result:?}");
}

/// With `plsql = "interpreter"` texts reach the interpreter as they reach Oracle: in the character
/// set of NLS_LANG, in which OCI converts them (Pro*COBOL Programmer's Guide 12.2, 4-33;
/// Database Globalization Support Guide 19, GUID-372A5104). A character which the set does not
/// have is put as Oracle Free 23.26.4 puts it in JA16SJIS, é as e and ā as X'8148' (？) (see
/// nls.rs, "ONE_WAY_SJIS"), or refused where the set refuses it, as US7ASCII does. Here the value
/// of PIC N goes as a national text, an NVARCHAR2 with all its characters (Pro*COBOL Developer's
/// Guide 26, 14.8.5), and what the block gives back to the PIC X host variable goes in that set
/// (docs/using/input/sqlca.md, "The same character set as the database"). A static text from the source with such
/// a character is refused before (T0301).
#[test]
fn texts_for_the_interpreter_in_the_set_of_nls_lang_guid_372a5104() {
    const INTERPRETER: &str = "[database]\nkind = \"oracle:23\"\nplsql = \"interpreter\"\n";
    let program = |procedure: &str| {
        let procedure = procedure.replace("SQL{", "EXEC SQL ").replace('}', " END-EXEC.");
        format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{SQLCA}\n01 NAME PIC X(5).\n01 K PIC N(2) VALUE N'\u{E9}\u{101}'.\nPROCEDURE DIVISION.\n{procedure}\n")
    };
    let japanese = format!("environment = {{ NLS_LANG = \"JAPANESE_JAPAN.JA16SJIS\", NLS_NCHAR = \"AL16UTF16\" }}\n{INTERPRETER}");
    let ascii = format!("environment = {{ NLS_LANG = false, NLS_NCHAR = \"AL16UTF16\" }}\n{INTERPRETER}");
    // PICX=VARCHAR2: NAME is a VARCHAR2 for the block. A CHARF one which the block gives a value
    // with NLS_LANG in another set than AL32UTF8 is USQ051, refused before the block
    // (`charf_host_variables_by_the_interpreter_guid_c6e97cc3`, T0391).
    let varchar2 = || Some(OracleOptions { picx: cobaltite_rules::oracle::Picx::Varchar2, ..Default::default() });
    let text = "SQL{EXECUTE BEGIN :NAME := '\u{E9}\u{101}'; END;}. IF NAME = X'6581482020' DISPLAY 'TEXT X658148' END-IF.";
    let value = "SQL{EXECUTE BEGIN :NAME := :K; END;}. IF NAME = X'6581482020' DISPLAY 'VALUE X658148' END-IF.";
    // The text of the statement, from a source in UTF-8, is refused before it is sent, as
    // Pro*COBOL sends the bytes of the source, which neither set has (T0301, GUID-50BE1BB8; see
    // `static_text_not_converted_to_nls_lang_guid_e8eed541_guid_302cbdbc_guid_50be1bb8`).
    for (toml, set) in [(&japanese, "JA16SJIS"), (&ascii, "US7ASCII")] {
        let (_, result, _) = outcome_with(toml, &program(text), varchar2());
        assert!(result.as_ref().is_err_and(|e| e.contains(&format!("as its text has the character \u{E9} (U+00E9) from the source, which is in UTF-8, and NLS_LANG has {set}"))), "{result:?}");
    }
    let (out, result, _) = outcome_with(&japanese, &program(value), varchar2());
    assert_eq!((out.as_str(), result), ("VALUE X658148\n", Ok(0)));
    let (_, result, _) = outcome_with(&ascii, &program(value), varchar2());
    assert!(result.as_ref().is_err_and(|e| e.contains("the character \u{E9} (U+00E9) in a value of the interpreter of PL/SQL, which the character set of NLS_LANG does not have")), "{result:?}");
    // The PIC N value is an NVARCHAR2 for the block, as for Oracle (14.8.5): LENGTHB counts the
    // two bytes of each character of AL16UTF16, ASCIISTR sees ā, and what the block gives back to
    // K comes back with all its characters, with NLS_LANG of either set.
    let national = "SQL{EXECUTE BEGIN :NAME := LENGTHB(:K); END;}. DISPLAY NAME. \
        SQL{EXECUTE BEGIN :NAME := SUBSTR(ASCIISTR(:K), 6, 5); :K := UNISTR('\\3042\\00E9'); END;}. DISPLAY NAME. \
        IF K = N'\u{3042}\u{E9}' DISPLAY 'BACK' END-IF.";
    for toml in [&japanese, &ascii] {
        let (out, result, _) = outcome_with(toml, &program(national), varchar2());
        assert_eq!((out.as_str(), result), ("4    \n\\0101\nBACK\n", Ok(0)));
    }
}

/// A PIC N item goes to the database only as a bind variable, a national text (Pro*COBOL
/// Developer's Guide 26, 14.8.5): where no bind takes its text, the precompiler refuses it, so
/// that no character of it is used as one of the set of NLS_LANG. The DIRECTORY and FILENAME of
/// LOB FILE SET are PIC X or VARCHAR (Programmer's Guide 10.2, 13-7, 13-15), CHARACTER_SET_NAME
/// of SET DESCRIPTOR a character string (10-12, 10-13), and VAR, so VAR ... IS BOOLEAN, is not
/// for NCHAR (4-34).
#[test]
fn pic_n_is_refused_where_no_bind_takes_it_14_8_5() {
    let program = |procedure: &str| {
        let procedure = procedure.replace("SQL{", "EXEC SQL ").replace('}', " END-EXEC.");
        format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{SQLCA}\n01 FNAME PIC X(10).\n01 K PIC N(10).\n01 A-BFILE SQL-BFILE.\nPROCEDURE DIVISION.\n{procedure}\n")
    };
    let why = |given: &[&str], procedure: &str| {
        let options = Some(OracleOptions::of(&[&given.iter().map(|s| s.to_string()).collect::<Vec<_>>()]).unwrap());
        lowered_with(&program(procedure), options).unwrap_err().join("\n")
    };
    let e = why(&[], "SQL{ALLOCATE :A-BFILE}. SQL{LOB FILE SET :A-BFILE DIRECTORY = :K, FILENAME = :FNAME}.");
    assert!(e.contains("as :K is not a text, PIC X or VARCHAR"), "{e}");
    let e = why(&[], "SQL{ALLOCATE :A-BFILE}. SQL{LOB FILE SET :A-BFILE DIRECTORY = :FNAME, FILENAME = :K}.");
    assert!(e.contains("as :K is not a text, PIC X or VARCHAR"), "{e}");
    let e = why(&["DYNAMIC=ANSI"], "SQL{ALLOCATE DESCRIPTOR 'D'}. SQL{SET DESCRIPTOR 'D' VALUE 1 CHARACTER_SET_NAME = :K}.");
    assert!(e.contains("not supported: CHARACTER_SET_NAME in :K, as it must be a character string"), "{e}");
    let e = why(&[], "SQL{VAR K IS BOOLEAN}.");
    assert!(e.contains("not supported: VAR of K, which is NCHAR (Pro*COBOL Programmer's Guide 10.2, 4-34)"), "{e}");
}

/// Pro*COBOL embeds CREATE PACKAGE and CREATE PACKAGE BODY (Pro*COBOL Programmer's Guide 23,
/// "Creating Stored Subprograms", 6-16, and the CALL Example, 6-18; SQLWARN5, 8-10): the text is
/// PL/SQL, where `:=` is an assignment and not a host variable.
#[test]
fn create_package_body_of_pro_cobol() {
    let other = "other-sql = { sqlcode = 0 }";
    let body = "SQL{CREATE OR REPLACE PACKAGE BODY P AS\n R NUMBER := 1;\n FUNCTION TWICE(N NUMBER) RETURN NUMBER IS\n BEGIN R := N * 2; RETURN R; END;\n END P\n}. DISPLAY SQLCODE.";
    let (out, result, _) = outcome_for(other, &source(body), true);
    assert_eq!((out.as_str(), result), ("+0000000000\n", Ok(0)));
    let spec = "SQL{CREATE OR REPLACE PACKAGE P AS\n FUNCTION TWICE(N NUMBER) RETURN NUMBER;\n END P\n}. DISPLAY SQLCODE.";
    let (out, result, _) = outcome_for(other, &source(spec), true);
    assert_eq!((out.as_str(), result), ("+0000000000\n", Ok(0)));
}

/// The connection string of the database through ODBC of the tests, without the user and the
/// password, which are COBALTITE and COBALTITE (lower case in PostgreSQL), as `tools/odbc-test.sh`
/// makes it: such as `Driver={PostgreSQL Unicode};Server=localhost;Port=5432;Database=cobaltite`.
/// Without COBALTITE_ODBC the tests which need it say so and pass.
fn odbc_connection(test: &str) -> Option<String> {
    let c = std::env::var("COBALTITE_ODBC").ok().filter(|c| !c.is_empty());
    if c.is_none() {
        eprintln!("{test}: skipped, as COBALTITE_ODBC is not set (tools/odbc-test.sh)");
    }
    c
}

/// A program of OpenESQL with the database of `[database]` of `toml`, with CS, which has the
/// connection string `connection` with the user and the password.
fn odbc_outcome(toml: &str, procedure: &str, connection: &str) -> (String, Result<i32, String>) {
    let cs = format!("01 CS PIC X(200) VALUE '{connection};Uid=cobaltite;Pwd=cobaltite'.");
    let source = source(procedure).replace(SQLCA, OPEN_ESQL_SQLCA).replace("01 C PIC -(4)9.", &format!("01 C PIC -(4)9. {cs} 01 UP PIC 9(5) COMP-3. 01 OUT PIC X(1000)."));
    let (out, result, _) = open_esql(|| outcome(toml, &source));
    (out, result)
}

/// OpenESQL with `[database]` of an ODBC kind refuses what it cannot do before it asks the driver,
/// which these need not (input.md, "A database through ODBC"): OS authentication with PostgreSQL
/// (CONNECT, bcj1764777205979 of Visual COBOL 12.0); an unsigned
/// packed decimal host variable (uie1742952528511); a statement of Pro*COBOL, and OpenESQL with
/// Oracle, which is not in scope. A statement before any CONNECT is -19701, "NULL connection
/// name" (hqm1742952528237 of the messages of 12.0).
#[test]
fn open_esql_through_odbc_without_a_driver_bcj1764777205979() {
    let toml = "[database]\nkind = \"postgresql\"";
    let run = |procedure: &str| odbc_outcome(toml, procedure, "DSN=NONE");
    assert_eq!(run("SQL{SELECT A INTO :NAME FROM T} DISPLAY SQLCODE."), ("-0000019701\n".into(), Ok(0)));
    let (_, result) = run("SQL{DELETE FROM T} DISPLAY SQLSTATE.");
    assert!(result.as_ref().unwrap_err().contains("not supported: SQLSTATE after SQLCODE -19701, \"NULL connection name\", for which the page gives no SQLSTATE (hqm1742952528237"), "{result:?}");
    let (_, result) = run("SQL{CONNECT TO 'PG1' USER '/'}.");
    assert!(result.as_ref().unwrap_err().contains("which is OS authentication: the page states it \"When using Oracle, DB2 or SQL Server\" (bcj1764777205979)"), "{result:?}");
    let (_, result) = run("SQL{CONNECT RESET C1}.");
    assert!(result.as_ref().unwrap_err().contains("as the page lists only CURRENT, DEFAULT and ALL for its name (bcj1764777205979)"), "{result:?}");
    let (_, result) = run("SQL{CONNECT USING :CS AS DEFAULT}.");
    assert!(result.as_ref().unwrap_err().contains("the connection name DEFAULT, as the page says that CURRENT, DEFAULT and ALL \"are invalid\""), "{result:?}");
    // Without connect of [database], a CONNECT which names no data source has none.
    let (_, result) = run("SQL{CONNECT 'A' IDENTIFIED BY 'B'}.");
    assert!(result.as_ref().unwrap_err().contains("a CONNECT which names no data source, as [database] of the description of the input has no connect"), "{result:?}");
    let (_, result) = run("SQL{SELECT A INTO :UP FROM T}.");
    assert!(result.as_ref().unwrap_err().contains("the unsigned packed decimal host variable UP, as \"OpenESQL doesn't support using unsigned packed decimal host variables\" (uie1742952528511"), "{result:?}");
    // COMP-2 goes as SQL_DOUBLE (uie1742952528511), so a statement with it needs a connection.
    assert_eq!(run("SQL{INSERT INTO T VALUES (:F2)} DISPLAY SQLCODE."), ("-0000019701\n".into(), Ok(0)));
    // PICXBINDING=DEFAULT with SQL Server depends on the locale (ski1742952487030), at the default
    // and with PICXBINDING=DEFAULT written; another value, or no PIC X host variable, is not refused.
    let sqlserver = "[database]\nkind = \"sqlserver\"";
    let (_, result) = odbc_outcome(sqlserver, "SQL{INSERT INTO T VALUES (:NAME)}.", "DSN=NONE");
    assert!(result.as_ref().unwrap_err().contains("a PIC X host variable with PICXBINDING=DEFAULT and kind = \"sqlserver\", which passes it as fixed-length data in an SBCS locale"), "{result:?}");
    let (_, result) = with_sql_directive("SQL(PICXBINDING=DEFAULT)", sqlserver, "SQL{INSERT INTO T VALUES (:NAME)}.");
    assert!(result.as_ref().unwrap_err().contains("ski1742952487030"), "{result:?}");
    assert_eq!(with_sql_directive("SQL(PICXBINDING=TRIM)", sqlserver, "SQL{INSERT INTO T VALUES (:NAME)} DISPLAY SQLCODE."), ("-0000019701\n".into(), Ok(0)));
    assert_eq!(odbc_outcome(sqlserver, "SQL{INSERT INTO T VALUES (:N)} DISPLAY SQLCODE.", "DSN=NONE"), ("-0000019701\n".into(), Ok(0)));
    // A data source which is not there: the driver manager refuses it (IM002), or this was built
    // without ODBC.
    let (_, result) = run("SQL{CONNECT TO 'COBALTITE_NO_SUCH_DSN' USER 'A.B'}.");
    let e = result.unwrap_err();
    assert!(e.contains("this was built without ODBC (the cargo feature \"odbc\")") || e.contains("a CONNECT which the driver refused (with SQLSTATE IM002"), "{e}");
    // ALLOWNULLCHAR with PostgreSQL, which does not take NUL in CHAR (HRDBRHSQLO04).
    let (_, result) = with_sql_directive("SQL(ALLOWNULLCHAR)", toml, "SQL{DELETE FROM T}.");
    assert!(result.as_ref().unwrap_err().contains("not supported: ALLOWNULLCHAR with kind = \"postgresql\", as PostgreSQL does not take NUL in CHAR"), "{result:?}");
    // INIT=PROT connects at the start (ibk1742952485065), which is not done with the database yet.
    let (_, result) = with_sql_directive("SQL(INIT=PROT DB=D)", toml, "SQL{DELETE FROM T}.");
    assert!(result.as_ref().unwrap_err().contains("not supported with a database through ODBC yet: INIT=PROT or INIT=P"), "{result:?}");
    // Not done with the database yet, and refused before the driver (input.md, "What runs through
    // ODBC"): AT. PREPARE INTO, which needs a connection, is -19701 without one.
    let (_, result) = run("SQL{AT C2 DELETE FROM T}.");
    assert!(result.as_ref().unwrap_err().contains("not supported with a database through ODBC yet: AT: "), "{result:?}");
    assert_eq!(run("MOVE 1 TO SQLN. SQL{PREPARE S1 INTO SQLDA FROM 'SELECT A FROM T'} DISPLAY SQLCODE."), ("-0000019701\n".into(), Ok(0)));
    // A statement of neither OpenESQL nor Pro*COBOL.
    let (_, result, _) = outcome(toml, &source("SQL{COMMIT}."));
    assert!(result.as_ref().unwrap_err().contains("not supported: a database through ODBC is for OpenESQL: "), "{result:?}");
    // Pro*COBOL needs kind = "oracle"; OpenESQL with Oracle is not in scope.
    let (_, result, _) = outcome_for(toml, &source("SQL{COMMIT}."), true);
    assert!(result.as_ref().unwrap_err().contains("this statement is of Pro*COBOL, which needs kind = \"oracle\""), "{result:?}");
    let (_, result) = odbc_outcome("[database]\nkind = \"oracle\"\nconnect = \"//h:1521/X\"", "SQL{COMMIT}.", "DSN=NONE");
    assert!(result.as_ref().unwrap_err().contains("OpenESQL with kind = \"oracle\" of [database], as Oracle through ODBC is not in scope"), "{result:?}");
}

/// A statement of OpenESQL through ODBC without a connection is -19701, whether it is done through ODBC yet or
/// not (the exceptions are in `statements_which_need_no_connection_through_odbc_zao1742952516965`): the page
/// gives it for "attempting to execute an Embedded SQL statement before
/// a CONNECT has executed successfully" (SQLCODE Values, hqm1742952528237 of the messages of Visual COBOL
/// 12.0). So are CALL (iaq1742951816041) with host variables and with host tables, EXECSP and a cursor of
/// CALL, and EXECUTE, DESCRIBE and OPEN of a statement whose PREPARE got -19701 or which has none, although it
/// is not prepared; the program goes on, and WHENEVER SQLERROR sees it. DISCONNECT,
/// which "closes the connection(s) to a
/// database" (iij1742952484981), is -19702, "Attempt to close non-existent connection", as CONNECT RESET is.
#[test]
fn statements_without_a_connection_through_odbc_hqm1742952528237() {
    for kind in ["postgresql", "mysql", "db2"] {
        let toml = format!("[database]\nkind = \"{kind}\"");
        for (statement, code) in [
            ("SQL{CALL P(:NAMES)}", "-0000019701"),
            ("SQL{CALL P(:NUMS, :NAMES)}", "-0000019701"),
            ("MOVE 2 TO N. SQL{FOR :N CALL P(:NUMS)}", "-0000019701"),
            ("SQL{CALL P(:N)}", "-0000019701"),
            ("SQL{CALL P(:N OUT)}", "-0000019701"),
            ("SQL{CALL P}", "-0000019701"),
            ("SQL{:N = CALL P(:I)}", "-0000019701"),
            ("SQL{EXECSP P :N}", "-0000019701"),
            ("SQL{DECLARE C1 CURSOR FOR CALL P(:N)} SQL{OPEN C1}", "-0000019701"),
            ("SQL{DECLARE C1 CURSOR FOR SELECT A FROM T} SQL{OPEN C1}", "-0000019701"),
            ("SQL{DECLARE C1 CURSOR FOR SELECT A FROM T} SQL{FETCH C1 INTO :NAMES}", "-0000019701"),
            ("SQL{INSERT INTO T VALUES (:NUMS)}", "-0000019701"),
            ("SQL{EXECUTE IMMEDIATE 'CALL P()'}", "-0000019701"),
            ("SQL{PREPARE S1 FROM 'CALL P(?)'}", "-0000019701"),
            ("SQL{EXECUTE S1}", "-0000019701"),
            ("SQL{EXECUTE S1 USING :NUMS}", "-0000019701"),
            ("MOVE 1 TO SQLN. SQL{DESCRIBE S1 INTO :SQLDA}", "-0000019701"),
            ("MOVE 1 TO SQLN. SQL{DESCRIBE BIND VARIABLES FOR S1 INTO :SQLDA}", "-0000019701"),
            ("SQL{DECLARE C1 CURSOR FOR S1} SQL{OPEN C1}", "-0000019701"),
            ("SQL{DECLARE C1 CURSOR FOR S1} SQL{OPEN C1 USING :N}", "-0000019701"),
            ("SQL{COMMIT}", "-0000019701"),
            ("SQL{BEGIN TRAN}", "-0000019701"),
            ("SQL{SET AUTOCOMMIT ON}", "-0000019701"),
            ("SQL{SET SCROLLOPTION STATIC}", "-0000019701"),
            ("SQL{DISCONNECT}", "-0000019702"),
            ("SQL{DISCONNECT ALL}", "-0000019702"),
            ("SQL{DISCONNECT C1}", "-0000019702"),
        ] {
            let ran = odbc_outcome(&toml, &format!("{statement} DISPLAY SQLCODE."), "DSN=NONE");
            assert_eq!(ran, (format!("{code}\n"), Ok(0)), "{kind}: {statement}");
        }
    }
    let toml = "[database]\nkind = \"postgresql\"";
    let whenever = "SQL{WHENEVER SQLERROR GOTO FAILED} SQL{CALL P(:NAMES)} DISPLAY 'NOT HERE'. STOP RUN. FAILED. DISPLAY 'FAILED' SQLCODE.";
    assert_eq!(odbc_outcome(toml, whenever, "DSN=NONE"), ("FAILED-0000019701\n".into(), Ok(0)));
    // After a PREPARE which got -19701.
    let prepared = "MOVE 1 TO SQLN. SQL{DECLARE C1 CURSOR FOR S1} SQL{PREPARE S1 FROM 'SELECT A FROM T'} DISPLAY SQLCODE.
        MOVE 0 TO SQLCODE. SQL{EXECUTE S1} DISPLAY SQLCODE. MOVE 0 TO SQLCODE. SQL{DESCRIBE S1 INTO :SQLDA} DISPLAY SQLCODE.
        MOVE 0 TO SQLCODE. SQL{OPEN C1} DISPLAY SQLCODE.";
    assert_eq!(odbc_outcome(toml, prepared, "DSN=NONE"), ("-0000019701\n".repeat(4), Ok(0)));
    // SET of a host variable to an expression is for the database (Db2).
    let expressions = "SQL{SET :TS = CURRENT TIMESTAMP} DISPLAY SQLCODE. SQL{SET :NAME = :Q} DISPLAY SQLCODE.";
    assert_eq!(odbc_outcome("[database]\nkind = \"db2\"", expressions, "DSN=NONE"), ("-0000019701\n".repeat(2), Ok(0)));
    // The text of -19702 for DISCONNECT is the point USQ059, as for CONNECT RESET.
    let read = "SQL{DISCONNECT ALL} DISPLAY SQLCODE ' ' SQLERRMC(1:40).";
    let (out, result) = odbc_outcome(toml, read, "DSN=NONE");
    let failed = result.unwrap_err();
    assert!(out.is_empty() && failed.contains("not supported: SQLERRMC after SQLCODE -19702") && failed.ends_with(&unspecified_text("USQ059", None)), "{failed}");
    let accepted = with_unspecified("USQ059=unguaranteed", || odbc_outcome(toml, read, "DSN=NONE"));
    assert_eq!(accepted, ("-0000019702 Attempt to close non-existent connection\n".into(), Ok(0)));
}

/// Statements of OpenESQL for which -19701 without a connection would be wrong or a guess run without one, and need no
/// driver. SET OPTION, whose example sets LOGINTIME before CONNECT, with "=" or without, and a literal or a host variable
/// (zao1742952516965 of Visual COBOL 12.0), those of dates and times as with the answers of a description
/// (`set_option_of_dates_and_times_zao1742952516965`); SET of a host variable to CURRENT CONNECTION and CURRENT DATABASE, "set to
/// NONE" if there is no connection (dvh1742952516867); SET TRACELEVEL with each level of its page (dkf1742952517148),
/// whose traces are not written, as with the directive: 1 to 6, which ask for one, warn of it once in a run (in the messages of
/// `run` and of a compiled program: apps/cobaltite-cli/tests/compile/sql-tracelevel-mf.cbl). SQLCODE is 0 after them. What their pages do not have, or what is
/// not done, is refused before anything of the statement runs: another option, a value which is no number of seconds or no text,
/// a host variable which is not PIC X(n), an indicator, another level; GET HENV (tmr1742952515452) and BIND CONNECTION,
/// which shares a connection of JDBC (oyt1742952487615 of Enterprise Developer 12.0). With a connection: `options_and_information_through_odbc_zao1742952516965_dvh1742952516867`.
#[test]
fn statements_which_need_no_connection_through_odbc_zao1742952516965() {
    let toml = "[database]\nkind = \"postgresql\"";
    for statement in [
        "SET OPTION LOGINTIME 5", "SET OPTION LOGINTIME = 0", "SET OPTION QUERYTIME :N", "SET OPTION querytime=:N", "SET OPTION APPLICATION 'A'", "SET OPTION APPLICATION = :NAME",
        "SET OPTION HOST :NAME", "SET OPTION HOST \"H\"", "SET OPTION DATE EUR", "SET OPTION TIME=ISO", "SET OPTION DATEDELIM '/'", "SET OPTION TIMEDELIM ':'",
        "SET OPTION TSTAMPSEP 'T'", "SET OPTION DETECTDATE=CLIENT", "SET OPTION DETECTDATE OFF",
    ] {
        let run = odbc_outcome(toml, &format!("MOVE 7 TO N. SQL{{{statement}}} DISPLAY SQLCODE."), "DSN=NONE");
        assert_eq!(run, ("+0000000000\n".into(), Ok(0)), "{statement}");
    }
    for level in ["0", "1", "2", "3", "4", "5", "6", "OFF", "DEFAULT"] {
        let run = odbc_outcome(toml, &format!("SQL{{SET TRACELEVEL {level}}} DISPLAY SQLCODE."), "DSN=NONE");
        assert_eq!(run, ("+0000000000\n".into(), Ok(0)), "{level}");
        let warned = cobaltite_interp::description::sql::take_warnings();
        let traces = !["0", "OFF", "DEFAULT"].contains(&level);
        let expected: &[&str] = if traces { &["SET TRACELEVEL of OpenESQL writes no trace file: Cobaltite does not write its traces (dkf1742952517148 of Visual COBOL 12.0)"] } else { &[] };
        assert_eq!(warned, expected, "{level}");
    }
    // Once, however often a run asks for a trace.
    odbc_outcome(toml, "PERFORM 3 TIMES SQL{SET TRACELEVEL 2} END-PERFORM.", "DSN=NONE").1.unwrap();
    assert_eq!(cobaltite_interp::description::sql::take_warnings().len(), 1);
    for what in ["CONNECTION", "DATABASE"] {
        let run = odbc_outcome(toml, &format!("MOVE ALL '-' TO NAME. SQL{{SET :NAME = CURRENT {what}}} DISPLAY SQLCODE ' ' NAME '.'."), "DSN=NONE");
        assert_eq!(run, ("+0000000000 NONE .\n".into(), Ok(0)), "{what}");
    }
    let characters = |name: &str| format!("not supported: SET OPTION {name} with a value which is not a literal or a host variable with characters, as its page has it (zao1742952516965 of Visual COBOL 12.0)");
    let seconds = |name: &str| format!("not supported: SET OPTION {name} with a value which is not a number of seconds, as its page has it (zao1742952516965 of Visual COBOL 12.0)");
    let picx = "not supported: SET of other than one PIC X(n) host variable without an indicator, which its page has (dvh1742952516867 of Visual COBOL 12.0)".to_string();
    for (statement, expected) in [
        ("SET OPTION APPLICATION :N", characters("APPLICATION")),
        ("SET OPTION HOST 5", characters("HOST")),
        ("SET OPTION DATE EXTERNAL", "not supported: SET OPTION DATE EXTERNAL, the format of NLS_DATE_FORMAT and NLS_TIMESTAMP_FORMAT of Oracle (DATE, gxg1742952483267 of Visual COBOL 12.0), which is no database of OpenESQL here".to_string()),
        ("SET OPTION LOGINTIME 'X'", seconds("LOGINTIME")),
        ("SET OPTION QUERYTIME :N", seconds("QUERYTIME")),
        ("SET OPTION QUERYTIME 1.5", seconds("QUERYTIME")),
        ("SET :N = CURRENT CONNECTION", picx.clone()),
        ("SET :NAME :I = CURRENT DATABASE", picx),
        ("SET TRACELEVEL 7", "not supported: SET TRACELEVEL with a level which is not 0 to 6, OFF or DEFAULT, those of its page (dkf1742952517148 of Visual COBOL 12.0)".to_string()),
        ("GET HENV INTO :N", "not supported: GET HENV, which gives the handle of the ODBC environment in a PIC X(4) COMP-5 for calls of ODBC which the program makes itself, which are not executed (tmr1742952515452 of Visual COBOL 12.0)".to_string()),
        ("BIND CONNECTION TO :N", "not supported: BIND CONNECTION, which \"Enables a JDBC connection object to be shared with OpenESQL\", of which there are none through ODBC (oyt1742952487615 of Enterprise Developer 12.0)".to_string()),
    ] {
        let (out, result) = odbc_outcome(toml, &format!("DISPLAY 'BEFORE'. MOVE -1 TO N. SQL{{{statement}}} DISPLAY SQLCODE."), "DSN=NONE");
        assert_eq!((out.as_str(), result), ("BEFORE\n", Err(format!("{expected}: {statement}"))), "{statement}");
    }
}

/// SET of a host variable to OPTION is the point USQ091, refused at every level before the host variable gets anything:
/// the page draws OPTION with an option and a value, and does not say what the host variable gets, nor whether the option
/// is set (SET host_variable, dvh1742952516867 of Visual COBOL 12.0). With "=" before OPTION or without it, as the
/// example of the page has it.
#[test]
fn set_host_variable_to_option_through_odbc_dvh1742952516867() {
    let toml = "[database]\nkind = \"postgresql\"";
    for statement in ["SET :NAME = OPTION DATE EUR", "SET :NAME OPTION DATE EUR", "SET :NAME OPTION DATE=EUR"] {
        for level in [None, Some("USQ091=measured"), Some("USQ091=unguaranteed")] {
            let run = || odbc_outcome(toml, &format!("DISPLAY 'BEFORE'. SQL{{{statement}}} DISPLAY 'NOT HERE'."), "DSN=NONE");
            let (out, result) = match level {
                Some(l) => with_unspecified(l, run),
                None => run(),
            };
            assert_eq!(out, "BEFORE\n", "{statement}");
            let failed = result.unwrap_err();
            assert!(
                failed.starts_with("not supported: SET of a host variable to OPTION, as the page draws it with a value of the option and does not say what the host variable gets") && failed.ends_with(&unspecified_text("USQ091", level)),
                "{statement}: {failed}"
            );
        }
    }
}

/// GET DIAGNOSTICS without a connection (ykl1742952515265 of Visual COBOL 12.0), which needs no driver: of a statement which
/// ended well "only one record is generated", with SQLCODE 0 and SQLSTATE 00000, also when it is asked again, as GET
/// DIAGNOSTICS has no diagnostics itself. Where the page does not say what it gives is the point USQ092, refused at every
/// level before a host variable gets anything: no statement before it, ROW_COUNT of a statement other than INSERT, UPDATE,
/// DELETE and FETCH or of one which failed, a record which there is not, the records of an error of OpenESQL itself, also with
/// ERRORMAP. The message of one which ended well, which the example of the page displays, is the point USQ094: refused by
/// default and at `measured`, spaces with a warning at `unguaranteed`, where the loop of the example runs. With a connection: `get_diagnostics_through_odbc_ykl1742952515265`.
#[test]
fn get_diagnostics_without_a_connection_through_odbc_ykl1742952515265() {
    let toml = "[database]\nkind = \"postgresql\"";
    let procedure = "SQL{SET TRACELEVEL OFF}
        SQL{GET DIAGNOSTICS :N = NUMBER} DISPLAY N.
        MOVE 1 TO I.
        SQL{GET CURRENT DIAGNOSTICS CONDITION :I :N = RETURNED_SQLCODE, :NAME = RETURNED_SQLSTATE} DISPLAY N ' ' NAME.
        MOVE 9 TO N. SQL{GET DIAGNOSTICS CONDITION 1 :N = DB2_RETURNED_SQLCODE} DISPLAY N ' ' SQLCODE.";
    assert_eq!(odbc_outcome(toml, procedure, "DSN=NONE"), ("+0001\n+0000 00000\n+0000 +0000000000\n".into(), Ok(0)));
    let first = "SQL{SET TRACELEVEL OFF}";
    let missing = "SQL{DELETE FROM T}";
    for (before, statement, what) in [
        ("", "GET DIAGNOSTICS :N = NUMBER", "a statement of OpenESQL before it, when there is none"),
        (first, "GET DIAGNOSTICS :N = ROW_COUNT", "ROW_COUNT after a statement other than INSERT, UPDATE, DELETE and FETCH"),
        (missing, "GET DIAGNOSTICS :N = ROW_COUNT", "ROW_COUNT after a statement which ended with an error"),
        (missing, "GET DIAGNOSTICS :N = NUMBER", "the records of a statement whose SQLCODE is not 0 and not that of a record of the driver"),
        (missing, "GET DIAGNOSTICS CONDITION 1 :N = RETURNED_SQLCODE", "the records of a statement whose SQLCODE is not 0 and not that of a record of the driver"),
        (first, "GET DIAGNOSTICS CONDITION 2 :N = RETURNED_SQLCODE", "CONDITION 2 with 1 diagnostic records"),
        (first, "GET DIAGNOSTICS CONDITION 0 :N = RETURNED_SQLCODE", "CONDITION 0 with 1 diagnostic records"),
    ] {
        for level in [None, Some("USQ092=measured"), Some("USQ092=unguaranteed")] {
            let run = || odbc_outcome(toml, &format!("{before} DISPLAY 'BEFORE'. SQL{{{statement}}} DISPLAY 'NOT HERE'."), "DSN=NONE");
            let (out, result) = match level {
                Some(l) => with_unspecified(l, run),
                None => run(),
            };
            let expected = format!("not supported: GET DIAGNOSTICS for {what}, as its page does not say what it gives then (ykl1742952515265 of Visual COBOL 12.0): {statement}{}", unspecified_text("USQ092", level));
            assert_eq!((out.as_str(), result), ("BEFORE\n", Err(expected)), "{statement}");
        }
    }
    // USQ094, with the loop of the example of the page.
    let example = format!("MOVE ALL '-' TO Q. {first} DISPLAY 'BEFORE'. SQL{{GET DIAGNOSTICS :V-L = NUMBER}}
        PERFORM VARYING I FROM 1 BY 1 UNTIL I > V-L
            SQL{{GET DIAGNOSTICS CONDITION :I :NAME = RETURNED_SQLSTATE, :N = DB2_RETURNED_SQLCODE, :Q = MESSAGE_TEXT}}
            DISPLAY N ' ' NAME ' ' Q(1:10) '.'
        END-PERFORM.");
    let statement = "GET DIAGNOSTICS CONDITION :I :NAME = RETURNED_SQLSTATE, :N = DB2_RETURNED_SQLCODE, :Q = MESSAGE_TEXT";
    cobaltite_rules::unspecified::take_reached();
    for level in [None, Some("USQ094=measured")] {
        let run = || odbc_outcome(toml, &example, "DSN=NONE");
        let (out, result) = match level {
            Some(l) => with_unspecified(l, run),
            None => run(),
        };
        assert_eq!(out, "BEFORE\n");
        let failed = result.unwrap_err();
        assert!(failed.starts_with("not supported: GET DIAGNOSTICS for MESSAGE_TEXT of a statement which ended well, as its page does not say which message its record has (ykl1742952515265 of Visual COBOL 12.0): GET DIAGNOSTICS CONDITION :I"), "{statement}: {failed}");
        assert!(failed.ends_with(&unspecified_text("USQ094", level)), "{failed}");
    }
    let ran = with_unspecified("USQ094=unguaranteed", || odbc_outcome(toml, &example, "DSN=NONE"));
    assert_eq!(ran, ("BEFORE\n+0000 00000           .\n".into(), Ok(0)));
    let noticed: Vec<String> = cobaltite_interp::reached().reached.iter().map(|r| r.notice.code.clone()).collect();
    assert_eq!(noticed, ["USQ094"]);
    // USQ101: the record of a statement which ended well has no row and no column.
    for item in ["ROW_NUMBER", "DB2_ROW_NUMBER", "COLUMN_NUMBER"] {
        let statement = format!("GET DIAGNOSTICS CONDITION 1 :N = {item}");
        let procedure = format!("{first} DISPLAY 'BEFORE'. SQL{{{statement}}} DISPLAY N.");
        for level in [None, Some("USQ101=measured")] {
            let run = || odbc_outcome(toml, &procedure, "DSN=NONE");
            let (out, result) = match level {
                Some(l) => with_unspecified(l, run),
                None => run(),
            };
            let expected = format!(
                "not supported: GET DIAGNOSTICS for {item} of a record for which there is no such number, as its page does not say what it gives then (ykl1742952515265 of Visual COBOL 12.0): {statement}{}",
                unspecified_text("USQ101", level)
            );
            assert_eq!((out.as_str(), result), ("BEFORE\n", Err(expected)), "{item}");
        }
        let ran = with_unspecified("USQ101=unguaranteed", || odbc_outcome(toml, &procedure, "DSN=NONE"));
        assert_eq!(ran, ("BEFORE\n-0001\n".into(), Ok(0)), "{item}");
        let noticed: Vec<String> = cobaltite_interp::reached().reached.iter().map(|r| r.notice.code.clone()).collect();
        assert_eq!(noticed, ["USQ101"], "{item}");
    }
    // ERRORMAP maps the records of the driver (`get_diagnostics_through_odbc_ykl1742952515265`), not an error of OpenESQL itself.
    let mapped = format!("{toml}\n[error-maps]\nPgMap = [\"1, 21000, ,-811, 21000\"]");
    let (out, result) = with_sql_directive("SQL(ERRORMAP=PgMap)", &mapped, &format!("{missing} DISPLAY 'BEFORE'. SQL{{GET DIAGNOSTICS :N = NUMBER}} DISPLAY 'NOT HERE'."));
    assert_eq!(out, "BEFORE\n");
    let failed = result.unwrap_err();
    assert!(failed.starts_with("not supported: GET DIAGNOSTICS for the records of a statement whose SQLCODE is not 0 and not that of a record of the driver") && failed.ends_with(&unspecified_text("USQ092", None)), "{failed}");
    // What its page does not have, and what is not done yet.
    let page = "ykl1742952515265 of Visual COBOL 12.0";
    let yet = "not supported with a database through ODBC yet: ";
    for (statement, expected) in [
        ("GET DIAGNOSTICS CONDITION 1 :N = NUMBER", format!("not supported: NUMBER of GET DIAGNOSTICS, which its page does not have there ({page})")),
        ("GET DIAGNOSTICS :N = RETURNED_SQLCODE", format!("not supported: RETURNED_SQLCODE of GET DIAGNOSTICS, which its page does not have there ({page})")),
        ("GET DIAGNOSTICS CONDITION :Q :N = RETURNED_SQLCODE", format!("not supported: GET DIAGNOSTICS CONDITION with what is not the number of a diagnostic record ({page})")),
        ("GET DIAGNOSTICS :NAME = NUMBER", format!("not supported: NUMBER of GET DIAGNOSTICS into NAME, which is not a numeric host variable without an indicator, as its page has it ({page})")),
        ("GET DIAGNOSTICS CONDITION 1 :N = RETURNED_SQLSTATE", format!("not supported: RETURNED_SQLSTATE of GET DIAGNOSTICS into N, which is not a PIC X(n) host variable without an indicator, as its page has it ({page})")),
        ("GET DIAGNOSTICS", format!("not supported: GET DIAGNOSTICS without a host variable for each of its items, which its page has ({page})")),
        ("GET DIAGNOSTICS :UP = NUMBER", "not supported: the unsigned packed decimal host variable UP, as \"OpenESQL doesn't support using unsigned packed decimal host variables\" (uie1742952528511 of Visual COBOL 12.0)".to_string()),
        ("AT C2 GET DIAGNOSTICS :N = NUMBER", format!("{yet}AT")),
    ] {
        let (out, result) = odbc_outcome(toml, &format!("MOVE 'X' TO Q. {first} DISPLAY 'BEFORE'. SQL{{{statement}}} DISPLAY 'NOT HERE'."), "DSN=NONE");
        assert_eq!(out, "BEFORE\n", "{statement}");
        let failed = result.unwrap_err();
        assert!(failed.starts_with(&expected), "{statement}: {failed}");
    }
    let (_, result) = with_sql_directive("SQL(INIT=PROT DB=D)", toml, "SQL{GET DIAGNOSTICS :N = NUMBER}.");
    assert!(result.as_ref().unwrap_err().contains(&format!("{yet}INIT=PROT or INIT=P")), "{result:?}");
}

/// SET OPTION and SET of a host variable with a connection. LOGINTIME before CONNECT is taken by the driver, and QUERYTIME 1
/// ends a statement which runs longer with an error of the driver, -10000 (SET OPTION, zao1742952516965 of Visual COBOL 12.0;
/// SQLSTATE Values, fne1742952527671), QUERYTIME 0 waits for it, and its row is discarded with +1 (ezh1742952515167). CURRENT
/// CONNECTION is the name "as specified in the EXEC SQL CONNECT statement", which SET CONNECTION takes, and DEFAULT for a
/// connection without one (bcj1764777205979); CURRENT DATABASE is POSTGRESQL; a value longer than its host variable is cut
/// with SQLWARN1 (iaf1742952518103); after CONNECT RESET ALL both are NONE (SET host_variable, dvh1742952516867). After
/// RESET of the current one while another is open no page says which is current, so it is refused as other statements are.
#[test]
fn options_and_information_through_odbc_zao1742952516965_dvh1742952516867() {
    let Some(c) = odbc_connection("options_and_information_through_odbc_zao1742952516965_dvh1742952516867") else { return };
    let toml = format!("[database]\nkind = \"postgresql\"\nconnect = \"{c}\"");
    let procedure = "SQL{SET OPTION LOGINTIME 5} SQL{CONNECT USING :CS AS Conn1} DISPLAY SQLCODE.
        SQL{SET :V-T = CURRENT CONNECTION} DISPLAY SQLCODE ' ' V-T(1:7) '.'.
        SQL{CONNECT 'cobaltite' IDENTIFIED BY 'cobaltite'}
        SQL{SET :Q = CURRENT CONNECTION} DISPLAY Q(1:8) '.'.
        SQL{SET CONNECTION :V-T} DISPLAY SQLCODE.
        SQL{SET :Q = CURRENT CONNECTION} DISPLAY Q(1:8) '.'.
        SQL{SET :Q = CURRENT DATABASE} DISPLAY SQLCODE ' ' Q(1:11) '.'.
        SQL{SET :NAME = CURRENT DATABASE} DISPLAY SQLCODE ' ' SQLWARN1 ' ' NAME.
        SQL{SET OPTION QUERYTIME 1} DISPLAY SQLCODE.
        SQL{EXECUTE IMMEDIATE 'SELECT pg_sleep(4)'} DISPLAY SQLCODE.
        SQL{ROLLBACK} DISPLAY SQLCODE.
        SQL{SELECT 5 INTO :N} DISPLAY SQLCODE ' ' N.
        SQL{SET OPTION QUERYTIME 0}
        SQL{EXECUTE IMMEDIATE 'SELECT pg_sleep(2)'} DISPLAY SQLCODE.
        SQL{ROLLBACK} SQL{CONNECT RESET ALL} DISPLAY SQLCODE.
        SQL{SET :Q = CURRENT CONNECTION} DISPLAY Q(1:5) '.'.
        SQL{SET :Q = CURRENT DATABASE} DISPLAY Q(1:5) '.'.";
    let expected = "+0000000000\n+0000000000 Conn1  .\nDEFAULT .\n+0000000000\nConn1   .\n+0000000000 POSTGRESQL .\n+0000000001 W POSTG\n+0000000000\n-0000010000\n\
        +0000000000\n+0000000000 +0005\n+0000000001\n+0000000000\nNONE .\nNONE .\n";
    assert_eq!(odbc_outcome(&toml, procedure, &c), (expected.into(), Ok(0)));
    let two = "SQL{CONNECT USING :CS AS Conn1} SQL{CONNECT 'cobaltite' IDENTIFIED BY 'cobaltite'} SQL{CONNECT RESET} DISPLAY SQLCODE.";
    let (out, result) = odbc_outcome(&toml, &format!("{two} SQL{{SET :Q = CURRENT CONNECTION}} DISPLAY 'NOT HERE'."), &c);
    assert_eq!(out, "+0000000000\n");
    assert!(result.as_ref().unwrap_err().contains("not supported: a statement after CONNECT RESET of the current connection while others are open"), "{result:?}");
}

/// GET DIAGNOSTICS with a connection (ykl1742952515265 of Visual COBOL 12.0): ROW_COUNT is the rows which INSERT, UPDATE or
/// DELETE changed, with host variables or by EXECUTE IMMEDIATE, and those which FETCH returned, not of a statement whose result set was discarded (USQ092); it "has no effect on the
/// SQLCA", so SQLCODE is still +100 after it. After an error of the driver the records are the driver's, the first of them that
/// of the SQLCA. The records of a statement which cut a value, with a record for each column which was, are the point
/// USQ092; so is, at the default and at `unguaranteed`, WHENEVER after GET DIAGNOSTICS where it would act on the SQLCODE of
/// the statement before (WHENEVER, HRDBRHESQL12 of 11.0), which with CONTINUE, or for another condition than the one which that
/// statement met, is not asked. ERRORMAP "also applies to GET DIAGNOSTICS statements, using the data in RETURNED_SQLCODE,
/// RETURNED_SQLSTATE, and MESSAGE_TEXT", and ~ makes the host variable of MESSAGE_TEXT spaces (rzl1742952189757).
#[test]
fn get_diagnostics_through_odbc_ykl1742952515265() {
    let Some(c) = odbc_connection("get_diagnostics_through_odbc_ykl1742952515265") else { return };
    let toml = format!("[database]\nkind = \"postgresql\"\nconnect = \"{c}\"");
    let table = "SQL{CONNECT 'cobaltite' IDENTIFIED BY 'cobaltite'}
        SQL{CREATE TEMPORARY TABLE CBL_ODBC_GD (K INTEGER, NAME VARCHAR(9))}
        SQL{INSERT INTO CBL_ODBC_GD VALUES (1, 'A'), (2, 'B')}";
    let rows = format!(
        "{table} SQL{{GET DIAGNOSTICS :N = ROW_COUNT, :I = NUMBER}} DISPLAY N ' ' I.
        SQL{{EXECUTE IMMEDIATE 'UPDATE CBL_ODBC_GD SET NAME = ''C'''}} SQL{{GET DIAGNOSTICS :N = ROW_COUNT}} DISPLAY N.
        SQL{{DELETE FROM CBL_ODBC_GD WHERE K = 9}} SQL{{GET DIAGNOSTICS :N = ROW_COUNT}} DISPLAY N ' ' SQLCODE.
        SQL{{DECLARE C1 CURSOR FOR SELECT K FROM CBL_ODBC_GD WHERE K = 1}} SQL{{OPEN C1}}
        SQL{{FETCH C1 INTO :I}} SQL{{GET DIAGNOSTICS :N = ROW_COUNT}} DISPLAY N ' ' SQLCODE.
        SQL{{FETCH C1 INTO :I}} SQL{{GET DIAGNOSTICS :N = ROW_COUNT}} DISPLAY N ' ' SQLCODE.
        SQL{{CLOSE C1}} SQL{{ROLLBACK}}."
    );
    assert_eq!(odbc_outcome(&toml, &rows, &c), ("+0002 +0001\n+0002\n+0000 +0000000100\n+0001 +0000000000\n+0000 +0000000100\n".into(), Ok(0)));
    let error = "SQL{CONNECT 'cobaltite' IDENTIFIED BY 'cobaltite'} SQL{DELETE FROM CBL_ODBC_NO_TABLE} DISPLAY SQLCODE.
        SQL{GET DIAGNOSTICS :I = NUMBER} IF I > 0 DISPLAY 'RECORDS' END-IF.
        SQL{GET DIAGNOSTICS CONDITION 1 :SV-DATA = RETURNED_SQLCODE, :NAME = RETURNED_SQLSTATE, :Q = MESSAGE_TEXT}
        IF SV-DATA = -10000 AND NAME = SQLSTATE AND Q(1:20) = SQLERRMC(1:20) AND Q NOT = SPACES DISPLAY 'AS THE SQLCA' END-IF.
        DISPLAY SQLCODE. SQL{ROLLBACK}.";
    assert_eq!(odbc_outcome(&toml, error, &c), ("-0000010000\nRECORDS\nAS THE SQLCA\n-0000010000\n".into(), Ok(0)));
    let cut = "SQL{CONNECT 'cobaltite' IDENTIFIED BY 'cobaltite'} SQL{SELECT 'ABCDEFGH' INTO :NAME} DISPLAY SQLCODE ' ' NAME. SQL{GET DIAGNOSTICS :N = NUMBER} DISPLAY 'NOT HERE'.";
    let continued = |then: &str| {
        format!(
            "SQL{{WHENEVER NOT FOUND CONTINUE}} {table} SQL{{WHENEVER NOT FOUND PERFORM ENDED}} SQL{{DELETE FROM CBL_ODBC_GD WHERE K = 9}}
            {then} SQL{{GET DIAGNOSTICS :N = ROW_COUNT}} DISPLAY N. SQL{{WHENEVER NOT FOUND CONTINUE}} SQL{{ROLLBACK}} STOP RUN. ENDED. DISPLAY 'ENDED'."
        )
    };
    assert_eq!(odbc_outcome(&toml, &continued("SQL{WHENEVER NOT FOUND CONTINUE}"), &c), ("ENDED\n+0000\n".into(), Ok(0)));
    // The error is not NOT FOUND, whatever WHENEVER does after GET DIAGNOSTICS.
    let other = "SQL{CONNECT 'cobaltite' IDENTIFIED BY 'cobaltite'} SQL{WHENEVER NOT FOUND PERFORM ENDED} SQL{DELETE FROM CBL_ODBC_NO_TABLE}
        SQL{GET DIAGNOSTICS :N = NUMBER} DISPLAY SQLCODE. SQL{WHENEVER NOT FOUND CONTINUE} SQL{ROLLBACK} STOP RUN. ENDED. DISPLAY 'ENDED'.";
    assert_eq!(odbc_outcome(&toml, other, &c), ("-0000010000\n".into(), Ok(0)));
    for (message, shown) in [("No table", "No table "), ("~", "         "), ("", "ERROR")] {
        let message = if message.is_empty() { String::new() } else { format!(", {message}") };
        let mapped = format!("{toml}\n[error-maps]\nPgMap = [\"0, 42P01, , -204, 42704{message}\"]");
        let procedure = "SQL{CONNECT 'cobaltite' IDENTIFIED BY 'cobaltite'} MOVE ALL '-' TO Q. SQL{DELETE FROM CBL_ODBC_NO_TABLE} DISPLAY SQLCODE.
            SQL{GET DIAGNOSTICS CONDITION 1 :N = RETURNED_SQLCODE, :NAME = RETURNED_SQLSTATE, :Q = MESSAGE_TEXT} DISPLAY N ' ' NAME. DISPLAY Q(1:70). SQL{ROLLBACK}.";
        let (out, result) = with_sql_directive("SQL(ERRORMAP=PgMap)", &mapped, procedure);
        assert_eq!(result, Ok(0), "{message}");
        let lines: Vec<&str> = out.lines().collect();
        assert_eq!(lines[..2], ["-0000000204", "-0204 42704"], "{message}");
        // A map without a message keeps that of the driver.
        assert!(lines[2].contains(shown) && (message.is_empty() || lines[2].trim_end() == shown.trim_end()), "{message}: {out}");
    }
    for level in [None, Some("USQ092=unguaranteed")] {
        let at_level = |procedure: &str| {
            let run = || odbc_outcome(&toml, procedure, &c);
            match level {
                Some(l) => with_unspecified(l, run),
                None => run(),
            }
        };
        let (out, result) = at_level(cut);
        assert_eq!(out, "+0000000001 ABCDE\n");
        let failed = result.unwrap_err();
        assert!(failed.starts_with("not supported: GET DIAGNOSTICS for the records of a statement whose SQLCODE is not 0 and not that of a record of the driver") && failed.ends_with(&unspecified_text("USQ092", level)), "{failed}");
        let discarded = format!("{table} SQL{{EXECUTE IMMEDIATE 'UPDATE CBL_ODBC_GD SET K = 3 RETURNING K'}} DISPLAY SQLCODE. SQL{{GET DIAGNOSTICS :N = ROW_COUNT}} DISPLAY 'NOT HERE'.");
        let (out, result) = at_level(&discarded);
        assert_eq!(out, "+0000000001\n");
        let failed = result.unwrap_err();
        assert!(
            failed.starts_with("not supported: GET DIAGNOSTICS for ROW_COUNT after a dynamic statement which changes rows and whose result set was discarded") && failed.ends_with(&unspecified_text("USQ092", level)),
            "{failed}"
        );
        let (out, result) = at_level(&continued(""));
        assert_eq!(out, "ENDED\n");
        let failed = result.unwrap_err();
        assert!(
            failed.contains("WHENEVER looks at how the last SQL statement ended, which is not known, as it is after GET DIAGNOSTICS, which leaves the SQLCODE of the statement before it")
                && failed.ends_with(&unspecified_text("USQ092", level)),
            "{failed}"
        );
    }
}

/// CONNECT through ODBC in its forms, with names, RESET and the errors of OpenESQL itself (CONNECT,
/// bcj1764777205979 of Visual COBOL 12.0; SQLCODE Values, hqm1742952528237): form 2 at the default
/// data source of connect, a second connection DEFAULT is -19707, form 6 with a name, RESET of the
/// current one and of DEFAULT, then a statement "after all connections have been disconnected" is
/// -19701 and RESET without one is -19702. After RESET of the current one while DEFAULT is still
/// open no page says which is current: a statement, and RESET of the current one, are refused. The
/// cursors of a connection which RESET closed are closed, and FETCH of one is refused as after
/// COMMIT.
#[test]
fn connect_through_odbc_bcj1764777205979() {
    let Some(c) = odbc_connection("connect_through_odbc_bcj1764777205979") else { return };
    let toml = format!("[database]\nkind = \"postgresql\"\nconnect = \"{c}\"");
    let procedure = "SQL{CONNECT 'cobaltite' IDENTIFIED BY 'cobaltite'} DISPLAY SQLCODE.
        SQL{CONNECT 'cobaltite' IDENTIFIED BY 'cobaltite'} DISPLAY SQLCODE.
        SQL{CONNECT USING :CS AS C2} DISPLAY SQLCODE.
        SQL{CONNECT RESET} DISPLAY SQLCODE.
        SQL{CONNECT RESET DEFAULT} DISPLAY SQLCODE.
        SQL{DELETE FROM T} DISPLAY SQLCODE.
        SQL{CONNECT RESET} DISPLAY SQLCODE.
        SQL{CONNECT DSN :CS RETURNING :OUT} DISPLAY SQLCODE.
        IF OUT(1:7) = 'DRIVER=' DISPLAY 'RETURNED' END-IF.
        SQL{CONNECT RESET ALL} DISPLAY SQLCODE.";
    let expected = "+0000000000\n-0000019707\n+0000000000\n+0000000000\n+0000000000\n-0000019701\n-0000019702\n+0000000000\nRETURNED\n+0000000000\n";
    assert_eq!(odbc_outcome(&toml, procedure, &c), (expected.into(), Ok(0)));
    let two = "SQL{CONNECT 'cobaltite' IDENTIFIED BY 'cobaltite'} SQL{CONNECT USING :CS AS C2} SQL{CONNECT RESET} DISPLAY SQLCODE.";
    for then in ["SQL{DELETE FROM T}.", "SQL{CONNECT RESET}."] {
        let (out, result) = odbc_outcome(&toml, &format!("{two} {then}"), &c);
        assert_eq!(out, "+0000000000\n");
        let e = result.unwrap_err();
        assert!(e.contains("not supported: a statement after CONNECT RESET of the current connection while others are open") && e.contains("hqm1742952528237"), "{then}: {e}");
    }
    let procedure = "SQL{CONNECT 'cobaltite' IDENTIFIED BY 'cobaltite'}
        SQL{DECLARE C5 CURSOR FOR SELECT 1} SQL{OPEN C5} DISPLAY SQLCODE.
        SQL{CONNECT USING :CS AS C2} SQL{CONNECT RESET DEFAULT} DISPLAY SQLCODE.
        SQL{FETCH C5 INTO :N}.";
    let (out, result) = odbc_outcome(&toml, procedure, &c);
    assert_eq!(out, "+0000000000\n+0000000000\n");
    assert!(result.as_ref().unwrap_err().contains("not supported: FETCH of the cursor C5, which is not open, as the pages of OpenESQL do not give its SQLCODE"), "{result:?}");
}

/// SQLCODE and SQLSTATE of the diagnostics of the driver: the SQLSTATE which it gives, with -10000
/// for an error (SQLSTATE Values, fne1742952527671; SQLCODE Values, hqm1742952528237), the message
/// in SQLERRMC; SQLERRD(3) has the rows which INSERT changed, and an UPDATE of no rows is 100 and
/// 02000, "No rows were processed" (hqm1742952528237).
#[test]
fn sqlcode_of_the_driver_through_odbc_fne1742952527671() {
    let Some(c) = odbc_connection("sqlcode_of_the_driver_through_odbc_fne1742952527671") else { return };
    let toml = format!("[database]\nkind = \"postgresql\"\nconnect = \"{c}\"");
    let procedure = "SQL{CONNECT 'cobaltite' IDENTIFIED BY 'cobaltite'}
        SQL{DROP TABLE IF EXISTS CBL_ODBC_A} DISPLAY SQLCODE.
        SQL{CREATE TABLE CBL_ODBC_A (K INTEGER PRIMARY KEY, NAME VARCHAR(5), PRICE NUMERIC(7,2))} DISPLAY SQLCODE.
        SQL{COMMIT} DISPLAY SQLCODE.
        MOVE 1 TO N. MOVE 'AB' TO NAME. MOVE 12.5 TO PRICE.
        SQL{INSERT INTO CBL_ODBC_A VALUES (:N, :NAME, :PRICE)} DISPLAY SQLCODE ' ' SQLSTATE ' ' SQLERRD(3).
        SQL{COMMIT}
        SQL{INSERT INTO CBL_ODBC_A VALUES (:N, :NAME, :PRICE)} DISPLAY SQLCODE ' ' SQLSTATE.
        IF SQLERRMC NOT = SPACES DISPLAY 'MESSAGE' END-IF.
        SQL{ROLLBACK}
        SQL{UPDATE CBL_ODBC_A SET NAME = 'X' WHERE K = 99} DISPLAY SQLCODE ' ' SQLSTATE ' ' SQLERRD(3).
        SQL{UPDATE CBL_ODBC_A SET NAME = 'X' WHERE K = 1} DISPLAY SQLCODE ' ' SQLSTATE ' ' SQLERRD(3).
        SQL{SELECT NAME INTO :NAME FROM CBL_ODBC_NO_SUCH_TABLE} DISPLAY SQLCODE ' ' SQLSTATE.
        SQL{ROLLBACK}
        SQL{SELECT NAME, PRICE INTO :NAME, :PRICE FROM CBL_ODBC_A WHERE K = 1} DISPLAY SQLCODE ' ' NAME ' ' PRICE.
        SQL{DROP TABLE CBL_ODBC_A} SQL{COMMIT} SQL{CONNECT RESET}.";
    let expected = "+0000000000\n+0000000000\n+0000000000\n+0000000000 00000 +0000000001\n-0000010000 23505\nMESSAGE\n\
        +0000000100 02000 +0000000000\n+0000000000 00000 +0000000001\n-0000010000 42P01\n+0000000000 AB    +00012.50\n";
    let (out, result) = odbc_outcome(&toml, procedure, &c);
    assert_eq!((out.as_str(), result), (expected, Ok(0)));
}

/// SELECT INTO and a cursor through ODBC: a SELECT INTO which finds two rows keeps the first, with
/// +1, 21000 and SQLWARN4 (SELECT INTO, HRDBRHSQLO0B of Visual COBOL 11.0), one which finds none
/// is 100; FETCH gives 100 after the last row (FETCH, HRDBRHESQL0I); a date goes into PIC X as
/// DATE has it (GUID-E8BBD698).
#[test]
fn select_into_and_cursors_through_odbc_hrdbrhsqlo0b() {
    let Some(c) = odbc_connection("select_into_and_cursors_through_odbc_hrdbrhsqlo0b") else { return };
    let toml = format!("[database]\nkind = \"postgresql\"\nconnect = \"{c}\"");
    let procedure = "SQL{CONNECT 'cobaltite' IDENTIFIED BY 'cobaltite'}
        SQL{DROP TABLE IF EXISTS CBL_ODBC_B}
        SQL{CREATE TABLE CBL_ODBC_B (K INTEGER, NAME CHAR(5), D DATE)}
        SQL{INSERT INTO CBL_ODBC_B VALUES (1, 'A1', DATE '2026-12-22'), (2, 'A2', NULL)}
        SQL{COMMIT}
        SQL{SELECT NAME INTO :NAME FROM CBL_ODBC_B WHERE K = 1} DISPLAY SQLCODE ' ' NAME.
        SQL{SELECT NAME INTO :NAME FROM CBL_ODBC_B ORDER BY K DESC} DISPLAY SQLCODE ' ' SQLSTATE ' ' SQLWARN0 SQLWARN4 ' ' NAME.
        SQL{SELECT NAME INTO :NAME FROM CBL_ODBC_B WHERE K = 9} DISPLAY SQLCODE ' ' SQLSTATE.
        SQL{SELECT D INTO :DT FROM CBL_ODBC_B WHERE K = 1} DISPLAY DT(1:10).
        SQL{DECLARE C1 CURSOR FOR SELECT K, NAME FROM CBL_ODBC_B WHERE K >= :I ORDER BY K}
        MOVE 1 TO I. SQL{OPEN C1} DISPLAY SQLCODE.
        PERFORM UNTIL SQLCODE NOT = 0 SQL{FETCH C1 INTO :N, :NAME} IF SQLCODE = 0 DISPLAY N ' ' NAME END-IF END-PERFORM.
        DISPLAY SQLCODE ' ' SQLSTATE.
        SQL{CLOSE C1}
        SQL{DROP TABLE CBL_ODBC_B} SQL{COMMIT} SQL{CONNECT RESET}.";
    let expected = "+0000000000 A1   \n+0000000001 21000 WW A2   \n+0000000100 02000\n2026-12-22\n+0000000000\n+0001 A1   \n+0002 A2   \n\
        +0000000100 02000\n";
    let (out, result) = odbc_outcome(&toml, procedure, &c);
    assert_eq!((out.as_str(), result), (expected, Ok(0)));
    // CLOSE of a cursor which is not open has no SQLCODE on the pages (hqm1742952528237).
    let procedure = "SQL{CONNECT 'cobaltite' IDENTIFIED BY 'cobaltite'}
        SQL{DECLARE C2 CURSOR FOR SELECT 1} SQL{CLOSE C2}.";
    let (_, result) = odbc_outcome(&toml, procedure, &c);
    assert!(result.as_ref().unwrap_err().contains("CLOSE of the cursor C2, which is not open"), "{result:?}");
}

/// What the driver gives goes into the host variables as the same values of the answers of a
/// description do, as the rest of the rules of OpenESQL apply to it (input.md, "What runs through
/// ODBC"): a text with its indicator, NULL with an indicator, and a timestamp into PIC X with the
/// digits of its fraction as the driver gives them (GUID-E8BBD698, GUID-297498B4; the table of
/// HRDBRHESQL13 of Visual COBOL 11.0, uie1742952528511 of 12.0). A text longer
/// than its PIC X host variable is cut, with +1 and 01004 (iaf1742952518103 of 12.0).
/// FETCH of a cursor which COMMIT closed, as CLOSE_ON_COMMIT does by default, has no SQLCODE on the
/// pages (hqm1742952528237) and is refused.
#[test]
fn nulls_and_timestamps_through_odbc_guid_e8bbd698_hrdbrhesql13() {
    let Some(c) = odbc_connection("nulls_and_timestamps_through_odbc_guid_e8bbd698_hrdbrhesql13") else { return };
    let toml = format!("[database]\nkind = \"postgresql\"\nconnect = \"{c}\"");
    let selects = "SQL{SELECT NAME INTO :NAME:I FROM CBL_ODBC_C WHERE K = 1} DISPLAY SQLCODE ' ' SQLSTATE ' ' NAME ' ' I.
        MOVE 'XXXXX' TO NAME. SQL{SELECT NAME INTO :NAME:I FROM CBL_ODBC_C WHERE K = 2} DISPLAY SQLCODE ' ' SQLSTATE ' ' NAME ' ' I.
        SQL{SELECT TS INTO :TS FROM CBL_ODBC_C WHERE K = 1} DISPLAY SQLCODE ' ' TS.";
    let procedure = format!(
        "SQL{{CONNECT 'cobaltite' IDENTIFIED BY 'cobaltite'}}
        SQL{{DROP TABLE IF EXISTS CBL_ODBC_C}}
        SQL{{CREATE TABLE CBL_ODBC_C (K INTEGER, NAME VARCHAR(10), TS TIMESTAMP(3))}}
        SQL{{INSERT INTO CBL_ODBC_C VALUES (1, 'ABC', TIMESTAMP '2026-12-25 10:11:12.125'), (2, NULL, NULL), (3, 'ABCDEFGH', NULL)}}
        SQL{{COMMIT}}
        {selects}
        SQL{{CONNECT RESET}}."
    );
    let (by_driver, result) = odbc_outcome(&toml, &procedure, &c);
    assert_eq!(result, Ok(0), "{by_driver}");
    let answers = [
        answer("SELECT NAME ... K = 1", "rows = [['ABC']]"),
        answer("SELECT NAME ... K = 2", "rows = [[{ null = true }]]"),
        answer("SELECT TS ...", "rows = [[{ timestamp = \"2026-12-25 10:11:12.125\" }]]"),
    ]
    .concat();
    let source = source(&format!("{selects}.")).replace(SQLCA, OPEN_ESQL_SQLCA);
    let (by_answers, result, _) = open_esql(|| outcome(&answers, &source));
    assert_eq!(result, Ok(0), "{by_answers}");
    assert_eq!(by_driver, by_answers);
    assert!(by_driver.lines().nth(2).is_some_and(|l| l.ends_with(" 2026-12-25 10:11:12.125       ")), "{by_driver}");
    let procedure = "SQL{CONNECT 'cobaltite' IDENTIFIED BY 'cobaltite'}
        SQL{SELECT NAME INTO :NAME FROM CBL_ODBC_C WHERE K = 3} DISPLAY SQLCODE ' ' SQLSTATE ' ' NAME.";
    assert_eq!(odbc_outcome(&toml, procedure, &c), ("+0000000001 01004 ABCDE\n".into(), Ok(0)));
    let procedure = "SQL{CONNECT 'cobaltite' IDENTIFIED BY 'cobaltite'}
        SQL{DECLARE C3 CURSOR FOR SELECT 1} SQL{OPEN C3} SQL{FETCH C3 INTO :N} DISPLAY SQLCODE ' ' N.
        SQL{COMMIT} SQL{FETCH C3 INTO :N}.";
    let (out, result) = odbc_outcome(&toml, procedure, &c);
    assert_eq!(out, "+0000000000 +0001\n");
    assert!(result.as_ref().unwrap_err().contains("not supported: FETCH of the cursor C3, which is not open, as the pages of OpenESQL do not give its SQLCODE"), "{result:?}");
    let procedure = "SQL{CONNECT 'cobaltite' IDENTIFIED BY 'cobaltite'} SQL{DROP TABLE CBL_ODBC_C} SQL{COMMIT} SQL{CONNECT RESET}.";
    assert_eq!(odbc_outcome(&toml, procedure, &c), (String::new(), Ok(0)));
}

/// OPEN of a cursor which is open with ANSI92ENTRY, of which the page does not tell (HRDBRHSQLO0A
/// of Visual COBOL 11.0), is refused before the database runs its query: the sequence which the
/// query takes a value of has given only one.
#[test]
fn open_again_with_ansi92entry_through_odbc_hrdbrhsqlo0a() {
    let Some(c) = odbc_connection("open_again_with_ansi92entry_through_odbc_hrdbrhsqlo0a") else { return };
    let toml = format!("[database]\nkind = \"postgresql\"\nconnect = \"{c}\"");
    let procedure = "SQL{CONNECT 'cobaltite' IDENTIFIED BY 'cobaltite'}
        SQL{DROP SEQUENCE IF EXISTS CBL_ODBC_S} SQL{CREATE SEQUENCE CBL_ODBC_S} SQL{COMMIT}
        SQL{DECLARE C6 CURSOR FOR SELECT NEXTVAL('cbl_odbc_s')} SQL{OPEN C6} DISPLAY SQLCODE.
        SQL{OPEN C6}.";
    let (out, result) = with_sql_directive("SQL(ANSI92ENTRY)", &toml, procedure);
    assert_eq!(out, "+0000000000\n");
    assert!(result.as_ref().unwrap_err().contains("the cursor C6 is open already, and what happens then is not supported"), "{result:?}");
    let procedure = "SQL{CONNECT 'cobaltite' IDENTIFIED BY 'cobaltite'}
        SQL{SELECT NEXTVAL('cbl_odbc_s') INTO :N} DISPLAY N.
        SQL{DROP SEQUENCE CBL_ODBC_S} SQL{COMMIT} SQL{CONNECT RESET}.";
    assert_eq!(odbc_outcome(&toml, procedure, &c), ("+0002\n".into(), Ok(0)));
}

/// PICXBINDING through ODBC (ski1742952487030 of Visual COBOL 12.0, GUID-B62C5427 of 11.0): a PIC X
/// host variable of only spaces inserts into a VARCHAR column one space with DEFAULT and TRIM, a
/// space-padded value with PAD, and an empty string, not NULL, with TRIMALL, "with all non-Oracle
/// DBMSs" (Comments of the page); 'AB' keeps its spaces only with PAD and FIXED ("Always preserves
/// trailing spaces"). The lengths are those which PostgreSQL gives.
#[test]
fn picxbinding_through_odbc_ski1742952487030() {
    let Some(c) = odbc_connection("picxbinding_through_odbc_ski1742952487030") else { return };
    let toml = format!("[database]\nkind = \"postgresql\"\nconnect = \"{c}\"");
    let procedure = "SQL{CONNECT 'cobaltite' IDENTIFIED BY 'cobaltite'}
        SQL{DROP TABLE IF EXISTS CBL_ODBC_D} SQL{CREATE TABLE CBL_ODBC_D (K INTEGER, V VARCHAR(10))}
        MOVE SPACES TO NAME. SQL{INSERT INTO CBL_ODBC_D VALUES (1, :NAME)}
        MOVE 'AB' TO NAME. SQL{INSERT INTO CBL_ODBC_D VALUES (2, :NAME)}
        SQL{SELECT LENGTH(V) INTO :N FROM CBL_ODBC_D WHERE K = 1} DISPLAY N.
        SQL{SELECT LENGTH(V) INTO :N FROM CBL_ODBC_D WHERE K = 2} DISPLAY N.
        SQL{SELECT COUNT(*) INTO :N FROM CBL_ODBC_D WHERE V IS NULL} DISPLAY N.
        SQL{ROLLBACK} SQL{CONNECT RESET}.";
    for (directive, expected) in [
        ("SQL(PICXBINDING=DEFAULT)", "+0001\n+0002\n+0000\n"),
        ("SQL(PICXBINDING=PAD)", "+0005\n+0005\n+0000\n"),
        ("SQL(PICXBINDING=FIXED)", "+0005\n+0005\n+0000\n"),
        ("SQL(PICXBINDING=TRIM)", "+0001\n+0002\n+0000\n"),
        ("SQL(PICXBINDING=VARIABLE)", "+0001\n+0002\n+0000\n"),
        ("SQL(PICXBINDING=TRIMALL)", "+0000\n+0002\n+0000\n"),
    ] {
        assert_eq!(with_sql_directive(directive, &toml, procedure), (expected.into(), Ok(0)), "{directive}");
    }
    assert_eq!(odbc_outcome(&toml, procedure, &c), ("+0001\n+0002\n+0000\n".into(), Ok(0)));
}

/// AUTOCOMMIT (HRDBRHSQLO06), TRANSACTION=AUTO (GUID-89019343) and ESQLVERSION=2.0 (HRDBRHSQLO0K of
/// Visual COBOL 11.0) commit each statement through ODBC (SQL_AUTOCOMMIT_ON): an INSERT without
/// COMMIT, in a run which ends with its connection open, is there for the next run, and the end of
/// the run is not the point USQ055.
#[test]
fn autocommit_through_odbc_hrdbrhsqlo06() {
    let Some(c) = odbc_connection("autocommit_through_odbc_hrdbrhsqlo06") else { return };
    let toml = format!("[database]\nkind = \"postgresql\"\nconnect = \"{c}\"");
    let setup = "SQL{CONNECT 'cobaltite' IDENTIFIED BY 'cobaltite'}
        SQL{DROP TABLE IF EXISTS CBL_ODBC_AC} SQL{CREATE TABLE CBL_ODBC_AC (K INTEGER)} SQL{COMMIT} SQL{CONNECT RESET}.";
    assert_eq!(odbc_outcome(&toml, setup, &c), (String::new(), Ok(0)));
    let insert = "SQL{CONNECT 'cobaltite' IDENTIFIED BY 'cobaltite'} SQL{INSERT INTO CBL_ODBC_AC VALUES (1)} DISPLAY SQLCODE.";
    for directive in ["SQL(AUTOCOMMIT)", "SQL(TRANSACTION=AUTO)", "SQL(ESQLVERSION=2.0)"] {
        assert_eq!(with_sql_directive(directive, &toml, insert), ("+0000000000\n".into(), Ok(0)), "{directive}");
    }
    let count = "SQL{CONNECT 'cobaltite' IDENTIFIED BY 'cobaltite'}
        SQL{SELECT COUNT(*) INTO :N FROM CBL_ODBC_AC} DISPLAY N.
        SQL{DROP TABLE CBL_ODBC_AC} SQL{COMMIT} SQL{CONNECT RESET}.";
    assert_eq!(odbc_outcome(&toml, count, &c), ("+0003\n".into(), Ok(0)));
}

/// USQ055: a run of OpenESQL through ODBC without AUTOCOMMIT which ends with changes that no COMMIT
/// or ROLLBACK ended. INIT=PROT rolls back only at an abnormal end (ibk1742952485065), and no page
/// says what a normal end does (Database Connections, nbj1742952474252). The changes are rolled
/// back at both levels; by default the run then ends with the error of the point, which names the
/// connection; at `unguaranteed` it ends normally with the warning of the point.
#[test]
fn a_run_which_ends_in_a_transaction_through_odbc_usq055() {
    let Some(c) = odbc_connection("a_run_which_ends_in_a_transaction_through_odbc_usq055") else { return };
    let toml = format!("[database]\nkind = \"postgresql\"\nconnect = \"{c}\"");
    let setup = "SQL{CONNECT 'cobaltite' IDENTIFIED BY 'cobaltite'}
        SQL{DROP TABLE IF EXISTS CBL_ODBC_E} SQL{CREATE TABLE CBL_ODBC_E (K INTEGER)} SQL{COMMIT} SQL{CONNECT RESET}.";
    assert_eq!(odbc_outcome(&toml, setup, &c), (String::new(), Ok(0)));
    let insert = "SQL{CONNECT USING :CS AS C2} SQL{INSERT INTO CBL_ODBC_E VALUES (1)} DISPLAY SQLCODE.";
    cobaltite_rules::unspecified::take_reached();
    let (out, result) = odbc_outcome(&toml, insert, &c);
    assert_eq!(out, "+0000000000\n");
    let failed = result.unwrap_err();
    assert!(failed.contains("not supported: the run ended with changes which no COMMIT or ROLLBACK ended, on the connection C2, which were rolled back"), "{failed}");
    assert!(failed.contains(&unspecified_text("USQ055", None)), "{failed}");
    let (out, result) = with_unspecified("USQ055=unguaranteed", || odbc_outcome(&toml, insert, &c));
    assert_eq!((out.as_str(), result), ("+0000000000\n", Ok(0)));
    let noticed: Vec<String> = cobaltite_rules::unspecified::take_reached().into_iter().map(|(n, _)| n.code).collect();
    assert_eq!(noticed, ["USQ055"]);
    // Committed, the run ends without the point.
    let committed = "SQL{CONNECT USING :CS AS C2} SQL{INSERT INTO CBL_ODBC_E VALUES (2)} SQL{COMMIT} DISPLAY SQLCODE.";
    assert_eq!(odbc_outcome(&toml, committed, &c), ("+0000000000\n".into(), Ok(0)));
    let count = "SQL{CONNECT 'cobaltite' IDENTIFIED BY 'cobaltite'}
        SQL{SELECT COUNT(*) INTO :N FROM CBL_ODBC_E WHERE K = 1} DISPLAY N.
        SQL{SELECT COUNT(*) INTO :N FROM CBL_ODBC_E WHERE K = 2} DISPLAY N.
        SQL{DROP TABLE CBL_ODBC_E} SQL{COMMIT} SQL{CONNECT RESET}.";
    assert_eq!(odbc_outcome(&toml, count, &c), ("+0000\n+0001\n".into(), Ok(0)));
}

/// What a run of OpenESQL through ODBC without AUTOCOMMIT changed is what the server says
/// (`Odbc::changes`; USQ055 at the end of the run, ibk1742952485065, nbj1742952474252): an UPDATE
/// and a DELETE of no row, which are 100 and 02000 (hqm1742952528237), a query and a cursor change
/// nothing for PostgreSQL, so the run ends without the point; a SELECT INTO of a function which
/// writes changes a row, so the run ends with the error of the point, and at `unguaranteed` with its
/// warning, and the row is rolled back at both levels. PostgreSQL gives the transaction its id for
/// SELECT ... FOR UPDATE too, which only locks, and cannot be asked which of the two it was, so the
/// message says that the statements "wrote or locked rows".
#[test]
fn what_a_run_changed_through_odbc_usq055() {
    let Some(c) = odbc_connection("what_a_run_changed_through_odbc_usq055") else { return };
    let toml = format!("[database]\nkind = \"postgresql\"\nconnect = \"{c}\"");
    let setup = "SQL{CONNECT 'cobaltite' IDENTIFIED BY 'cobaltite'}
        SQL{DROP FUNCTION IF EXISTS CBL_ODBC_W()} SQL{DROP TABLE IF EXISTS CBL_ODBC_G}
        SQL{CREATE TABLE CBL_ODBC_G (K INTEGER)} SQL{INSERT INTO CBL_ODBC_G VALUES (1)}
        SQL{CREATE FUNCTION CBL_ODBC_W() RETURNS INTEGER LANGUAGE SQL AS 'INSERT INTO CBL_ODBC_G VALUES (7) RETURNING 1'}
        SQL{COMMIT} SQL{CONNECT RESET}.";
    assert_eq!(odbc_outcome(&toml, setup, &c), (String::new(), Ok(0)));
    let nothing = "SQL{CONNECT 'cobaltite' IDENTIFIED BY 'cobaltite'}
        SQL{UPDATE CBL_ODBC_G SET K = 2 WHERE K = 99} DISPLAY SQLCODE ' ' SQLSTATE.
        SQL{DELETE FROM CBL_ODBC_G WHERE K = 99} DISPLAY SQLCODE ' ' SQLSTATE.
        SQL{SELECT COUNT(*) INTO :N FROM CBL_ODBC_G} DISPLAY N.
        SQL{DECLARE C11 CURSOR FOR SELECT K FROM CBL_ODBC_G WHERE K = 99} SQL{OPEN C11} SQL{FETCH C11 INTO :N} DISPLAY SQLCODE.";
    cobaltite_rules::unspecified::take_reached();
    assert_eq!(odbc_outcome(&toml, nothing, &c), ("+0000000100 02000\n+0000000100 02000\n+0001\n+0000000100\n".into(), Ok(0)));
    assert!(cobaltite_rules::unspecified::take_reached().is_empty());
    let written = "not supported: the run ended with statements which no COMMIT or ROLLBACK ended and which wrote or locked rows, on the connection DEFAULT, as PostgreSQL gives a transaction its id when it first writes or locks a row (SELECT ... FOR UPDATE), and cannot be asked which, which were rolled back";
    let writes = "SQL{CONNECT 'cobaltite' IDENTIFIED BY 'cobaltite'} SQL{SELECT CBL_ODBC_W() INTO :N} DISPLAY SQLCODE ' ' N.";
    let locks = "SQL{CONNECT 'cobaltite' IDENTIFIED BY 'cobaltite'} SQL{SELECT K INTO :N FROM CBL_ODBC_G FOR UPDATE} DISPLAY SQLCODE ' ' N.";
    for (procedure, shown) in [(writes, "+0000000000 +0001\n"), (locks, "+0000000000 +0001\n")] {
        let (out, result) = odbc_outcome(&toml, procedure, &c);
        assert_eq!(out, shown, "{procedure}");
        let failed = result.unwrap_err();
        assert!(failed.contains(written), "{failed}");
        assert!(failed.contains(&unspecified_text("USQ055", None)), "{failed}");
        let (out, result) = with_unspecified("USQ055=unguaranteed", || odbc_outcome(&toml, procedure, &c));
        assert_eq!((out.as_str(), result), (shown, Ok(0)), "{procedure}");
        let noticed: Vec<String> = cobaltite_rules::unspecified::take_reached().into_iter().map(|(n, _)| n.code).collect();
        assert_eq!(noticed, ["USQ055"]);
    }
    // An INSERT, which says that it changed a row, is a change.
    let inserts = "SQL{CONNECT 'cobaltite' IDENTIFIED BY 'cobaltite'} SQL{SELECT CBL_ODBC_W() INTO :N} SQL{INSERT INTO CBL_ODBC_G VALUES (8)}.";
    let failed = odbc_outcome(&toml, inserts, &c).1.unwrap_err();
    assert!(failed.contains("not supported: the run ended with changes which no COMMIT or ROLLBACK ended, on the connection DEFAULT, which were rolled back"), "{failed}");
    let count = "SQL{CONNECT 'cobaltite' IDENTIFIED BY 'cobaltite'}
        SQL{SELECT COUNT(*) INTO :N FROM CBL_ODBC_G} DISPLAY N.
        SQL{DROP FUNCTION CBL_ODBC_W()} SQL{DROP TABLE CBL_ODBC_G} SQL{COMMIT} SQL{CONNECT RESET}.";
    assert_eq!(odbc_outcome(&toml, count, &c), ("+0001\n".into(), Ok(0)));
}

/// A server which cannot be asked what a transaction wrote (here kind = "db2", with the database of
/// the tests): a query and an UPDATE of no row may have changed rows, by a function or a trigger, so
/// a run which ends after them without COMMIT or ROLLBACK is the point USQ055 too, with a message
/// which says so; at `unguaranteed` it ends with the warning. After COMMIT the run ends without it.
#[test]
fn what_a_run_may_have_changed_through_odbc_usq055() {
    let Some(c) = odbc_connection("what_a_run_may_have_changed_through_odbc_usq055") else { return };
    let toml = format!("[database]\nkind = \"db2\"\nconnect = \"{c}\"");
    let query = "SQL{CONNECT 'cobaltite' IDENTIFIED BY 'cobaltite'} SQL{SELECT 1 INTO :N} DISPLAY N.";
    let (out, result) = odbc_outcome(&toml, query, &c);
    assert_eq!(out, "+0001\n");
    let failed = result.unwrap_err();
    assert!(
        failed.contains("not supported: the run ended with statements which no COMMIT or ROLLBACK ended and which may have changed rows, on the connection DEFAULT, as a query can call a function which writes")
            && failed.contains("and that server cannot be asked whether they did, which were rolled back"),
        "{failed}"
    );
    assert!(failed.contains(&unspecified_text("USQ055", None)), "{failed}");
    cobaltite_rules::unspecified::take_reached();
    let (out, result) = with_unspecified("USQ055=unguaranteed", || odbc_outcome(&toml, query, &c));
    assert_eq!((out.as_str(), result), ("+0001\n", Ok(0)));
    let noticed: Vec<String> = cobaltite_rules::unspecified::take_reached().into_iter().map(|(n, _)| n.code).collect();
    assert_eq!(noticed, ["USQ055"]);
    let committed = "SQL{CONNECT 'cobaltite' IDENTIFIED BY 'cobaltite'} SQL{SELECT 1 INTO :N} SQL{COMMIT} DISPLAY N.";
    assert_eq!(odbc_outcome(&toml, committed, &c), ("+0001\n".into(), Ok(0)));
}

/// MySQL commits by itself before and after a definition: the statements of "Statements That Cause
/// an Implicit Commit" (15.3.3 of the MySQL 8.4 Reference Manual) "implicitly end any transaction
/// active in the current session, as if you had done a COMMIT before executing the statement", and
/// most of them commit after too; CREATE TABLE and DROP TABLE with TEMPORARY do not. With kind =
/// "mysql" (here with the database of the tests, as no MySQL is checked, decision of 2026-12-22):
/// a definition leaves nothing open, so the run ends without the point USQ055; one after
/// statements which no COMMIT or ROLLBACK ended is refused before the driver executes it, written
/// or dynamic, as whether a definition which fails committed them is not followed; CREATE
/// TEMPORARY TABLE is not refused and leaves the changes open.
#[test]
fn definitions_commit_with_mysql_through_odbc_usq055() {
    let Some(c) = odbc_connection("definitions_commit_with_mysql_through_odbc_usq055") else { return };
    let toml = format!("[database]\nkind = \"mysql\"\nconnect = \"{c}\"");
    let connect = "SQL{CONNECT 'cobaltite' IDENTIFIED BY 'cobaltite'}";
    cobaltite_rules::unspecified::take_reached();
    let defined = format!("{connect} SQL{{CREATE TABLE CBL_ODBC_MY (K INTEGER)}} DISPLAY SQLCODE. SQL{{CREATE INDEX CBL_ODBC_MYI ON CBL_ODBC_MY (K)}} DISPLAY SQLCODE.");
    assert_eq!(odbc_outcome(&toml, &defined, &c), ("+0000000000\n+0000000000\n".into(), Ok(0)));
    assert!(cobaltite_rules::unspecified::take_reached().is_empty());
    let written = format!("{connect} SQL{{CREATE TABLE CBL_ODBC_MY (K INTEGER)}} SQL{{INSERT INTO CBL_ODBC_MY VALUES (1)}} DISPLAY SQLCODE.
        SQL{{CREATE INDEX CBL_ODBC_MYI ON CBL_ODBC_MY (K)}} DISPLAY 'NOT REFUSED'.");
    let dynamic = format!("{connect} SQL{{CREATE TABLE CBL_ODBC_MY (K INTEGER)}} SQL{{INSERT INTO CBL_ODBC_MY VALUES (1)}} DISPLAY SQLCODE.
        MOVE 'DROP TABLE CBL_ODBC_MY' TO Q. SQL{{EXECUTE IMMEDIATE :Q}} DISPLAY 'NOT REFUSED'.");
    let prepared = format!("{connect} SQL{{CREATE TABLE CBL_ODBC_MY (K INTEGER)}} MOVE 'DROP TABLE CBL_ODBC_MY' TO Q. SQL{{PREPARE S1 FROM :Q}}
        SQL{{INSERT INTO CBL_ODBC_MY VALUES (1)}} DISPLAY SQLCODE. SQL{{EXECUTE S1}} DISPLAY 'NOT REFUSED'.");
    for procedure in [&written, &dynamic, &prepared] {
        let (out, result) = odbc_outcome(&toml, procedure, &c);
        assert_eq!(out, "+0000000000\n", "{procedure}");
        let failed = result.unwrap_err();
        assert!(
            failed.contains("not supported with a database through ODBC yet: a definition with kind = \"mysql\" after changes which no COMMIT or ROLLBACK ended, on the connection DEFAULT, as MySQL commits them before a definition (\"Statements That Cause an Implicit Commit\", 15.3.3 of the MySQL 8.4 Reference Manual)"),
            "{failed}"
        );
    }
    // A query may have changed rows (kind = "mysql" is not asked), so it too.
    let queried = format!("{connect} SQL{{SELECT 1 INTO :N}} DISPLAY N. SQL{{CREATE TABLE CBL_ODBC_MY (K INTEGER)}} DISPLAY 'NOT REFUSED'.");
    let (out, result) = odbc_outcome(&toml, &queried, &c);
    assert_eq!(out, "+0001\n");
    assert!(result.as_ref().unwrap_err().contains("a definition with kind = \"mysql\" after statements which no COMMIT or ROLLBACK ended and which may have changed rows, on the connection DEFAULT"), "{result:?}");
    // After COMMIT it runs.
    let committed = format!("{connect} SQL{{SELECT 1 INTO :N}} SQL{{COMMIT}} SQL{{CREATE TABLE CBL_ODBC_MY (K INTEGER)}} DISPLAY SQLCODE.");
    assert_eq!(odbc_outcome(&toml, &committed, &c), ("+0000000000\n".into(), Ok(0)));
    // CREATE TEMPORARY TABLE commits nothing: the INSERT before it is still open when the run ends.
    let temporary = format!("{connect} SQL{{CREATE TABLE CBL_ODBC_MY (K INTEGER)}} SQL{{INSERT INTO CBL_ODBC_MY VALUES (1)}}
        SQL{{CREATE TEMPORARY TABLE CBL_ODBC_MYT (K INTEGER)}} DISPLAY SQLCODE.");
    let (out, result) = odbc_outcome(&toml, &temporary, &c);
    assert_eq!(out, "+0000000000\n");
    let failed = result.unwrap_err();
    assert!(failed.contains("not supported: the run ended with changes which no COMMIT or ROLLBACK ended, on the connection DEFAULT, which were rolled back"), "{failed}");
    assert!(failed.contains(&unspecified_text("USQ055", None)), "{failed}");
}

/// A run which fails ends with the session of the database dropped, which rolls back what no COMMIT
/// ended (`Drop` of the driver; INIT=PROT rolls back at an abnormal end, ibk1742952485065): the row
/// inserted before a statement which is refused is not there for the next run.
#[test]
fn a_failed_run_rolls_back_through_odbc_ibk1742952485065() {
    let Some(c) = odbc_connection("a_failed_run_rolls_back_through_odbc_ibk1742952485065") else { return };
    let toml = format!("[database]\nkind = \"postgresql\"\nconnect = \"{c}\"");
    let setup = "SQL{CONNECT 'cobaltite' IDENTIFIED BY 'cobaltite'}
        SQL{DROP TABLE IF EXISTS CBL_ODBC_H} SQL{CREATE TABLE CBL_ODBC_H (K INTEGER)} SQL{COMMIT} SQL{CONNECT RESET}.";
    assert_eq!(odbc_outcome(&toml, setup, &c), (String::new(), Ok(0)));
    let failing = "SQL{CONNECT 'cobaltite' IDENTIFIED BY 'cobaltite'} SQL{INSERT INTO CBL_ODBC_H VALUES (1)} DISPLAY SQLCODE.
        SQL{SYNCPOINT}.";
    let (out, result) = odbc_outcome(&toml, failing, &c);
    assert_eq!(out, "+0000000000\n");
    assert!(result.as_ref().unwrap_err().contains("not supported with a database through ODBC yet: this statement"), "{result:?}");
    let count = "SQL{CONNECT 'cobaltite' IDENTIFIED BY 'cobaltite'}
        SQL{SELECT COUNT(*) INTO :N FROM CBL_ODBC_H} DISPLAY N.
        SQL{DROP TABLE CBL_ODBC_H} SQL{COMMIT} SQL{CONNECT RESET}.";
    assert_eq!(odbc_outcome(&toml, count, &c), ("+0000\n".into(), Ok(0)));
}

/// USQ058: CONNECT RESET of a connection with changes which no COMMIT or ROLLBACK ended, of which
/// neither CONNECT (bcj1764777205979) nor DISCONNECT (iij1742952484981) speaks. By default it is
/// refused before any connection is reset; at `unguaranteed` the changes are rolled back, with the
/// warning, and RESET is 0. RESET after an UPDATE of no row, which changed nothing, is not the point.
#[test]
fn connect_reset_with_changes_through_odbc_usq058() {
    let Some(c) = odbc_connection("connect_reset_with_changes_through_odbc_usq058") else { return };
    let toml = format!("[database]\nkind = \"postgresql\"\nconnect = \"{c}\"");
    let setup = "SQL{CONNECT 'cobaltite' IDENTIFIED BY 'cobaltite'}
        SQL{DROP TABLE IF EXISTS CBL_ODBC_F} SQL{CREATE TABLE CBL_ODBC_F (K INTEGER)} SQL{COMMIT} SQL{CONNECT RESET}.";
    assert_eq!(odbc_outcome(&toml, setup, &c), (String::new(), Ok(0)));
    let reset = "SQL{CONNECT 'cobaltite' IDENTIFIED BY 'cobaltite'} SQL{CONNECT USING :CS AS C2}
        SQL{INSERT INTO CBL_ODBC_F VALUES (1)} DISPLAY SQLCODE.
        SQL{CONNECT RESET ALL} DISPLAY SQLCODE.";
    cobaltite_rules::unspecified::take_reached();
    let (out, result) = odbc_outcome(&toml, reset, &c);
    assert_eq!(out, "+0000000000\n");
    let failed = result.unwrap_err();
    assert!(failed.contains("not supported: CONNECT RESET with changes which no COMMIT or ROLLBACK ended, on the connection C2, as no page of OpenESQL says whether CONNECT RESET commits or rolls them back"), "{failed}");
    assert!(failed.contains(&unspecified_text("USQ058", None)), "{failed}");
    let (out, result) = with_unspecified("USQ058=unguaranteed", || odbc_outcome(&toml, reset, &c));
    assert_eq!((out.as_str(), result), ("+0000000000\n+0000000000\n", Ok(0)));
    // Noted at the statement, so with the position of the operation (`cobaltite_interp::reached`).
    let noticed: Vec<String> = cobaltite_interp::reached().reached.iter().map(|r| r.notice.code.clone()).collect();
    assert_eq!(noticed, ["USQ058"]);
    let nothing = "SQL{CONNECT 'cobaltite' IDENTIFIED BY 'cobaltite'}
        SQL{UPDATE CBL_ODBC_F SET K = 2 WHERE K = 99} DISPLAY SQLCODE.
        SQL{SELECT COUNT(*) INTO :N FROM CBL_ODBC_F} DISPLAY N.
        SQL{CONNECT RESET} DISPLAY SQLCODE.
        SQL{CONNECT 'cobaltite' IDENTIFIED BY 'cobaltite'} SQL{DROP TABLE CBL_ODBC_F} SQL{COMMIT} SQL{CONNECT RESET}.";
    assert_eq!(odbc_outcome(&toml, nothing, &c), ("+0000000100\n+0000\n+0000000000\n".into(), Ok(0)));
}

/// USQ059: the page gives two texts for each of -19701 and -19702 and not which one comes when
/// (SQLCODE Values, hqm1742952528237 of Visual COBOL 12.0, HRDBRHESQL17 of 11.0): a program which reads SQLERRMC after
/// one is refused by default; at `unguaranteed` it gets the text of the case, "NULL connection name"
/// for a statement without a connection and "Attempt to close non-existent connection" for CONNECT
/// RESET without one. A program which does not read it is not the point.
#[test]
fn texts_of_minus_19701_and_19702_through_odbc_usq059() {
    let toml = "[database]\nkind = \"postgresql\"";
    let statement = "SQL{DELETE FROM T} DISPLAY SQLCODE ' ' SQLERRMC(1:20).";
    let (out, result) = odbc_outcome(toml, statement, "DSN=NONE");
    assert_eq!(out, "");
    let failed = result.unwrap_err();
    assert!(failed.contains("not supported: SQLERRMC after SQLCODE -19701, for which the page gives two texts, \"NULL connection name\" or \"Connection name not found\", and not which one comes when (hqm1742952528237"), "{failed}");
    assert!(failed.contains(&unspecified_text("USQ059", None)), "{failed}");
    cobaltite_rules::unspecified::take_reached();
    let (out, result) = with_unspecified("USQ059=unguaranteed", || odbc_outcome(toml, statement, "DSN=NONE"));
    assert_eq!((out.as_str(), result), ("-0000019701 NULL connection name\n", Ok(0)));
    // Noted at the statement, so with the position of the operation (`cobaltite_interp::reached`).
    let noticed: Vec<String> = cobaltite_interp::reached().reached.iter().map(|r| r.notice.code.clone()).collect();
    assert_eq!(noticed, ["USQ059"]);
    let Some(c) = odbc_connection("texts_of_minus_19701_and_19702_through_odbc_usq059") else { return };
    let toml = format!("[database]\nkind = \"postgresql\"\nconnect = \"{c}\"");
    let reset = "SQL{CONNECT 'cobaltite' IDENTIFIED BY 'cobaltite'} SQL{CONNECT RESET} SQL{CONNECT RESET} DISPLAY SQLCODE ' ' SQLERRMC(1:40).";
    let (out, result) = odbc_outcome(&toml, reset, &c);
    assert_eq!(out, "");
    let failed = result.unwrap_err();
    assert!(failed.contains("not supported: SQLERRMC after SQLCODE -19702, for which the page gives two texts, \"Connection name not found\" or \"Attempt to close non-existent connection\""), "{failed}");
    assert!(failed.contains(&unspecified_text("USQ059", None)), "{failed}");
    let (out, result) = with_unspecified("USQ059=unguaranteed", || odbc_outcome(&toml, reset, &c));
    assert_eq!((out.as_str(), result), ("-0000019702 Attempt to close non-existent connection\n", Ok(0)));
}

/// SQL_SUCCESS_WITH_INFO of a SELECT INTO: a warning of class 01 is SQLCODE +1 with its SQLSTATE
/// (SQLSTATE Values, fne1742952527671 of Visual COBOL 12.0), and the row goes into the host
/// variables. PostgreSQL gives a warning which a function raises, here 01000.
#[test]
fn warnings_of_select_into_through_odbc_fne1742952527671() {
    let Some(c) = odbc_connection("warnings_of_select_into_through_odbc_fne1742952527671") else { return };
    let toml = format!("[database]\nkind = \"postgresql\"\nconnect = \"{c}\"");
    let procedure = "SQL{CONNECT 'cobaltite' IDENTIFIED BY 'cobaltite'}
        SQL{DROP FUNCTION IF EXISTS CBL_ODBC_WARN()}
        SQL{CREATE FUNCTION CBL_ODBC_WARN() RETURNS INTEGER LANGUAGE PLPGSQL AS 'BEGIN RAISE WARNING ''careful''; RETURN 3; END'}
        SQL{COMMIT}
        SQL{SELECT CBL_ODBC_WARN() INTO :N} DISPLAY SQLCODE ' ' SQLSTATE ' ' N.
        SQL{DROP FUNCTION CBL_ODBC_WARN()} SQL{COMMIT} SQL{CONNECT RESET}.";
    assert_eq!(odbc_outcome(&toml, procedure, &c), ("+0000000001 01000 +0003\n".into(), Ok(0)));
}

/// What is not done through ODBC yet is refused before the driver runs it, after CONNECT (input.md,
/// "What runs through ODBC"; CONNECT, bcj1764777205979 of Visual COBOL 12.0): COMMIT and ROLLBACK
/// other than [WORK], INTO other than that of SELECT INTO, a cursor of other than a query, and the
/// other statements. A SELECT INTO of more
/// rows with CHECKSINGLETON or ANSI92ENTRY gives -811 or -1, 21000 and SQLWARN4, but no page says
/// what the host variables get then (SELECT INTO, HRDBRHSQLO0B of Visual COBOL 11.0). What the
/// driver gives which has no value in COBOL yet: a binary column, NaN, and
/// values too long for their host variables, which OpenESQL would cut, and NULL without an indicator
/// (HRDBRHESQL13 of Visual COBOL 11.0). Without CHECKSINGLETON the second row of a SELECT INTO only
/// tells that there are more: a value of it which would not go into the host variables is no matter.
#[test]
fn not_done_through_odbc_yet_hrdbrhsqlo0b() {
    let Some(c) = odbc_connection("not_done_through_odbc_yet_hrdbrhsqlo0b") else { return };
    let toml = format!("[database]\nkind = \"postgresql\"\nconnect = \"{c}\"");
    let connect = "SQL{CONNECT 'cobaltite' IDENTIFIED BY 'cobaltite'} ";
    let refused = |directive: &str, procedure: &str| -> String {
        let (_, result) = with_sql_directive(directive, &toml, &format!("{connect}{procedure}"));
        result.expect_err(procedure)
    };
    let yet = "not supported with a database through ODBC yet: ";
    for (procedure, fragment) in [
        ("SQL{COMMIT WORK RELEASE}.", "COMMIT other than COMMIT [WORK]"),
        ("SQL{ROLLBACK TRANSACTION}.", "ROLLBACK other than ROLLBACK [WORK]"),
        ("SQL{WITH X AS (SELECT 1 AS K) SELECT K INTO :N FROM X}.", "INTO other than that of SELECT INTO"),
        ("SQL{DECLARE C9 CURSOR FOR (SELECT 1)} SQL{OPEN C9}.", "a cursor of other than a query"),
        ("SQL{SYNCPOINT}.", "this statement"),
        ("SQL{CALL P(:N)}.", "this statement"),
        ("SQL{DISCONNECT ALL}.", "this statement"),
        ("SQL{PREPARE S1 FROM 'COMMIT'}.", "PREPARE of a statement which begins with COMMIT"),
        ("SQL{EXECUTE IMMEDIATE 'CALL P()'}.", "EXECUTE IMMEDIATE of a statement which begins with CALL"),
        ("SQL{EXECUTE IMMEDIATE 'SET OPTION DATE EUR'}.", "EXECUTE IMMEDIATE of a statement which begins with SET"),
        ("SQL{EXECUTE IMMEDIATE '/* nothing */'}.", "EXECUTE IMMEDIATE of a text without a statement"),
        ("SQL{EXECUTE IMMEDIATE 'DELETE FROM T WHERE CURRENT OF C1'}.", "WHERE CURRENT OF"),
        ("SQL{SELECT CAST('NaN' AS NUMERIC) INTO :N}.", "the number NaN which the driver gave"),
    ] {
        let failed = refused("SQL", procedure);
        assert!(failed.contains(&format!("{yet}{fragment}")), "{procedure}: {failed}");
    }
    let two = "SQL{SELECT K INTO :N FROM (VALUES (1), (2)) AS X(K)}.";
    for (directive, by) in [("SQL(CHECKSINGLETON)", "with CHECKSINGLETON gives -811"), ("SQL(ANSI92ENTRY)", "with ANSI92ENTRY gives -1")] {
        let failed = refused(directive, two);
        assert!(failed.contains(&format!("not supported: a SELECT INTO which finds more than one row, which {by}, 21000 and SQLWARN4")), "{directive}: {failed}");
    }
    let failed = refused("SQL", "SQL{SELECT 1234567 INTO :N}.");
    assert!(failed.contains(&format!("{yet}the number which the database gives: ")) && failed.contains("does not fit into"), "{failed}");
    let failed = refused("SQL", "SQL{SELECT CAST('2024-01-02 03:04:05' AS TIMESTAMP) INTO :NAME}.");
    assert!(failed.contains(&format!("{yet}the 2024-01-02")) && failed.contains("which as DATE, TIME and TSTAMPSEP show it has"), "{failed}");
    let failed = refused("SQL", "SQL{SELECT CAST(NULL AS VARCHAR) INTO :NAME}.");
    assert!(failed.contains(&format!("{yet}NULL for ")) && failed.contains("which has no indicator, as what OpenESQL gives then is not done yet"), "{failed}");
    let more = format!("{connect}SQL{{SELECT V INTO :NAME FROM (VALUES ('ab'), ('abcdefgh')) AS X(V)}} DISPLAY SQLCODE NAME.");
    assert_eq!(with_sql_directive("SQL", &toml, &more), ("+0000000001ab   \n".into(), Ok(0)));
}

/// Dynamic SQL through ODBC (input.md, "What runs through ODBC"): PREPARE is SQLPrepare of the text
/// of a host variable, EXECUTE replaces its parameter markers by the host variables of USING
/// (PREPARE, jmt1742952515913, and EXECUTE, xhp1742952515067, of Visual COBOL 12.0; HRDBRHESQL0M,
/// HRDBRHESQL0G of 11.0), with SQLERRD(3) as for the statement written in the program; EXECUTE
/// IMMEDIATE executes a text without parameters, and a cursor of a prepared query is opened with the
/// host variables of USING (OPEN, xth1742952515813). A result set of EXECUTE IMMEDIATE which gives a
/// row is discarded with SQLCODE +1, one of no row is 0 (ezh1742952515167); an empty text is -19957,
/// "Statement text not found or empty" (hqm1742952528237). An error of the driver is -10000. After
/// CONNECT RESET of its connection a statement is no longer prepared.
#[test]
fn dynamic_sql_through_odbc_jmt1742952515913() {
    let Some(c) = odbc_connection("dynamic_sql_through_odbc_jmt1742952515913") else { return };
    let toml = format!("[database]\nkind = \"postgresql\"\nconnect = \"{c}\"");
    let procedure = "SQL{CONNECT 'cobaltite' IDENTIFIED BY 'cobaltite'}
        SQL{DROP TABLE IF EXISTS CBL_ODBC_K} SQL{CREATE TABLE CBL_ODBC_K (K INTEGER, NAME VARCHAR(5))} SQL{COMMIT}
        MOVE 'INSERT INTO CBL_ODBC_K VALUES (?, ?)' TO Q.
        SQL{PREPARE S1 FROM :Q} DISPLAY SQLCODE.
        MOVE 1 TO N. MOVE 'A1' TO NAME. SQL{EXECUTE S1 USING :N, :NAME} DISPLAY SQLCODE ' ' SQLERRD(3).
        MOVE 2 TO N. MOVE 'A2' TO NAME. SQL{EXECUTE S1 USING :N, :NAME} DISPLAY SQLCODE ' ' SQLERRD(3).
        MOVE 'UPDATE CBL_ODBC_K SET NAME = ''B2'' WHERE K = 2' TO Q.
        SQL{EXECUTE IMMEDIATE :Q} DISPLAY SQLCODE ' ' SQLERRD(3).
        MOVE 'DELETE FROM CBL_ODBC_K WHERE K = 9' TO Q.
        SQL{EXECUTE IMMEDIATE :Q} DISPLAY SQLCODE ' ' SQLERRD(3).
        MOVE 'SELECT K, NAME FROM CBL_ODBC_K WHERE K >= ? ORDER BY K' TO Q.
        SQL{PREPARE S2 FROM :Q}
        SQL{DECLARE C1 CURSOR FOR S2}
        MOVE 1 TO I. SQL{OPEN C1 USING :I} DISPLAY SQLCODE.
        PERFORM UNTIL SQLCODE NOT = 0 SQL{FETCH C1 INTO :N, :NAME} IF SQLCODE = 0 DISPLAY N ' ' NAME END-IF END-PERFORM.
        DISPLAY SQLCODE.
        SQL{CLOSE C1}
        SQL{COMMIT}
        MOVE 'SELECT K FROM CBL_ODBC_K' TO Q. SQL{EXECUTE IMMEDIATE :Q} DISPLAY SQLCODE.
        MOVE 'SELECT K FROM CBL_ODBC_K WHERE K = 9' TO Q. SQL{EXECUTE IMMEDIATE :Q} DISPLAY SQLCODE.
        MOVE SPACES TO Q. SQL{EXECUTE IMMEDIATE :Q} DISPLAY SQLCODE.
        SQL{PREPARE S3 FROM :Q} DISPLAY SQLCODE.
        MOVE 'DELETE FROM CBL_ODBC_NO_SUCH_TABLE' TO Q. SQL{EXECUTE IMMEDIATE :Q} DISPLAY SQLCODE.
        SQL{ROLLBACK}
        SQL{SELECT COUNT(*) INTO :N FROM CBL_ODBC_K WHERE NAME = 'B2'} DISPLAY N.
        SQL{DROP TABLE CBL_ODBC_K} SQL{COMMIT} SQL{CONNECT RESET}.";
    let expected = "+0000000000\n+0000000000 +0000000001\n+0000000000 +0000000001\n+0000000000 +0000000001\n+0000000100 +0000000000\n\
        +0000000000\n+0001 A1   \n+0002 B2   \n+0000000100\n+0000000001\n+0000000000\n-0000019957\n-0000019957\n-0000010000\n+0001\n";
    assert_eq!(odbc_outcome(&toml, procedure, &c), (expected.into(), Ok(0)));
    // The statements prepared at a connection go with it.
    let reset = "SQL{CONNECT 'cobaltite' IDENTIFIED BY 'cobaltite'}
        MOVE 'CREATE TABLE CBL_ODBC_M (K INTEGER)' TO Q. SQL{PREPARE S1 FROM :Q} DISPLAY SQLCODE.
        SQL{CONNECT RESET} SQL{CONNECT 'cobaltite' IDENTIFIED BY 'cobaltite'} SQL{EXECUTE S1}.";
    let (out, result) = odbc_outcome(&toml, reset, &c);
    assert_eq!(out, "+0000000000\n");
    assert!(result.as_ref().unwrap_err().contains("the statement S1 is not prepared"), "{result:?}");
    // "after all connections have been disconnected" EXECUTE of it is -19701 (hqm1742952528237).
    let gone = "SQL{CONNECT 'cobaltite' IDENTIFIED BY 'cobaltite'}
        MOVE 'CREATE TABLE CBL_ODBC_M (K INTEGER)' TO Q. SQL{PREPARE S1 FROM :Q} DISPLAY SQLCODE.
        SQL{CONNECT RESET} SQL{EXECUTE S1} DISPLAY SQLCODE.";
    assert_eq!(odbc_outcome(&toml, gone, &c), ("+0000000000\n-0000019701\n".into(), Ok(0)));
    // SQLSTATE after +1 of discarded rows, which the page does not give (ezh1742952515167): refused
    // before the driver executes a statement which returns a result set, so that nothing of it is
    // done. Here with AUTOCOMMIT, which would commit the row of INSERT ... RETURNING at once; and
    // with TESTSQLSTATE, where WHENEVER goes by SQLSTATE (GUID-299C4668); and for EXECUTE at
    // USQ063=unguaranteed.
    let setup = "SQL{CONNECT 'cobaltite' IDENTIFIED BY 'cobaltite'}
        SQL{DROP TABLE IF EXISTS CBL_ODBC_I} SQL{CREATE TABLE CBL_ODBC_I (K INTEGER)} SQL{COMMIT} SQL{CONNECT RESET}.";
    assert_eq!(odbc_outcome(&toml, setup, &c), (String::new(), Ok(0)));
    let refused = "not supported: SQLSTATE after a dynamic statement which returns a result set, whose rows are discarded with SQLCODE +1 when there are any, for which the page gives no SQLSTATE (ezh1742952515167";
    let immediate = "SQL{CONNECT 'cobaltite' IDENTIFIED BY 'cobaltite'} MOVE 'INSERT INTO CBL_ODBC_I VALUES (1) RETURNING K' TO Q. SQL{EXECUTE IMMEDIATE :Q} DISPLAY SQLSTATE.";
    let (out, result) = with_sql_directive("SQL(AUTOCOMMIT)", &toml, immediate);
    assert_eq!(out, "");
    assert!(result.as_ref().unwrap_err().contains(refused), "{result:?}");
    let tested = "SQL{CONNECT 'cobaltite' IDENTIFIED BY 'cobaltite'} MOVE 'INSERT INTO CBL_ODBC_I VALUES (2) RETURNING K' TO Q. SQL{EXECUTE IMMEDIATE :Q} DISPLAY SQLCODE.";
    let (out, result) = with_sql_directive("SQL(AUTOCOMMIT TESTSQLSTATE)", &toml, tested);
    assert_eq!(out, "");
    assert!(result.as_ref().unwrap_err().contains(refused), "{result:?}");
    let execute = "SQL{CONNECT 'cobaltite' IDENTIFIED BY 'cobaltite'} MOVE 'INSERT INTO CBL_ODBC_I VALUES (3) RETURNING K' TO Q. SQL{PREPARE S1 FROM :Q} SQL{EXECUTE S1} DISPLAY SQLSTATE.";
    let (out, result) = with_unspecified("USQ063=unguaranteed", || with_sql_directive("SQL(AUTOCOMMIT)", &toml, execute));
    assert_eq!(out, "");
    assert!(result.as_ref().unwrap_err().contains(refused), "{result:?}");
    // Nothing was written; without SQLSTATE the row is inserted and the code is +1.
    let count = "SQL{CONNECT 'cobaltite' IDENTIFIED BY 'cobaltite'} SQL{SELECT COUNT(*) INTO :N FROM CBL_ODBC_I} DISPLAY N.
        MOVE 'INSERT INTO CBL_ODBC_I VALUES (4) RETURNING K' TO Q. SQL{EXECUTE IMMEDIATE :Q} DISPLAY SQLCODE.
        SQL{SELECT COUNT(*) INTO :N FROM CBL_ODBC_I} DISPLAY N.
        SQL{DROP TABLE CBL_ODBC_I} SQL{COMMIT} SQL{CONNECT RESET}.";
    assert_eq!(odbc_outcome(&toml, count, &c), ("+0000\n+0000000001\n+0001\n".into(), Ok(0)));
}

/// DESCRIBE and PREPARE INTO through ODBC put into the SQLDA what SQLDescribeCol gives, with the
/// SQLTYPE values of the SQLDA (HRDBRHESQL18 of Visual COBOL 11.0): INTEGER, SMALLINT and NUMERIC are
/// COMP-5 and COMP-3, ESQL-INTEGER 496 and ESQL-SMALLINT 500 with SQLLEN 4 and 2, and ESQL-DECIMAL
/// 484 with the precision and the scale in the first and the second byte of SQLLEN (here BINARY, so
/// 7 * 256 + 2); an odd SQLTYPE for a column which can be NULL; SQLD the number of columns, SQLNAME
/// the name (DESCRIBE HRDBRHESQL0C, BKDBDBDATAS019, BKDBDBDATAS022). Then FETCH, EXECUTE and OPEN
/// USING DESCRIPTOR take the host variables at SQLDATA, with their indicators at SQLIND, after the
/// program has set SQLTYPE and SQLLEN for them (BKDBDBDATAS020, BKDBDBDATAS021). DESCRIBE of a
/// statement which is not a query sets SQLD to 0; SQLN smaller than the columns only sets SQLD.
#[test]
fn describe_through_odbc_hrdbrhesql0c() {
    let Some(c) = odbc_connection("describe_through_odbc_hrdbrhesql0c") else { return };
    let toml = format!("[database]\nkind = \"postgresql\"\nconnect = \"{c}\"");
    let show = "DISPLAY SQLDAID ' ' SQLDABC ' ' SQLD. PERFORM VARYING N FROM 1 BY 1 UNTIL N > SQLD DISPLAY SQLTYPE(N) ' ' SQLLEN(N) ' ' SQLNAMEC(N)(1:SQLNAMEL(N)) END-PERFORM.";
    let procedure = format!(
        "SQL{{CONNECT 'cobaltite' IDENTIFIED BY 'cobaltite'}}
        SQL{{DROP TABLE IF EXISTS CBL_ODBC_DS}} SQL{{CREATE TABLE CBL_ODBC_DS (K INTEGER NOT NULL, S SMALLINT, P NUMERIC(7,2))}}
        SQL{{INSERT INTO CBL_ODBC_DS VALUES (7, NULL, 12.34)}} SQL{{COMMIT}}
        MOVE 'SELECT K, S, P FROM CBL_ODBC_DS' TO Q. MOVE 5 TO SQLN.
        SQL{{PREPARE S1 FROM :Q}} SQL{{DESCRIBE S1 INTO :SQLDA}} DISPLAY SQLCODE. {show}
        MOVE 1 TO SQLN. SQL{{PREPARE S2 INTO :SQLDA FROM :Q}} DISPLAY SQLCODE ' ' SQLD.
        MOVE 'DELETE FROM CBL_ODBC_DS WHERE K = 0' TO Q. MOVE 5 TO SQLN. SQL{{PREPARE S3 INTO :SQLDA FROM :Q}} DISPLAY SQLD.
        MOVE 3 TO SQLN SQLD.
        MOVE 500 TO SQLTYPE(1) MOVE 2 TO SQLLEN(1) SET SQLDATA(1) TO ADDRESS OF N.
        MOVE 501 TO SQLTYPE(2) MOVE 2 TO SQLLEN(2) SET SQLDATA(2) TO ADDRESS OF I SET SQLIND(2) TO ADDRESS OF INDS(1).
        MOVE 485 TO SQLTYPE(3) COMPUTE SQLLEN(3) = 7 * 256 + 2 SET SQLDATA(3) TO ADDRESS OF PRICE SET SQLIND(3) TO ADDRESS OF INDS(2).
        SQL{{DECLARE C1 CURSOR FOR S1}} SQL{{OPEN C1}} SQL{{FETCH C1 USING DESCRIPTOR :SQLDA}} DISPLAY SQLCODE ' ' N ' ' INDS(1) ' ' PRICE ' ' INDS(2).
        SQL{{FETCH C1 USING DESCRIPTOR :SQLDA}} DISPLAY SQLCODE. SQL{{CLOSE C1}}
        MOVE 'INSERT INTO CBL_ODBC_DS VALUES (?, ?, ?)' TO Q. SQL{{PREPARE S4 FROM :Q}}
        MOVE 8 TO N MOVE 9 TO I MOVE 0 TO INDS(1) MOVE 1.5 TO PRICE MOVE -1 TO INDS(2).
        SQL{{EXECUTE S4 USING DESCRIPTOR :SQLDA}} DISPLAY SQLCODE ' ' SQLERRD(3).
        MOVE 'SELECT K, S, P FROM CBL_ODBC_DS WHERE K > ?' TO Q. SQL{{PREPARE S5 FROM :Q}} SQL{{DECLARE C2 CURSOR FOR S5}}
        MOVE 1 TO SQLD. MOVE 7 TO N. SQL{{OPEN C2 USING DESCRIPTOR :SQLDA}} MOVE 3 TO SQLD.
        SQL{{FETCH C2 USING DESCRIPTOR :SQLDA}} DISPLAY SQLCODE ' ' N ' ' I ' ' INDS(1) ' ' INDS(2). SQL{{CLOSE C2}}
        SQL{{ROLLBACK}} SQL{{DROP TABLE CBL_ODBC_DS}} SQL{{COMMIT}} SQL{{CONNECT RESET}}."
    );
    let expected = "+0000000000\nSQLDA    +000000236 +0003\n+0496 +0004 k\n+0501 +0002 s\n+0485 +1794 p\n+0000000000 +0003\n+0000\n\
        +0000000000 +0007 -0001 +00012.34 +0000\n+0000000100\n+0000000000 +0000000001\n+0000000000 +0008 +0009 +0000 -0001\n";
    assert_eq!(odbc_outcome(&toml, &procedure, &c), (expected.into(), Ok(0)));
}

/// USQ074: what the pages leave open of SQLTYPE and SQLLEN of DESCRIBE (HRDBRHESQL18,
/// BKDBDBDATAS022): here SQLLEN of BIGINT, for which the page gives "1, 2, 4, or 18", and that of a
/// date. Refused by default before the SQLDA is touched; at `unguaranteed` the SQLTYPE of the same
/// name, ESQL-BIGINT 492 with SQLLEN 8. USQ075: a date without BEHAVIOR, DESCRIBEDTCHAR or
/// DESCRIBEDTREC, as DESCRIBE (HRDBRHESQL0C) and DESCRIBEDTREC (GUID-D9FDAD96) give the records as
/// the default and BEHAVIOR=OPTIMIZED, the default of BEHAVIOR (HRDBRHSQLO08), sets DESCRIBEDTCHAR
/// (GUID-158F8CE2); at `unguaranteed` the record, ESQL-DATE-REC 386. DESCRIBEDTREC and DESCRIBEDTCHAR
/// settle it: 387 with 6, the ODBC record, and 385 with the length of the column.
#[test]
fn describe_through_odbc_usq074_usq075() {
    let Some(c) = odbc_connection("describe_through_odbc_usq074_usq075") else { return };
    let toml = format!("[database]\nkind = \"postgresql\"\nconnect = \"{c}\"");
    let of = |query: &str| {
        format!(
            "SQL{{CONNECT 'cobaltite' IDENTIFIED BY 'cobaltite'}} SQL{{CREATE TEMPORARY TABLE CBL_ODBC_DT (B BIGINT, D DATE)}}
            MOVE '{query}' TO Q. MOVE 5 TO SQLN MOVE 0 TO SQLD. SQL{{PREPARE S1 FROM :Q}} SQL{{DESCRIBE S1 INTO :SQLDA}}
            DISPLAY SQLD ' ' SQLTYPE(1) ' ' SQLLEN(1). SQL{{ROLLBACK}}."
        )
    };
    let (bigint, date) = (of("SELECT B FROM CBL_ODBC_DT"), of("SELECT D FROM CBL_ODBC_DT"));
    cobaltite_rules::unspecified::take_reached();
    let (out, result) = odbc_outcome(&toml, &bigint, &c);
    assert_eq!(out, "");
    let failed = result.unwrap_err();
    assert!(failed.contains("not supported: DESCRIBE through ODBC of what the pages leave open of SQLTYPE, SQLLEN and SQLNAME (SQLLEN of a BIGINT column, as the page gives SQLLEN of an integer column as \"1, 2, 4, or 18\" (BKDBDBDATAS022)"), "{failed}");
    assert!(failed.contains(&unspecified_text("USQ074", None)), "{failed}");
    assert_eq!(with_unspecified("USQ074=unguaranteed", || odbc_outcome(&toml, &bigint, &c)), ("+0001 +0493 +0008\n".into(), Ok(0)));
    let noticed: Vec<String> = cobaltite_interp::reached().reached.iter().map(|r| r.notice.code.clone()).collect();
    assert_eq!(noticed, ["USQ074"]);
    // A date without the directives: USQ075 first, then the SQLLEN of USQ074.
    let failed = with_unspecified("USQ074=unguaranteed", || odbc_outcome(&toml, &date, &c)).1.unwrap_err();
    assert!(failed.contains("not supported: DESCRIBE of a date, a time or a timestamp without BEHAVIOR, DESCRIBEDTCHAR or DESCRIBEDTREC"), "{failed}");
    assert!(failed.contains(&unspecified_text("USQ075", None)), "{failed}");
    let failed = with_unspecified("USQ075=unguaranteed", || odbc_outcome(&toml, &date, &c)).1.unwrap_err();
    assert!(failed.contains("SQLLEN of a date, a time or a timestamp, which no page gives"), "{failed}");
    assert_eq!(with_unspecified("USQ074=unguaranteed", || with_unspecified("USQ075=unguaranteed", || odbc_outcome(&toml, &date, &c))), ("+0001 +0387 +0006\n".into(), Ok(0)));
    let noticed: Vec<String> = cobaltite_interp::reached().reached.iter().map(|r| r.notice.code.clone()).collect();
    assert_eq!(noticed, ["USQ075", "USQ074"]);
    // DESCRIBEDTREC and DESCRIBEDTCHAR settle USQ075.
    let directed = |directive: &str| with_unspecified("USQ074=unguaranteed", || with_sql_directive(directive, &toml, &date));
    assert_eq!(directed("SQL(DESCRIBEDTREC)"), ("+0001 +0387 +0006\n".into(), Ok(0)));
    assert_eq!(directed("SQL(DESCRIBEDTCHAR)"), ("+0001 +0385 +0010\n".into(), Ok(0)));
    // BEHAVIOR=OPTIMIZED sets DESCRIBEDTCHAR (GUID-158F8CE2), and MAINFRAME is the same (HRDBRHSQLO08); ANSI leaves the default.
    assert_eq!(directed("SQL(TARGETDB=DB2 BEHAVIOR=OPTIMIZED)"), ("+0001 +0385 +0010\n".into(), Ok(0)));
    assert_eq!(directed("SQL(TARGETDB=DB2 BEHAVIOR=MAINFRAME)"), ("+0001 +0385 +0010\n".into(), Ok(0)));
    assert_eq!(directed("SQL(TARGETDB=DB2 BEHAVIOR=ANSI)"), ("+0001 +0387 +0006\n".into(), Ok(0)));
    assert_eq!(directed("SQL(TARGETDB=DB2 BEHAVIOR=OPTIMIZED DESCRIBEDTREC)"), ("+0001 +0387 +0006\n".into(), Ok(0)));
    // An explicit DESCRIBEDTCHAR or DESCRIBEDTREC wins over a later BEHAVIOR: only OPTIMIZED sets DESCRIBEDTCHAR
    // (GUID-158F8CE2), and DESCRIBEDTREC overrides it (GUID-D9FDAD96).
    assert_eq!(directed("SQL(DESCRIBEDTREC TARGETDB=DB2 BEHAVIOR=OPTIMIZED)"), ("+0001 +0387 +0006\n".into(), Ok(0)));
    assert_eq!(directed("SQL(DESCRIBEDTCHAR TARGETDB=DB2 BEHAVIOR=ANSI)"), ("+0001 +0385 +0010\n".into(), Ok(0)));
    let noticed: Vec<String> = cobaltite_interp::reached().reached.iter().map(|r| r.notice.code.clone()).collect();
    assert_eq!(noticed, ["USQ074"]);
    // DESCRIBEVARCHARPICX, the default, and DESCRIBEVARCHAR49 (GUID-56744C9F, GUID-AE7E4012) for a VARCHAR column.
    let varchar = date.replace("(B BIGINT, D DATE)", "(B BIGINT, D DATE, V VARCHAR(12))").replace("SELECT D FROM", "SELECT V FROM");
    let directed = |directive: &str| with_sql_directive(directive, &toml, &varchar);
    assert_eq!(directed("SQL(DESCRIBEVARCHAR49)"), ("+0001 +0449 +0012\n".into(), Ok(0)));
    assert_eq!(directed("SQL(DESCRIBEVARCHARPICX)"), ("+0001 +0453 +0012\n".into(), Ok(0)));
    assert_eq!(directed("SQL(DESCRIBEVARCHAR49 DESCRIBEVARCHARPICX)"), ("+0001 +0453 +0012\n".into(), Ok(0)));
    assert!(cobaltite_interp::reached().reached.is_empty());
    // Not done yet, at every level, before the SQLDA is touched: a binary column, one longer than
    // SQLLEN PIC S9(4) COMP-5 holds, and a DECIMAL whose precision does not go into a byte.
    let column = |definition: &str| {
        format!(
            "SQL{{CONNECT 'cobaltite' IDENTIFIED BY 'cobaltite'}} SQL{{CREATE TEMPORARY TABLE CBL_ODBC_DY (X {definition})}}
            MOVE 'SELECT X FROM CBL_ODBC_DY' TO Q. MOVE 5 TO SQLN MOVE 0 TO SQLD. SQL{{PREPARE S1 FROM :Q}} SQL{{DESCRIBE S1 INTO :SQLDA}}
            DISPLAY SQLD. SQL{{ROLLBACK}}."
        )
    };
    for (definition, why) in [
        ("BYTEA", "DESCRIBE of the column x, a binary column"),
        ("VARCHAR(40000)", "DESCRIBE of the column x, of 40000 characters, more than SQLLEN PIC S9(4) COMP-5 holds"),
        ("NUMERIC(300, 2)", "DESCRIBE of the column x, whose precision 300 or scale 2 does not go into a byte of SQLLEN"),
    ] {
        let (out, result) = with_unspecified("unguaranteed", || odbc_outcome(&toml, &column(definition), &c));
        assert_eq!(out, "", "{definition}");
        assert!(result.as_ref().unwrap_err().contains(&format!("not supported with a database through ODBC yet: {why}")), "{definition}: {result:?}");
    }
}

/// DESCRIBE BIND VARIABLES FOR through ODBC: "information about input parameters is returned in the
/// SQLDA rather than information about results columns" (DESCRIBE, HRDBRHESQL0C of Visual COBOL
/// 11.0, elf1742952514882 in English), as SQLDescribeParam gives them: SQLD the number of the parameters, SQLTYPE and SQLLEN of
/// each (BKDBDBDATAS019, HRDBRHESQL18), 0 for a statement which has none. No page gives SQLNAME of a
/// parameter (HRDBRHESQL18 names only columns), which is left open with the rest of USQ074: refused
/// by default before the SQLDA is touched, and at `unguaranteed` the position, as for a derived
/// column. SELECT LIST FOR is DESCRIBE, the columns.
#[test]
fn describe_bind_variables_through_odbc_hrdbrhesql0c() {
    let Some(c) = odbc_connection("describe_bind_variables_through_odbc_hrdbrhesql0c") else { return };
    let toml = format!("[database]\nkind = \"postgresql\"\nconnect = \"{c}\"");
    let procedure = "SQL{CONNECT 'cobaltite' IDENTIFIED BY 'cobaltite'} SQL{CREATE TEMPORARY TABLE CBL_ODBC_DB (K INTEGER NOT NULL, P NUMERIC(7,2))}
        MOVE 'SELECT K FROM CBL_ODBC_DB WHERE K = ? AND P > ?' TO Q. MOVE 5 TO SQLN. SQL{PREPARE S1 FROM :Q}
        SQL{DESCRIBE SELECT LIST FOR S1 INTO :SQLDA} DISPLAY SQLD ' ' SQLTYPE(1) ' ' SQLNAMEC(1)(1:SQLNAMEL(1)).
        MOVE 9 TO SQLD. SQL{DESCRIBE BIND VARIABLES FOR S1 INTO :SQLDA} DISPLAY SQLCODE ' ' SQLD.
        PERFORM VARYING N FROM 1 BY 1 UNTIL N > SQLD DISPLAY SQLTYPE(N) ' ' SQLLEN(N) ' ' SQLNAMEC(N)(1:SQLNAMEL(N)) END-PERFORM.
        MOVE 'DELETE FROM CBL_ODBC_DB' TO Q. SQL{PREPARE S2 FROM :Q} SQL{DESCRIBE BIND VARIABLES FOR S2 INTO :SQLDA} DISPLAY SQLD.
        SQL{ROLLBACK}.";
    cobaltite_rules::unspecified::take_reached();
    let (out, result) = odbc_outcome(&toml, procedure, &c);
    assert_eq!(out, "+0001 +0496 k\n");
    let failed = result.unwrap_err();
    assert!(failed.contains("SQLNAME of an input parameter of DESCRIBE BIND VARIABLES FOR, which no page gives (HRDBRHESQL0C, HRDBRHESQL18)"), "{failed}");
    assert!(failed.contains(&unspecified_text("USQ074", None)), "{failed}");
    // psqlODBC gives the parameter of the NUMERIC(7,2) column as NUMERIC(28,6), 28 * 256 + 6, and does not
    // know whether a parameter can be NULL, so SQLTYPE is odd (USQ074).
    let expected = "+0001 +0496 k\n+0000000000 +0002\n+0497 +0004 1\n+0485 +7174 2\n+0000\n";
    assert_eq!(with_unspecified("USQ074=unguaranteed", || odbc_outcome(&toml, procedure, &c)), (expected.into(), Ok(0)));
    let noticed: Vec<String> = cobaltite_interp::reached().reached.iter().map(|r| r.notice.code.clone()).collect();
    assert_eq!(noticed, ["USQ074"]);
}

/// USQ063: EXECUTE of a prepared statement which returns a result set, which the pages say cannot
/// be executed so, and not what happens then (EXECUTE, xhp1742952515067, and PREPARE,
/// jmt1742952515913, of Visual COBOL 12.0). Refused by default before the driver executes it; at
/// `unguaranteed` the result set is discarded as by EXECUTE IMMEDIATE, +1 when it gave a row
/// (ezh1742952515167), with the warning.
#[test]
fn execute_of_a_query_through_odbc_usq063() {
    let Some(c) = odbc_connection("execute_of_a_query_through_odbc_usq063") else { return };
    let toml = format!("[database]\nkind = \"postgresql\"\nconnect = \"{c}\"");
    let procedure = "SQL{CONNECT 'cobaltite' IDENTIFIED BY 'cobaltite'}
        MOVE 'SELECT 1 WHERE 1 = ?' TO Q. SQL{PREPARE S1 FROM :Q} DISPLAY SQLCODE.
        MOVE 1 TO N. SQL{EXECUTE S1 USING :N} DISPLAY SQLCODE.
        MOVE 2 TO N. SQL{EXECUTE S1 USING :N} DISPLAY SQLCODE.
        SQL{CONNECT RESET}.";
    cobaltite_rules::unspecified::take_reached();
    let (out, result) = odbc_outcome(&toml, procedure, &c);
    assert_eq!(out, "+0000000000\n");
    let failed = result.unwrap_err();
    assert!(failed.contains("not supported: EXECUTE of the prepared statement S1, which returns a result set of 1 columns, as the pages say that only statements which do not return results can be executed so (xhp1742952515067"), "{failed}");
    assert!(failed.contains(&unspecified_text("USQ063", None)), "{failed}");
    let (out, result) = with_unspecified("USQ063=unguaranteed", || odbc_outcome(&toml, procedure, &c));
    assert_eq!((out.as_str(), result), ("+0000000000\n+0000000001\n+0000000000\n", Ok(0)));
    let noticed: Vec<String> = cobaltite_interp::reached().reached.iter().map(|r| r.notice.code.clone()).collect();
    assert_eq!(noticed, ["USQ063"]);
}

/// USQ064: dynamic SQL with what the pages say it cannot have, and not what happens then (PREPARE,
/// jmt1742952515913; EXECUTE IMMEDIATE, ezh1742952515167; EXECUTE, xhp1742952515067; OPEN,
/// xth1742952515813, of Visual COBOL 12.0): a host variable, SELECT INTO or a comment in the text of
/// PREPARE, a parameter marker in that of EXECUTE IMMEDIATE, and USING with other than one host
/// variable for each parameter marker. Refused by default before the driver is asked; at
/// `unguaranteed` the text and the host variables go to the driver as they are, with the warning, and
/// the program gets what psqlODBC answers: an error (-10000) for a host variable, a parameter
/// marker of EXECUTE IMMEDIATE and too few host variables; one more is not used.
#[test]
fn dynamic_sql_through_odbc_usq064() {
    let Some(c) = odbc_connection("dynamic_sql_through_odbc_usq064") else { return };
    let toml = format!("[database]\nkind = \"postgresql\"\nconnect = \"{c}\"");
    let connect = "SQL{CONNECT 'cobaltite' IDENTIFIED BY 'cobaltite'} ";
    let page = "and no page says what happens then: ";
    for (procedure, fragment, unguaranteed) in [
        ("MOVE 'SELECT 1 WHERE 1 = :N' TO Q. SQL{PREPARE S1 FROM :Q} DISPLAY SQLCODE.", "PREPARE of a text with a host variable, as the text of PREPARE \"cannot contain host variables or comments\"", "-0000010000\n"),
        ("MOVE 'SELECT 1 INTO CBL_ODBC_L' TO Q. SQL{PREPARE S1 FROM :Q} DISPLAY SQLCODE.", "PREPARE of a text with SELECT INTO", "+0000000000\n"),
        ("MOVE 'SELECT 1 -- one' TO Q. SQL{PREPARE S1 FROM :Q} DISPLAY SQLCODE.", "PREPARE of a text with a comment", "+0000000000\n"),
        ("MOVE 'DELETE FROM CBL_ODBC_L WHERE K = ?' TO Q. SQL{EXECUTE IMMEDIATE :Q} DISPLAY SQLCODE.", "EXECUTE IMMEDIATE of a text with a parameter marker, as EXECUTE IMMEDIATE \"cannot contain input parameter markers or host variables\"", "-0000010000\n"),
        ("MOVE 'SELECT 1 WHERE 1 = ?' TO Q. SQL{PREPARE S1 FROM :Q} SQL{DECLARE C1 CURSOR FOR S1} SQL{OPEN C1} DISPLAY SQLCODE.", "OPEN with 0 host variables in USING for a prepared statement with 1 parameter markers", "-0000010000\n"),
        ("SQL{CREATE TEMPORARY TABLE CBL_ODBC_L (K INTEGER)} MOVE 'DELETE FROM CBL_ODBC_L WHERE K = ?' TO Q. SQL{PREPARE S1 FROM :Q} MOVE 1 TO N. SQL{EXECUTE S1 USING :N, :I} DISPLAY SQLCODE.", "EXECUTE with 2 host variables in USING for a prepared statement with 1 parameter markers", "+0000000100\n"),
    ] {
        let procedure = format!("{connect}{procedure} SQL{{ROLLBACK}} SQL{{CONNECT RESET}}.");
        let (out, result) = odbc_outcome(&toml, &procedure, &c);
        assert_eq!(out, "", "{procedure}");
        let failed = result.unwrap_err();
        assert!(failed.contains(&format!("not supported: {fragment}")) && failed.contains(page), "{procedure}: {failed}");
        assert!(failed.contains(&unspecified_text("USQ064", None)), "{failed}");
        let (out, result) = with_unspecified("USQ064=unguaranteed", || odbc_outcome(&toml, &procedure, &c));
        assert_eq!((out.as_str(), result), (unguaranteed, Ok(0)), "{procedure}");
    }
}

/// USQ065: EXECUTE, and OPEN of a cursor of a prepared statement, while the current connection is
/// another than the one where PREPARE prepared it: no page says at which of the two it runs
/// (PREPARE jmt1742952515913, EXECUTE xhp1742952515067, OPEN xth1742952515813 of Visual COBOL 12.0;
/// DECLARE CURSOR HRDBRHESQL08, SET CONNECTION HRDBRHESQL0W of 11.0). Refused at every level, as no
/// value is recorded, before the driver is asked; at the connection of PREPARE both run.
#[test]
fn prepared_at_another_connection_through_odbc_usq065() {
    let Some(c) = odbc_connection("prepared_at_another_connection_through_odbc_usq065") else { return };
    let toml = format!("[database]\nkind = \"postgresql\"\nconnect = \"{c}\"");
    let prepare = "SQL{CONNECT 'cobaltite' IDENTIFIED BY 'cobaltite'}
        MOVE 'SELECT 1' TO Q. SQL{PREPARE S1 FROM :Q} SQL{DECLARE C1 CURSOR FOR S1}
        MOVE 'CREATE TEMPORARY TABLE CBL_ODBC_J (K INTEGER)' TO Q. SQL{PREPARE S2 FROM :Q} DISPLAY SQLCODE.";
    for (then, verb) in [("SQL{OPEN C1}", "OPEN of the statement S1"), ("SQL{EXECUTE S2}", "EXECUTE of the statement S2")] {
        let procedure = format!("{prepare} SQL{{CONNECT USING :CS AS C2}} {then} DISPLAY SQLCODE.");
        let place = format!("not supported: {verb}, which was prepared at the connection DEFAULT, while the current connection is C2, as no page says at which of the two it runs (PREPARE jmt1742952515913");
        for level in [None, Some("USQ065=unguaranteed")] {
            let (out, result) = match level {
                None => odbc_outcome(&toml, &procedure, &c),
                Some(l) => with_unspecified(l, || odbc_outcome(&toml, &procedure, &c)),
            };
            assert_eq!(out, "+0000000000\n", "{procedure}");
            let failed = result.unwrap_err();
            assert!(failed.contains(&place), "{failed}");
            assert!(failed.contains(&unspecified_text("USQ065", level)), "{failed}");
        }
    }
    let here = format!("{prepare} SQL{{OPEN C1}} DISPLAY SQLCODE. SQL{{EXECUTE S2}} DISPLAY SQLCODE. SQL{{ROLLBACK}} SQL{{CONNECT RESET}}.");
    assert_eq!(odbc_outcome(&toml, &here, &c), ("+0000000000\n+0000000000\n+0000000000\n".into(), Ok(0)));
}

/// SET CONNECTION through ODBC makes the connection which it names, by a name, DEFAULT or a host
/// variable, the current one, where the statements after it go (SET CONNECTION, yfj1742952516683 of
/// Visual COBOL 12.0, HRDBRHESQL0W of 11.0): a temporary table of C2 is not seen at DEFAULT. After
/// CONNECT RESET of the current connection while DEFAULT is open, it chooses one again. A name of no
/// connection is the point USQ072, refused by default before anything runs: -19701 and -19702 are both for a program which "refers
/// to a connection which does not exist", each with "Connection name not found" among its texts, and
/// no page says which one comes (SQLCODE Values, hqm1742952528237); at unguaranteed it is -19701.
#[test]
fn set_connection_through_odbc_yfj1742952516683() {
    let Some(c) = odbc_connection("set_connection_through_odbc_yfj1742952516683") else { return };
    let toml = format!("[database]\nkind = \"postgresql\"\nconnect = \"{c}\"");
    let procedure = "SQL{CONNECT 'cobaltite' IDENTIFIED BY 'cobaltite'}
        SQL{CONNECT USING :CS AS C2}
        SQL{CREATE TEMPORARY TABLE CBL_ODBC_K (K INTEGER)}
        SQL{INSERT INTO CBL_ODBC_K VALUES (2)} DISPLAY SQLCODE.
        SQL{SET CONNECTION DEFAULT} DISPLAY SQLCODE.
        SQL{SELECT K INTO :N FROM CBL_ODBC_K} DISPLAY SQLCODE ' ' SQLSTATE.
        SQL{ROLLBACK}
        MOVE 'c2' TO Q. SQL{SET CONNECTION :Q} DISPLAY SQLCODE.
        SQL{SELECT K INTO :N FROM CBL_ODBC_K} DISPLAY SQLCODE ' ' N.
        SQL{ROLLBACK} SQL{CONNECT RESET}
        SQL{SET CONNECTION DEFAULT} DISPLAY SQLCODE.
        SQL{SELECT 1 INTO :N} DISPLAY SQLCODE ' ' N.
        SQL{CONNECT RESET}.";
    let expected = "+0000000000\n+0000000000\n-0000010000 42P01\n+0000000000\n+0000000000 +0002\n+0000000000\n+0000000000 +0001\n";
    assert_eq!(odbc_outcome(&toml, procedure, &c), (expected.into(), Ok(0)));
    // USQ072: refused by default before anything runs; at unguaranteed -19701 with the warning of
    // the point, and the current connection stays as it was.
    let none = "DISPLAY 'BEFORE'. SQL{SET CONNECTION C9} DISPLAY SQLCODE.";
    let one = "SQL{CONNECT 'cobaltite' IDENTIFIED BY 'cobaltite'} DISPLAY 'BEFORE'. SQL{SET CONNECTION C9} DISPLAY SQLCODE. SQL{SELECT 1 INTO :N} DISPLAY SQLCODE ' ' N. SQL{CONNECT RESET}.";
    for (procedure, accepted) in [(none, "BEFORE\n-0000019701\n"), (one, "BEFORE\n-0000019701\n+0000000000 +0001\n")] {
        for level in [None, Some("USQ072=unguaranteed")] {
            let (out, result) = match level {
                None => odbc_outcome(&toml, procedure, &c),
                Some(l) => with_unspecified(l, || odbc_outcome(&toml, procedure, &c)),
            };
            if level.is_some() {
                assert_eq!((out.as_str(), result), (accepted, Ok(0)), "{procedure}");
                continue;
            }
            assert_eq!(out, "BEFORE\n", "{procedure}");
            let failed = result.unwrap_err();
            assert!(failed.contains("not supported: SET CONNECTION to C9, which is no connection, as -19701 and -19702 are both for a program which \"refers to a connection which does not exist\"") && failed.contains("hqm1742952528237"), "{failed}");
            assert!(failed.contains(&unspecified_text("USQ072", level)), "{failed}");
        }
    }
}

/// A cursor declared STATIC or KEYSET through ODBC asks the driver for that scroll option before its
/// query runs (DECLARE CURSOR, vrs1742952484075 of Visual COBOL 12.0), and FETCH NEXT, PRIOR, FIRST
/// and LAST go where they say; where there is no row, "SQLCODE is set to 100 and SQLSTATE is set to
/// 02000" (FETCH, wyi1742952484157 of 12.0, HRDBRHESQL0I of 11.0). Refused before the query runs:
/// one which scrolls by BEHAVIOR without a scroll option (FOR UPDATE, HRDBRHSQLO08), whose KEYSET or
/// DYNAMIC is not passed yet; SENSITIVE and INSENSITIVE; FETCH ABSOLUTE, which the page of FETCH
/// does not have; and a scroll option which the driver does not take as it is (DYNAMIC with
/// psqlODBC), as the pages do not say what OpenESQL does then. SCROLL "selects a scroll option, other
/// than FORWARD, that is supported by the driver", of which psqlODBC has KEYSET and STATIC: which one, no
/// page says, the point USQ079, refused by default, at unguaranteed KEYSET with the warning.
#[test]
fn scrollable_cursors_through_odbc_wyi1742952484157() {
    let Some(c) = odbc_connection("scrollable_cursors_through_odbc_wyi1742952484157") else { return };
    let toml = format!("[database]\nkind = \"postgresql\"\nconnect = \"{c}\"");
    let table = "SQL{CONNECT 'cobaltite' IDENTIFIED BY 'cobaltite'}
        SQL{CREATE TEMPORARY TABLE CBL_ODBC_L (K INTEGER)}
        SQL{INSERT INTO CBL_ODBC_L VALUES (1), (2), (3)}";
    for option in ["STATIC", "KEYSET"] {
        let procedure = format!(
            "{table}
            SQL{{DECLARE C1 {option} CURSOR FOR SELECT K FROM CBL_ODBC_L ORDER BY K}}
            SQL{{OPEN C1}} DISPLAY SQLCODE.
            SQL{{FETCH LAST C1 INTO :N}} DISPLAY SQLCODE ' ' N.
            SQL{{FETCH PRIOR C1 INTO :N}} DISPLAY SQLCODE ' ' N.
            SQL{{FETCH FIRST C1 INTO :N}} DISPLAY SQLCODE ' ' N.
            SQL{{FETCH PRIOR C1 INTO :N}} DISPLAY SQLCODE ' ' SQLSTATE.
            SQL{{FETCH NEXT C1 INTO :N}} DISPLAY SQLCODE ' ' N.
            SQL{{FETCH LAST C1 INTO :N}} SQL{{FETCH C1 INTO :N}} DISPLAY SQLCODE ' ' SQLSTATE.
            SQL{{CLOSE C1}} SQL{{ROLLBACK}} SQL{{CONNECT RESET}}."
        );
        let expected = "+0000000000\n+0000000000 +0003\n+0000000000 +0002\n+0000000000 +0001\n+0000000100 02000\n+0000000000 +0001\n+0000000100 02000\n";
        assert_eq!(odbc_outcome(&toml, &procedure, &c), (expected.into(), Ok(0)), "{option}");
    }
    let yet = "not supported with a database through ODBC yet: ";
    for (declare, then, fragment) in [
        ("DECLARE C4 STATIC CURSOR FOR SELECT K FROM CBL_ODBC_L", "SQL{OPEN C4} DISPLAY SQLCODE. SQL{FETCH ABSOLUTE 2 C4 INTO :N}", "FETCH other than FETCH NEXT, PRIOR, FIRST or LAST of one row"),
    ] {
        let procedure = format!("{table} SQL{{{declare}}} DISPLAY 'BEFORE'. {then}.");
        let (out, result) = odbc_outcome(&toml, &procedure, &c);
        let shown = if then.contains("DISPLAY") { "BEFORE\n+0000000000\n" } else { "BEFORE\n" };
        assert_eq!(out, shown, "{declare}");
        let failed = result.unwrap_err();
        assert!(failed.contains(&format!("{yet}{fragment}")), "{declare}: {failed}");
    }
    // USQ079: psqlODBC supports KEYSET and STATIC (SQL_SCROLL_OPTIONS), of which SCROLL picks one.
    let scroll = format!(
        "{table} SQL{{DECLARE C5 SCROLL CURSOR FOR SELECT K FROM CBL_ODBC_L ORDER BY K}} DISPLAY 'BEFORE'.
        SQL{{OPEN C5}} DISPLAY SQLCODE. SQL{{FETCH LAST C5 INTO :N}} DISPLAY SQLCODE ' ' N. SQL{{FETCH PRIOR C5 INTO :N}} DISPLAY SQLCODE ' ' N.
        SQL{{CLOSE C5}} SQL{{ROLLBACK}} SQL{{CONNECT RESET}}."
    );
    for level in [None, Some("USQ079=measured")] {
        let (out, result) = match level {
            None => odbc_outcome(&toml, &scroll, &c),
            Some(l) => with_unspecified(l, || odbc_outcome(&toml, &scroll, &c)),
        };
        assert_eq!(out, "BEFORE\n", "{level:?}");
        let failed = result.unwrap_err();
        assert!(failed.contains("not supported: SCROLL with a driver which supports KEYSET and STATIC, as SCROLL \"selects a scroll option, other than FORWARD, that is supported by the driver\"") && failed.contains("vrs1742952484075"), "{failed}");
        assert!(failed.contains(&unspecified_text("USQ079", level)), "{failed}");
    }
    cobaltite_rules::unspecified::take_reached();
    let ran = with_unspecified("USQ079=unguaranteed", || odbc_outcome(&toml, &scroll, &c));
    assert_eq!(ran, ("BEFORE\n+0000000000\n+0000000000 +0003\n+0000000000 +0002\n".into(), Ok(0)));
    let noticed: Vec<String> = cobaltite_interp::reached().reached.iter().map(|r| r.notice.code.clone()).collect();
    assert_eq!(noticed, ["USQ079"]);
    // psqlODBC gives another cursor type for SQL_CURSOR_DYNAMIC (01S02), and does not take
    // SQL_ATTR_CURSOR_SENSITIVITY (HYC00): refused before the query runs.
    for (option, said) in [("DYNAMIC", "SQL_ATTR_CURSOR_TYPE = SQL_CURSOR_DYNAMIC, for DYNAMIC, as it does not take that as it is (SQLSTATE 01S02"), ("INSENSITIVE STATIC", "SQL_ATTR_CURSOR_SENSITIVITY = SQL_INSENSITIVE, for INSENSITIVE, as it does not take that as it is (SQLSTATE HYC00"), ("SENSITIVE KEYSET", "SQL_ATTR_CURSOR_SENSITIVITY = SQL_SENSITIVE, for SENSITIVE, as it does not take that as it is (SQLSTATE HYC00")] {
        let procedure = format!("{table} SQL{{DECLARE C6 {option} CURSOR FOR SELECT K FROM CBL_ODBC_L}} DISPLAY 'BEFORE'. SQL{{OPEN C6}} DISPLAY SQLCODE.");
        let (out, result) = odbc_outcome(&toml, &procedure, &c);
        assert_eq!(out, "BEFORE\n", "{option}");
        let failed = result.unwrap_err();
        assert!(failed.contains(&format!("not supported: a cursor which the driver is asked for {said}")) && failed.contains("vrs1742952484075"), "{option}: {failed}");
    }
}

/// As [`odbc_outcome`], with `$SET {directive}` before the program, with the rules of Micro Focus.
fn odbc_directive_outcome(directive: &str, toml: &str, procedure: &str, connection: &str) -> (String, Result<i32, String>) {
    let cs = format!("01 CS PIC X(200) VALUE '{connection};Uid=cobaltite;Pwd=cobaltite'.");
    let source = format!("$SET {directive}\n{}", source(procedure).replace(SQLCA, OPEN_ESQL_SQLCA).replace("01 C PIC -(4)9.", &format!("01 C PIC -(4)9. {cs} 01 UP PIC 9(5) COMP-3. 01 OUT PIC X(1000).")));
    MICRO_FOCUS.with(|m| m.set(true));
    let (out, result, _) = open_esql(|| outcome(toml, &source));
    MICRO_FOCUS.with(|m| m.set(false));
    (out, result)
}

/// A cursor through ODBC is opened with the type and the concurrency which BEHAVIOR and its primitive
/// directives give it, "standard ODBC types": an updatable one UPD_CURSOR and UPD_CONCURRENCY, by
/// default KEYSET and LOCK, a read only one RO_CURSOR, by default FORWARD (HRDBRHSQLO08,
/// BKDBDBESQL08F004, BKDBDBESQL08F005, BKDBDBESQL08F006); the concurrency of DECLARE CURSOR wins, and
/// OPTIMISTIC is the optimistic one which the driver supports, OPTCC with psqlODBC (DECLARE CURSOR,
/// vrs1742952484075 of Visual COBOL 12.0). Refused before the query runs: what the driver changes
/// (psqlODBC takes no SQL_CONCUR_LOCK), FF and IC_FH of SQL Server, FASTFORWARD, a concurrency of
/// DECLARE CURSOR without a scroll option, and what BEHAVIOR=UNOPTIMIZED makes scroll.
#[test]
fn cursors_through_odbc_by_behavior_hrdbrhsqlo08() {
    let Some(c) = odbc_connection("cursors_through_odbc_by_behavior_hrdbrhsqlo08") else { return };
    let toml = format!("[database]\nkind = \"postgresql\"\nconnect = \"{c}\"");
    let table = "SQL{CONNECT 'cobaltite' IDENTIFIED BY 'cobaltite'}
        SQL{CREATE TEMPORARY TABLE CBL_ODBC_B (K INTEGER)}
        SQL{INSERT INTO CBL_ODBC_B VALUES (1), (2), (3)}";
    let scrolls = |declare: &str| {
        format!(
            "{table} SQL{{{declare}}}
            SQL{{OPEN C1}} DISPLAY SQLCODE.
            SQL{{FETCH LAST C1 INTO :N}} DISPLAY SQLCODE ' ' N.
            SQL{{FETCH PRIOR C1 INTO :N}} DISPLAY SQLCODE ' ' N.
            SQL{{CLOSE C1}} SQL{{ROLLBACK}} SQL{{CONNECT RESET}}."
        )
    };
    let expected = "+0000000000\n+0000000000 +0003\n+0000000000 +0002\n";
    let update = "DECLARE C1 CURSOR FOR SELECT K FROM CBL_ODBC_B FOR UPDATE";
    // A cursor neither FOR UPDATE nor FOR READ ONLY is updatable with ANSI.
    let neither = "DECLARE C1 CURSOR FOR SELECT K FROM CBL_ODBC_B";
    for directive in ["SQL(TARGETDB=DB2 BEHAVIOR=ANSI UPD_CURSOR=STATIC UPD_CONCURRENCY=OPTCC)", "SQL(TARGETDB=DB2 BEHAVIOR=ANSI UPD_CURSOR=STATIC UPD_CONCURRENCY=OPTIMISTIC)"] {
        assert_eq!(odbc_directive_outcome(directive, &toml, &scrolls(neither), &c), (expected.into(), Ok(0)), "{directive}");
    }
    // OPTCC of DECLARE CURSOR wins over LOCK, the default of UPD_CONCURRENCY.
    assert_eq!(odbc_directive_outcome("SQL(TARGETDB=DB2 BEHAVIOR=ANSI)", &toml, &scrolls("DECLARE C1 STATIC OPTCC CURSOR FOR SELECT K FROM CBL_ODBC_B"), &c), (expected.into(), Ok(0)));
    // psqlODBC opens an updatable cursor FOR UPDATE, and its FETCH is an error of the driver, which is
    // that of the statement: the driver adds a condition after FOR UPDATE.
    let fetched = format!("{table} SQL{{{update}}} SQL{{OPEN C1}} DISPLAY SQLCODE. SQL{{FETCH LAST C1 INTO :N}} DISPLAY SQLCODE ' ' SQLSTATE. SQL{{ROLLBACK}} SQL{{CONNECT RESET}}.");
    assert_eq!(odbc_directive_outcome("SQL(TARGETDB=DB2 BEHAVIOR=OPTIMIZED UPD_CURSOR=STATIC UPD_CONCURRENCY=OPTCC)", &toml, &fetched, &c), ("+0000000000\n-0000010000 42601\n".into(), Ok(0)));
    assert_eq!(odbc_directive_outcome("SQL(TARGETDB=DB2 BEHAVIOR=ANSI RO_CURSOR=STATIC)", &toml, &scrolls("DECLARE C1 CURSOR FOR SELECT K FROM CBL_ODBC_B FOR READ ONLY"), &c), (expected.into(), Ok(0)));
    let yet = "not supported with a database through ODBC yet: ";
    for (directive, declare, fragment) in [
        ("SQL", update, "not supported: a cursor which the driver is asked for SQL_ATTR_CONCURRENCY = SQL_CONCUR_LOCK, for LOCK, as it does not take that as it is (SQLSTATE 01S02"),
        ("SQL(TARGETDB=DB2 BEHAVIOR=OPTIMIZED UPD_CURSOR=STATIC)", update, "not supported: a cursor which the driver is asked for SQL_ATTR_CONCURRENCY = SQL_CONCUR_LOCK, for LOCK"),
        ("SQL(TARGETDB=DB2 BEHAVIOR=OPTIMIZED UPD_CURSOR=STATIC UPD_CONCURRENCY=OPTCCVAL)", update, "not supported: a cursor which the driver is asked for SQL_ATTR_CONCURRENCY = SQL_CONCUR_VALUES, for OPTCCVAL"),
        ("SQL(TARGETDB=DB2 BEHAVIOR=OPTIMIZED RO_CURSOR=FF)", "DECLARE C1 CURSOR FOR SELECT K FROM CBL_ODBC_B", &format!("{yet}RO_CURSOR=FF or IC_FH, cursors of SQL Server (BKDBDBESQL08F004)")),
        ("SQL(TARGETDB=DB2 BEHAVIOR=OPTIMIZED RO_CURSOR=IC_FH)", "DECLARE C1 CURSOR FOR SELECT K FROM CBL_ODBC_B", &format!("{yet}RO_CURSOR=FF or IC_FH")),
        ("SQL", "DECLARE C1 FORWARD FASTFORWARD CURSOR FOR SELECT K FROM CBL_ODBC_B", &format!("{yet}FASTFORWARD, a cursor of SQL Server (vrs1742952484075)")),
        ("SQL", "DECLARE C1 LOCK CURSOR FOR SELECT K FROM CBL_ODBC_B", &format!("{yet}a cursor declared LOCK without SCROLL, KEYSET, DYNAMIC, STATIC or FORWARD, as no page says whether UPD_CURSOR of BEHAVIOR then chooses its type (HRDBRHSQLO08)")),
        ("SQL(TARGETDB=DB2 BEHAVIOR=UNOPTIMIZED)", "DECLARE C1 CURSOR FOR SELECT K FROM CBL_ODBC_B", &format!("{yet}a cursor which BEHAVIOR=UNOPTIMIZED makes updatable and scroll")),
    ] {
        let procedure = format!("{table} SQL{{{declare}}} DISPLAY 'BEFORE'. SQL{{OPEN C1}} DISPLAY SQLCODE.");
        let (out, result) = odbc_directive_outcome(directive, &toml, &procedure, &c);
        assert_eq!(out, "BEFORE\n", "{directive} {declare}");
        let failed = result.unwrap_err();
        assert!(failed.contains(fragment), "{directive} {declare}: {failed}");
    }
}

/// Each value of RO_CURSOR, UPD_CURSOR and UPD_CONCURRENCY (BKDBDBESQL08F004, BKDBDBESQL08F005,
/// BKDBDBESQL08F006) and each concurrency of DECLARE CURSOR (vrs1742952484075 of Visual COBOL 12.0) is
/// asked of the driver, which runs it or is refused where psqlODBC changes it or does not take it.
/// With kind = "sqlserver" (here over psqlODBC) an updatable cursor is DYNAMIC, which psqlODBC changes,
/// and a read only one without RO_CURSOR is refused, as its default is "FORWARD or IC_FH" (HRDBRHSQLO08)
/// and IC_FH is FORWARD with MARS (BKDBDBESQL08F004). A cursor of a prepared statement is updatable by the
/// text of its query as one written in the program is. CURRENT OF in a literal makes no positioned UPDATE.
#[test]
fn cursor_types_and_concurrencies_through_odbc_bkdbdbesql08f004() {
    let Some(c) = odbc_connection("cursor_types_and_concurrencies_through_odbc_bkdbdbesql08f004") else { return };
    let table = "SQL{CONNECT 'cobaltite' IDENTIFIED BY 'cobaltite'}
        SQL{CREATE TEMPORARY TABLE CBL_ODBC_T (K INTEGER)}
        SQL{INSERT INTO CBL_ODBC_T VALUES (1), (2), (3)}";
    let ran = "+0000000000\n+0000000000 +0001\n";
    // psqlODBC opens an updatable KEYSET or FORWARD cursor with 01S02, "cursor updatability changed": a
    // warning of the driver, +1 (fne1742952527671).
    let warned = "+0000000001\n+0000000000 +0001\n";
    let yet = "not supported with a database through ODBC yet: ";
    let several = "SCROLL with a driver which supports KEYSET and STATIC";
    let dynamic = "a cursor which the driver is asked for SQL_ATTR_CURSOR_TYPE = SQL_CURSOR_DYNAMIC, for DYNAMIC, as it does not take that as it is (SQLSTATE 01S02";
    let lock = "a cursor which the driver is asked for SQL_ATTR_CONCURRENCY = SQL_CONCUR_LOCK, for LOCK, as it does not take that as it is (SQLSTATE 01S02";
    let values = "a cursor which the driver is asked for SQL_ATTR_CONCURRENCY = SQL_CONCUR_VALUES, for OPTCCVAL, as it does not take that as it is (SQLSTATE 01S02";
    let neither = "DECLARE C1 CURSOR FOR SELECT K FROM CBL_ODBC_T";
    let update = "DECLARE C1 CURSOR FOR SELECT K FROM CBL_ODBC_T FOR UPDATE";
    let prepared = "MOVE 'SELECT K FROM CBL_ODBC_T FOR UPDATE' TO Q. SQL{PREPARE S1 FROM :Q} SQL{DECLARE C1 CURSOR FOR S1}";
    let prepared_neither = "MOVE 'SELECT K FROM CBL_ODBC_T' TO Q. SQL{PREPARE S1 FROM :Q} SQL{DECLARE C1 CURSOR FOR S1}";
    let ansi = "SQL(TARGETDB=DB2 BEHAVIOR=ANSI";
    let optimized = "SQL(TARGETDB=DB2 BEHAVIOR=OPTIMIZED";
    let cases: Vec<(&str, String, String, Result<&str, String>)> = vec![
        // UPD_CURSOR, for a cursor which ANSI makes updatable.
        ("postgresql", format!("{ansi} UPD_CURSOR=SCROLL UPD_CONCURRENCY=OPTCC)"), neither.into(), Err(format!("not supported: {several}"))),
        ("postgresql", format!("{ansi} UPD_CURSOR=KEYSET UPD_CONCURRENCY=OPTCC)"), neither.into(), Ok(warned)),
        ("postgresql", format!("{ansi} UPD_CURSOR=DYNAMIC UPD_CONCURRENCY=OPTCC)"), neither.into(), Err(format!("not supported: {dynamic}"))),
        ("postgresql", format!("{ansi} UPD_CURSOR=FORWARD UPD_CONCURRENCY=OPTCC)"), neither.into(), Ok(warned)),
        ("postgresql", format!("{ansi} UPD_CURSOR=STATIC UPD_CONCURRENCY=LOCK)"), neither.into(), Err(format!("not supported: {lock}"))),
        // RO_CURSOR, for a cursor which OPTIMIZED makes read only.
        ("postgresql", format!("{optimized} RO_CURSOR=SCROLL)"), neither.into(), Err(format!("not supported: {several}"))),
        ("postgresql", format!("{optimized} RO_CURSOR=FORWARD)"), neither.into(), Ok(ran)),
        ("postgresql", format!("{optimized} RO_CURSOR=DYNAMIC)"), neither.into(), Err(format!("not supported: {dynamic}"))),
        ("postgresql", format!("{optimized} RO_CURSOR=KEYSET)"), neither.into(), Ok(ran)),
        // The concurrency of DECLARE CURSOR.
        ("postgresql", "SQL".into(), "DECLARE C1 STATIC LOCKCC CURSOR FOR SELECT K FROM CBL_ODBC_T".into(), Err(format!("not supported: {lock}"))),
        ("postgresql", "SQL".into(), "DECLARE C1 STATIC OPTIMISTIC CURSOR FOR SELECT K FROM CBL_ODBC_T".into(), Ok(ran)),
        ("postgresql", "SQL".into(), "DECLARE C1 STATIC OPTCCVAL CURSOR FOR SELECT K FROM CBL_ODBC_T".into(), Err(format!("not supported: {values}"))),
        ("postgresql", "SQL".into(), "DECLARE C1 STATIC READ ONLY CURSOR FOR SELECT K FROM CBL_ODBC_T".into(), Ok(ran)),
        // SQL Server.
        ("sqlserver", "SQL".into(), update.into(), Err(format!("not supported: {dynamic}"))),
        ("sqlserver", "SQL".into(), neither.into(), Err(format!("{yet}a read only cursor with kind = \"sqlserver\" without RO_CURSOR, whose default is \"FORWARD or IC_FH\" (HRDBRHSQLO08)"))),
        ("sqlserver", format!("{optimized} RO_CURSOR=FORWARD)"), neither.into(), Ok(ran)),
        // A cursor of a prepared statement, as the same cursor written in the program.
        ("postgresql", "SQL".into(), format!("SQL{{{update}}}"), Err(format!("not supported: {lock}"))),
        ("postgresql", "SQL".into(), prepared.into(), Err(format!("not supported: {lock}"))),
        ("postgresql", format!("{ansi} UPD_CURSOR=STATIC)"), prepared_neither.into(), Err(format!("not supported: {lock}"))),
        ("postgresql", format!("{ansi} UPD_CURSOR=STATIC UPD_CONCURRENCY=OPTCC)"), prepared_neither.into(), Ok(ran)),
        ("postgresql", "SQL".into(), prepared_neither.into(), Ok(ran)),
        ("postgresql", "SQL(TARGETDB=DB2 BEHAVIOR=UNOPTIMIZED)".into(), prepared_neither.into(), Err(format!("{yet}a cursor which BEHAVIOR=UNOPTIMIZED makes updatable and scroll"))),
    ];
    for (kind, directive, declare, expected) in cases {
        let toml = format!("[database]\nkind = \"{kind}\"\nconnect = \"{c}\"");
        let declare = if declare.starts_with("DECLARE") { format!("SQL{{{declare}}}") } else { declare };
        let procedure = format!(
            "{table} {declare} DISPLAY 'BEFORE'. SQL{{OPEN C1}} DISPLAY SQLCODE. SQL{{FETCH C1 INTO :N}} DISPLAY SQLCODE ' ' N.
            SQL{{UPDATE CBL_ODBC_T SET K = 9 WHERE CURRENT OF C1}} SQL{{CLOSE C1}} SQL{{ROLLBACK}} SQL{{CONNECT RESET}}."
        );
        let (out, result) = odbc_directive_outcome(&directive, &toml, &procedure, &c);
        match expected {
            Ok(shown) => {
                assert_eq!((out, result), (format!("BEFORE\n{shown}"), Ok(0)), "{kind} {directive} {declare}");
            }
            Err(fragment) => {
                assert_eq!(out, "BEFORE\n", "{kind} {directive} {declare}");
                let failed = result.unwrap_err();
                assert!(failed.contains(&fragment), "{kind} {directive} {declare}: {failed}");
            }
        }
    }
    // CURRENT OF in a literal: a searched UPDATE, of no row here.
    let toml = format!("[database]\nkind = \"postgresql\"\nconnect = \"{c}\"");
    let literal = format!("{table} SQL{{UPDATE CBL_ODBC_T SET K = 4 WHERE 'CURRENT OF X' = 'Y'}} DISPLAY SQLCODE. SQL{{ROLLBACK}} SQL{{CONNECT RESET}}.");
    assert_eq!(odbc_outcome(&toml, &literal, &c), ("+0000000100\n".into(), Ok(0)));
}

/// The check of a definition with kind = "mysql" (`definitions_commit_with_mysql_through_odbc_usq055`) on
/// the paths which came after it. MySQL commits what is open "in the current session" ("Statements That
/// Cause an Implicit Commit", 15.3.3 of the MySQL 8.4 Reference Manual), and each connection is a session:
/// - SET CONNECTION sends nothing to the server, so it is no statement of that list; the check follows the
///   connection which it makes current (SET CONNECTION, yfj1742952516683 of Visual COBOL 12.0).
/// - OPEN of a cursor which scrolls runs a query, which is not in the list either, but which may have
///   changed rows, as one which does not scroll.
/// - A positioned UPDATE or DELETE is not in the list; what it changed is of the connection of its
///   cursor, where it runs (UPDATE (Positioned), bmh1742952517431), not of the current one.
#[test]
fn mysql_definitions_through_odbc_on_cursor_and_connection_paths_usq055() {
    let Some(c) = odbc_connection("mysql_definitions_through_odbc_on_cursor_and_connection_paths_usq055") else { return };
    let c = format!("{c};UseDeclareFetch=1;Fetch=1");
    let toml = format!("[database]\nkind = \"mysql\"\nconnect = \"{c}\"");
    let connect = "SQL{CONNECT USING :CS AS C2} SQL{CONNECT 'cobaltite' IDENTIFIED BY 'cobaltite'} MOVE 'c2' TO Q.";
    let pending = "a definition with kind = \"mysql\" after changes which no COMMIT or ROLLBACK ended, on the connection DEFAULT";
    let maybe = "a definition with kind = \"mysql\" after statements which no COMMIT or ROLLBACK ended and which may have changed rows, on the connection DEFAULT";
    // Changes at DEFAULT do not stop a definition at C2, but stop one at DEFAULT again.
    let switched = format!(
        "{connect} SQL{{CREATE TABLE CBL_ODBC_MS (K INTEGER)}} SQL{{INSERT INTO CBL_ODBC_MS VALUES (1)}}
        SQL{{SET CONNECTION :Q}} SQL{{CREATE TABLE CBL_ODBC_MU (K INTEGER)}} DISPLAY SQLCODE.
        SQL{{SET CONNECTION DEFAULT}} SQL{{CREATE INDEX CBL_ODBC_MSI ON CBL_ODBC_MS (K)}} DISPLAY 'NOT REFUSED'."
    );
    // A cursor which scrolls: its query may have changed rows.
    let scrolled = format!(
        "{connect} SQL{{CREATE TABLE CBL_ODBC_MS (K INTEGER)}} SQL{{DECLARE C1 STATIC CURSOR FOR SELECT K FROM CBL_ODBC_MS}}
        SQL{{OPEN C1}} DISPLAY SQLCODE. SQL{{CREATE INDEX CBL_ODBC_MSI ON CBL_ODBC_MS (K)}} DISPLAY 'NOT REFUSED'."
    );
    // A positioned UPDATE while C2 is current changes DEFAULT, where its cursor is: a definition at C2
    // runs, one at DEFAULT is refused after changes, not after a query which may have changed rows.
    let positioned = format!(
        "{connect} SQL{{CREATE TEMPORARY TABLE CBL_ODBC_MP (K INTEGER)}} SQL{{INSERT INTO CBL_ODBC_MP VALUES (1)}} SQL{{COMMIT}}
        SQL{{DECLARE c1 CURSOR FOR SELECT K FROM CBL_ODBC_MP}} SQL{{OPEN c1}} SQL{{FETCH c1 INTO :N}}
        SQL{{SET CONNECTION :Q}} SQL{{UPDATE CBL_ODBC_MP SET K = 2 WHERE CURRENT OF c1}} DISPLAY SQLCODE ' ' SQLERRD(3).
        SQL{{CREATE TABLE CBL_ODBC_MU (K INTEGER)}} DISPLAY SQLCODE.
        SQL{{SET CONNECTION DEFAULT}} SQL{{CREATE INDEX CBL_ODBC_MSI ON CBL_ODBC_MS (K)}} DISPLAY 'NOT REFUSED'."
    );
    for (procedure, shown, fragment) in [(&switched, "+0000000000\n", pending), (&scrolled, "+0000000000\n", maybe), (&positioned, "+0000000000 +0000000001\n+0000000000\n", pending)] {
        let (out, result) = odbc_directive_outcome("SQL(CURSORCASE)", &toml, procedure, &c);
        assert_eq!(out, shown, "{procedure}");
        let failed = result.unwrap_err();
        assert!(failed.contains(&format!("not supported with a database through ODBC yet: {fragment}")), "{procedure}: {failed}");
    }
}

/// A positioned UPDATE or DELETE through ODBC goes to the driver as it is written, with the cursor name
/// of ODBC that of the COBOL cursor (UPDATE (Positioned) bmh1742952517431, DELETE (Positioned)
/// fut1742952514698 of Visual COBOL 12.0), at the connection of the cursor for the statement only
/// (the same pages; FETCH wyi1742952484157). psqlODBC does positioned statements only with
/// UseDeclareFetch, where it declares a cursor of PostgreSQL of that name, which PostgreSQL folds to
/// lower case where the statement does not quote it: so with CURSORCASE a cursor written in lower case
/// works, and C1 with NOCURSORCASE is the error of the driver ("Not all drivers provide support for
/// positioned update"). Refused before the driver runs it: a cursor which is not open, and one written
/// in lower case with NOCURSORCASE.
#[test]
fn positioned_update_through_odbc_bmh1742952517431() {
    let Some(c) = odbc_connection("positioned_update_through_odbc_bmh1742952517431") else { return };
    let c = format!("{c};UseDeclareFetch=1;Fetch=1");
    let toml = format!("[database]\nkind = \"postgresql\"\nconnect = \"{c}\"");
    let table = "SQL{CONNECT USING :CS AS C2}
        SQL{CONNECT 'cobaltite' IDENTIFIED BY 'cobaltite'}
        SQL{CREATE TEMPORARY TABLE CBL_ODBC_P (K INTEGER, V VARCHAR(5))}
        SQL{INSERT INTO CBL_ODBC_P VALUES (1, 'a'), (2, 'b'), (3, 'c')}";
    let cased = format!(
        "{table} SQL{{DECLARE c1 CURSOR FOR SELECT K FROM CBL_ODBC_P}}
        SQL{{OPEN c1}} SQL{{FETCH c1 INTO :N}} SQL{{FETCH c1 INTO :N}} DISPLAY SQLCODE ' ' N.
        MOVE 'c2' TO Q. SQL{{SET CONNECTION :Q}}
        SQL{{UPDATE CBL_ODBC_P SET V = 'x' WHERE CURRENT OF c1}} DISPLAY SQLCODE ' ' SQLERRD(3).
        SQL{{FETCH c1 INTO :N}} DISPLAY SQLCODE ' ' N.
        SQL{{DELETE FROM CBL_ODBC_P WHERE CURRENT OF c1}} DISPLAY SQLCODE ' ' SQLERRD(3).
        SQL{{SET CONNECTION DEFAULT}} SQL{{CLOSE c1}}
        SQL{{SELECT V INTO :NAME FROM CBL_ODBC_P WHERE K = 2}} DISPLAY SQLCODE ' ' NAME.
        SQL{{SELECT COUNT(*) INTO :N FROM CBL_ODBC_P}} DISPLAY SQLCODE ' ' N.
        SQL{{ROLLBACK}} SQL{{SET CONNECTION :Q}}
        SQL{{SELECT K INTO :N FROM CBL_ODBC_P WHERE K = 1}} DISPLAY SQLCODE ' ' SQLSTATE.
        SQL{{ROLLBACK}} SQL{{CONNECT RESET ALL}}."
    );
    // The UPDATE and the DELETE ran at DEFAULT, where the table is, while C2 was current; C2 has no
    // such table.
    let expected = "+0000000000 +0002\n+0000000000 +0000000001\n+0000000000 +0003\n+0000000000 +0000000001\n+0000000000 x    \n+0000000000 +0002\n-0000010000 42P01\n";
    assert_eq!(odbc_directive_outcome("SQL(CURSORCASE)", &toml, &cased, &c), (expected.into(), Ok(0)));
    // NOCURSORCASE, the default: the cursor name of ODBC is C1, which PostgreSQL does not find for
    // the unquoted C1 of the statement.
    let upper = format!(
        "{table} SQL{{DECLARE C1 CURSOR FOR SELECT K FROM CBL_ODBC_P}}
        SQL{{OPEN C1}} SQL{{FETCH C1 INTO :N}}
        SQL{{UPDATE CBL_ODBC_P SET V = 'x' WHERE CURRENT OF C1}} DISPLAY SQLCODE ' ' SQLSTATE.
        SQL{{ROLLBACK}} SQL{{CONNECT RESET ALL}}."
    );
    assert_eq!(odbc_outcome(&toml, &upper, &c), ("-0000010000 34000\n".into(), Ok(0)));
    let refused = |procedure: &str, fragment: &str| {
        let (out, result) = odbc_outcome(&toml, &format!("{table} {procedure}"), &c);
        assert_eq!(out, "BEFORE\n", "{procedure}");
        let failed = result.unwrap_err();
        assert!(failed.contains(fragment), "{procedure}: {failed}");
    };
    refused(
        "SQL{DECLARE C1 CURSOR FOR SELECT K FROM CBL_ODBC_P} DISPLAY 'BEFORE'. SQL{UPDATE CBL_ODBC_P SET V = 'x' WHERE CURRENT OF C1} DISPLAY SQLCODE.",
        "not supported: UPDATE WHERE CURRENT OF the cursor C1, which is not open, as the pages of OpenESQL do not give its SQLCODE (UPDATE (Positioned) bmh1742952517431",
    );
    refused(
        "SQL{DECLARE c1 CURSOR FOR SELECT K FROM CBL_ODBC_P} SQL{OPEN c1} SQL{FETCH c1 INTO :N} DISPLAY 'BEFORE'. SQL{DELETE FROM CBL_ODBC_P WHERE CURRENT OF c1} DISPLAY SQLCODE.",
        "not supported: DELETE WHERE CURRENT OF the cursor C1, whose DECLARE CURSOR writes its name in lower case, with NOCURSORCASE",
    );
}

/// A program with PREPROCESS(cobsql) of Micro Focus and no binary item runs as one of Pro*COBOL with the options
/// between END-C and ENDP (qfm1742952511753), here END_OF_FETCH=100 (Pro*COBOL Programmer's Guide 26ai, 14-14), which
/// the CLI passes as OracleOptions: no row gives SQLCODE 100 in place of 1403. It runs as the same program without the
/// directive does with that option (cobaltite-cli tests/input.rs `cobsql_runs_with_its_options` for the CLI).
#[test]
fn cobsql_end_of_fetch() {
    let lines = format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{}\n01 NAME PIC X(5).\nPROCEDURE DIVISION.\n    EXEC SQL SELECT NAME INTO :NAME FROM CUST END-EXEC.\n    DISPLAY NAME '/' SQLCODE.\n    EXEC SQL SELECT NAME INTO :NAME FROM OTHER END-EXEC.\n    DISPLAY SQLCODE.\n    STOP RUN.", SQLCA.replace("\n    ", "\n"));
    // One entry or statement a line, in columns 8 and on.
    let fixed: String = lines.lines().flat_map(|l| l.split(". ")).map(|part| format!("       {}.\n", part.trim_end().trim_end_matches('.'))).collect();
    let model = |source: &str| {
        let parser = CobolParser::new(ParserConfig { format: SourceFormat::FIXED, ..Default::default() }).unwrap();
        let results = parser.parse_string(source);
        assert!(results.valid, "{:?}\n{source}", results.errors);
        let mut rules = (*cobaltite_semantics::Rules::of(cobaltite_semantics::Dialect::MicroFocus)).clone();
        rules.run.shown = Some(cobaltite_rules::Shown::Readable);
        let oracle = OracleOptions { end_of_fetch: 100, ..Default::default() };
        cobaltite_semantics::analyze(&results.tree.unwrap(), cobaltite_semantics::Options { rules: rules.into(), pro_cobol: true, oracle, ..cobaltite_semantics::Options::of(cobaltite_semantics::Dialect::MicroFocus) })
    };
    let toml = description("[[sql]]\nstatement = 'SELECT NAME INTO ... FROM CUST'\nrows = [['ABC']]\n[[sql]]\nstatement = 'SELECT NAME INTO ... FROM OTHER'\nrows = []\n");
    let cobsql = ran(&[model(&format!("      $SET P(cobsql) END-C END_OF_FETCH=100 ENDP\n{fixed}"))], true, Some(&toml));
    let plain = ran(&[model(&fixed)], true, Some(&toml));
    assert_eq!((cobsql.0.as_str(), &cobsql.1), (plain.0.as_str(), &Ok(0)));
    assert_eq!(cobsql.0, "ABC  /+0000000000\n+0000000100\n");
}

/// CSTOP of COBSQL, the stop run module "that performs a rollback if the application terminates abnormally", which
/// "is not available on UNIX" (kzt1742952534548), and its short name CSP, change nothing on Windows with the description
/// of the input, which keeps nothing of a run after it: a program which ends at a statement the description has no
/// answer for ends as without CSTOP and without the directive. With the database every way of running it rolls back
/// (Pro*COBOL Developer's Guide 26, 3.5, 3.9; cobaltite-cli tests/oracle.rs `cstop_abnormal_end_rolls_back_kzt1742952534548`);
/// on UNIX and without a platform it is refused (cobaltite-interp tests/cobsql.rs `cobsql_cstart_cstop_by_platform`).
/// CSTART and CST (ozg1742952534466), which only change how the program is loaded and are not available on UNIX
/// either, likewise.
#[test]
fn cobsql_cstop_kzt1742952534548() {
    let lines = format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{}\nPROCEDURE DIVISION.\n    DISPLAY 'BEFORE'.\n    EXEC SQL INSERT INTO T1 (A) VALUES (1) END-EXEC.\n    DISPLAY 'AFTER'.\n    STOP RUN.", SQLCA.replace("\n    ", "\n"));
    let fixed: String = lines.lines().flat_map(|l| l.split(". ")).map(|part| format!("       {}.\n", part.trim_end().trim_end_matches('.'))).collect();
    let model = |source: &str| {
        let parser = CobolParser::new(ParserConfig { format: SourceFormat::FIXED, ..Default::default() }).unwrap();
        let results = parser.parse_string(source);
        assert!(results.valid, "{:?}\n{source}", results.errors);
        let mut rules = (*cobaltite_semantics::Rules::of(cobaltite_semantics::Dialect::MicroFocus)).clone();
        rules.run.shown = Some(cobaltite_rules::Shown::Readable);
        rules.platform = Some(cobaltite_rules::Platform::Windows);
        cobaltite_semantics::analyze(&results.tree.unwrap(), cobaltite_semantics::Options { rules: rules.into(), pro_cobol: true, ..cobaltite_semantics::Options::of(cobaltite_semantics::Dialect::MicroFocus) })
    };
    let toml = description("");
    let plain = ran(&[model(&fixed)], true, Some(&toml));
    assert_eq!((plain.0.as_str(), &plain.1), ("BEFORE\n", &Err("the description of the input has no answer for INSERT INTO T1 (A) VALUES (1)".to_string())));
    for option in ["CSTOP", "CSP", "NOCSTOP", "CSTART", "CST", "NOCSTART"] {
        let cobsql = ran(&[model(&format!("      $SET P(cobsql) {option} END-C ENDP\n{fixed}"))], true, Some(&toml));
        assert_eq!((cobsql.0.as_str(), &cobsql.1), (plain.0.as_str(), &plain.1), "{option}");
    }
}

/// EXEC SQL hands its input host variables to the database: "You use input host variables to pass
/// data to the database. You use output host variables to pass data and status information from the
/// database to your program" (Pro*COBOL Programmer's Guide 10.2, 2-5). So an input host variable
/// with bytes which a shorter record left undefined ("READ statement notes" of the Enterprise COBOL
/// 6.4 Language Reference) ends the program where the statement reads it: also one in the query of
/// the cursor which OPEN opens, the text of EXECUTE IMMEDIATE, and each row of a host table which is
/// sent, as many as FOR says.
#[test]
fn undefined_bytes_in_input_host_variables() {
    let folder = std::env::temp_dir().join(format!("cobaltite-sql-{}-undefined", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let program = |procedure: &str| undefined_program(&folder, FR, "MOVE '001' TO FR-A", procedure);
    let toml = "other-files = 'environment'\nother-sql = { sqlcode = 0 }";
    let fr_b = cobaltite_ir::undefined::message("FR-B", "F");
    let (out, result, _) = outcome(toml, &program("SQL{INSERT INTO CUST VALUES (:FR-A, :FR-B)}. DISPLAY 'no'."));
    assert_eq!((out.as_str(), result), ("", Err(fr_b.clone())));
    let cursor = "SQL{DECLARE C1 CURSOR FOR SELECT X FROM T WHERE Y = :FR-B}. SQL{OPEN C1}. DISPLAY 'no'.";
    let (out, result, _) = outcome(toml, &program(cursor));
    assert_eq!((out.as_str(), result), ("", Err(fr_b.clone())));
    let (out, result, _) = outcome(toml, &program("SQL{EXECUTE IMMEDIATE :FR}. DISPLAY 'no'."));
    assert_eq!((out.as_str(), result), ("", Err(cobaltite_ir::undefined::message("FR", "F"))));
    // A host table: the record has only T(1).
    let table = |procedure: &str| undefined_program(&folder, "01 FT. 05 T PIC X(3) OCCURS 2.", "MOVE '001' TO T(1)", procedure);
    let (out, result, _) = outcome(toml, &table("SQL{INSERT INTO T VALUES (:T)}. DISPLAY 'no'."));
    assert!(out.is_empty() && result.as_ref().is_err_and(|e| e.contains("READ left it undefined") && e.starts_with('T')), "{out}{result:?}");
    let (out, result, _) = outcome(toml, &table("MOVE 1 TO N. SQL{FOR :N INSERT INTO T VALUES (:T)}. DISPLAY 'one'."));
    assert_eq!((out.as_str(), result), ("one\n", Ok(0)));
    // A VARCHAR sends as many characters as its length field says (Pro*COBOL Programmer's Guide
    // 10.2, 4-21): the record has its length and one character.
    let varchar = |procedure: &str| undefined_program(&folder, "01 VR. 49 VR-L PIC S9(4) COMP. 49 VR-T PIC X(4).", "MOVE 1 TO VR-L MOVE 'A' TO VR-T", procedure);
    let (out, result, _) = outcome(toml, &varchar("SQL{INSERT INTO T VALUES (:VR)}. DISPLAY 'one'."));
    assert_eq!((out.as_str(), result), ("one\n", Ok(0)));
    let (out, result, _) = outcome(toml, &varchar("MOVE 2 TO VR-L. SQL{INSERT INTO T VALUES (:VR)}. DISPLAY 'no'."));
    assert_eq!((out.as_str(), result), ("", Err(cobaltite_ir::undefined::message("VR", "F"))));
    // The text of a dynamic statement is checked whole, of a VARCHAR too.
    let (out, result, _) = outcome(toml, &varchar("SQL{EXECUTE IMMEDIATE :VR}. DISPLAY 'no'."));
    assert!(out.is_empty() && result.as_ref().is_err_and(|e| e.contains("READ left it undefined")), "{out}{result:?}");
    std::fs::remove_dir_all(&folder).unwrap();
}

/// What EXEC SQL puts into storage defines only those bytes, and a statement which puts nothing
/// there, as COMMIT, forgets no marks: "You use output host variables to pass data and status
/// information from the database to your program" (Pro*COBOL Programmer's Guide 10.2, 2-5). So an
/// output host variable (INTO) is not checked, and the rest of a record which READ left undefined
/// stays so after COMMIT.
#[test]
fn output_host_variables_are_not_checked_for_undefined_bytes() {
    let folder = std::env::temp_dir().join(format!("cobaltite-sql-{}-undefined-into", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let program = |procedure: &str| undefined_program(&folder, FR, "MOVE '001' TO FR-A", procedure);
    let select = format!("other-files = 'environment'\n{}", answer("select name ... from cust where ...", "rows = [['ABC']]"));
    let (out, result, _) = outcome(&select, &program("SQL{SELECT NAME INTO :FR-B FROM CUST WHERE N = :FR-A}. DISPLAY FR-B '|'."));
    assert_eq!((out.as_str(), result), ("ABC|\n", Ok(0)));
    let toml = "other-files = 'environment'\nother-sql = { sqlcode = 0 }";
    let (out, result, _) = outcome(toml, &program("SQL{COMMIT}. DISPLAY FR-A '|'. DISPLAY FR-B."));
    assert_eq!((out.as_str(), result), ("001|\n", Err(cobaltite_ir::undefined::message("FR-B", "F"))));
    std::fs::remove_dir_all(&folder).unwrap();
}

/// The record of [`undefined_program`] with two items.
const FR: &str = "01 FR. 05 FR-A PIC X(3). 05 FR-B PIC X(3).";

/// A program which writes a record of 3 bytes, after `first`, and reads it into `record`, whose record
/// area has 6 bytes, then does `procedure`.
fn undefined_program(folder: &Path, record: &str, first: &str, procedure: &str) -> String {
    let procedure = procedure.replace("SQL{", "EXEC SQL ").replace('}', " END-EXEC");
    format!(
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\nSELECT F ASSIGN TO '{}/f' FILE STATUS S.\n\
         DATA DIVISION.\nFILE SECTION.\nFD F RECORD VARYING FROM 1 TO 6 DEPENDING ON L.\n{record}\n\
         WORKING-STORAGE SECTION.\n{SQLCA}\n01 S PIC XX.\n01 L PIC 9.\n01 N PIC S9(4) COMP.\n\
         PROCEDURE DIVISION.\nOPEN OUTPUT F {first} MOVE 3 TO L WRITE {} CLOSE F OPEN INPUT F READ F.\n{procedure}\nSTOP RUN.\n",
        folder.display(),
        record.split_whitespace().nth(1).unwrap_or_default().trim_end_matches('.')
    )
}

/// Pro*COBOL: what EXEC SQL VAR ... IS RAW and IS ROWID send, with the answers of a description of the input. RAW
/// sends the bytes as they are (G 4-6), and the answers compare them as bytes: those of a text in UTF-8 match that
/// text, any bytes `{ hex = "..." }` in `with`, such as X'0102ABFF' or those of 日 in a source in Shift_JIS or
/// EUC-JP, and other bytes do not, rather than all being U+FFFD. A statement which does not compare them goes on
/// (varsend.cbl). A ROWID holds the text which a statement put into it (G 4-7; Table 4-7 on 4-14, note 6), which
/// is ASCII; other bytes are refused. The Java runtime does the same.
#[test]
fn raw_bytes_compared_as_bytes_and_rowid_as_ascii_g_4_6() {
    let program = |declarations: &str, procedure: &str| {
        let procedure = procedure.replace("SQL{", "EXEC SQL ").replace('}', " END-EXEC");
        format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{SQLCA}\n{declarations}\nPROCEDURE DIVISION.\n{procedure}\n")
    };
    let run = |toml: &str, declarations: &str, procedure: &str| {
        let (out, result, _) = outcome_for(toml, &program(declarations, procedure), true);
        (out, result)
    };
    let raw = |with: &str| format!("[[sql]]\nstatement = \"UPDATE T SET A = :VB\"\nwith = {{ VB = {with} }}\nsqlcode = 0\n");
    let send_raw = "SQL{UPDATE T SET A = :VB}. DISPLAY SQLCODE.";
    let ok = ("+0000000000\n".to_string(), Ok(0));
    assert_eq!(run(&raw("\"AB\""), "01 VB PIC X(2) VALUE \"AB\". EXEC SQL VAR VB IS RAW(2) END-EXEC.", send_raw), ok);
    assert_eq!(run(&raw("{ hex = \"4142\" }"), "01 VB PIC X(2) VALUE \"AB\". EXEC SQL VAR VB IS RAW(2) END-EXEC.", send_raw), ok);
    let bytes = "01 VB PIC X(4) VALUE X\"0102ABFF\". EXEC SQL VAR VB IS RAW(4) END-EXEC.";
    assert_eq!(run(&raw("{ hex = \"0102ABFF\" }"), bytes, send_raw), ok);
    let (_, result) = run(&raw("{ hex = \"0102ABFE\" }"), bytes, send_raw);
    let error = result.unwrap_err();
    assert!(error.starts_with("the description of the input has no answer with :VB = X'0102ABFF' for UPDATE"), "{error}");
    // Without `with` the bytes are not compared (varsend.cbl).
    let (out, result) = run("other-sql = { sqlcode = 0 }\n", bytes, send_raw);
    assert_eq!((out, result), ok);
    for (encoding, hex) in [("Shift_JIS", "93FA"), ("EUC-JP", "C6FC")] {
        let japanese = "01 VB PIC X(2) VALUE \"日\". EXEC SQL VAR VB IS RAW(2) END-EXEC.";
        assert_eq!(encoded(encoding, || run(&raw(&format!("{{ hex = \"{hex}\" }}")), japanese, send_raw)), ok, "{encoding}");
        let rowid = "[[sql]]\nstatement = \"DELETE FROM T WHERE ROWID = :RID\"\nwith = { RID = \"AAAR3sAAEAAAACXAAA\" }\nsqlcode = 0\n";
        let send_rowid = "SQL{DELETE FROM T WHERE ROWID = :RID}. DISPLAY SQLCODE.";
        assert_eq!(encoded(encoding, || run(rowid, "01 RID PIC X(20) VALUE \"AAAR3sAAEAAAACXAAA\". EXEC SQL VAR RID IS ROWID END-EXEC.", send_rowid)), ok);
        let (_, result) = encoded(encoding, || run(rowid, "01 RID PIC X(20) VALUE \"日\". EXEC SQL VAR RID IS ROWID END-EXEC.", send_rowid));
        let error = result.unwrap_err();
        assert!(error.contains(&format!("not supported: RID of ROWID has the bytes X'{hex}20")), "{encoding}: {error}");
    }
}

/// Statements after COMMIT or ROLLBACK ... RELEASE, which "logs off the database" (Pro*COBOL Programmer's Guide 10.2,
/// 3-11, 3-12), and before CONNECT: a program "must log on to Oracle before querying or manipulating data" (3-1), and no
/// page says what such a statement gives, so it is the point USQ067 (T0522), refused before anything is sent, by
/// default and with `measured` (no source: SQLLIB). `unguaranteed` gives ORA-01012 "not logged on" (Oracle Database
/// Error Messages 8.0.5 15-73, 19 and 21 72-15) and executes nothing; its text in another language of NLS_LANG is not
/// known. What only allocates or frees memory or moves values of a descriptor (Table E-2, E-3; before CONNECT in the
/// examples of 12-8, 12-6) still runs, and CONNECT logs on again. The session is that of the database of AT and of
/// the runtime context.
#[test]
fn statements_after_release_3_11_3_12() {
    let program = |procedure: &str| {
        let procedure = procedure.replace("SQL{", "EXEC SQL ").replace('}', " END-EXEC");
        let decl = "01 A-CLOB SQL-CLOB. 01 CTX1 SQL-CONTEXT. 01 N PIC S9(9) COMP. 01 AMT PIC S9(9) COMP. 01 BUF PIC X(5).
            01 USR PIC X(5) VALUE 'SCOTT'. 01 DSC PIC X(10) VALUE 'OUT'. 01 CNT PIC S9(9) COMP.";
        format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{SQLCA}\n{decl}\nPROCEDURE DIVISION.\n{procedure}\n")
    };
    let options = || Some(OracleOptions::of(&[&["DYNAMIC=ANSI".to_string()]]).unwrap());
    let run = |toml: &str, procedure: &str| {
        let (out, result, _) = outcome_with(toml, &program(procedure), options());
        (out, result)
    };
    let ok = |out: &str| (out.to_string(), Ok::<i32, String>(0));
    let toml = format!("other-sql = {{ sqlcode = 0 }}\n{}", answer("SELECT 1 INTO ...", "rows = [[1]]\nrepeat = true"));
    let place = "as COMMIT or ROLLBACK ... RELEASE logged off the database (Pro*COBOL Programmer's Guide 10.2, 3-11, 3-12) and no CONNECT followed: a program must log on before it queries or changes data (3-1), but no page says what a statement gives then";
    let refused = |toml: &str, procedure: &str, argument: Option<&str>| {
        let (out, result) = match argument {
            Some(a) => with_unspecified(a, || run(toml, procedure)),
            None => run(toml, procedure),
        };
        let failed = result.unwrap_err();
        assert_eq!(out, "", "{procedure}: {failed}");
        assert!(failed.contains(place), "{procedure}: {failed}");
        assert!(failed.ends_with(&unspecified_text("USQ067", argument)), "{procedure} {argument:?}: {failed}");
    };
    // Refused by default and with `measured`: a query, a change, dynamic SQL, a block of PL/SQL, COMMIT, a statement of
    // LOBs, also after ROLLBACK ... RELEASE.
    let after = |release: &str, statement: &str| format!("SQL{{{release}}}. SQL{{{statement}}}. DISPLAY 'NOT REFUSED'.");
    for statement in ["SELECT 1 INTO :N FROM DUAL", "UPDATE T SET A = 1", "EXECUTE IMMEDIATE 'DELETE FROM T'", "EXECUTE BEGIN NULL; END;", "COMMIT"] {
        for release in ["COMMIT WORK RELEASE", "ROLLBACK RELEASE"] {
            refused(&toml, &after(release, statement), None);
        }
        refused(&toml, &after("COMMIT WORK RELEASE", statement), Some("USQ067=measured"));
    }
    let lob = "SQL{ALLOCATE :A-CLOB}. SQL{SELECT C INTO :A-CLOB FROM T FOR UPDATE}. SQL{COMMIT WORK RELEASE}. MOVE 5 TO AMT.
        SQL{LOB READ :AMT FROM :A-CLOB INTO :BUF}. DISPLAY 'NOT REFUSED'.";
    let clob = format!("other-sql = {{ sqlcode = 0 }}\n{}", answer("SELECT C INTO ...", "rows = [['HELLO']]"));
    refused(&clob, lob, None);
    refused(&clob, lob, Some("USQ067=measured"));
    // FILE CLOSE ALL, which gave ORA-22289 in a session with no BFILE opened (T0481), is the same.
    refused(&toml, "SQL{COMMIT WORK RELEASE}. SQL{LOB FILE CLOSE ALL}. DISPLAY 'NOT REFUSED'.", None);
    // `unguaranteed`: ORA-01012, which WHENEVER and SQLCA see as an error, and nothing is executed; CONNECT logs on
    // again.
    let shown = "DISPLAY SQLCODE ' ' SQLSTATE ' ' SQLERRMC(1:SQLERRML).";
    let again = format!(
        "SQL{{COMMIT WORK RELEASE}}. SQL{{SELECT 1 INTO :N FROM DUAL}}. {shown} SQL{{LOB FILE CLOSE ALL}}. {shown}
        SQL{{CONNECT :USR IDENTIFIED BY :USR}}. SQL{{SELECT 1 INTO :N FROM DUAL}}. DISPLAY N ' ' SQLCODE."
    );
    let not_logged_on = "-0000001012 72000 ORA-01012: not logged on\n";
    assert_eq!(with_unspecified("USQ067=unguaranteed", || run(&toml, &again)), ok(&format!("{not_logged_on}{not_logged_on}+000000001 +0000000000\n")));
    let lob_read = lob.replace("DISPLAY 'NOT REFUSED'.", shown);
    assert_eq!(with_unspecified("USQ=unguaranteed", || run(&clob, &lob_read)), ok(not_logged_on));
    // Its text was not measured in another language of NLS_LANG.
    let japanese = format!("environment = {{ NLS_LANG = \"JAPANESE_JAPAN.AL32UTF8\" }}\n{toml}");
    let (out, result) = with_unspecified("USQ067=unguaranteed", || run(&japanese, &after("COMMIT WORK RELEASE", "UPDATE T SET A = 1")));
    let failed = result.unwrap_err();
    assert_eq!(out, "", "{failed}");
    assert!(failed.contains(place) && failed.ends_with("(USQ067: the text of ORA-01012 is that of the Error Messages manual, \"ORA-01012: not logged on\"; its text in JAPANESE, which NLS_LANG asks for, is not known)"), "{failed}");
    // What needs no session runs: ALLOCATE and FREE of a locator, CONTEXT ALLOCATE and FREE, the statements of
    // descriptors of ANSI dynamic SQL; then CONNECT, after which a query runs again.
    let memory = "SQL{COMMIT WORK RELEASE}. SQL{ALLOCATE :A-CLOB}. SQL{FREE :A-CLOB}. SQL{CONTEXT ALLOCATE :CTX1}. SQL{CONTEXT FREE :CTX1}.
        SQL{ALLOCATE DESCRIPTOR :DSC}. MOVE 1 TO N. SQL{SET DESCRIPTOR :DSC COUNT = :N}. SQL{GET DESCRIPTOR :DSC :CNT = COUNT}. SQL{DEALLOCATE DESCRIPTOR :DSC}.
        DISPLAY CNT ' ' SQLCODE. SQL{CONNECT :USR IDENTIFIED BY :USR}. SQL{SELECT 1 INTO :N FROM DUAL}. DISPLAY N ' ' SQLCODE.";
    assert_eq!(run(&toml, memory), ok("+000000001 +0000000000\n+000000001 +0000000000\n"));
    // The session is that of the database of AT and of the runtime context: another one is still logged on.
    let at = "SQL{DECLARE REMOTE DATABASE}. SQL{AT REMOTE COMMIT WORK RELEASE}. SQL{UPDATE T SET A = 1}. DISPLAY SQLCODE.
        SQL{AT REMOTE UPDATE T SET A = 1}. DISPLAY 'NOT REFUSED'.";
    let (out, result) = run(&toml, at);
    let failed = result.unwrap_err();
    assert_eq!(out, "+0000000000\n", "{failed}");
    assert!(failed.contains(place) && failed.ends_with(&unspecified_text("USQ067", None)), "{failed}");
    let context = "SQL{CONTEXT ALLOCATE :CTX1}. SQL{COMMIT WORK RELEASE}. SQL{CONTEXT USE :CTX1}. SQL{UPDATE T SET A = 1}. DISPLAY SQLCODE.
        SQL{CONTEXT USE DEFAULT}. SQL{UPDATE T SET A = 1}. DISPLAY 'NOT REFUSED'.";
    let (out, result) = run(&toml, context);
    let failed = result.unwrap_err();
    assert_eq!(out, "+0000000000\n", "{failed}");
    assert!(failed.contains(place), "{failed}");
    // A statement of LOBs is at the database of its AT (E-42 to E-50): RELEASE of REMOTE refuses AT REMOTE LOB FILE CLOSE ALL,
    // not FILE CLOSE ALL at the default one, which gives ORA-22289 as no BFILE was opened there (T0481); after RELEASE of
    // the default one AT REMOTE runs.
    let none_open = "-0000022289\n";
    let remote = "SQL{DECLARE REMOTE DATABASE}. SQL{AT REMOTE COMMIT WORK RELEASE}. SQL{LOB FILE CLOSE ALL}. DISPLAY SQLCODE.
        SQL{AT REMOTE LOB FILE CLOSE ALL}. DISPLAY 'NOT REFUSED'.";
    let (out, result) = run(&toml, remote);
    let failed = result.unwrap_err();
    assert_eq!(out, none_open, "{failed}");
    assert!(failed.contains(place) && failed.ends_with(&unspecified_text("USQ067", None)), "{failed}");
    let default = "SQL{DECLARE REMOTE DATABASE}. SQL{COMMIT WORK RELEASE}. SQL{AT REMOTE LOB FILE CLOSE ALL}. DISPLAY SQLCODE.";
    assert_eq!(run(&toml, default), ok(none_open));
    // FETCH and CLOSE have no AT: they are at the database of the DECLARE of their cursor (3-5). RELEASE of the default one
    // leaves a cursor at REMOTE to them, RELEASE of REMOTE does not.
    let cursor = format!("other-sql = {{ sqlcode = 0 }}\n{}", answer("AT REMOTE SELECT N FROM T2", "rows = [[5]]\nrepeat = true"));
    let fetch = |release: &str| {
        format!("SQL{{DECLARE REMOTE DATABASE}}. SQL{{AT REMOTE DECLARE C1 CURSOR FOR SELECT N FROM T2}}. SQL{{OPEN C1}}. SQL{{{release}}}.
            SQL{{FETCH C1 INTO :N}}. DISPLAY N. SQL{{CLOSE C1}}. DISPLAY SQLCODE.")
    };
    assert_eq!(run(&cursor, &fetch("COMMIT WORK RELEASE")), ok("+000000005\n+0000000000\n"));
    let (out, result) = run(&cursor, &fetch("AT REMOTE COMMIT WORK RELEASE"));
    let failed = result.unwrap_err();
    assert_eq!(out, "", "{failed}");
    assert!(failed.contains("FETCH C1 INTO :N") && failed.contains(place), "{failed}");
}

/// T0538: COMMIT or ROLLBACK ... RELEASE logs off the database and frees its cursors (Pro*COBOL Programmer's Guide
/// 10.2, 3-11, 3-12), and with Method 2 a statement has to be prepared again after the program logs off and reconnects
/// (9-10). So after CONNECT a FETCH or CLOSE of a cursor opened before RELEASE, an EXECUTE of a statement prepared
/// before it, and an OPEN of a cursor for such a statement are refused before anything is sent, with nothing shown,
/// at every level of behaviour no manual settles, as no page says what they give then. OPEN and PREPARE again make
/// them run. Only those of the database of AT and of the runtime context which RELEASE logged off are freed.
#[test]
fn cursors_and_statements_after_release_3_11_9_10() {
    let program = |procedure: &str| {
        let procedure = procedure.replace("SQL{", "EXEC SQL ").replace('}', " END-EXEC");
        let decl = "01 CTX1 SQL-CONTEXT. 01 N PIC S9(9) COMP. 01 USR PIC X(5) VALUE 'SCOTT'. 01 DSC PIC X(10) VALUE 'OUT'.";
        format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{SQLCA}\n{decl}\nPROCEDURE DIVISION.\n{procedure}\n")
    };
    let run = |procedure: &str| {
        let rows = "rows = [[5]]\nrepeat = true";
        let toml = format!("other-sql = {{ sqlcode = 0 }}\n{}{}", answer("SELECT N FROM T2", rows), answer("AT REMOTE SELECT N FROM T2", rows));
        let options = OracleOptions::of(&[&["DYNAMIC=ANSI".to_string()]]).unwrap();
        let (out, result, _) = outcome_with(&toml, &program(procedure), Some(options));
        (out, result)
    };
    let ok = |out: &str| (out.to_string(), Ok::<i32, String>(0));
    let freed = "before COMMIT or ROLLBACK ... RELEASE, which frees the cursors and the prepared statements of the database (Pro*COBOL Programmer's Guide 10.2, 3-11; a statement must be prepared again after the program logs on again, 9-10), but no page says what a statement of them gives then";
    let refused = |procedure: &str, statement: &str, what: &str| {
        for argument in [None, Some("USQ=unguaranteed"), Some("USQ=measured")] {
            let (out, result) = match argument {
                Some(a) => with_unspecified(a, || run(procedure)),
                None => run(procedure),
            };
            let failed = result.unwrap_err();
            assert_eq!(out, "", "{procedure} {argument:?}: {failed}");
            assert_eq!(failed, format!("not supported: {statement}, as {what} {freed}"), "{procedure} {argument:?}");
        }
    };
    let connect = "SQL{CONNECT :USR IDENTIFIED BY :USR}.";
    // A cursor which COMMIT leaves open with MODE=ORACLE (CLOSE_ON_COMMIT=NO, 3-11): after COMMIT or ROLLBACK ... RELEASE and
    // CONNECT, its FETCH and CLOSE are refused; OPEN again opens it in the new session.
    let cursor = "SQL{DECLARE C1 CURSOR FOR SELECT N FROM T2}. SQL{OPEN C1}.";
    for release in ["COMMIT WORK RELEASE", "ROLLBACK WORK RELEASE"] {
        refused(&format!("{cursor} SQL{{{release}}}. {connect} SQL{{FETCH C1 INTO :N}}. DISPLAY N."), "FETCH C1 INTO :N", "the cursor C1 was open");
        refused(&format!("{cursor} SQL{{{release}}}. {connect} SQL{{CLOSE C1}}. DISPLAY SQLCODE."), "CLOSE C1", "the cursor C1 was open");
    }
    let again = format!("{cursor} SQL{{COMMIT WORK RELEASE}}. {connect} SQL{{OPEN C1}}. SQL{{FETCH C1 INTO :N}}. DISPLAY N ' ' SQLCODE.");
    assert_eq!(run(&again), ok("+000000005 +0000000000\n"));
    // A prepared statement: EXECUTE of it, and OPEN of a cursor for it, are refused until PREPARE again.
    let prepared = "SQL{PREPARE S1 FROM 'UPDATE T SET A = 1'}. SQL{COMMIT WORK RELEASE}.";
    refused(&format!("{prepared} {connect} SQL{{EXECUTE S1}}. DISPLAY SQLCODE."), "EXECUTE S1", "the statement S1 was prepared");
    let query = "SQL{DECLARE C2 CURSOR FOR S2}. SQL{PREPARE S2 FROM 'SELECT N FROM T2'}. SQL{COMMIT WORK RELEASE}.";
    refused(&format!("{query} {connect} SQL{{OPEN C2}}. DISPLAY SQLCODE."), "OPEN C2", "the statement S2 was prepared");
    let describe = format!("SQL{{ALLOCATE DESCRIPTOR :DSC}}. {query} {connect} SQL{{DESCRIBE OUTPUT S2 USING DESCRIPTOR :DSC}}. DISPLAY SQLCODE.");
    refused(&describe, "DESCRIBE OUTPUT S2 USING DESCRIPTOR :DSC", "the statement S2 was prepared");
    let again = format!("{prepared} {connect} SQL{{PREPARE S1 FROM 'UPDATE T SET A = 1'}}. SQL{{EXECUTE S1}}. DISPLAY SQLCODE.
        SQL{{PREPARE S2 FROM 'SELECT N FROM T2'}}. SQL{{DECLARE C2 CURSOR FOR S2}}. SQL{{OPEN C2}}. SQL{{FETCH C2 INTO :N}}. DISPLAY N.");
    assert_eq!(run(&again), ok("+0000000000\n+000000005\n"));
    // Before CONNECT they are still the point USQ067 (`statements_after_release_3_11_3_12`).
    let (out, result) = run(&format!("{prepared} SQL{{EXECUTE S1}}. DISPLAY SQLCODE."));
    let failed = result.unwrap_err();
    assert_eq!(out, "", "{failed}");
    assert!(failed.contains("no CONNECT followed") && failed.ends_with(&unspecified_text("USQ067", None)), "{failed}");
    // RELEASE of another database (AT) or in another runtime context frees nothing of the default one.
    let remote = "SQL{DECLARE REMOTE DATABASE}. SQL{DECLARE C1 CURSOR FOR SELECT N FROM T2}. SQL{OPEN C1}.
        SQL{PREPARE S1 FROM 'UPDATE T SET A = 1'}. SQL{AT REMOTE COMMIT WORK RELEASE}.
        SQL{FETCH C1 INTO :N}. DISPLAY N. SQL{EXECUTE S1}. DISPLAY SQLCODE.";
    assert_eq!(run(remote), ok("+000000005\n+0000000000\n"));
    let context = "SQL{CONTEXT ALLOCATE :CTX1}. SQL{DECLARE C1 CURSOR FOR SELECT N FROM T2}. SQL{OPEN C1}.
        SQL{CONTEXT USE :CTX1}. SQL{COMMIT WORK RELEASE}. SQL{CONNECT :USR IDENTIFIED BY :USR}. SQL{CONTEXT USE DEFAULT}.
        SQL{FETCH C1 INTO :N}. DISPLAY N.";
    assert_eq!(run(context), ok("+000000005\n"));
    // A cursor at REMOTE is freed by AT REMOTE ... RELEASE (T0552): after CONNECT ... AT REMOTE its FETCH and CLOSE are
    // refused, while one at the default database stays open.
    let at_remote = "SQL{DECLARE REMOTE DATABASE}. SQL{AT REMOTE DECLARE C3 CURSOR FOR SELECT N FROM T2}. SQL{OPEN C3}.
        SQL{DECLARE C1 CURSOR FOR SELECT N FROM T2}. SQL{OPEN C1}. SQL{AT REMOTE COMMIT WORK RELEASE}.
        SQL{AT REMOTE CONNECT :USR IDENTIFIED BY :USR}.";
    refused(&format!("{at_remote} SQL{{FETCH C3 INTO :N}}. DISPLAY N."), "FETCH C3 INTO :N", "the cursor C3 was open");
    refused(&format!("{at_remote} SQL{{CLOSE C3}}. DISPLAY SQLCODE."), "CLOSE C3", "the cursor C3 was open");
    assert_eq!(run(&format!("{at_remote} SQL{{FETCH C1 INTO :N}}. DISPLAY N.")), ok("+000000005\n"));
}

/// T0552: FETCH and CLOSE of a cursor of Pro*COBOL which is not open.
///
/// A CLOSE of a cursor which CLOSE, COMMIT or ROLLBACK closed is settled, and goes neither to the answers nor to the
/// database: with MODE=ORACLE (and ANSI13) it ends with 0, as "A CLOSEd cursor can be re-CLOSEd only when
/// MODE={ORACLE|ANSI13}" (Oracle Database Error Messages 19, 154-2; Programmer's Guide to the Oracle Precompilers 1.8,
/// Table 6-4: "no error"), and with MODE=ANSI or ANSI14 it is SQL-02114, SQLSTATE 24000 (the same page; Pro*COBOL
/// Programmer's Guide 10.2, 14-22, Table 8-4 on 8-24).
///
/// The rest is the point USQ077: "You cannot fetch from a closed cursor" (5-11; E-10), but no page says what a FETCH
/// then gives, nor what a CLOSE of a cursor never opened gives. Refused before anything goes to the answers, with
/// nothing shown, by default and with `measured` (no source: SQLLIB), whatever closed the cursor. `unguaranteed` goes on
/// as before. A CLOSE of a cursor never opened with MODE=ANSI is refused at every level. A FETCH of a cursor FOR UPDATE
/// which COMMIT closed is not the point: the database gives its "Fetch out of Sequence error" (3-16).
#[test]
fn statements_on_a_closed_cursor_usq077_5_11_e_10() {
    let program = |data: &str, procedure: &str| {
        let procedure = procedure.replace("SQL{", "EXEC SQL ").replace('}', " END-EXEC");
        format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{data}\nPROCEDURE DIVISION.\n{procedure}\n")
    };
    let data = format!("{SQLCA}\n01 N PIC S9(9) COMP. 01 USR PIC X(5) VALUE 'SCOTT'.");
    let run = |given: &[&str], toml: &str, data: &str, procedure: &str, argument: Option<&str>| {
        let given: Vec<String> = given.iter().map(|s| s.to_string()).collect();
        let options = OracleOptions::of(&[&given]).unwrap();
        let go = || {
            let (out, result, _) = outcome_with(toml, &program(data, procedure), Some(options));
            (out, result)
        };
        match argument {
            Some(a) => with_unspecified(a, go),
            None => go(),
        }
    };
    let toml = format!("other-sql = {{ sqlcode = 0 }}\n{}", answer("SELECT N FROM T2", "rows = [[5]]\nrepeat = true"));
    let ok = |out: &str| (out.to_string(), Ok::<i32, String>(0));
    let place = |statement: &str, why: &str| {
        format!("not supported: {statement}, as {why}: a program cannot fetch from a closed cursor (Pro*COBOL Programmer's Guide 10.2, 5-11, E-10), and no page says what such a statement gives")
    };
    let not_open = "the cursor C1 is not open: it was not opened, or its OPEN failed";
    let closed = "CLOSE closed the cursor C1";
    let committed = |by: &str| format!("{by} closed the cursor C1 as the options of the precompiler have it (3-11, 3-12, 14-11)");
    let refused = |given: &[&str], toml: &str, procedure: &str, statement: &str, why: &str, shown: &str| {
        for argument in [None, Some("USQ077=measured")] {
            let (out, result) = run(given, toml, &data, procedure, argument);
            let failed = result.unwrap_err();
            assert_eq!(out, shown, "{procedure} {argument:?}: {failed}");
            assert_eq!(failed, format!("{}{}", place(statement, why), unspecified_text("USQ077", argument)), "{procedure} {argument:?}");
        }
    };
    let declare = "SQL{DECLARE C1 CURSOR FOR SELECT N FROM T2}.";
    let fetch = "SQL{FETCH C1 INTO :N}. DISPLAY N.";
    let close = "SQL{CLOSE C1}. DISPLAY SQLCODE.";
    // FETCH of a cursor never opened, or closed by CLOSE: refused, also with an answer for it.
    let answered = format!("{toml}{}", answer("FETCH C1 ...", "sqlcode = -1001\nsqlstate = '24000'"));
    for t in [&toml, &answered] {
        refused(&[], t, &format!("{declare} {fetch}"), "FETCH C1 INTO :N", not_open, "");
        refused(&[], t, &format!("{declare} SQL{{OPEN C1}}. SQL{{CLOSE C1}}. {fetch}"), "FETCH C1 INTO :N", closed, "");
    }
    // CLOSE of a cursor never opened.
    refused(&[], &toml, &format!("{declare} {close}"), "CLOSE C1", not_open, "");
    // An OPEN which failed opened nothing.
    let failed_open = format!("other-sql = {{ sqlcode = 0 }}\n{}", answer("OPEN C1", "sqlcode = -942"));
    refused(&[], &failed_open, &format!("{declare} SQL{{OPEN C1}}. DISPLAY SQLCODE. {fetch}"), "FETCH C1 INTO :N", not_open, "-0000000942\n");
    // FETCH of a cursor closed by COMMIT or ROLLBACK with CLOSE_ON_COMMIT=YES (14-11).
    for end in ["COMMIT", "ROLLBACK"] {
        refused(&["CLOSE_ON_COMMIT=YES"], &toml, &format!("{declare} SQL{{OPEN C1}}. SQL{{{end}}}. {fetch}"), "FETCH C1 INTO :N", &committed(end), "");
    }
    // A cursor FOR UPDATE which COMMIT closed (3-11): its FETCH is not the point, but takes the answer of the Fetch out
    // of Sequence error (3-16), and without one needs it.
    let for_update = "SQL{DECLARE C1 CURSOR FOR SELECT N FROM T2 FOR UPDATE}. SQL{OPEN C1}. SQL{COMMIT}.";
    let toml_for_update = format!("other-sql = {{ sqlcode = 0 }}\n{}", answer("SELECT N FROM T2 FOR UPDATE", "rows = [[5]]"));
    let out_of_sequence = format!("{toml_for_update}{}", answer("FETCH C1 ...", "sqlcode = -1002\nsqlstate = '72000'"));
    assert_eq!(run(&[], &out_of_sequence, &data, &format!("{for_update} SQL{{FETCH C1 INTO :N}}. DISPLAY SQLCODE."), None), ok("-0000001002\n"));
    let needs = "whether the cursor C1 is still open after COMMIT depends on the database: the description of the input needs an answer for FETCH C1 INTO :N";
    assert_eq!(run(&[], &toml_for_update, &data, &format!("{for_update} {fetch}"), None), (String::new(), Err(needs.to_string())));
    // CLOSE again with MODE=ORACLE: 0, without an answer, after CLOSE, COMMIT with CLOSE_ON_COMMIT=YES, or COMMIT of a
    // cursor FOR UPDATE; OPEN opens it again.
    let zero = "+0000000000\n";
    assert_eq!(run(&[], &toml, &data, &format!("{declare} SQL{{OPEN C1}}. SQL{{CLOSE C1}}. {close} {close}"), None), ok(&zero.repeat(2)));
    assert_eq!(run(&["CLOSE_ON_COMMIT=YES"], &toml, &data, &format!("{declare} SQL{{OPEN C1}}. SQL{{COMMIT}}. {close}"), None), ok(zero));
    assert_eq!(run(&[], &toml_for_update, &data, &format!("{for_update} {close}"), None), ok(zero));
    assert_eq!(run(&["MODE=ANSI13"], &toml, &data, &format!("{declare} SQL{{OPEN C1}}. SQL{{CLOSE C1}}. {close}"), None), ok(zero));
    let again = format!("{declare} SQL{{OPEN C1}}. SQL{{CLOSE C1}}. SQL{{OPEN C1}}. {fetch} {close} {close}");
    assert_eq!(run(&[], &toml, &data, &again, None), ok(&format!("+000000005\n{zero}{zero}")));
    // After RELEASE and CONNECT a cursor closed before is one which was not opened.
    let released = format!("{declare} SQL{{OPEN C1}}. SQL{{CLOSE C1}}. SQL{{COMMIT WORK RELEASE}}. SQL{{CONNECT :USR IDENTIFIED BY :USR}}. {close}");
    refused(&[], &toml, &released, "CLOSE C1", not_open, "");
    // CLOSE again with MODE=ANSI or ANSI14: SQL-02114, SQLSTATE 24000, without an answer.
    let ansi_data = "EXEC SQL BEGIN DECLARE SECTION END-EXEC.\n01 SQLCODE PIC S9(9) COMP. 01 SQLSTATE PIC X(5). 01 N PIC S9(9) COMP.\nEXEC SQL END DECLARE SECTION END-EXEC.";
    let shown = "SQL{CLOSE C1}. DISPLAY SQLCODE ' ' SQLSTATE.";
    // SQLSTATE is not a status variable with MODE=ANSI14 (8-2), so SQLCODE alone shows it there.
    let ansi14_data = "EXEC SQL BEGIN DECLARE SECTION END-EXEC.\n01 SQLCODE PIC S9(9) COMP. 01 N PIC S9(9) COMP.\nEXEC SQL END DECLARE SECTION END-EXEC.";
    for (mode, data, shown, out) in [("MODE=ANSI", ansi_data, shown, "-000002114 24000\n"), ("MODE=ANSI14", ansi14_data, close, "-000002114\n")] {
        assert_eq!(run(&[mode], &toml, data, &format!("{declare} SQL{{OPEN C1}}. SQL{{CLOSE C1}}. {shown}"), None), ok(out), "{mode}");
        // Whether COMMIT closes it with MODE=ANSI14 alone is the point USQ080 (`cursor_after_commit_with_mode_ansi14_usq080`).
        let given = [mode, "CLOSE_ON_COMMIT=YES"];
        assert_eq!(run(&given, &toml, data, &format!("{declare} SQL{{OPEN C1}}. SQL{{COMMIT}}. {shown}"), None), ok(out), "{mode}");
    }
    assert_eq!(run(&["MODE=ANSI"], &toml, ansi_data, &format!("{declare} SQL{{OPEN C1}}. SQL{{COMMIT}}. {shown}"), None), ok("-000002114 24000\n"));
    // The settled CLOSE of a cursor which COMMIT closed closes it as CLOSE does (T0559): a FETCH after it is of a cursor
    // which CLOSE closed, and a CLOSE again is settled again.
    let committed_closed = format!("{declare} SQL{{OPEN C1}}. SQL{{COMMIT}}. SQL{{CLOSE C1}}.");
    refused(&["CLOSE_ON_COMMIT=YES"], &toml, &format!("{committed_closed} {fetch}"), "FETCH C1 INTO :N", closed, "");
    assert_eq!(run(&["CLOSE_ON_COMMIT=YES"], &toml, &data, &format!("{committed_closed} {close}"), None), ok(zero));
    assert_eq!(run(&["MODE=ANSI"], &toml, ansi_data, &format!("{committed_closed} {shown}"), None), ok("-000002114 24000\n"));
    // CLOSE of a cursor never opened with MODE=ANSI or ANSI14: refused at every level; its FETCH is the point.
    for (mode, data, shown) in [("MODE=ANSI", ansi_data, shown), ("MODE=ANSI14", ansi14_data, close)] {
        for argument in [None, Some("USQ077=unguaranteed"), Some("USQ077=measured")] {
            let (out, result) = run(&[mode], &toml, data, &format!("{declare} {shown}"), argument);
            let failed = result.unwrap_err();
            assert_eq!(out, "", "{mode} {argument:?}: {failed}");
            let why = "; with MODE=ANSI and ANSI14 a CLOSE of a closed cursor is SQL-02114 (Database Error Messages 19, 154-2), but whether one never opened is closed no page says";
            assert_eq!(failed, format!("{}{why}", place("CLOSE C1", not_open)), "{mode} {argument:?}");
        }
    }
    let (out, result) = run(&["MODE=ANSI"], &toml, ansi_data, &format!("{declare} SQL{{OPEN C1}}. SQL{{CLOSE C1}}. {fetch}"), None);
    assert_eq!((out.as_str(), result), ("", Err(format!("{}{}", place("FETCH C1 INTO :N", closed), unspecified_text("USQ077", None)))));
    // `unguaranteed`: as before, the answer is taken, and without one the statement needs it; a CLOSE of a cursor never
    // opened takes the answer of other-sql.
    let level = Some("USQ077=unguaranteed");
    let fetched = "SQL{FETCH C1 INTO :N}. DISPLAY SQLCODE ' ' SQLSTATE.";
    assert_eq!(run(&[], &answered, &data, &format!("{declare} SQL{{OPEN C1}}. SQL{{CLOSE C1}}. {fetched}"), level), ok("-0000001001 24000\n"));
    let no_answer = "the cursor C1 is not open, and the description of the input has no answer for FETCH C1 INTO :N";
    assert_eq!(run(&[], &toml, &data, &format!("{declare} {fetch}"), level), (String::new(), Err(no_answer.to_string())));
    assert_eq!(run(&[], &toml, &data, &format!("{declare} {close}"), Some("USQ=unguaranteed")), ok(zero));
    let ended = format!("{declare} SQL{{OPEN C1}}. SQL{{COMMIT}}. {fetch}");
    assert_eq!(run(&["CLOSE_ON_COMMIT=YES"], &toml, &data, &ended, level), (String::new(), Err(needs.to_string())));
    // An open cursor is not the point.
    assert_eq!(run(&[], &toml, &data, &format!("{declare} SQL{{OPEN C1}}. {fetch} {close}"), None), ok(&format!("+000000005\n{zero}")));
}

/// T0575: the point USQ080, whether COMMIT and ROLLBACK close a cursor of Pro*COBOL with MODE=ANSI14 or ISO14 and no
/// CLOSE_ON_COMMIT. "If MODE=ANSI | ANSI14 or CLOSE_ON_COMMIT=YES is used, then all explicit cursors are closed"
/// (Developer's Guide 26, 3.6, LNPCB-GUID-F6D78EC6; the same of ROLLBACK, 3.7, LNPCB-GUID-C323E4D2), but MODE=ANSI14 sets
/// CLOSE_ON_COMMIT=NO (Table 14-1, LNPCB-GUID-B8F5D2F9), which keeps them open (14.8.6, LNPCB-GUID-839B1E64). The next
/// OPEN, FETCH or CLOSE of the cursor is refused by default and with `measured` (no source: SQLLIB); with `unguaranteed`
/// the cursor is closed, as with MODE=ANSI. A CLOSE_ON_COMMIT which is given settles it, and MODE=ANSI and ANSI13 are not in
/// doubt; nor is a cursor which both readings close (FOR UPDATE, WITH HOLD at ROLLBACK, RELEASE) or keep open (WITH HOLD).
#[test]
fn cursor_after_commit_with_mode_ansi14_usq080() {
    let program = |data: &str, procedure: &str| {
        let procedure = procedure.replace("SQL{", "EXEC SQL ").replace('}', " END-EXEC");
        format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{data}\nPROCEDURE DIVISION.\n{procedure}\n")
    };
    let run = |given: &[&str], toml: &str, data: &str, procedure: &str, argument: Option<&str>| {
        let given: Vec<String> = given.iter().map(|s| s.to_string()).collect();
        let options = OracleOptions::of(&[&given]).unwrap();
        let go = || {
            let (out, result, _) = outcome_with(toml, &program(data, procedure), Some(options));
            (out, result)
        };
        match argument {
            Some(a) => with_unspecified(a, go),
            None => go(),
        }
    };
    let ok = |out: &str| (out.to_string(), Ok::<i32, String>(0));
    // SQLSTATE is not a status variable with MODE=ANSI14 (8-2), so SQLCODE alone.
    let hosts = "01 N PIC S9(9) COMP. 01 USR PIC X(5) VALUE 'SCOTT'.\nEXEC SQL END DECLARE SECTION END-EXEC.";
    let data = format!("EXEC SQL BEGIN DECLARE SECTION END-EXEC.\n01 SQLCODE PIC S9(9) COMP. {hosts}");
    let toml = format!("other-sql = {{ sqlcode = 0 }}\n{}", answer("SELECT N FROM T2 ...", "rows = [[5], [6]]\nrepeat = true"));
    let declare = "SQL{DECLARE C1 CURSOR FOR SELECT N FROM T2}.";
    let fetch = "SQL{FETCH C1 INTO :N}. DISPLAY N.";
    let close = "SQL{CLOSE C1}. DISPLAY SQLCODE.";
    let place = |statement: &str, by: &str| {
        format!("not supported: {statement}, as the pages disagree whether {by} closed the cursor C1 with MODE=ANSI14 (or ISO14) and no CLOSE_ON_COMMIT: COMMIT and ROLLBACK close all explicit cursors (Pro*COBOL Developer's Guide 26, 3.6, 3.7), but CLOSE_ON_COMMIT is NO, which keeps them open (Table 14-1, 14.8.6); CLOSE_ON_COMMIT=YES or NO settles it")
    };
    let closed_by = |by: &str| {
        format!(
            "not supported: FETCH C1 INTO :N, as {by} closed the cursor C1 as the options of the precompiler have it (3-11, 3-12, 14-11): a program cannot fetch from a closed cursor (Pro*COBOL Programmer's Guide 10.2, 5-11, E-10), and no page says what such a statement gives{}",
            unspecified_text("USQ077", None)
        )
    };
    let level = Some("USQ080=unguaranteed");
    // A data definition statement commits too (3-11).
    for (end, by) in [("COMMIT", "COMMIT"), ("ROLLBACK WORK", "ROLLBACK"), ("CREATE TABLE T3 (N NUMBER)", "CREATE")] {
        let ended = format!("{declare} SQL{{OPEN C1}}. SQL{{{end}}}.");
        for mode in ["MODE=ANSI14", "MODE=ISO14"] {
            for statement in ["OPEN C1", "FETCH C1 INTO :N", "CLOSE C1"] {
                for argument in [None, Some("USQ080=measured")] {
                    let expected = (String::new(), Err(format!("{}{}", place(statement, by), unspecified_text("USQ080", argument))));
                    let procedure = format!("{ended} SQL{{{statement}}}. DISPLAY 'NOT REFUSED'.");
                    assert_eq!(run(&[mode], &toml, &data, &procedure, argument), expected, "{mode} {end} {statement} {argument:?}");
                }
            }
            // Closed: OPEN opens it again from the first row, CLOSE is SQL-02114, FETCH is of a closed cursor (USQ077).
            assert_eq!(run(&[mode], &toml, &data, &format!("{ended} SQL{{OPEN C1}}. DISPLAY SQLCODE. {fetch}"), level), ok("+000000000\n+000000005\n"), "{mode} {end}");
            assert_eq!(run(&[mode], &toml, &data, &format!("{ended} {close}"), level), ok("-000002114\n"), "{mode} {end}");
            assert_eq!(run(&[mode], &toml, &data, &format!("{ended} {fetch}"), level), (String::new(), Err(closed_by(by))), "{mode} {end}");
            // CLOSE_ON_COMMIT given settles it (14.8.6): NO keeps the cursor on its row, YES closes it.
            let on = format!("{declare} SQL{{OPEN C1}}. {fetch} SQL{{{end}}}.");
            assert_eq!(run(&[mode, "CLOSE_ON_COMMIT=NO"], &toml, &data, &format!("{on} {fetch} {close}"), None), ok("+000000005\n+000000006\n+000000000\n"), "{mode} {end}");
            assert_eq!(run(&[mode, "CLOSE_ON_COMMIT=YES"], &toml, &data, &format!("{on} {close}"), None), ok("+000000005\n-000002114\n"), "{mode} {end}");
        }
        // MODE=ANSI closes it, ANSI13 keeps it open.
        let ansi_data = format!("EXEC SQL BEGIN DECLARE SECTION END-EXEC.\n01 SQLCODE PIC S9(9) COMP. 01 SQLSTATE PIC X(5). {hosts}");
        assert_eq!(run(&["MODE=ANSI"], &toml, &ansi_data, &format!("{ended} {close}"), None), ok("-000002114\n"), "{end}");
        let data13 = format!("{SQLCA}\nEXEC SQL BEGIN DECLARE SECTION END-EXEC.\n{hosts}");
        assert_eq!(run(&["MODE=ANSI13"], &toml, &data13, &format!("{ended} {fetch}"), None), ok("+000000005\n"), "{end}");
    }
    let run14 = |procedure: &str| run(&["MODE=ANSI14"], &toml, &data, procedure, None);
    // A COMMIT after REQUEST END, which only may have closed the cursor (26, 5.10), is the point again.
    let expected = (String::new(), Err(format!("{}{}", place("OPEN C1", "COMMIT"), unspecified_text("USQ080", None))));
    assert_eq!(run14(&format!("{declare} SQL{{OPEN C1}}. SQL{{REQUEST END}}. SQL{{COMMIT}}. SQL{{OPEN C1}}. DISPLAY 'NOT REFUSED'.")), expected);
    // Both readings agree: closed before COMMIT, FOR UPDATE, WITH HOLD, and a cursor which RELEASE freed and OPEN opens again.
    assert_eq!(run14(&format!("{declare} SQL{{OPEN C1}}. SQL{{CLOSE C1}}. SQL{{COMMIT}}. SQL{{OPEN C1}}. {fetch}")), ok("+000000005\n"));
    assert_eq!(run14(&format!("SQL{{DECLARE C1 CURSOR FOR SELECT N FROM T2 FOR UPDATE}}. SQL{{OPEN C1}}. SQL{{COMMIT}}. {close}")), ok("-000002114\n"));
    let held = "SQL{DECLARE C1 CURSOR WITH HOLD FOR SELECT N FROM T2}. SQL{OPEN C1}.";
    assert_eq!(run14(&format!("{held} SQL{{COMMIT}}. {fetch}")), ok("+000000005\n"));
    assert_eq!(run14(&format!("{held} SQL{{ROLLBACK}}. {fetch}")), (String::new(), Err(closed_by("ROLLBACK"))));
    // With CWH_SQL99=NO only CLOSE_ON_COMMIT could close a cursor WITH HOLD at ROLLBACK: the point.
    let expected = (String::new(), Err(format!("{}{}", place("FETCH C1 INTO :N", "ROLLBACK"), unspecified_text("USQ080", None))));
    assert_eq!(run(&["MODE=ANSI14", "CWH_SQL99=NO"], &toml, &data, &format!("{held} SQL{{ROLLBACK}}. {fetch}"), None), expected);
    let released = "SQL{COMMIT WORK RELEASE}. SQL{CONNECT :USR IDENTIFIED BY :USR}.";
    assert_eq!(run14(&format!("{declare} SQL{{OPEN C1}}. {released} SQL{{OPEN C1}}. {fetch}")), ok("+000000005\n"));
}

/// T0559: OPEN of a cursor of Pro*COBOL which is open.
///
/// With MODE=ORACLE it opens it again (Pro*COBOL Programmer's Guide 10.2, 14-22: "When MODE=ORACLE, you can reOPEN an open
/// cursor to avoid re-parsing"; Programmer's Guide to the Oracle Precompilers 1.8, Table 6-4: "open an already OPENed
/// cursor", "no error"), and the active set starts again. With MODE=ANSI, ANSI14 or ANSI13 it is SQL-02117 "Invalid SQL
/// Cursor usage: trying to OPEN an OPENed cursor": "An attempt was made to OPEN a cursor that was already OPENed with
/// MODE={ANSI|ANSI14|ANSI13}. An open cursor can be re-OPENed only when MODE=ORACLE" (Oracle Database Error Messages 19,
/// 154-3; 21, 158-3; Table 6-4: error -2117 with MODE=ANSI), SQLSTATE 24000 (Table 8-4 on 8-24). It goes neither to the
/// answers nor to the database, and the cursor stays open where it was. A cursor which REQUEST BEGIN may have closed
/// (Pro*COBOL Programmer's Guide 26, 5.10) is open or not: with MODE=ANSI its OPEN is refused at every level.
#[test]
fn open_of_an_open_cursor_sql_02117_table_6_4() {
    let program = |data: &str, procedure: &str| {
        let procedure = procedure.replace("SQL{", "EXEC SQL ").replace('}', " END-EXEC");
        format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{data}\nPROCEDURE DIVISION.\n{procedure}\n")
    };
    let run = |given: &[&str], toml: &str, data: &str, procedure: &str, argument: Option<&str>| {
        let given: Vec<String> = given.iter().map(|s| s.to_string()).collect();
        let options = OracleOptions::of(&[&given]).unwrap();
        let go = || {
            let (out, result, _) = outcome_with(toml, &program(data, procedure), Some(options));
            (out, result)
        };
        match argument {
            Some(a) => with_unspecified(a, go),
            None => go(),
        }
    };
    let ok = |out: &str| (out.to_string(), Ok::<i32, String>(0));
    let data = format!("{SQLCA}\n01 N PIC S9(9) COMP.");
    // One answer for the query, taken once: a second OPEN which asked for it would fail.
    let once = format!("other-sql = {{ sqlcode = 0 }}\n{}", answer("SELECT N FROM T2", "rows = [[5], [6]]"));
    let repeated = format!("other-sql = {{ sqlcode = 0 }}\n{}", answer("SELECT N FROM T2", "rows = [[5], [6]]\nrepeat = true"));
    let declare = "SQL{DECLARE C1 CURSOR FOR SELECT N FROM T2}.";
    let fetch = "SQL{FETCH C1 INTO :N}. DISPLAY N.";
    let twice = format!("{declare} SQL{{OPEN C1}}. {fetch} SQL{{OPEN C1}}.");
    // MODE=ORACLE (the default): opened again, from the first row.
    let shown = "DISPLAY SQLCODE ' ' SQLERRMC(1:SQLERRML).";
    assert_eq!(run(&[], &repeated, &data, &format!("{twice} DISPLAY SQLCODE. {fetch}"), None), ok("+000000005\n+0000000000\n+000000005\n"));
    // MODE=ANSI13, with the SQLCA: SQL-02117, and the cursor goes on where it was.
    let error = "-0000002117 SQL-02117: Invalid SQL Cursor usage: trying to OPEN an OPENed cursor\n";
    // MODE=ANSI13 implies DECLARE_SECTION=YES (Table 14-1; 14-13): N in the Declare Section.
    let data13 = format!("{SQLCA}\nEXEC SQL BEGIN DECLARE SECTION END-EXEC.\n01 N PIC S9(9) COMP.\nEXEC SQL END DECLARE SECTION END-EXEC.");
    assert_eq!(run(&["MODE=ANSI13"], &once, &data13, &format!("{twice} {shown} {fetch}"), None), ok(&format!("+000000005\n{error}+000000006\n")));
    // MODE=ANSI with SQLCODE and SQLSTATE; MODE=ANSI14 with SQLCODE alone, as SQLSTATE is not a status variable there (8-2).
    let ansi_data = "EXEC SQL BEGIN DECLARE SECTION END-EXEC.\n01 SQLCODE PIC S9(9) COMP. 01 SQLSTATE PIC X(5). 01 N PIC S9(9) COMP.\nEXEC SQL END DECLARE SECTION END-EXEC.";
    let ansi14_data = "EXEC SQL BEGIN DECLARE SECTION END-EXEC.\n01 SQLCODE PIC S9(9) COMP. 01 N PIC S9(9) COMP.\nEXEC SQL END DECLARE SECTION END-EXEC.";
    let ansi = format!("{twice} DISPLAY SQLCODE ' ' SQLSTATE. {fetch}");
    assert_eq!(run(&["MODE=ANSI"], &once, ansi_data, &ansi, None), ok("+000000005\n-000002117 24000\n+000000006\n"));
    let ansi14 = format!("{twice} DISPLAY SQLCODE. {fetch}");
    assert_eq!(run(&["MODE=ANSI14"], &once, ansi14_data, &ansi14, None), ok("+000000005\n-000002117\n+000000006\n"));
    // After CLOSE, or COMMIT (CLOSE_ON_COMMIT=YES by default with MODE=ANSI, 14-11), OPEN opens it again.
    let closed = format!("{declare} SQL{{OPEN C1}}. SQL{{CLOSE C1}}. SQL{{OPEN C1}}. {fetch}");
    assert_eq!(run(&["MODE=ANSI"], &repeated, ansi_data, &closed, None), ok("+000000005\n"));
    let committed = format!("{declare} SQL{{OPEN C1}}. SQL{{COMMIT}}. SQL{{OPEN C1}}. {fetch}");
    assert_eq!(run(&["MODE=ANSI"], &repeated, ansi_data, &committed, None), ok("+000000005\n"));
    // A cursor which REQUEST BEGIN or END may have closed (FOR UPDATE, which the rollback of REQUEST END may close, 3-12):
    // refused with MODE=ANSI, ANSI14 and ANSI13 at every level, before anything is shown.
    let for_update = format!("other-sql = {{ sqlcode = 0 }}\n{}", answer("SELECT N FROM T2 FOR UPDATE", "rows = [[5], [6]]\nrepeat = true"));
    let declare_for_update = "SQL{DECLARE C1 CURSOR FOR SELECT N FROM T2 FOR UPDATE}.";
    for request in ["REQUEST BEGIN", "REQUEST END"] {
        let maybe = format!("{declare_for_update} SQL{{OPEN C1}}. SQL{{{request}}}. SQL{{OPEN C1}}. DISPLAY 'NOT REFUSED'.");
        let why = format!("not supported: OPEN C1, as {request} may have closed the cursor C1: with MODE=ANSI, ANSI14 and ANSI13 an OPEN of an open cursor is SQL-02117 (Database Error Messages 19, 154-3), but whether the cursor is still open no page says");
        for (mode, data) in [("MODE=ANSI", ansi_data), ("MODE=ANSI14", ansi14_data), ("MODE=ANSI13", data13.as_str())] {
            for argument in [None, Some("USQ=unguaranteed")] {
                assert_eq!(run(&[mode], &for_update, data, &maybe, argument), (String::new(), Err(why.clone())), "{request} {mode} {argument:?}");
            }
        }
        // With MODE=ORACLE it is opened again.
        assert_eq!(run(&[], &for_update, &data, &maybe, None), ok("NOT REFUSED\n"), "{request}");
    }
    // A COMMIT after REQUEST BEGIN closes the cursor for certain (CLOSE_ON_COMMIT=YES with MODE=ANSI, 14-11): OPEN opens it
    // again, and CLOSE is SQL-02114.
    let begun = format!("{declare} SQL{{OPEN C1}}. SQL{{REQUEST BEGIN}}. SQL{{COMMIT}}.");
    assert_eq!(run(&["MODE=ANSI"], &repeated, ansi_data, &format!("{begun} SQL{{OPEN C1}}. DISPLAY SQLCODE ' ' SQLSTATE. {fetch}"), None), ok("+000000000 00000\n+000000005\n"));
    assert_eq!(run(&["MODE=ANSI"], &repeated, ansi_data, &format!("{begun} SQL{{CLOSE C1}}. DISPLAY SQLCODE ' ' SQLSTATE."), None), ok("-000002114 24000\n"));
}

/// OpenESQL with `$SET directive`, the data of the tests with `more` before DT, and `[database]` of `toml`.
fn odbc_with_data(directive: &str, more: &str, toml: &str, procedure: &str) -> (String, Result<i32, String>) {
    let source = format!("$SET {directive}\n{}", source(procedure).replace(SQLCA, OPEN_ESQL_SQLCA)).replace("01 DT PIC", &format!("{more} 01 DT PIC"));
    MICRO_FOCUS.with(|m| m.set(true));
    let out = outcome(toml, &source);
    MICRO_FOCUS.with(|m| m.set(false));
    (out.0, out.1)
}

/// Host tables through ODBC: INSERT and a searched UPDATE and DELETE are "executed once for each set
/// of array elements", with SQLERRD(3) "the total number of rows" (INSERT HRDBRHESQL0K, UPDATE
/// HRDBRHESQL11, DELETE HRDBRHESQL0B of Visual COBOL 11.0); no row changed by any set is 100. SELECT
/// INTO gets as many rows as the tables hold, or none with 100 (HRDBRHESQL0T). FOR :n is "the maximum
/// number of host array elements processed" of each (HRDBRHESQL0K, HRDBRHESQL11, HRDBRHESQL0B,
/// HRDBRHESQL0T) and does not go to the driver. The points, at the default and at unguaranteed:
/// USQ085, SELECT INTO which finds more rows than the elements it is for; USQ086, fewer but some; USQ087,
/// an error of the driver for one set of several (PARAMARRAY, HRDBRHSQLO0V). Refused: tables of another
/// statement, such as EXECUTE. FETCH into tables is in `fetch_into_host_tables_through_odbc_hrdbrhesql0i`.
#[test]
fn host_tables_through_odbc_hrdbrhesql0k() {
    let Some(c) = odbc_connection("host_tables_through_odbc_hrdbrhesql0k") else { return };
    let toml = format!("[database]\nkind = \"postgresql\"\nconnect = \"{c}\"");
    let table = "SQL{CONNECT 'cobaltite' IDENTIFIED BY 'cobaltite'}
        SQL{CREATE TEMPORARY TABLE CBL_ODBC_T (K INTEGER, NAME CHAR(3))}
        MOVE 1 TO NUMS(1) MOVE 2 TO NUMS(2) MOVE 3 TO NUMS(3) MOVE 'A1' TO NAMES(1) MOVE 'A2' TO NAMES(2) MOVE 'A3' TO NAMES(3)
        SQL{INSERT INTO CBL_ODBC_T VALUES (:NUMS, :NAMES)}";
    let procedure = format!(
        "{table} DISPLAY SQLCODE ' ' SQLERRD(3).
        MOVE 4 TO NUMS(1) MOVE 5 TO NUMS(2) MOVE 6 TO NUMS(3) SQL{{INSERT INTO CBL_ODBC_T VALUES (:NUMS, :NAMES)}}
        MOVE 1 TO NUMS(1) MOVE 2 TO NUMS(2) MOVE 9 TO NUMS(3) MOVE 'B1' TO NAMES(1) MOVE 'B2' TO NAMES(2) MOVE 'B9' TO NAMES(3)
        SQL{{UPDATE CBL_ODBC_T SET NAME = :NAMES WHERE K = :NUMS}} DISPLAY SQLCODE ' ' SQLERRD(3).
        MOVE 5 TO NUMS(1) MOVE 6 TO NUMS(2) SQL{{DELETE FROM CBL_ODBC_T WHERE K = :NUMS}} DISPLAY SQLCODE ' ' SQLERRD(3).
        MOVE 7 TO NUMS(1) MOVE 8 TO NUMS(2) SQL{{DELETE FROM CBL_ODBC_T WHERE K = :NUMS}} DISPLAY SQLCODE ' ' SQLSTATE ' ' SQLERRD(3).
        SQL{{SELECT K, NAME INTO :NUMS, :NAMES FROM CBL_ODBC_T WHERE K <= 3 ORDER BY K}} DISPLAY SQLCODE ' ' SQLERRD(3) ' ' NUMS(1) NAMES(1) NUMS(2) NAMES(2) NUMS(3) NAMES(3).
        SQL{{SELECT K, NAME INTO :NUMS, :NAMES FROM CBL_ODBC_T WHERE K > 100}} DISPLAY SQLCODE ' ' SQLERRD(3).
        SQL{{ROLLBACK}} SQL{{CONNECT RESET}}."
    );
    let expected = "+0000000000 +0000000003\n+0000000000 +0000000002\n+0000000000 +0000000002\n+0000000100 02000 +0000000000\n\
        +0000000000 +0000000003 +0001B1 +0002B2 +0003A3 \n+0000000100 +0000000000\n";
    assert_eq!(odbc_outcome(&toml, &procedure, &c), (expected.into(), Ok(0)));
    // FOR :n: two of the three elements, and the statement without FOR goes to the driver.
    let for_n = format!(
        "{table} MOVE 2 TO N. MOVE 7 TO NUMS(1) MOVE 8 TO NUMS(2) MOVE 9 TO NUMS(3)
        SQL{{FOR :N INSERT INTO CBL_ODBC_T VALUES (:NUMS, :NAMES)}} DISPLAY SQLCODE ' ' SQLERRD(3).
        SQL{{SELECT COUNT(*) INTO :I FROM CBL_ODBC_T WHERE K > 6}} DISPLAY I.
        MOVE 0 TO NUMS(1) NUMS(2) NUMS(3). SQL{{FOR :N SELECT K INTO :NUMS FROM CBL_ODBC_T WHERE K > 6 ORDER BY K}}
        DISPLAY SQLCODE ' ' SQLERRD(3) ' ' NUMS(1) NUMS(2) NUMS(3).
        SQL{{FOR :N UPDATE CBL_ODBC_T SET NAME = 'X' WHERE K = :NUMS}} DISPLAY SQLCODE ' ' SQLERRD(3).
        SQL{{FOR :N DELETE FROM CBL_ODBC_T WHERE K = :NUMS}} DISPLAY SQLCODE ' ' SQLERRD(3).
        SQL{{ROLLBACK}} SQL{{CONNECT RESET}}."
    );
    let expected = "+0000000000 +0000000002
+0002
+0000000000 +0000000002 +0007+0008+0000
+0000000000 +0000000002
+0000000000 +0000000002
";
    assert_eq!(odbc_outcome(&toml, &for_n, &c), (expected.into(), Ok(0)));
    let refused = |procedure: &str, level: Option<&str>| -> String {
        let run = || odbc_outcome(&toml, &format!("{table} {procedure} SQL{{ROLLBACK}}."), &c);
        let (out, result) = match level {
            Some(l) => with_unspecified(l, run),
            None => run(),
        };
        assert_eq!(out, "", "{procedure}");
        result.expect_err(procedure)
    };
    for level in [None, Some("USQ085=unguaranteed")] {
        let failed = refused("SQL{SELECT K, NAME INTO :NUMS, :NAMES FROM CBL_ODBC_T UNION ALL SELECT 4, 'A4'}", level);
        assert!(failed.contains("not supported: a SELECT INTO which finds more rows than the 3 elements of its host tables which it is for") && failed.ends_with(&unspecified_text("USQ085", level)), "{failed}");
        let failed = refused("MOVE 2 TO N. SQL{FOR :N SELECT K INTO :NUMS FROM CBL_ODBC_T WHERE K <= 3}", level);
        assert!(failed.contains("finds more rows than the 2 elements of its host tables") && failed.ends_with(&unspecified_text("USQ085", level)), "{failed}");
    }
    for level in [None, Some("USQ086=unguaranteed")] {
        let failed = refused("SQL{SELECT K, NAME INTO :NUMS, :NAMES FROM CBL_ODBC_T WHERE K < 3}", level);
        assert!(failed.contains("not supported: a SELECT INTO which finds 2 rows for the 3 elements of its host tables which it is for, as no page gives its SQLCODE then") && failed.ends_with(&unspecified_text("USQ086", level)), "{failed}");
    }
    let duplicate = "SQL{CONNECT 'cobaltite' IDENTIFIED BY 'cobaltite'} SQL{CREATE TEMPORARY TABLE CBL_ODBC_U (K INTEGER PRIMARY KEY)}
        MOVE 1 TO NUMS(1) MOVE 1 TO NUMS(2) MOVE 2 TO NUMS(3) SQL{INSERT INTO CBL_ODBC_U VALUES (:NUMS)}.";
    for level in [None, Some("USQ087=unguaranteed")] {
        let run = || odbc_outcome(&toml, duplicate, &c);
        let failed = match level {
            Some(l) => with_unspecified(l, run),
            None => run(),
        }
        .1
        .unwrap_err();
        assert!(failed.contains("not supported: an error of the driver (SQLSTATE 23505") && failed.contains("for the set 2 of 3 of the elements of the host tables") && failed.ends_with(&unspecified_text("USQ087", level)), "{failed}");
    }
    let failed = refused("SQL{CALL P(:NUMS, :NAMES)}", None);
    assert!(failed.contains("not supported with a database through ODBC yet: host tables other than those of INSERT, a searched UPDATE or DELETE, SELECT INTO, FETCH NEXT and EXECUTE"), "{failed}");
}

/// EXECUTE of a prepared INSERT, UPDATE or DELETE with host tables in USING through ODBC: executed once
/// for each set of their elements, as many as the tables have or as FOR :host_integer says, "the maximum
/// number of host array elements processed" (EXECUTE, xhp1742952515067 of Visual COBOL 12.0, HRDBRHESQL0G
/// of 11.0), as host arrays perform "multiple CALL, EXECUTE, INSERT, or UPDATE operations" (ホスト配列,
/// BKDBDBHOSTU002 of Visual COBOL 11.0); SQLERRD(3) the total, none changed 100, as for the statements
/// written in the program (`host_tables_through_odbc_hrdbrhesql0k`). One set which fails is the error of
/// the driver; an error for one set of several is the point USQ087, at the default and at unguaranteed.
/// Refused before the driver is asked: a prepared statement with a result set, or one which is not
/// INSERT, UPDATE or DELETE.
#[test]
fn execute_with_host_tables_through_odbc_xhp1742952515067() {
    let Some(c) = odbc_connection("execute_with_host_tables_through_odbc_xhp1742952515067") else { return };
    let toml = format!("[database]\nkind = \"postgresql\"\nconnect = \"{c}\"");
    let table = "SQL{CONNECT 'cobaltite' IDENTIFIED BY 'cobaltite'}
        SQL{CREATE TEMPORARY TABLE CBL_ODBC_T (K INTEGER PRIMARY KEY, NAME CHAR(3))}
        MOVE 1 TO NUMS(1) MOVE 2 TO NUMS(2) MOVE 3 TO NUMS(3) MOVE 'A1' TO NAMES(1) MOVE 'A2' TO NAMES(2) MOVE 'A3' TO NAMES(3)
        SQL{INSERT INTO CBL_ODBC_T VALUES (:NUMS, :NAMES)}";
    let procedure = format!(
        "{table}
        MOVE 'UPDATE CBL_ODBC_T SET NAME = ? WHERE K = ?' TO Q. SQL{{PREPARE S1 FROM :Q}}
        MOVE 'C1' TO NAMES(1) MOVE 'C2' TO NAMES(2) MOVE 'C9' TO NAMES(3) MOVE 9 TO NUMS(3)
        SQL{{EXECUTE S1 USING :NAMES, :NUMS}} DISPLAY SQLCODE ' ' SQLERRD(3).
        MOVE 'INSERT INTO CBL_ODBC_T VALUES (?, ?)' TO Q. SQL{{PREPARE S2 FROM :Q}}
        MOVE 7 TO NUMS(1) MOVE 8 TO NUMS(2) MOVE 9 TO NUMS(3) MOVE 2 TO N
        SQL{{FOR :N EXECUTE S2 USING :NUMS, :NAMES}} DISPLAY SQLCODE ' ' SQLERRD(3).
        SQL{{SELECT COUNT(*) INTO :I FROM CBL_ODBC_T WHERE K > 6}} DISPLAY I.
        MOVE 'DELETE FROM CBL_ODBC_T WHERE K = ?' TO Q. SQL{{PREPARE S3 FROM :Q}}
        MOVE 50 TO NUMS(1) MOVE 51 TO NUMS(2) MOVE 52 TO NUMS(3) SQL{{EXECUTE S3 USING :NUMS}} DISPLAY SQLCODE ' ' SQLSTATE ' ' SQLERRD(3).
        MOVE 7 TO NUMS(1) MOVE 8 TO NUMS(2) SQL{{EXECUTE S3 USING :NUMS}} DISPLAY SQLCODE ' ' SQLERRD(3).
        SQL{{SELECT NAME INTO :NAME FROM CBL_ODBC_T WHERE K = 2}} DISPLAY NAME.
        MOVE 1 TO N MOVE 1 TO NUMS(1) SQL{{FOR :N EXECUTE S2 USING :NUMS, :NAMES}} DISPLAY SQLCODE ' ' SQLSTATE.
        SQL{{ROLLBACK}} SQL{{CONNECT RESET}}."
    );
    let expected = "+0000000000 +0000000002\n+0000000000 +0000000002\n+0002\n+0000000100 02000 +0000000000\n+0000000000 +0000000002\nC2   \n-0000010000 23505\n";
    assert_eq!(odbc_outcome(&toml, &procedure, &c), (expected.into(), Ok(0)));
    let refused = |procedure: &str, level: Option<&str>| -> String {
        let run = || odbc_outcome(&toml, &format!("{table} {procedure} DISPLAY 'AFTER'. SQL{{ROLLBACK}}."), &c);
        let (out, result) = match level {
            Some(l) => with_unspecified(l, run),
            None => run(),
        };
        assert_eq!(out, "", "{procedure}");
        result.expect_err(procedure)
    };
    let query = "MOVE 'SELECT K FROM CBL_ODBC_T WHERE K = ?' TO Q. SQL{PREPARE S4 FROM :Q} SQL{EXECUTE S4 USING :NUMS}";
    let failed = refused(query, None);
    assert!(failed.contains("not supported with a database through ODBC yet: host tables in USING of EXECUTE of a prepared statement other than INSERT, UPDATE or DELETE without a result set"), "{failed}");
    let duplicate = "MOVE 'INSERT INTO CBL_ODBC_T VALUES (?, ?)' TO Q. SQL{PREPARE S2 FROM :Q} MOVE 4 TO NUMS(1) MOVE 2 TO NUMS(2) MOVE 5 TO NUMS(3) SQL{EXECUTE S2 USING :NUMS, :NAMES}";
    for level in [None, Some("USQ087=unguaranteed")] {
        let failed = refused(duplicate, level);
        assert!(failed.contains("not supported: an error of the driver (SQLSTATE 23505") && failed.contains("for the set 2 of 3 of the elements of the host tables") && failed.ends_with(&unspecified_text("USQ087", level)), "{failed}");
    }
}

/// The bytes of a binary column go into SQL TYPE BINARY(n), and with PICXBINARY into PIC X(n), with "no
/// data conversion": cut with SQLWARN1 when the host variable is smaller, filled with x"00" when it is
/// larger (固定長バイナリ文字列, GUID-54084BF1 of Visual COBOL 11.0); the cut is SQLCODE +1 and 01004 as
/// for a text (iaf1742952518103 of 12.0, HRDBRHESQL16 of 11.0). SQL TYPE BINARY(n) goes to the driver
/// as SQL_BINARY with all of its bytes (uie1742952528511 of 12.0). Without PICXBINARY a PIC X host
/// variable is the point USQ033 (GUID-4C913416), which has no value, so unguaranteed refuses it too.
/// The point USQ081: a cut with an indicator, of which no page says what it gets. Refused: a binary
/// column for a host variable which is neither of these.
#[test]
fn binary_columns_through_odbc_guid_54084bf1() {
    let Some(c) = odbc_connection("binary_columns_through_odbc_guid_54084bf1") else { return };
    let toml = format!("[database]\nkind = \"postgresql\"\nconnect = \"{c}\"");
    let more = "01 BIN USAGE IS SQL TYPE IS BINARY(4). 01 BIN2 USAGE IS SQL TYPE IS BINARY(2).";
    let table = "SQL{CONNECT 'cobaltite' IDENTIFIED BY 'cobaltite'}
        SQL{CREATE TEMPORARY TABLE CBL_ODBC_Y (K INTEGER, B BYTEA)}
        MOVE X\"41FF0042\" TO BIN. SQL{INSERT INTO CBL_ODBC_Y VALUES (1, :BIN)} DISPLAY SQLCODE.
        SQL{INSERT INTO CBL_ODBC_Y VALUES (2, DECODE('4142', 'hex'))}";
    let procedure = format!(
        "{table}
        SQL{{SELECT ENCODE(B, 'hex') INTO :Q FROM CBL_ODBC_Y WHERE K = 1}} DISPLAY Q(1:8).
        MOVE ALL 'Z' TO BIN. SQL{{SELECT B INTO :BIN FROM CBL_ODBC_Y WHERE K = 2}} DISPLAY SQLCODE '/' SQLWARN1 '/'.
        IF BIN = X\"41420000\" DISPLAY 'FILLED' END-IF.
        SQL{{SELECT B INTO :BIN2 FROM CBL_ODBC_Y WHERE K = 1}} DISPLAY SQLCODE ' ' SQLSTATE ' ' SQLWARN0 SQLWARN1.
        IF BIN2 = X\"41FF\" DISPLAY 'CUT' END-IF.
        SQL{{ROLLBACK}} SQL{{CONNECT RESET}}."
    );
    let expected = "+0000000000\n41ff0042\n+0000000000/ /\nFILLED\n+0000000001 01004 WW\nCUT\n";
    assert_eq!(odbc_with_data("SQL", more, &toml, &procedure), (expected.into(), Ok(0)));
    let picx = format!("{table} SQL{{SELECT B INTO :NAME FROM CBL_ODBC_Y WHERE K = 2}} IF NAME = X\"4142000000\" DISPLAY 'FILLED' END-IF. SQL{{ROLLBACK}}.");
    assert_eq!(odbc_with_data("SQL(PICXBINARY)", more, &toml, &picx), ("+0000000000\nFILLED\n".into(), Ok(0)));
    let failed = odbc_with_data("SQL", more, &toml, &picx).1.unwrap_err();
    assert!(failed.contains("without PICXBINARY its page (GUID-4C913416)") && failed.ends_with(&unspecified_text("USQ033", None)), "{failed}");
    let level = Some("USQ033=unguaranteed");
    let failed = with_unspecified("USQ033=unguaranteed", || odbc_with_data("SQL", more, &toml, &picx)).1.unwrap_err();
    assert!(failed.contains("without PICXBINARY its page (GUID-4C913416)") && failed.ends_with(&unspecified_text("USQ033", level)), "{failed}");
    let cut = format!("{table} SQL{{SELECT B INTO :BIN2:I FROM CBL_ODBC_Y WHERE K = 1}}.");
    for level in [None, Some("USQ081=unguaranteed")] {
        let run = || odbc_with_data("SQL", more, &toml, &cut);
        let failed = match level {
            Some(l) => with_unspecified(l, run),
            None => run(),
        }
        .1
        .unwrap_err();
        assert!(failed.contains("not supported: the 4 bytes of a binary column which the database gives for BIN2, which has 2 bytes and an indicator") && failed.ends_with(&unspecified_text("USQ081", level)), "{failed}");
    }
    let failed = odbc_with_data("SQL", more, &toml, &format!("{table} SQL{{SELECT B INTO :N FROM CBL_ODBC_Y WHERE K = 1}}.")).1.unwrap_err();
    assert!(failed.contains("not supported: a binary column for N, which is neither SQL TYPE BINARY nor PIC X"), "{failed}");
}

/// COMP-1 and COMP-2 in the hexadecimal format of the mainframe (the rules of IBM, which these tests
/// have without those of Micro Focus) go to the driver as SQL_DOUBLE, the nearest double to their value
/// (COMP-2 as SQL_DOUBLE, uie1742952528511 of Visual COBOL 12.0; the format is that of the program, as for
/// Pro*COBOL in `comp_1_and_comp_2_host_variables`): 0.1 in COMP-1 is X'4019999A', exactly
/// 0.10000002384185791015625, which the binary COMP-1 is not, and 0.1 in COMP-2 is X'401999999999999A',
/// the double 0.1. A floating point column comes into them as the text of the driver.
#[test]
fn hexadecimal_floating_point_through_odbc_uie1742952528511() {
    let Some(c) = odbc_connection("hexadecimal_floating_point_through_odbc_uie1742952528511") else { return };
    let toml = format!("[database]\nkind = \"postgresql\"\nconnect = \"{c}\"");
    let procedure = "SQL{CONNECT 'cobaltite' IDENTIFIED BY 'cobaltite'}
        SQL{CREATE TEMPORARY TABLE CBL_ODBC_F (K INTEGER, D DOUBLE PRECISION)}
        SQL{SELECT 0.1, 0.1 INTO :F1, :F2} DISPLAY SQLCODE.
        SQL{INSERT INTO CBL_ODBC_F VALUES (1, :F1)} SQL{INSERT INTO CBL_ODBC_F VALUES (2, :F2)} DISPLAY SQLCODE.
        SQL{SELECT COUNT(*) INTO :N FROM CBL_ODBC_F WHERE K = 1 AND D = CAST(0.10000002384185791015625 AS DOUBLE PRECISION)} DISPLAY N.
        SQL{SELECT COUNT(*) INTO :N FROM CBL_ODBC_F WHERE K = 1 AND D = CAST(CAST(0.1 AS REAL) AS DOUBLE PRECISION)} DISPLAY N.
        SQL{SELECT COUNT(*) INTO :N FROM CBL_ODBC_F WHERE K = 2 AND D = CAST(0.1 AS DOUBLE PRECISION)} DISPLAY N.
        SQL{ROLLBACK} SQL{CONNECT RESET}.";
    let cs = format!("01 CS PIC X(200) VALUE '{c};Uid=cobaltite;Pwd=cobaltite'.");
    let source = source(procedure).replace(SQLCA, OPEN_ESQL_SQLCA).replace("01 C PIC -(4)9.", &format!("01 C PIC -(4)9. {cs} 01 F1 COMP-1."));
    let (out, result, _) = open_esql(|| outcome(&toml, &source));
    assert_eq!((out.as_str(), result), ("+0000000000\n+0000000000\n+0001\n+0000\n+0001\n", Ok(0)));
}

/// SQL TYPE IS VARBINARY(n) through ODBC goes to the driver as SQL_VARBINARY with the bytes which its length item tells, as
/// they are (SQL/COBOL Data Type Mappings, uie1742952528511 of Visual COBOL 12.0; Variable-length Binary Strings,
/// tvg1742952540748, "OpenESQL does not perform data conversion"), NULL by its indicator. A binary column comes into
/// VARBINARY and LONG-VARBINARY as it is, the rest of the data x"00" and the length item the number of bytes; one longer
/// than the data is cut with SQLWARN1, +1 and 01004, as for BINARY (tvg1742952540748; fne1742952527671, iaf1742952518103).
#[test]
fn varbinary_through_odbc_tvg1742952540748() {
    let Some(c) = odbc_connection("varbinary_through_odbc_tvg1742952540748") else { return };
    let toml = format!("[database]\nkind = \"postgresql\"\nconnect = \"{c}\"");
    let procedure = "SQL{CONNECT 'cobaltite' IDENTIFIED BY 'cobaltite'}
        SQL{CREATE TEMPORARY TABLE CBL_ODBC_B (K INTEGER, B BYTEA)}
        MOVE 'AB' TO VB-VAL. MOVE LOW-VALUE TO VB-VAL(3:1). MOVE 3 TO VB-LEN.
        SQL{INSERT INTO CBL_ODBC_B VALUES (1, :VB)} DISPLAY SQLCODE.
        SQL{SELECT COUNT(*) INTO :N FROM CBL_ODBC_B WHERE B = DECODE('414200', 'hex')} DISPLAY N.
        MOVE ALL 'Q' TO LVB-VAL. SQL{SELECT B INTO :LVB FROM CBL_ODBC_B WHERE K = 1} MOVE LVB-LEN TO C.
        DISPLAY SQLCODE ' ' C ' ' LVB-VAL(1:2). IF LVB-VAL(3:3) = LOW-VALUES DISPLAY 'ZEROS' END-IF.
        SQL{SELECT B INTO :VB2 FROM CBL_ODBC_B WHERE K = 1} MOVE VB2-LEN TO C. DISPLAY SQLCODE ' ' SQLSTATE ' ' SQLWARN1 ' ' C ' ' VB2-VAL.
        MOVE -1 TO I. SQL{INSERT INTO CBL_ODBC_B VALUES (2, :VB:I)}
        SQL{SELECT COUNT(*) INTO :N FROM CBL_ODBC_B WHERE B IS NULL} DISPLAY N.
        SQL{ROLLBACK} SQL{CONNECT RESET}.";
    let data = "01 VB SQL TYPE IS VARBINARY(6). 01 VB2 SQL TYPE IS VARBINARY(2). 01 LVB SQL TYPE IS LONG-VARBINARY(5).";
    let source = source(procedure).replace(SQLCA, OPEN_ESQL_SQLCA).replace("01 C PIC -(4)9.", &format!("01 C PIC -(4)9. {data}"));
    let (out, result, _) = open_esql(|| outcome(&toml, &source));
    assert_eq!((out.as_str(), result), ("+0000000000\n+0001\n+0000000000     3 AB\nZEROS\n+0000000001 01004 W     2 AB\n+0001\n", Ok(0)));
}

/// COMP-1 goes to the driver as SQL_REAL and COMP-2 as SQL_DOUBLE, the binary value as it is, and a
/// column of the database gets into them as a number (SQL/COBOL Data Type Mappings, uie1742952528511 of
/// Visual COBOL 12.0, HRDBRHESQL13 of 11.0): 0.1 of COMP-1 is the REAL 0.1 in the database, not the
/// text 0.1, and 1/3 of the database comes back into COMP-2, and that REAL into COMP-1, and each goes to
/// it again equal; NULL goes by the indicator. Into other host variables a floating point column comes as
/// the text of the driver, as the other types do: REAL 0.1 into PIC V9(9) is .1. The point USQ088, at the
/// default and at unguaranteed: a double beyond the largest value of COMP-1 (HRDBRHESQL0T: the host
/// variable "must be compatible with the value assigned to it").
#[test]
fn floating_point_through_odbc_uie1742952528511() {
    let Some(c) = odbc_connection("floating_point_through_odbc_uie1742952528511") else { return };
    let toml = format!("[database]\nkind = \"postgresql\"\nconnect = \"{c}\"");
    let procedure = "SQL{CONNECT 'cobaltite' IDENTIFIED BY 'cobaltite'}
        SQL{CREATE TEMPORARY TABLE CBL_ODBC_F (K INTEGER, D DOUBLE PRECISION)}
        MOVE 0.1 TO F1. SQL{INSERT INTO CBL_ODBC_F VALUES (1, :F1)} DISPLAY SQLCODE.
        SQL{SELECT COUNT(*) INTO :N FROM CBL_ODBC_F WHERE D = CAST(CAST(0.1 AS REAL) AS DOUBLE PRECISION)} DISPLAY N.
        SQL{SELECT CAST(1 AS DOUBLE PRECISION) / 3 INTO :F2} DISPLAY SQLCODE.
        SQL{INSERT INTO CBL_ODBC_F VALUES (2, :F2)}
        SQL{SELECT COUNT(*) INTO :N FROM CBL_ODBC_F WHERE D = CAST(1 AS DOUBLE PRECISION) / 3} DISPLAY N.
        MOVE -1 TO I. SQL{INSERT INTO CBL_ODBC_F VALUES (3, :F2:I)}
        SQL{SELECT COUNT(*) INTO :N FROM CBL_ODBC_F WHERE D IS NULL} DISPLAY N.
        MOVE 0 TO F1. SQL{SELECT D INTO :F1 FROM CBL_ODBC_F WHERE K = 1} SQL{INSERT INTO CBL_ODBC_F VALUES (4, :F1)}
        SQL{SELECT COUNT(*) INTO :N FROM CBL_ODBC_F WHERE D = CAST(CAST(0.1 AS REAL) AS DOUBLE PRECISION)} DISPLAY N.
        SQL{ROLLBACK} SQL{CONNECT RESET}.";
    let expected = "+0000000000\n+0001\n+0000000000\n+0001\n+0001\n+0002\n";
    assert_eq!(odbc_with_data("SQL", "01 F1 COMP-1.", &toml, procedure), (expected.into(), Ok(0)));
    let connect = "SQL{CONNECT 'cobaltite' IDENTIFIED BY 'cobaltite'}";
    let text = format!("{connect} SQL{{SELECT CAST(0.1 AS REAL) INTO :FR}} DISPLAY SQLCODE ' ' FR. SQL{{CONNECT RESET}}.");
    assert_eq!(odbc_with_data("SQL", "01 F1 COMP-1. 01 FR PIC V9(9).", &toml, &text), ("+0000000000 .100000000\n".into(), Ok(0)));
    let beyond = format!("{connect} SQL{{SELECT CAST(1E300 AS DOUBLE PRECISION) INTO :F1}}.");
    for level in [None, Some("USQ088=unguaranteed")] {
        let run = || odbc_with_data("SQL", "01 F1 COMP-1.", &toml, &beyond);
        let (out, result) = match level {
            Some(l) => with_unspecified(l, run),
            None => run(),
        };
        assert_eq!(out, "");
        let failed = result.unwrap_err();
        assert!(failed.contains("not supported: the double 1e300 which the database gives for the COMP-1 host variable F1, which is beyond the largest value of COMP-1") && failed.ends_with(&unspecified_text("USQ088", level)), "{failed}");
    }
}

/// A text longer than its PIC X host variable is cut: SQLCODE +1, as "a warning flag will be set if
/// SQLCODE contains a value of +1", SQLWARN1, "data was truncated on output to a character host
/// variable" (The SQLCA Data Structure, iaf1742952518103 of Visual COBOL 12.0, HRDBRHESQL15 of 11.0),
/// and SQLSTATE 01004 (SQLSTATE 値, HRDBRHESQL16 of 11.0; +1 for class 01, fne1742952527671), by SELECT
/// INTO and FETCH. The points, at the default and at unguaranteed: USQ081, one with an indicator, of
/// which no page says what it gets; USQ082, one which is not ASCII, as no page says how a character
/// which does not fit whole is cut; USQ083, SQLERRMC then, whose message is the driver's; USQ084, a cut
/// besides another warning, as SQLSTATE 21000 of a SELECT INTO of two rows.
#[test]
fn texts_cut_through_odbc_iaf1742952518103() {
    let Some(c) = odbc_connection("texts_cut_through_odbc_iaf1742952518103") else { return };
    let toml = format!("[database]\nkind = \"postgresql\"\nconnect = \"{c}\"");
    let connect = "SQL{CONNECT 'cobaltite' IDENTIFIED BY 'cobaltite'}";
    let procedure = format!(
        "{connect}
        SQL{{SELECT 'ABCDEFGH' INTO :NAME}} DISPLAY SQLCODE ' ' SQLSTATE ' ' SQLWARN0 SQLWARN1 ' ' NAME.
        SQL{{SELECT 'ABCDE' INTO :NAME}} DISPLAY SQLCODE ' ' SQLSTATE '/' SQLWARN1 '/' NAME.
        SQL{{DECLARE C1 CURSOR FOR SELECT 'VWXYZ12'}} SQL{{OPEN C1}} SQL{{FETCH C1 INTO :NAME}} DISPLAY SQLCODE ' ' SQLSTATE ' ' SQLWARN1 ' ' NAME.
        SQL{{CLOSE C1}} SQL{{CONNECT RESET}}."
    );
    let expected = "+0000000001 01004 WW ABCDE\n+0000000000 00000/ /ABCDE\n+0000000001 01004 W VWXYZ\n";
    assert_eq!(odbc_outcome(&toml, &procedure, &c), (expected.into(), Ok(0)));
    for (code, procedure, fragment) in [
        ("USQ081", "SQL{SELECT 'ABCDEFGH' INTO :NAME:I}.", "not supported: the text of 8 bytes which the database gives for NAME, which has 5 bytes and an indicator"),
        ("USQ082", "SQL{SELECT 'ÄÖÜABC' INTO :NAME}.", "as it is not ASCII and no page says how OpenESQL cuts a character which does not fit whole"),
        ("USQ083", "SQL{SELECT 'ABCDEFGH' INTO :NAME} DISPLAY SQLERRMC.", "not supported: SQLERRMC after a value cut to fit its host variable, SQLSTATE 01004"),
        ("USQ084", "SQL{SELECT V INTO :NAME FROM (VALUES ('abcdefgh'), ('b')) AS X(V)}.", "not supported: a value cut to fit its host variable by a statement which also gives SQLCODE 1, SQLSTATE 21000"),
    ] {
        let level = format!("{code}=unguaranteed");
        for level in [None, Some(level.as_str())] {
            let run = || odbc_outcome(&toml, &format!("{connect} {procedure}"), &c);
            let (out, result) = match level {
                Some(l) => with_unspecified(l, run),
                None => run(),
            };
            assert_eq!(out, "", "{procedure}");
            assert!(result.as_ref().is_err_and(|e| e.contains(fragment) && e.ends_with(&unspecified_text(code, level))), "{procedure} {level:?}: {result:?}");
        }
    }
}

/// FETCH NEXT into host tables through ODBC (FETCH, HRDBRHESQL0I of Visual COBOL 11.0, wyi1742952484157
/// of 12.0): the next rows, as many as the elements it is for; SQLERRD(3) is "the number of rows actually
/// fetched" by this FETCH, not a running total. FOR :n is "the maximum number of host array elements
/// processed", so a larger one is the size of the tables, as for INSERT (HRDBRHESQL0K). No more rows is
/// 100 and 02000, the tables unchanged. The point USQ089, at the default and at unguaranteed, before the
/// host variables get anything: some rows, but fewer than the elements, at the end of the rows, or by an
/// error of the driver (a cursor which psqlODBC fetches row by row, UseDeclareFetch=1 and Fetch=1).
#[test]
fn fetch_into_host_tables_through_odbc_hrdbrhesql0i() {
    let Some(c) = odbc_connection("fetch_into_host_tables_through_odbc_hrdbrhesql0i") else { return };
    let toml = format!("[database]\nkind = \"postgresql\"\nconnect = \"{c}\"");
    let table = "SQL{CONNECT 'cobaltite' IDENTIFIED BY 'cobaltite'}
        SQL{CREATE TEMPORARY TABLE CBL_ODBC_F (K INTEGER, NAME CHAR(3))}
        SQL{INSERT INTO CBL_ODBC_F VALUES (1, 'A1'), (2, 'A2'), (3, 'A3'), (4, 'A4'), (5, 'A5'), (6, 'A6'), (7, 'A7')}
        SQL{DECLARE C2 CURSOR FOR SELECT K, NAME FROM CBL_ODBC_F ORDER BY K} SQL{OPEN C2}";
    let procedure = format!(
        "{table}
        SQL{{FETCH C2 INTO :NUMS, :NAMES}} DISPLAY SQLCODE ' ' SQLERRD(3) ' ' NUMS(1) NAMES(1) NUMS(3) NAMES(3).
        MOVE 5 TO N. SQL{{FOR :N FETCH C2 INTO :NUMS, :NAMES}} DISPLAY SQLCODE ' ' SQLERRD(3) ' ' NUMS(1) NAMES(1) NUMS(3) NAMES(3).
        MOVE 1 TO N. SQL{{FOR :N FETCH C2 INTO :NUMS, :NAMES}} DISPLAY SQLCODE ' ' SQLERRD(3) ' ' NUMS(1) NAMES(1) NUMS(2).
        SQL{{FETCH C2 INTO :NUMS, :NAMES}} DISPLAY SQLCODE ' ' SQLSTATE ' ' SQLERRD(3) ' ' NUMS(1).
        SQL{{CLOSE C2}} MOVE 4 TO N. SQL{{FOR :N INSERT INTO CBL_ODBC_F VALUES (:NUMS, :NAMES)}} DISPLAY SQLCODE ' ' SQLERRD(3).
        SQL{{ROLLBACK}} SQL{{CONNECT RESET}}."
    );
    let expected = "+0000000000 +0000000003 +0001A1 +0003A3 
+0000000000 +0000000003 +0004A4 +0006A6 
+0000000000 +0000000001 +0007A7 +0005
+0000000100 02000 +0000000000 +0007
+0000000000 +0000000003
";
    assert_eq!(odbc_outcome(&toml, &procedure, &c), (expected.into(), Ok(0)));
    let fewer = format!("{table} SQL{{FETCH C2 INTO :NUMS, :NAMES}} SQL{{FETCH C2 INTO :NUMS, :NAMES}} DISPLAY NUMS(1). SQL{{FETCH C2 INTO :NUMS, :NAMES}} DISPLAY 'NOT HERE'.");
    let by_rows = format!("{toml}\n").replace(&format!("connect = \"{c}\""), &format!("connect = \"{c};UseDeclareFetch=1;Fetch=1\""));
    let failing = "SQL{CONNECT 'cobaltite' IDENTIFIED BY 'cobaltite'}
        SQL{DECLARE C3 CURSOR FOR SELECT 10 / (3 - K), 'X' FROM GENERATE_SERIES(1, 3) AS G(K)} SQL{OPEN C3} DISPLAY SQLCODE.
        SQL{FETCH C3 INTO :NUMS, :NAMES} DISPLAY 'NOT HERE'.";
    for level in [None, Some("USQ089=unguaranteed")] {
        let run = |toml: &str, procedure: &str| {
            let run = || odbc_outcome(toml, procedure, &c);
            match level {
                Some(l) => with_unspecified(l, run),
                None => run(),
            }
        };
        let (out, result) = run(&toml, &fewer);
        assert_eq!(out, "+0004\n");
        let failed = result.unwrap_err();
        assert!(failed.starts_with("not supported: a FETCH into host tables of 3 elements which gets fewer rows, 1, as the page of FETCH of OpenESQL gives 100") && failed.ends_with(&unspecified_text("USQ089", level)), "{failed}");
        let (out, result) = run(&by_rows, failing);
        assert_eq!(out, "+0000000000\n");
        let failed = result.unwrap_err();
        assert!(failed.starts_with("not supported: an error of the driver (SQLSTATE 22012) after 2 rows of a FETCH into host tables of 3 elements") && failed.ends_with(&unspecified_text("USQ089", level)), "{failed}");
    }
}

/// SET OPTION DATE, TIME, DATEDELIM, TIMEDELIM, TSTAMPSEP and DETECTDATE of OpenESQL stand in place of the directives of the same
/// names from then on (SET OPTION, zao1742952516965 of Visual COBOL 12.0, HRDBRHESQL0X of 11.0; the values are those of the
/// directives DATE gxg1742952483267, TIME lnr1742952483182, DATEDELIM erg1742952523196, TIMEDELIM ica1742952526758, TSTAMPSEP
/// kih1742952526947 and DETECTDATE xcz1742952523748), with the answers of a description. DATEDELIM and TIMEDELIM stay when the
/// format changes; DEFAULT is the default of the directive where the directive did not give another; one which ends with an
/// error sets nothing.
#[test]
fn set_option_of_dates_and_times_zao1742952516965() {
    let rows = "repeat = true\nrows = [[{ date = \"2026-12-07\" }, { time = \"13:05:09\" }, { timestamp = \"2026-12-07 13:05:09.123456\" }]]";
    let toml = "other-sql = { sqlcode = 0 }\n".to_string() + &answer("SELECT D, T, S INTO :DT, :TM, :TS FROM X", rows) + &answer("SET OPTION DATE JIS", "sqlcode = -1\nsqlstate = \"42000\"");
    let show = "SQL{SELECT D, T, S INTO :DT, :TM, :TS FROM X} DISPLAY FUNCTION TRIM(DT) \"|\" FUNCTION TRIM(TM) \"|\" FUNCTION TRIM(TS).";
    let procedure = format!(
        "{show} SQL{{SET OPTION DATE EUR}} SQL{{SET OPTION TIME=ISO}} SQL{{SET OPTION TSTAMPSEP '-'}} DISPLAY SQLCODE. {show}
        SQL{{SET OPTION DATEDELIM '/'}} SQL{{SET OPTION TIMEDELIM = ':'}} SQL{{SET OPTION TSTAMPSEP 'T'}} {show}
        SQL{{SET OPTION DATE USA}} SQL{{SET OPTION TIME USA}} {show}
        SQL{{SET OPTION DATE JIS}} DISPLAY SQLCODE. {show}
        SQL{{SET OPTION DATE DEFAULT}} SQL{{SET OPTION TIME DEFAULT}} {show}"
    );
    let expected = "2026-12-07|13:05:09|2026-12-07 13:05:09.123456\n+0000000000\n07.12.2026|13.05.09|2026-12-07-13.05.09.123456\n\
        07/12/2026|13:05:09|2026-12-07T13:05:09.123456\n12/07/2026|01:05 PM|2026-12-07T13:05:09.123456\n\
        -0000000001\n12/07/2026|01:05 PM|2026-12-07T13:05:09.123456\n2026/12/07|13:05:09|2026-12-07T13:05:09.123456\n";
    assert_eq!(with_sql_directive("SQL", &toml, &procedure), (expected.into(), Ok(0)));
    // Without the directive SQL the options are the defaults, and the statement changes them too.
    check_open_esql(&toml, &format!("SQL{{SET OPTION DATE=EUR}} {show}"), "07.12.2026|13:05:09|2026-12-07 13:05:09.123456\n");
    // The quote is a character as any other, also as a doubled one ("a single character", erg1742952523196).
    check_open_esql(&toml, &format!("SQL{{SET OPTION DATEDELIM ''''}} SQL{{SET OPTION TIMEDELIM \"'\"}} {show}"), "2026'12'07|13'05'09|2026-12-07 13:05:09.123456\n");
    // DETECTDATE: what a PIC X host variable sends.
    let toml = "other-sql = { sqlcode = 0 }\n".to_string()
        + &answer("INSERT INTO X VALUES (:DT)", "with = { DT = { date = \"2026-12-07\" } }\nrepeat = true\nsqlcode = 0")
        + &answer("INSERT INTO X VALUES (:DT)", "with = { DT = \"07.12.2026\" }\nrepeat = true\nsqlcode = 100");
    let insert = "MOVE \"07.12.2026\" TO DT. SQL{INSERT INTO X VALUES (:DT)} DISPLAY SQLCODE.";
    let procedure = format!("SQL{{SET OPTION DATE EUR}} {insert} SQL{{SET OPTION DETECTDATE CLIENT}} {insert} SQL{{SET OPTION DETECTDATE=OFF}} {insert}");
    assert_eq!(with_sql_directive("SQL", &toml, &procedure), ("+0000000100\n+0000000000\n+0000000100\n".into(), Ok(0)));
}

/// What SET OPTION of dates and times is refused for, before the statement runs (zao1742952516965 of Visual COBOL 12.0): DATE
/// EXTERNAL, the format of Oracle (gxg1742952483267); DETECTDATE SERVER, not done yet as with the directive (xcz1742952523748);
/// a host variable, which the page has for the other options; more than one character; any SET OPTION in dynamic SQL. TIME
/// EXTERNAL, which the page draws and that of TIME (lnr1742952483182) does not have, is the point USQ100, refused at every
/// level. DEFAULT where the directive gave another format than ODBC is the point USQ099: refused at the default and at `measured`, that of the directive at `unguaranteed`.
#[test]
fn set_option_of_dates_refused_zao1742952516965_usq099_usq100() {
    let toml = "other-sql = { sqlcode = 0 }\n".to_string() + &answer("SELECT D, T INTO :DT, :TM FROM X", "repeat = true\nrows = [[{ date = \"2026-12-07\" }, { time = \"13:05:09\" }]]");
    let run = |directive: &str, statement: &str, level: Option<&str>| {
        let run = || {
            let show = "SQL{SELECT D, T INTO :DT, :TM FROM X} DISPLAY FUNCTION TRIM(DT) \"|\" FUNCTION TRIM(TM).";
            with_sql_directive(directive, &toml, &format!("SQL{{SET OPTION DATE EUR}} SQL{{SET OPTION TIME JIS}} DISPLAY 'BEFORE'. SQL{{{statement}}} {show}"))
        };
        match level {
            Some(l) => with_unspecified(l, run),
            None => run(),
        }
    };
    for (statement, expected) in [
        ("SET OPTION DATE EXTERNAL", "not supported: SET OPTION DATE EXTERNAL, the format of NLS_DATE_FORMAT and NLS_TIMESTAMP_FORMAT of Oracle (DATE, gxg1742952483267 of Visual COBOL 12.0), which is no database of OpenESQL here"),
        ("SET OPTION DETECTDATE SERVER", "not supported yet: SET OPTION DETECTDATE SERVER, which asks the database which host variables are for columns of dates and times (DETECTDATE, xcz1742952523748 of Visual COBOL 12.0), as with the directive"),
        ("SET OPTION DATEDELIM 'AB'", "not supported: SET OPTION DATEDELIM with other than one character, which its page has (zao1742952516965 of Visual COBOL 12.0)"),
        ("SET OPTION DATEDELIM :NAME", "not supported: SET OPTION DATEDELIM with a host variable, which its page has for APPLICATION, HOST, LOGINTIME and QUERYTIME (zao1742952516965 of Visual COBOL 12.0)"),
    ] {
        assert_eq!(run("SQL", statement, None), ("BEFORE\n".into(), Err(format!("{expected}: {statement}"))), "{statement}");
    }
    // An answer cannot stand for SET OPTION in dynamic SQL, of any option, so PREPARE and EXECUTE IMMEDIATE of it are refused.
    for (before, statement, verb) in [
        ("", "EXECUTE IMMEDIATE 'SET OPTION DATE USA'", "EXECUTE IMMEDIATE"),
        ("", "EXECUTE IMMEDIATE 'set option logintime 5'", "EXECUTE IMMEDIATE"),
        ("MOVE 'SET OPTION TIME=USA' TO Q.", "EXECUTE IMMEDIATE :Q", "EXECUTE IMMEDIATE"),
        ("MOVE 'SET OPTION HOST A' TO Q.", "PREPARE S1 FROM :Q", "PREPARE"),
    ] {
        let (out, result) = with_sql_directive("SQL", &toml, &format!("{before} DISPLAY 'BEFORE'. SQL{{{statement}}} DISPLAY 'NOT HERE'."));
        assert_eq!(out, "BEFORE\n", "{statement}");
        let failed = result.unwrap_err();
        assert!(failed.starts_with(&format!("not supported yet: {verb} of SET OPTION, which is done only as a static statement (SET OPTION, zao1742952516965 of Visual COBOL 12.0): {verb}")), "{failed}");
    }
    for level in [None, Some("USQ100=measured"), Some("USQ100=unguaranteed")] {
        let (out, result) = run("SQL", "SET OPTION TIME EXTERNAL", level);
        let failed = result.unwrap_err();
        assert_eq!(out, "BEFORE\n");
        assert!(failed.starts_with("not supported: SET OPTION TIME EXTERNAL, which the page of SET OPTION draws") && failed.ends_with(&unspecified_text("USQ100", level)), "{failed}");
    }
    for (directive, statement, shown) in [("SQL(DATE=USA)", "SET OPTION DATE DEFAULT", "12/07/2026|13:05:09"), ("SQL(TIME=ISO)", "SET OPTION TIME DEFAULT", "07.12.2026|13.05.09")] {
        for level in [None, Some("USQ099=measured")] {
            let (out, result) = run(directive, statement, level);
            let failed = result.unwrap_err();
            assert_eq!(out, "BEFORE\n");
            assert!(failed.starts_with(&format!("not supported: {statement} where the directive ")) && failed.ends_with(&unspecified_text("USQ099", level)), "{failed}");
        }
        assert_eq!(run(directive, statement, Some("USQ099=unguaranteed")), (format!("BEFORE\n{shown}\n"), Ok(0)), "{statement}");
    }
}

/// SET OPTION DATE in one source file and a date in another of the run unit: no page says whether SET OPTION is for its source
/// file, as the directives are ("Behavior at run time: Source file"), or for the run unit (SET OPTION, zao1742952516965 of
/// Visual COBOL 12.0), the point USQ098. Refused where a date is shown or sent otherwise by the two, and only there; at
/// `unguaranteed` it is for its source file.
#[test]
fn set_option_in_another_source_file_zao1742952516965_usq098() {
    let toml = "other-sql = { sqlcode = 0 }\n".to_string()
        + &answer("SELECT D INTO :DT FROM X", "repeat = true\nrows = [[{ date = \"2026-12-07\" }]]")
        + &answer("SELECT T INTO :TM FROM X", "repeat = true\nrows = [[{ time = \"13:05:09\" }]]")
        + &answer("INSERT INTO X VALUES (:DT)", "with = { DT = \"07.12.2026\" }\nrepeat = true\nsqlcode = 100")
        + &answer("INSERT INTO X VALUES (:DT)", "with = { DT = \"ABC\" }\nrepeat = true\nsqlcode = 0");
    let show = "SQL{SELECT D INTO :DT FROM X} DISPLAY FUNCTION TRIM(DT).";
    let run = |set: &str, second: &str, level: Option<&str>| {
        let run = || {
            let of = |id: &str, procedure: &str| format!("$SET SQL\n{}", source(procedure).replace(SQLCA, OPEN_ESQL_SQLCA).replace("PROGRAM-ID. P.", &format!("PROGRAM-ID. {id}.")));
            MICRO_FOCUS.with(|m| m.set(true));
            let models = [model_with(&of("P", &format!("{set} CALL 'Q'. {show}")), None), model_with(&of("Q", &format!("{second} GOBACK.")), None)];
            MICRO_FOCUS.with(|m| m.set(false));
            let (out, result, _) = ran(&models, true, Some(&description(&toml)));
            (out, result)
        };
        match level {
            Some(l) => with_unspecified(l, run),
            None => run(),
        }
    };
    let (date, detect) = ("SQL{SET OPTION DATE EUR}.", "SQL{SET OPTION DATE EUR} SQL{SET OPTION DETECTDATE CLIENT}.");
    let insert = |text: &str| format!("MOVE '{text}' TO DT. SQL{{INSERT INTO X VALUES (:DT)}} DISPLAY SQLCODE.");
    for level in [None, Some("USQ098=measured")] {
        for (set, second, what) in [(date, show.to_string(), "for DT"), (detect, insert("07.12.2026"), "which may be in DT")] {
            let (out, result) = run(set, &second, level);
            assert_eq!(out, "", "{second}");
            let failed = result.unwrap_err();
            assert!(failed.starts_with(&format!("not supported: a date, a time or a timestamp {what}, for which SET OPTION in another source file of the run unit set another DATE")) && failed.ends_with(&unspecified_text("USQ098", level)), "{failed}");
        }
    }
    let source_file = Some("USQ098=unguaranteed");
    assert_eq!(run(date, show, source_file), ("2026-12-07\n07.12.2026\n".into(), Ok(0)));
    assert_eq!(run(detect, &insert("07.12.2026"), source_file), ("+0000000100\n07.12.2026\n".into(), Ok(0)));
    // What is the same either way is not asked: a time, a text which is no date, the same option set in both.
    assert_eq!(run(date, "SQL{SELECT T INTO :TM FROM X} DISPLAY FUNCTION TRIM(TM).", None), ("13:05:09\n07.12.2026\n".into(), Ok(0)));
    assert_eq!(run(detect, &insert("ABC"), None), ("+0000000000\n07.12.2026\n".into(), Ok(0)));
    assert_eq!(run(date, &format!("SQL{{SET OPTION DATE=EUR}} {show}"), None), ("07.12.2026\n07.12.2026\n".into(), Ok(0)));
}

/// SET TRACELEVEL with the answers of a description warns as with a database that no trace is written, once, for the levels which
/// ask for one, and not where the answer is an error (SET TRACELEVEL, dkf1742952517148 of Visual COBOL 12.0).
#[test]
fn set_tracelevel_with_answers_dkf1742952517148() {
    let warned = |toml: &str, level: &str| {
        cobaltite_interp::description::sql::take_warnings();
        check_open_esql(toml, &format!("PERFORM 2 TIMES SQL{{SET TRACELEVEL {level}}} END-PERFORM."), "");
        cobaltite_interp::description::sql::take_warnings()
    };
    let others = "other-sql = { sqlcode = 0 }\n";
    for level in ["1", "2", "3", "4", "5", "6"] {
        assert_eq!(warned(others, level), ["SET TRACELEVEL of OpenESQL writes no trace file: Cobaltite does not write its traces (dkf1742952517148 of Visual COBOL 12.0)"], "{level}");
    }
    for level in ["0", "OFF", "DEFAULT"] {
        assert!(warned(others, level).is_empty(), "{level}");
    }
    assert!(warned("other-sql = { sqlcode = -1, sqlstate = \"42000\" }\n", "2").is_empty());
}

/// FOR :host_integer larger than the host tables is for all of their elements, in each statement which has it: "The number of
/// array elements processed is determined by comparing the dimension of the host arrays with the FOR clause variable", the
/// smaller of them (ホスト配列, BKDBDBHOSTU002 of Visual COBOL 11.0 and Enterprise Developer 2.3): INSERT, UPDATE
/// (HRDBRHESQL11), DELETE (HRDBRHESQL0B), EXECUTE (HRDBRHESQL0G), CALL (HRDBRHESQL04) and SELECT INTO, "populated up to ... the
/// maximum size of the array, the value of host_integer or the number of rows returned, whichever is the smallest"
/// (HRDBRHESQL0T). FETCH is in `cursors_of_open_esql`; OPEN and CLOSE have no FOR.
#[test]
fn for_larger_than_the_tables_bkdbdbhostu002_hrdbrhesql0t() {
    let with = "with = { \"NUMS(3)\" = 6 }\nsqlcode = 0\nrow-count = 3";
    let toml = "other-sql = { sqlcode = 0 }\n".to_string()
        + &answer("INSERT INTO T VALUES (:NUMS)", with)
        + &answer("UPDATE T SET A = 1 WHERE K = :NUMS", with)
        + &answer("DELETE FROM T WHERE K = :NUMS", with)
        + &answer("EXECUTE S1 USING :NUMS", with)
        + &answer("FOR :I CALL P(:NUMS, :NAMES)", "with = { \"NUMS(3)\" = 6 }\nsqlcode = 0\nsets = { \"NAMES(3)\" = \"D6\" }")
        + &answer("FOR :I SELECT A INTO :NAMES FROM T", "rows = [[\"A1\"], [\"A2\"], [\"A3\"]]");
    let procedure = "MOVE 4 TO NUMS(1). MOVE 5 TO NUMS(2). MOVE 6 TO NUMS(3). MOVE 9 TO I.
        SQL{FOR :I INSERT INTO T VALUES (:NUMS)} DISPLAY SQLCODE SQLERRD(3).
        SQL{FOR :I UPDATE T SET A = 1 WHERE K = :NUMS} DISPLAY SQLCODE SQLERRD(3).
        SQL{FOR :I DELETE FROM T WHERE K = :NUMS} DISPLAY SQLCODE SQLERRD(3).
        MOVE 'DELETE FROM T WHERE K = ?' TO Q. SQL{PREPARE S1 FROM :Q} SQL{FOR :I EXECUTE S1 USING :NUMS} DISPLAY SQLCODE SQLERRD(3).
        SQL{FOR :I CALL P(:NUMS, :NAMES)} DISPLAY SQLCODE NAMES(3).
        SQL{FOR :I SELECT A INTO :NAMES FROM T} DISPLAY SQLCODE NAMES(1) NAMES(3).";
    let all = "+0000000000+0000000003\n";
    check_open_esql(&toml, procedure, &format!("{all}{all}{all}{all}+0000000000D6 \n+0000000000A1 A3 \n"));
}

/// "If the value of the FOR clause variable is less than or equal to zero, no rows are processed" (ホスト配列, BKDBDBHOSTU002 of
/// Visual COBOL 11.0 and Enterprise Developer 2.3), in each statement which has FOR. The page does not give the SQLCODE, the point
/// USQ103: refused before anything is executed at the default and at `measured`; at `unguaranteed` 100, 02000 and SQLERRD(3) 0, and
/// neither the answers nor the host variables are touched.
#[test]
fn for_of_zero_or_less_bkdbdbhostu002_usq103() {
    let toml = answer("SELECT A FROM T", "rows = [[\"A\"], [\"B\"], [\"C\"]]") + &answer("PREPARE S1 FROM :Q", "sqlcode = 0");
    let before = "MOVE 'DELETE FROM T WHERE K = ?' TO Q. SQL{PREPARE S1 FROM :Q} SQL{DECLARE C1 CURSOR FOR SELECT A FROM T} SQL{OPEN C1} MOVE ALL '-' TO NAMES(1).";
    for statement in [
        "FOR :I INSERT INTO T VALUES (:NUMS)",
        "FOR :I UPDATE T SET A = 1 WHERE K = :NUMS",
        "FOR :I DELETE FROM T WHERE K = :NUMS",
        "FOR :I EXECUTE S1 USING :NUMS",
        "FOR :I CALL P(:NUMS, :NAMES)",
        "FOR :I SELECT A INTO :NAMES FROM U",
        "FOR :I FETCH C1 INTO :NAMES",
    ] {
        for n in [0, -1] {
            let source = source(&format!("{before} MOVE {n} TO I. DISPLAY 'BEFORE'. SQL{{{statement}}} DISPLAY SQLCODE SQLSTATE SQLERRD(3) NAMES(1).")).replace(SQLCA, OPEN_ESQL_SQLCA);
            let run = || open_esql(|| outcome(&toml, &source));
            for level in [None, Some("USQ103=measured")] {
                let (out, result, _) = match level {
                    Some(l) => with_unspecified(l, run),
                    None => run(),
                };
                let expected = format!(
                    "not supported: FOR with the value {n}, with which no rows are processed (BKDBDBHOSTU002 of Visual COBOL 11.0), as no page of OpenESQL gives the SQLCODE of a statement which processes none for that: {statement}{}",
                    unspecified_text("USQ103", level)
                );
                assert_eq!((out.as_str(), result), ("BEFORE\n", Err(expected)), "{statement}");
            }
            let (out, result, _) = with_unspecified("USQ103=unguaranteed", run);
            assert_eq!((out.as_str(), result), ("BEFORE\n+000000010002000+0000000000---\n", Ok(0)), "{statement}");
        }
    }
}

/// FOR through ODBC beyond the host tables and of 0: a larger one is the size of the tables, in SELECT INTO too (HRDBRHESQL0T of
/// Visual COBOL 11.0; ホスト配列, BKDBDBHOSTU002); 0 is the point USQ103, refused before the driver is asked, and 100 with no row
/// changed at `unguaranteed`, of which GET DIAGNOSTICS gives ROW_COUNT 0 (ykl1742952515265 of 12.0). Without a connection it is
/// -19701 as any other (hqm1742952528237).
#[test]
fn for_beyond_the_tables_and_of_zero_through_odbc_bkdbdbhostu002() {
    let none = odbc_outcome("[database]\nkind = \"postgresql\"", "MOVE 0 TO N. SQL{FOR :N INSERT INTO CBL_ODBC_Z VALUES (:NUMS)} DISPLAY SQLCODE.", "DSN=NONE");
    assert_eq!(none, ("-0000019701\n".into(), Ok(0)));
    let Some(c) = odbc_connection("for_beyond_the_tables_and_of_zero_through_odbc_bkdbdbhostu002") else { return };
    let toml = format!("[database]\nkind = \"postgresql\"\nconnect = \"{c}\"");
    let table = "SQL{CONNECT 'cobaltite' IDENTIFIED BY 'cobaltite'} SQL{CREATE TEMPORARY TABLE CBL_ODBC_Z (K INTEGER)}
        MOVE 1 TO NUMS(1) MOVE 2 TO NUMS(2) MOVE 3 TO NUMS(3) MOVE 9 TO N.";
    let larger = format!(
        "{table} SQL{{FOR :N INSERT INTO CBL_ODBC_Z VALUES (:NUMS)}} DISPLAY SQLCODE ' ' SQLERRD(3).
        MOVE 0 TO NUMS(1) NUMS(2) NUMS(3) SQL{{FOR :N SELECT K INTO :NUMS FROM CBL_ODBC_Z ORDER BY K}} DISPLAY SQLCODE ' ' SQLERRD(3) ' ' NUMS(1) NUMS(2) NUMS(3).
        SQL{{FOR :N UPDATE CBL_ODBC_Z SET K = K WHERE K = :NUMS}} DISPLAY SQLCODE ' ' SQLERRD(3).
        MOVE 'DELETE FROM CBL_ODBC_Z WHERE K = ?' TO Q. SQL{{PREPARE S1 FROM :Q}} SQL{{FOR :N EXECUTE S1 USING :NUMS}} DISPLAY SQLCODE ' ' SQLERRD(3).
        SQL{{ROLLBACK}} SQL{{CONNECT RESET}}."
    );
    let three = "+0000000000 +0000000003\n";
    assert_eq!(odbc_outcome(&toml, &larger, &c), (format!("{three}+0000000000 +0000000003 +0001+0002+0003\n{three}{three}"), Ok(0)));
    let zero = format!(
        "{table} MOVE 0 TO N. SQL{{FOR :N INSERT INTO CBL_ODBC_Z VALUES (:NUMS)}} DISPLAY SQLCODE ' ' SQLSTATE ' ' SQLERRD(3).
        SQL{{GET DIAGNOSTICS :I = ROW_COUNT}} DISPLAY I. SQL{{SELECT COUNT(*) INTO :I FROM CBL_ODBC_Z}} DISPLAY I.
        MOVE 'DELETE FROM CBL_ODBC_Z WHERE K = ?' TO Q. SQL{{PREPARE S1 FROM :Q}} SQL{{FOR :N EXECUTE S1 USING :NUMS}} DISPLAY SQLCODE. MOVE 5 TO I.
        SQL{{GET DIAGNOSTICS :I = ROW_COUNT}} DISPLAY I. SQL{{ROLLBACK}}."
    );
    let (out, result) = odbc_outcome(&toml, &zero, &c);
    assert_eq!(out, "");
    let failed = result.unwrap_err();
    assert!(failed.starts_with("not supported: FOR with the value 0, with which no rows are processed") && failed.ends_with(&unspecified_text("USQ103", None)), "{failed}");
    let ran = with_unspecified("USQ103=unguaranteed", || odbc_outcome(&toml, &zero, &c));
    assert_eq!(ran, ("+0000000100 02000 +0000000000\n+0000\n+0000\n+0000000100\n+0000\n".into(), Ok(0)));
}

/// SET OPTION APPLICATION is "passed by OpenESQL to the data source when a CONNECT TO statement is executed" (zao1742952516965 of
/// Visual COBOL 12.0): PostgreSQL has it as application_name, of the CONNECT after it and not of the one before. HOST, for which
/// psqlODBC has no keyword, ends at CONNECT, as "The SET OPTION statement is not supported by all ODBC drivers". A connection
/// string which has the keyword already is the point USQ102, refused at every level before the driver is asked. The keywords of
/// the other servers are in `application_and_host_of_set_option_zao1742952516965` of cobaltite-description.
#[test]
fn application_of_connect_through_odbc_zao1742952516965() {
    let Some(c) = odbc_connection("application_of_connect_through_odbc_zao1742952516965") else { return };
    let toml = format!("[database]\nkind = \"postgresql\"\nconnect = \"{c}\"");
    let show = "SQL{SELECT current_setting('application_name') INTO :NAME} DISPLAY '[' NAME ']'.";
    let procedure = format!(
        "MOVE 'Ap''1' TO NAME. SQL{{SET OPTION APPLICATION :NAME}} DISPLAY SQLCODE. SQL{{CONNECT 'cobaltite' IDENTIFIED BY 'cobaltite'}} {show}
        SQL{{SET OPTION APPLICATION = 'B'}} {show} SQL{{CONNECT USING :CS AS C2}} {show} SQL{{ROLLBACK}} SQL{{SET CONNECTION DEFAULT}} SQL{{ROLLBACK}} SQL{{CONNECT RESET ALL}}."
    );
    assert_eq!(odbc_outcome(&toml, &procedure, &c), ("+0000000000\n[Ap'1 ]\n[Ap'1 ]\n[B    ]\n".into(), Ok(0)));
    let connect = "DISPLAY 'BEFORE'. SQL{CONNECT USING :CS} DISPLAY 'NOT HERE'.";
    let (out, result) = odbc_outcome(&toml, &format!("SQL{{SET OPTION HOST 'H'}} {connect}"), &c);
    assert_eq!(out, "BEFORE\n");
    assert!(result.as_ref().unwrap_err().starts_with("the ODBC driver of the server of [database] has no keyword of the connection string for SET OPTION HOST"), "{result:?}");
    for level in [None, Some("USQ102=measured"), Some("USQ102=unguaranteed")] {
        let run = || odbc_outcome(&toml, &format!("SQL{{SET OPTION APPLICATION 'A'}} {connect}"), &format!("{c};pqopt={{connect_timeout=5}}"));
        let (out, result) = match level {
            Some(l) => with_unspecified(l, run),
            None => run(),
        };
        assert_eq!(out, "BEFORE\n");
        let failed = result.unwrap_err();
        assert!(failed.starts_with("not supported: CONNECT with pqopt in the connection string after SET OPTION APPLICATION or HOST") && failed.ends_with(&unspecified_text("USQ102", level)), "{failed}");
    }
}

/// SET OPTION of dates and times with a database through ODBC, as with the answers of a description (zao1742952516965 of Visual
/// COBOL 12.0): what a PIC X host variable gets of a date and sends as one; and ROW_NUMBER and COLUMN_NUMBER of GET DIAGNOSTICS
/// (ykl1742952515265) after an error, for which psqlODBC gives no row and no column, the point USQ101.
#[test]
fn dates_by_set_option_and_row_numbers_through_odbc_zao1742952516965_ykl1742952515265() {
    let Some(c) = odbc_connection("dates_by_set_option_and_row_numbers_through_odbc_zao1742952516965_ykl1742952515265") else { return };
    let toml = format!("[database]\nkind = \"postgresql\"\nconnect = \"{c}\"");
    let connect = "SQL{CONNECT 'cobaltite' IDENTIFIED BY 'cobaltite'}";
    let show = "SQL{SELECT CAST('2026-12-07' AS DATE), CAST('13:05:09' AS TIME) INTO :DT, :TM} DISPLAY DT(1:10) ' ' TM(1:8) '.'.";
    let dates = format!(
        "{connect} {show} SQL{{SET OPTION DATE EUR}} SQL{{SET OPTION TIME ISO}} {show} SQL{{SET OPTION DATEDELIM '/'}} {show}
        SQL{{SET OPTION DETECTDATE CLIENT}} MOVE '31/12/2026' TO DT. SQL{{SELECT CAST(:DT AS VARCHAR(10)) INTO :TM}} DISPLAY TM(1:10). SQL{{ROLLBACK}} SQL{{CONNECT RESET}}."
    );
    let expected = "2026-12-07 13:05:09.\n07.12.2026 13.05.09.\n07/12/2026 13.05.09.\n2026-12-31\n";
    assert_eq!(odbc_outcome(&toml, &dates, &c), (expected.into(), Ok(0)));
    for item in ["ROW_NUMBER", "COLUMN_NUMBER"] {
        let error = format!("{connect} SQL{{DELETE FROM CBL_ODBC_NO_TABLE}} DISPLAY SQLCODE. SQL{{GET DIAGNOSTICS CONDITION 1 :N = {item}}} IF N = -1 OR N = -2 DISPLAY 'NONE' END-IF. SQL{{ROLLBACK}}.");
        let (out, result) = odbc_outcome(&toml, &error, &c);
        assert_eq!(out, "-0000010000\n");
        let failed = result.unwrap_err();
        assert!(failed.starts_with(&format!("not supported: GET DIAGNOSTICS for {item} of a record for which there is no such number")) && failed.ends_with(&unspecified_text("USQ101", None)), "{failed}");
        let ran = with_unspecified("USQ101=unguaranteed", || odbc_outcome(&toml, &error, &c));
        assert_eq!(ran, ("-0000010000\nNONE\n".into(), Ok(0)), "{item}");
    }
}

/// Host variables in the FROM of UPDATE and DELETE and in IS DISTINCT FROM: the statement goes to the database as written,
/// with them in the order of the text. OpenESQL passes UPDATE to the driver (HRDBRHESQL11 of Visual COBOL 11.0; "UPDATE",
/// "Table hints" and "IS [NOT] DISTINCT FROM" of Transact-SQL), Oracle has FROM from 23 on (from_using_clause::= of
/// UPDATE, page 152 of chapter 19 of the SQL Language Reference 23ai).
#[test]
fn host_variables_in_from_of_update_hrdbrhesql11() {
    let n = || (":N".to_string(), Some("7".to_string()));
    let i = || (":I".to_string(), Some("3".to_string()));
    let cases = [
        ("UPDATE T1 SET A = 1 FROM T2 JOIN T3 ON T2.K = :N", vec![n()], true),
        ("UPDATE T1 SET A = :I FROM T2 JOIN T3 ON T2.K = :N WHERE T1.K = T2.K AND T1.B = :I", vec![i(), n(), i()], true),
        ("DELETE FROM T1 FROM T2 JOIN T3 ON T2.K = :N WHERE T1.K = T2.K", vec![n()], true),
        ("UPDATE T1 SET A = 1 WHERE B IS DISTINCT FROM :N", vec![n()], false),
        ("DELETE FROM T1 WHERE B IS NOT DISTINCT FROM :N AND C = :I", vec![n(), i()], false),
        ("UPDATE T1 WITH (ROWLOCK) SET A = :I WHERE K = :N", vec![i(), n()], false),
    ];
    let toml = "other-sql = { sqlcode = 0 }";
    for (sql, values, oracle) in cases {
        let program = source(&format!("MOVE 7 TO N. MOVE 3 TO I. SQL{{{sql}}}. DISPLAY SQLCODE."));
        let mut runs = vec![open_esql(|| outcome(toml, &program.replace(SQLCA, OPEN_ESQL_SQLCA)))];
        if oracle {
            runs.push(outcome_for(toml, &program, true));
        }
        for (out, result, d) in runs {
            assert_eq!((out.as_str(), result), ("+0000000000\n", Ok(0)), "{sql}");
            assert_eq!(d.statements()[0].text, sql);
            assert_eq!(d.statements()[0].values, values, "{sql}");
        }
    }
}
