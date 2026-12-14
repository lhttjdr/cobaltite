//! EXEC SQL, with the answers from a description of the input.

use std::path::Path;

use cobaltite_interp::description::Description;
use cobaltite_interp::{run, run_in, Described, Failure, World};
use cobaltite_parser::{CobolParser, ParserConfig, SourceFormat};

fn lowered(source: &str) -> Result<Vec<cobaltite_ir::Program>, Vec<String>> {
    thread_local! {
        static PARSER: CobolParser =
            CobolParser::new(ParserConfig { format: SourceFormat::FREE, ..Default::default() }).unwrap();
    }
    let results = PARSER.with(|p| p.parse_string(source));
    assert!(results.valid, "{:?}\n{source}", results.errors);
    // DISPLAY shows numbers so that they can be read.
    let mut rules = (*cobaltite_semantics::Rules::of(Default::default())).clone();
    rules.run.shown = Some(cobaltite_rules::Shown::Readable);
    let rules: std::sync::Arc<cobaltite_semantics::Rules> = rules.into();
    let model = cobaltite_semantics::analyze(&results.tree.unwrap(), cobaltite_semantics::Options { rules: rules.clone(), ..Default::default() });
    let options = cobaltite_ir::Options { rules, utf8: true };
    cobaltite_ir::lower(&model, options).map_err(|e| e.into_iter().map(|e| e.text).collect())
}

/// As Db2 has it.
const SQLCA: &str = "01 SQLCA. 05 SQLCODE PIC S9(9) COMP-5. 05 SQLERRM. 49 SQLERRML PIC S9(4) COMP-5. 49 SQLERRMC PIC X(70).
    05 SQLERRD OCCURS 6 TIMES PIC S9(9) COMP-5. 05 SQLWARN. 10 SQLWARN0 PIC X. 05 SQLEXT. 10 SQLSTATE PIC X(5).";

const DATA: &str = "01 C PIC -(4)9.
01 N PIC S9(4) COMP. 01 NAME PIC X(5). 01 PRICE PIC S9(5)V99 COMP-3. 01 I PIC S9(4) COMP. 01 Q PIC X(80).
01 V. 49 V-L PIC S9(4) COMP. 49 V-T PIC X(20).
01 R. 05 R-N PIC 9(3). 05 R-V. 49 R-L PIC S9(4) COMP. 49 R-T PIC X(4).
01 IND. 05 INDS PIC S9(4) COMP OCCURS 2.
01 TAB. 05 T PIC X OCCURS 2.";

fn source(procedure: &str) -> String {
    let procedure = procedure.replace("SQL{", "EXEC SQL ").replace('}', " END-EXEC");
    format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{SQLCA}\n{DATA}\nPROCEDURE DIVISION.\n{procedure}\n")
}

/// What is displayed, or also why it ended early. `SQL{...}` is an SQL statement.
fn outcome(toml: &str, source: &str) -> (String, Result<i32, String>, Described) {
    let mut d = Described::recording(Description::parse(&format!("format = 1\n{toml}"), "in.toml", Path::new("")).unwrap());
    let mut out = Vec::new();
    let now = || panic!("the time of the computer is not asked for");
    let world = World { input: &mut &b""[..], out: &mut out, errors: &mut Vec::new(), now: &now, switches: Vec::new(), arguments: Vec::new(), debugging: false, mcs: None, described: Some(&mut d), terminal: None };
    let programs = lowered(source).unwrap_or_else(|e| panic!("{e:?}\n{source}"));
    let result = run_in(&programs, world).map_err(|e| match e {
        Failure::Program { text, .. } | Failure::Input(text) => text,
        e => panic!("{e}"),
    });
    (String::from_utf8(out).unwrap(), result, d)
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
    refused("SQL{OPEN C9}.", "there is no DECLARE for the cursor C9 in this program");
    refused(&format!("{declare} SQL{{FETCH PRIOR C1 INTO :NAME}}."), "not supported: FETCH PRIOR C1 INTO :NAME");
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

#[test]
fn not_supported() {
    // Nothing is executed without a description.
    let mut out = Vec::new();
    let result = run(&lowered(&source("DISPLAY 'X'. SQL{COMMIT}.")).unwrap(), &mut out, &mut Vec::new());
    let expected = "EXEC SQL is only executed with a description of the input, which has what it gives";
    assert!(matches!(result, Err(Failure::Program { text, .. }) if text == expected) && out.is_empty());
    refused("SQL{FETCH C1 USING DESCRIPTOR :Q}.", "not supported: FETCH C1 USING DESCRIPTOR :Q");
    refused("SQL{DESCRIBE S1 INTO SQLDA}.", "not supported: DESCRIBE S1 INTO SQLDA");
    refused("SQL{SELECT A INTO :TAB FROM T}.", "not supported: :TAB, as it has groups or tables in it");
    refused("SQL{SELECT A INTO NAME FROM T}.", "not understood: NAME");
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
    wrong(&answer("COMMIT", ""), "line 2: an answer of SQL must have rows or sqlcode");
    wrong(&answer("COMMIT", "rows = []\nsqlcode = -1"), "line 2: there are no rows after an error, but sqlcode is negative");
    wrong(&answer("COMMIT", "sqlcode = 0\nsqlstate = '0'"), "line 5: sqlstate must have 5 characters");
    wrong(&answer("COMMIT", "cols = 0"), "line 4: cols is not something which an answer of SQL has");
    wrong(&answer("SELECT", "rows = ['A']"), "line 4: rows must be a list of rows, which are lists of values: [[\"A\", 1], [\"B\", { null = true }]]");
    wrong(&answer("SELECT", "rows = [[true]]"), "line 4: a value must be a text, a number, { hex = \"00FF\" } or { null = true }");
    wrong("other-sql = { row-count = 1 }", "line 2: other-sql needs sqlcode");
    wrong("not-found = 0", "line 2: not-found must be more than zero");
}
