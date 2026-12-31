//! Files, tables, queues and programs which data comes from and goes to.

use cobaltite_parser::{CobolParser, ParserConfig, SourceFormat};
use cobaltite_semantics::dataflow::{self, Context, Executed, StoreKind};
use cobaltite_semantics::*;
use std::rc::Rc;
use std::sync::OnceLock;

fn parse(source: &str) -> Rc<cobaltite_core::trees::Tree> {
    // Reading the grammars takes much longer than parsing.
    thread_local!(static PARSER: CobolParser =
        CobolParser::new(ParserConfig { format: SourceFormat::FREE, ..Default::default() }).unwrap());
    let results = PARSER.with(|p| p.parse_string(source));
    assert!(results.valid, "{:?}\n{source}", results.errors);
    results.tree.unwrap()
}

fn parse_sql(sql: &str) -> Option<Rc<cobaltite_core::trees::Tree>> {
    fn first(node: &Rc<cobaltite_core::trees::Tree>) -> Option<Rc<cobaltite_core::trees::Tree>> {
        node.children().iter().find_map(|c| if c.is_node_named("execSQLStatement") { Some(c.clone()) } else { first(c) })
    }
    first(&parse(&format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. S.\nPROCEDURE DIVISION.\nEXEC SQL {sql} END-EXEC.\n")))
}

/// Programs in other files, named after what they do.
fn others() -> &'static calls::Settled {
    static OTHERS: OnceLock<calls::Settled> = OnceLock::new();
    OTHERS.get_or_init(link_others)
}

fn link_others() -> calls::Settled {
    let program = |name: &str, statement: &str| {
        format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. {name}.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 W PIC X.\n\
             LINKAGE SECTION.\n01 P PIC X.\nPROCEDURE DIVISION USING P.\n{statement}\nGOBACK.\n"
        )
    };
    let online = |name: &str, statement: &str| {
        program(name, &format!("{statement} EXEC CICS RETURN END-EXEC.")).replace("01 P", "01 DFHCOMMAREA").replace(" USING P", "")
    };
    let units = |source: String| {
        calls::summarize(&analyze(&parse(&source), Options::default())).iter().map(|u| u.at(&|_| ())).collect::<Vec<_>>()
    };
    let program = |name: &str, statement: &str| units(program(name, statement));
    let files = [
        units(online("SHOWS", "DISPLAY DFHCOMMAREA.")),
        units(online("SETS", "MOVE 'A' TO DFHCOMMAREA.")),
        program("READS", "DISPLAY P."),
        program("WRITES", "MOVE 'A' TO P."),
        program("NEITHER", "DISPLAY W."),
        // What others do counts, unless they are not known.
        program("PASSES", "CALL 'WRITES' USING P."),
        program("LOSES", "CALL 'NOWHERE' USING P."),
        program("TWICE", "DISPLAY P."),
        program("TWICE", "DISPLAY P."),
    ];
    calls::link_all(&files).1
}

/// `A<F` for a paragraph A which reads from F, `A>F` writes, `A<>F` both and
/// `A-F` neither; `*` if that is not known, `?` if never executed.
#[track_caller]
fn check(procedure: &str, expected: &str) {
    check_executed(procedure, &[], expected);
}

/// Each of `executed` is the number of an SQL statement, the text which it
/// executed, and the name of the input: `A>F{one}`.
#[track_caller]
fn check_executed(procedure: &str, executed: &[(usize, &str, &str)], expected: &str) {
    check_for(procedure, executed, expected, false);
}

/// For Pro*COBOL, if `pro_cobol`.
#[track_caller]
fn check_for(procedure: &str, executed: &[(usize, &str, &str)], expected: &str, pro_cobol: bool) {
    let source = format!(
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n\
         SELECT F ASSIGN TO 'IN.DAT'. SELECT G ASSIGN TO OUTDD. SELECT S ASSIGN TO SORTWK. SELECT H ASSIGN TO PRT.\n\
         DATA DIVISION.\nFILE SECTION.\nFD F.\n01 F-REC.\n  05 F-KEY PIC X.\nFD G.\n01 G-REC PIC X.\nFD H REPORT IS R1.\nSD S.\n01 S-REC PIC X.\n\
         WORKING-STORAGE SECTION.\n01 N PIC 9.\n01 PGM PIC X(8).\n01 X PIC X.\n01 Q PIC X(80).\n01 VT PIC X(20) VARYING.\n01 V.\n  49 V-LEN PIC S9(4) COMP.\n  49 V-TEXT PIC X(80).\n\
         01 W.\n  05 FILLER PIC X(14) VALUE 'DELETE FROM S.'.\n  05 W-NAME PIC X(8).\n  05 FILLER PIC X(12) VALUE ' WHERE C = 1'.\n01 TB.\n  05 TE PIC X(8) OCCURS 3.\n\
         REPORT SECTION.\nRD R1.\n01 LINE-1 TYPE DETAIL LINE PLUS 1.\n  05 COLUMN 1 PIC X SOURCE X.\n\
         PROCEDURE DIVISION.\n{procedure}\n"
    );
    let m = analyze(&parse(&source), Options { pro_cobol, ..Options::default() });
    let p = &m.programs[0];
    let passed = calls::passed(&m, others());
    let is_sql = |k: &flow::StepKind| matches!(k, flow::StepKind::Statement(s) if s.has_child("execSQLStatement"));
    let steps: Vec<usize> = (0..p.flow.steps.len()).filter(|&i| is_sql(&p.flow.steps[i].kind)).collect();
    let executed: Vec<Executed> =
        executed.iter().map(|&(n, text, input)| Executed { step: steps[n], text: text.into(), input: input.into() }).collect();
    let d = dataflow::analyze(&m.programs, 0, &Context { passed: &passed[0], parse_sql: &parse_sql, executed: &executed, oracle: m.pro_cobol, varchar: m.oracle.varchar });
    let found: Vec<String> = d
        .transfers
        .iter()
        .map(|t| {
            let s = &d.stores[t.store];
            let way = match (t.reads, t.writes) {
                (true, true) => "<>",
                (true, false) => "<",
                (false, true) => ">",
                _ => "-",
            };
            let name = match s.kind {
                StoreKind::Terminal => "terminal".to_string(),
                StoreKind::DynamicSql => "sql".to_string(),
                StoreKind::Container if !s.detail.is_empty() => format!("{}/{}", s.detail, s.name),
                StoreKind::File if !s.detail.is_empty() => format!("{}[{}]", s.name, s.detail),
                StoreKind::Table | StoreKind::SqlProcedure if !s.detail.is_empty() => format!("{:?}:{} via {}", s.kind, s.name, s.detail),
                StoreKind::File | StoreKind::Table | StoreKind::Program => s.name.clone(),
                kind => format!("{kind:?}:{}", s.name),
            };
            let name = if s.database.is_empty() { name } else { format!("{name} at {}", s.database) };
            let from = t.procedure.map_or("", |i| p.procedures[i].name.as_str());
            assert!(!t.statements.is_empty());
            let inputs = if t.inputs.is_empty() { String::new() } else { format!("{{{}}}", t.inputs.join(",")) };
            let partial = if t.partial { "~" } else { "" };
            format!("{from}{way}{name}{partial}{}{}{inputs}", if t.unsure { "*" } else { "" }, if t.reached { "" } else { "?" })
        })
        .collect();
    assert_eq!(found.join(" "), expected, "{procedure}");
}

#[test]
fn files() {
    check("READ F AT END WRITE G-REC END-READ.\nA. STOP RUN.\nB. REWRITE F-REC.", "<F['IN.DAT'] >G[OUTDD] B>F['IN.DAT']?");
    check("A. READ F INTO X. DELETE F RECORD. OPEN INPUT F. CLOSE F.", "A<>F['IN.DAT']");
    check("A. SORT S ASCENDING KEY S-REC USING F GIVING G.", "A<F['IN.DAT'] A<>SortFile:S A>G[OUTDD]");
    check(
        "A. SORT S ASCENDING KEY S-REC INPUT PROCEDURE B OUTPUT PROCEDURE C. STOP RUN.\nB. RELEASE S-REC FROM X.\nC. RETURN S AT END CONTINUE END-RETURN.",
        "B>SortFile:S C<SortFile:S",
    );
}

#[test]
fn terminal() {
    check("A. ACCEPT X. ACCEPT N FROM DATE.\nB. DISPLAY X.\nC. ACCEPT N FROM TIME.", "A<terminal B>terminal");
    // [MF] EXHIBIT "causes a display" (HRLHLHPDF906).
    check("A. EXHIBIT NAMED X.", "A>terminal");
}

#[test]
fn programs() {
    check("A. CALL 'SUB'.\nB. CALL 'SUB' USING X.\nC. CALL 'SUB' USING BY CONTENT X.\nD. CALL PGM USING 'A'.", "A-SUB B<>SUB* C>SUB D>PGM");
    check("A. CALL 'SUB' GIVING N.", "A<SUB");
    let use_x = |names: &[&str]| format!("A. {}", names.iter().map(|n| format!("CALL '{n}' USING X.")).collect::<Vec<_>>().join(" "));
    check(&use_x(&["READS", "WRITES", "NEITHER", "PASSES"]), "A>READS A<WRITES A-NEITHER A<PASSES");
    check(&use_x(&["LOSES", "TWICE"]), "A<>LOSES* A<>TWICE*");
    // It cannot change what is only a copy.
    check("A. CALL 'WRITES' USING BY CONTENT X.", "A-WRITES");
    // All the values it can have are known.
    check("A. MOVE 'ONE' TO PGM. CALL PGM.", "A-ONE");
}

#[test]
fn sql() {
    let exec = |s: &str| format!("EXEC SQL {s} END-EXEC.");
    check(&format!("A. {}", exec("SELECT C INTO :X FROM S.T1, T2 WHERE C IN (SELECT D FROM T3)")), "A<S.T1 A<T2 A<T3");
    check(&format!("A. {}\nB. {}", exec("INSERT INTO T1 SELECT C FROM T2"), exec("DELETE FROM T1 WHERE C = :X")), "A>T1 A<T2 B>T1");
    check(&format!("A. {}", exec("UPDATE T1 SET C = :X WHERE CURRENT OF C1")), "A>T1");
    // Where it is fetched.
    let cursor = exec("DECLARE C1 CURSOR FOR SELECT C FROM T1");
    check(&format!("A. {cursor} {}\nB. {}", exec("OPEN C1"), exec("FETCH C1 INTO :X")), "B<T1");
    check(&format!("A. {}", exec("FETCH C9 INTO :X")), "A<Cursor:C9");
    check(&format!("A. {}\nB. {}", exec("EXECUTE IMMEDIATE :X"), exec("CALL P1 (:X)")), "A-sql B<>SqlProcedure:P1");
    // The text is known.
    check(&format!("A. {}", exec("EXECUTE IMMEDIATE 'DELETE FROM T1'")), "A>T1");
    let move_to = |sql: &str| format!("MOVE '{sql}' TO Q.");
    check(
        &format!("A. {} {} {}", move_to("INSERT INTO T1 (C) VALUES (''x'')"), exec("PREPARE S1 FROM :Q"), exec("EXECUTE S1 USING :X")),
        "A>T1",
    );
    let cursor = exec("DECLARE C2 CURSOR FOR S2");
    check(
        &format!("A. {cursor} {} {} {}\nB. {}", move_to("SELECT C FROM T1 WHERE C = ?"), exec("PREPARE S2 FROM :Q"), exec("OPEN C2"), exec("FETCH C2 INTO :X")),
        "B<T1",
    );
    // The last one counts; or one of two; or not at all.
    let (one, two, run) = (move_to("DELETE FROM T1"), move_to("DELETE FROM T2"), exec("EXECUTE IMMEDIATE :Q"));
    check(&format!("A. {one} {two} {run}"), "A>T2");
    let choice = format!("IF N = 1 {} ELSE {} END-IF.", one.trim_end_matches('.'), two.trim_end_matches('.'));
    check(&format!("A. {choice} {run}"), "A>T1 A>T2");
    check(&format!("A. PERFORM B. PERFORM D. STOP RUN.\nB. {one}\nC. {two}\nD. {run}"), "D>T1");
    check(&format!("A. {} ACCEPT Q. {}", move_to("DELETE FROM T1"), exec("EXECUTE IMMEDIATE :Q")), "A<terminal A-sql");
    check(&format!("A. {} {}", exec("PREPARE S3 FROM :Q"), exec("EXECUTE S3")), "A-sql");
    // A VARCHAR.
    check(&format!("A. MOVE 'DELETE FROM T1' TO V-TEXT. MOVE 14 TO V-LEN. {}", exec("EXECUTE IMMEDIATE :V")), "A>T1");
    check(&format!("A. {}", exec("COMMIT")), "");
}

/// What is only known for an input is told apart from what always holds.
#[test]
fn executed_sql() {
    let run = "A. ACCEPT Q. EXEC SQL EXECUTE IMMEDIATE :Q END-EXEC.";
    let (one, two) = ((0, "DELETE FROM T1", "one"), (0, "INSERT INTO T2 SELECT C FROM T1", "two"));
    check_executed(run, &[one], "A<terminal A-sql A>T1{one}");
    check_executed(run, &[one, (0, "delete from t1 where c = ?", "two")], "A<terminal A-sql A>T1{one,two}");
    check_executed(run, &[one, two], "A<terminal A-sql A>T1{one} A<T1{two} A>T2{two}");
    // The text of the program tells it.
    let known = "A. EXEC SQL DELETE FROM T1 END-EXEC. EXEC SQL EXECUTE IMMEDIATE :Q END-EXEC.";
    check_executed(known, &[(1, "DELETE FROM T1", "one")], "A>T1 A-sql");
    check_executed(known, &[(1, "SELECT C FROM T1", "one")], "A>T1 A<T1{one} A-sql");
    // A part was known.
    let part = "A. STRING 'DELETE FROM CUST' X DELIMITED BY SIZE INTO Q. EXEC SQL EXECUTE IMMEDIATE :Q END-EXEC.";
    check_executed(part, &[(0, "DELETE FROM CUST7", "one")], "A>CUST?~ A>CUST7{one}");
    // What was executed was known in part, with UNKNOWN_PART for the rest; or not at all.
    let hole = |text: &str| text.replace('_', &dataflow::UNKNOWN_PART.to_string());
    check_executed(run, &[(0, &hole("DELETE FROM T1 WHERE C = _"), "one")], "A<terminal A-sql A>T1~{one}");
    check_executed(run, &[(0, &hole("DELETE FROM T1 WHERE C = _"), "one"), (0, "DELETE FROM T1", "two")], "A<terminal A-sql A>T1{one,two}");
    check_executed(run, &[(0, &hole("_"), "one")], "A<terminal A-sql");
    // In the paragraph of FETCH.
    let cursor = "A. EXEC SQL DECLARE C2 CURSOR FOR S2 END-EXEC. EXEC SQL PREPARE S2 FROM :Q END-EXEC.\nB. EXEC SQL FETCH C2 INTO :X END-EXEC.";
    check_executed(cursor, &[(2, "SELECT C FROM T1", "one")], "B<Cursor:C2 B<T1{one}");
}

#[test]
fn cics() {
    let exec = |s: &str| format!("EXEC CICS {s} END-EXEC.");
    check(&format!("A. {} {}", exec("READ FILE('CUST') INTO(X) RIDFLD(N) UPDATE"), exec("REWRITE FILE('CUST') FROM(X)")), "A<>CicsFile:CUST");
    check(&format!("A. {}\nB. {}", exec("SEND MAP('M1') MAPSET('MS')"), exec("RECEIVE MAP('M1') MAPSET('MS')")), "A>Map:M1 B<Map:M1");
    check(&format!("A. {}", exec("WRITEQ TS QUEUE(X) FROM(X)")), "A>Queue:X");
    check(&format!("A. {} {}", exec("LINK PROGRAM('SUB') COMMAREA(X)"), exec("RETURN TRANSID('T1') COMMAREA(X)")), "A<>SUB* A>Transaction:T1");
    // What the program does with it counts, if that is known.
    let link = |name: &str| exec(&format!("LINK PROGRAM('{name}') COMMAREA(X)"));
    check(&format!("A. {} {}", link("SHOWS"), link("SETS")), "A>SHOWS A<SETS");
    check(&format!("A. {}", exec("XCTL PROGRAM('SETS') COMMAREA(X)")), "A-SETS");
    check(&format!("A. {} {}", exec("LINK PROGRAM('SUB') CHANNEL('C')"), exec("LINK PROGRAM('SUB2')")), "A<>SUB A-SUB2");
}

#[test]
fn reports() {
    check("A. INITIATE R1.\nB. GENERATE LINE-1.\nC. GENERATE R1.\nD. TERMINATE R1.", "B>H[PRT] C>H[PRT] D>H[PRT]");
}

#[test]
fn containers() {
    let exec = |s: &str| format!("EXEC CICS {s} END-EXEC.");
    check(
        &format!("A. {} {}", exec("PUT CONTAINER('C1') CHANNEL('CH') FROM(X)"), exec("GET CONTAINER('C1') INTO(X)")),
        "A>CH/C1 A<Container:C1",
    );
    check(&format!("A. {}", exec("MOVE CONTAINER('C1') AS('C2') CHANNEL('CH') TOCHANNEL('DH')")), "A<CH/C1 A>DH/C2");
    // The name is in an item.
    check(&format!("A. MOVE 'C3' TO PGM. {}", exec("PUT CONTAINER(PGM) FROM(X)")), "A>Container:C3");
    check(&format!("A. MOVE 'CUST' TO PGM. {}", exec("READ FILE(PGM) INTO(X) RIDFLD(N)")), "A<CicsFile:CUST");
}

#[test]
fn ims() {
    let exec = |s: &str| format!("EXEC DLI {s} END-EXEC.");
    check(
        &format!("A. {}\nB. {}", exec("GU USING PCB(1) SEGMENT(CUST) WHERE(KEY=X) SEGMENT(ORD) INTO(X)"), exec("REPL SEGMENT(ORD) FROM(X)")),
        "A<Segment:ORD B>Segment:ORD",
    );
    check(&format!("A. {}", exec("GN USING PCB(1) SEGMENT(CUST) INTO(X) SEGMENT(ORD) INTO(Q)")), "A<Segment:CUST A<Segment:ORD");
    check(&format!("A. {} {}", exec("GN USING PCB(2) INTO(X)"), exec("DLET SEGMENT(CUST) FROM(X)")), "A<Segment:PCB(2) A>Segment:CUST");
    check(&format!("A. MOVE 'CUST' TO PGM. {} {}", exec("GU SEGMENT((PGM)) INTO(X)"), exec("CHKP ID(X)")), "A<Segment:CUST");
}

/// What an EXECUTE IMMEDIATE in a last paragraph E does.
#[track_caller]
fn check_sql(before: &str, expected: &str) {
    check(&format!("{before}\nE. EXEC SQL EXECUTE IMMEDIATE :Q END-EXEC."), expected);
}

#[test]
fn sql_put_together() {
    check_sql("STRING 'DELETE FROM T1 WHERE C = ' N DELIMITED BY SIZE INTO Q.", "E>T1~");
    check_sql("ACCEPT X. STRING 'DELETE FROM T_' X ' WHERE C = 1' DELIMITED BY SIZE INTO Q.", "<terminal E>T_?~");
    // Of the first one only DELETE is taken.
    check_sql("MOVE 'T7' TO PGM. STRING 'DELETE FROM S.' PGM DELIMITED BY SPACE ' WHERE C = 1' DELIMITED BY SIZE INTO Q.", "E-sql");
    check_sql("ACCEPT PGM. STRING 'DELETE FROM ' DELIMITED BY SIZE PGM DELIMITED BY SPACE ' WHERE C = 1' DELIMITED BY SIZE INTO Q.", "<terminal E>sql~");
    check_sql("MOVE 'T7' TO PGM. STRING 'DELETE FROM S.' DELIMITED BY SIZE PGM DELIMITED BY ' ' ' WHERE C = 1' DELIMITED BY SIZE INTO Q.", "E>S.T7");
    check_sql("MOVE 'T7' TO PGM. STRING 'DELETE FROM S.' FUNCTION TRIM(PGM) '_OLD' DELIMITED BY SIZE INTO Q.", "E>S.T7_OLD");
    // OWP-054: the part is one of the argument. OWP-056: of the function itself, which is not worked out.
    check_sql("MOVE 'T7X' TO PGM. STRING 'DELETE FROM S.' FUNCTION TRIM(PGM(1:2)) '_OLD' DELIMITED BY SIZE INTO Q.", "E>S.T7_OLD");
    check_sql("MOVE 'T7X' TO PGM. STRING 'DELETE FROM S.' FUNCTION TRIM(PGM)(1:2) '_OLD' DELIMITED BY SIZE INTO Q.", "E>S.?_OLD~");
    // OWP-055: an element has its 8 characters, though not known, whatever is in its subscript (HRLHLHCLANU045F005).
    for subscript in ["2", "FUNCTION NUMVAL(X)", "FUNCTION NUMVAL(X(1:1))"] {
        check_sql(&format!("STRING TE({subscript}) 'DELETE FROM T1' DELIMITED BY SIZE INTO V-TEXT. MOVE V-TEXT(9:14) TO Q."), "E>T1");
    }
    // The name is one of two.
    check_sql(
        "IF N = 1 MOVE 'T1' TO PGM ELSE MOVE 'T2' TO PGM END-IF. STRING 'DELETE FROM ' PGM DELIMITED BY SIZE INTO Q.",
        "E>T1 E>T2",
    );
    // Nothing at all.
    check_sql("ACCEPT PGM. STRING PGM X DELIMITED BY SIZE INTO Q.", "<terminal E-sql");
}

#[test]
fn sql_put_together_in_steps() {
    check_sql(
        "MOVE 1 TO N. STRING 'SELECT C ' DELIMITED BY SIZE INTO Q POINTER N. STRING 'FROM T1' DELIMITED BY SIZE INTO Q WITH POINTER N.",
        "E<T1",
    );
    // Each round adds to it.
    check_sql(
        "MOVE 1 TO N. STRING 'DELETE FROM T1 WHERE C = 0 ' DELIMITED BY SIZE INTO Q POINTER N.\nPERFORM 3 TIMES STRING ' OR C = ' X DELIMITED BY SIZE INTO Q POINTER N END-PERFORM.",
        "E>T1",
    );
    check_sql(
        "MOVE 1 TO N. STRING 'SELECT C' DELIMITED BY SIZE INTO Q POINTER N.\nPERFORM 3 TIMES STRING ', ' X DELIMITED BY SIZE INTO Q POINTER N END-PERFORM.\nSTRING ' FROM T1' DELIMITED BY SIZE INTO Q POINTER N.",
        "E<T1",
    );
    check_sql("MOVE 'DELETE FROM' TO Q. MOVE 'T1' TO Q(13:2).", "E>T1");
    check_sql("MOVE 'DELETE FROM T1' TO Q. MOVE 'T2' TO Q(N:2).", "E-sql");
    // By another item.
    check_sql("MOVE 'DELETE FROM T1' TO V-TEXT. MOVE V-TEXT TO Q.", "E>T1");
}

#[test]
fn sql_put_together_elsewhere() {
    let paragraphs = "B. STRING 'DELETE FROM ' PGM DELIMITED BY SIZE INTO Q.\nC. EXEC SQL EXECUTE IMMEDIATE :Q END-EXEC.";
    // In a paragraph which is performed for several tables.
    check(&format!("A. MOVE 'T1' TO PGM. PERFORM B THRU C. MOVE 'T2' TO PGM. PERFORM B THRU C. STOP RUN.\n{paragraphs}"), "C>T1 C>T2");
    // It does not tell from where B was performed when it was executed.
    check(
        &format!("A. MOVE 'T1' TO PGM. PERFORM B. EXEC SQL EXECUTE IMMEDIATE :Q END-EXEC. MOVE 'T2' TO PGM. PERFORM B. STOP RUN.\n{paragraphs}"),
        "A>T1 A>T2 C>T1? C>T2?",
    );
    // A program which is called may change it.
    check("A. MOVE 'DELETE FROM T1' TO Q. CALL 'SUB' USING Q. EXEC SQL EXECUTE IMMEDIATE :Q END-EXEC.", "A<>SUB* A-sql");
    // In an earlier call of the program.
    check_sql("IF N = 1 MOVE 'DELETE FROM T1' TO Q END-IF.", "E>T1");
}

#[test]
fn sql_in_a_group() {
    let run = "EXEC SQL EXECUTE IMMEDIATE :W END-EXEC.";
    check(&format!("A. MOVE 'T1' TO W-NAME. {run}"), "A>S.T1");
    check(&format!("A. ACCEPT W-NAME. {run}"), "A<terminal A>S.?~");
}

/// Oracle: `@` and the name of a database link after that of a table or a procedure, which is
/// told apart. For Db2 `@` can be in a name.
#[test]
fn database_links() {
    let sql = |s: &str| format!("A. EXEC SQL {s} END-EXEC.");
    let oracle = |procedure: &str, expected: &str| check_for(procedure, &[], expected, true);
    oracle(&sql("DELETE FROM EMP@REMOTE"), "A>Table:EMP via REMOTE");
    oracle(&sql("SELECT C INTO :X FROM SCOTT.EMP@REMOTE"), "A<Table:SCOTT.EMP via REMOTE");
    oracle(&sql("SELECT C INTO :X FROM EMP@REMOTE.EXAMPLE.COM"), "A<Table:EMP via REMOTE.EXAMPLE.COM");
    oracle(&sql("SELECT C INTO :X FROM SCOTT.EMP@REMOTE.EXAMPLE.COM"), "A<Table:SCOTT.EMP via REMOTE.EXAMPLE.COM");
    oracle(&sql("INSERT INTO T SELECT C FROM EMP@REMOTE"), "A>T A<Table:EMP via REMOTE");
    oracle(&sql("CALL RAISE_SALARY@DALLAS(:N)"), "A<>SqlProcedure:RAISE_SALARY via DALLAS");
    check(&sql("DELETE FROM EMP@REMOTE"), "A>EMP@REMOTE");
    let run = "A. EXEC SQL EXECUTE IMMEDIATE :Q END-EXEC.";
    check_for(run, &[(0, "DELETE FROM EMP@REMOTE", "one")], "A-sql A>Table:EMP via REMOTE{one}", true);
}

/// Db2: the statement in FINAL TABLE changes its table, and the query around it reads the rows (data-change-table-reference,
/// Db2 12 for z/OS SQL Reference SC27-8859-02, p. 1055).
#[test]
fn table_of_final_table() {
    let sql = |s: &str| format!("A. EXEC SQL {s} END-EXEC.");
    check(&sql("SELECT C INTO :X FROM FINAL TABLE (INSERT INTO T (C) VALUES (1))"), "A<>T");
    check(&sql("SELECT C INTO :X FROM OLD TABLE (DELETE FROM T WHERE C IN (SELECT C FROM U))"), "A<>T A<U");
}

/// The text of `PIC X(n) VARYING` of Pro*COBOL is in NAME-ARR.
#[test]
fn varying_text() {
    let procedure = "A. MOVE 'DELETE FROM T1' TO VT-ARR. MOVE 14 TO VT-LEN. EXEC SQL EXECUTE IMMEDIATE :VT END-EXEC.";
    check_for(procedure, &[], "A>T1", true);
}

/// Pro*COBOL: the tables in a block of PL/SQL which is the text of dynamic SQL (G 9-22).
#[test]
fn dynamic_blocks_of_pl_sql() {
    let block = "BEGIN DELETE FROM T1; UPDATE T2 SET C = 1; END;";
    let run = format!("A. MOVE '{block}' TO Q. EXEC SQL PREPARE S1 FROM :Q END-EXEC. EXEC SQL EXECUTE S1 END-EXEC.");
    check_for(&run, &[], "A>T1 A>T2", true);
    let immediate = "A. EXEC SQL EXECUTE IMMEDIATE 'BEGIN DELETE FROM T1; UPDATE T2 SET C = 1; END;' END-EXEC.";
    check_for(immediate, &[], "A>T1 A>T2", true);
}

/// Pro*COBOL: the database of AT, by its name or a host variable, is told apart from the table;
/// a cursor is at that of its DECLARE, a prepared statement at that of its DECLARE STATEMENT.
#[test]
fn databases_of_at() {
    let sql = |s: &str| format!("EXEC SQL {s} END-EXEC.");
    let oracle = |procedure: &str, expected: &str| check_for(procedure, &[], expected, true);
    oracle(&format!("A. {}", sql("AT REMOTE DELETE FROM EMP")), "A>EMP at REMOTE");
    oracle(&format!("A. {}", sql("AT REMOTE DELETE FROM EMP@LINK")), "A>Table:EMP via LINK at REMOTE");
    oracle(&format!("A. MOVE 'oracle1' TO PGM. {}", sql("AT :PGM SELECT C INTO :X FROM EMP")), "A<EMP at ORACLE1");
    oracle(&format!("A. {}", sql("AT REMOTE CALL RAISE_SALARY(:N)")), "A<>SqlProcedure:RAISE_SALARY at REMOTE");
    let cursor = sql("AT REMOTE DECLARE C1 CURSOR FOR SELECT C FROM EMP");
    oracle(&format!("A. {cursor} {} {}", sql("OPEN C1"), sql("FETCH C1 INTO :X")), "A<EMP at REMOTE");
    let declared = sql("AT REMOTE DECLARE S1 STATEMENT");
    let run = format!("A. {declared} MOVE 'DELETE FROM EMP' TO Q. {} {}", sql("PREPARE S1 FROM :Q"), sql("EXECUTE S1"));
    oracle(&run, "A>EMP at REMOTE");
    oracle(&format!("A. {} {}", sql("DECLARE REMOTE DATABASE"), sql("DELETE FROM EMP")), "A>EMP");
}

/// Pro*COBOL: the tables of the statements of SQL in a block of PL/SQL (G E-28, chapter 6). A
/// name without a colon there is a variable of PL/SQL.
#[test]
fn blocks_of_pl_sql() {
    let block = "EXECUTE DECLARE N NUMBER; BEGIN SELECT A INTO N FROM DEPT WHERE B = :X; \
        IF N > 0 THEN UPDATE EMP SET SAL = :N WHERE C = N; ELSE INSERT INTO LOG VALUES (N); END IF; \
        DELETE FROM OLD; END;";
    check_for(&format!("A. EXEC SQL {block} END-EXEC."), &[], "A<DEPT A>EMP A>LOG A>OLD", true);
    let exec = parse_sql(block).unwrap();
    let found = dataflow::sql_tables(&exec);
    let expected = [("DEPT", "SELECT"), ("EMP", "UPDATE"), ("LOG", "INSERT"), ("OLD", "DELETE")];
    assert_eq!(found, expected.map(|(t, v)| (t.to_string(), v.to_string())));
}

/// The tables which one statement changes and reads beside the usual: each INTO of a multitable INSERT
/// (multi_table_insert::= of INSERT, SQL Language Reference 26, chapter 18), INSERT of a record and SET ROW of PL/SQL
/// (chapter 14 of the PL/SQL Language Reference 26), FROM and USING of UPDATE and DELETE (from_using_clause::=; OpenESQL,
/// HRDBRHESQL11 of Visual COBOL 11.0, "UPDATE" of Transact-SQL), where FROM can name the table which is changed.
#[test]
fn other_tables_of_a_statement() {
    let cases: &[(&str, &[(&str, &str)])] = &[
        ("INSERT ALL INTO T1 (A) VALUES (B) INTO T2 (A) VALUES (B) SELECT B FROM U", &[("T1", "INSERT"), ("T2", "INSERT"), ("U", "SELECT")]),
        ("EXECUTE BEGIN INSERT ALL INTO T1 (A) VALUES (B) SELECT B FROM U; END;", &[("T1", "INSERT"), ("U", "SELECT")]),
        ("EXECUTE DECLARE R T1%ROWTYPE; BEGIN INSERT INTO T1 VALUES R; UPDATE T2 SET ROW = R; END;", &[("T1", "INSERT"), ("T2", "UPDATE")]),
        ("UPDATE T1 SET A = U.B FROM U WHERE T1.K = U.K", &[("T1", "UPDATE"), ("U", "SELECT")]),
        ("UPDATE E SET A = U.B FROM T1 AS E JOIN U ON E.K = U.K", &[("T1", "UPDATE"), ("T1", "SELECT"), ("U", "SELECT")]),
        // With a name of its own after it, T1 is the table, whatever FROM calls T1.
        ("UPDATE T1 E SET E.A = 1 FROM U T1 WHERE E.K = T1.K", &[("T1", "UPDATE"), ("U", "SELECT")]),
        ("DELETE E FROM T1 E, U WHERE E.K = U.K", &[("T1", "DELETE"), ("T1", "SELECT"), ("U", "SELECT")]),
        ("DELETE FROM T1 USING U WHERE T1.K = U.K", &[("T1", "DELETE"), ("U", "SELECT")]),
        // The name of a query is no table.
        ("UPDATE S SET X = 1 FROM (SELECT B X FROM U) AS S", &[("U", "SELECT")]),
    ];
    for (sql, expected) in cases {
        let found = dataflow::sql_tables(&parse_sql(sql).unwrap());
        assert_eq!(found, expected.iter().map(|(t, v)| (t.to_string(), v.to_string())).collect::<Vec<_>>(), "{sql}");
    }
    check_for("A. EXEC SQL INSERT ALL INTO T1 (A) VALUES (B) INTO T2 (A) VALUES (B) SELECT B FROM U END-EXEC.", &[], "A>T1 A>T2 A<U", true);
}

/// Pro*COBOL: EXECUTE IMMEDIATE of PL/SQL in a block, of a literal, of a host variable whose
/// texts are known, or of a variable of the block to which only literals are assigned; else
/// the SQL is not known.
#[test]
fn execute_immediate_in_blocks_of_pl_sql() {
    let block = |b: &str| format!("EXEC SQL EXECUTE {b} END-EXEC.");
    let check = |procedure: String, expected: &str| check_for(&procedure, &[], expected, true);
    check(format!("A. {}", block("BEGIN EXECUTE IMMEDIATE 'DELETE FROM T1'; END;")), "A>T1");
    check(format!("A. {}", block("BEGIN EXECUTE IMMEDIATE 'DELETE FROM T4 WHERE C = :1' USING :X; END;")), "A>T4");
    check(format!("A. MOVE 'DELETE FROM T2' TO Q. {}", block("BEGIN EXECUTE IMMEDIATE :Q; END;")), "A>T2");
    // The block may change what it is given, but only while it runs: after it, Q is unknown.
    let after = block("BEGIN :Q := 'X'; END;");
    check(format!("A. MOVE 'DELETE FROM T2' TO Q. {after} EXEC SQL EXECUTE IMMEDIATE :Q END-EXEC."), "A-sql");
    // One which only reads it leaves it as it was; one whose structure is not known may not.
    let reads = block("BEGIN IF :Q IS NULL THEN RETURN; END IF; END;");
    check(format!("A. MOVE 'DELETE FROM T2' TO Q. {reads} EXEC SQL EXECUTE IMMEDIATE :Q END-EXEC."), "A>T2");
    let reads = block("BEGIN IF CASE WHEN :Q IS NULL THEN 1 END = 1 THEN RETURN; END IF; END;");
    check(format!("A. MOVE 'DELETE FROM T2' TO Q. {reads} EXEC SQL EXECUTE IMMEDIATE :Q END-EXEC."), "A>T2");
    // Text which is no PL/SQL.
    let unknown = block("BEGIN :Q FROB; END;");
    check(format!("A. MOVE 'DELETE FROM T2' TO Q. {unknown} EXEC SQL EXECUTE IMMEDIATE :Q END-EXEC."), "A-sql");
    check(format!("A. MOVE 'DELETE FROM T2' TO Q. {after} MOVE 'DELETE FROM T6' TO Q. {}", block("BEGIN EXECUTE IMMEDIATE :Q; END;")), "A>T6");
    check(format!("A. {}", block("DECLARE S VARCHAR2(100) := 'DELETE FROM T3'; BEGIN EXECUTE IMMEDIATE S; END;")), "A>T3");
    check(format!("A. {}", block("DECLARE S VARCHAR2(100); BEGIN S := 'DELETE FROM T5'; EXECUTE IMMEDIATE S; END;")), "A>T5");
    // Given another value by SQL, or by a procedure.
    check(format!("A. {}", block("DECLARE S VARCHAR2(100) := 'DELETE FROM T5'; BEGIN SELECT C INTO S FROM U; EXECUTE IMMEDIATE S; END;")), "A<U A>T5 A-sql");
    check(format!("A. {}", block("DECLARE S VARCHAR2(100) := 'DELETE FROM T5'; BEGIN P(S); EXECUTE IMMEDIATE S; END;")), "A>T5 A-sql");
    check(format!("A. {}", block("DECLARE S VARCHAR2(100); BEGIN S := 'DELETE FROM ' || T; EXECUTE IMMEDIATE S; END;")), "A-sql");
    check(format!("A. {}", block("BEGIN EXECUTE IMMEDIATE 'DELETE FROM ' || :Q; END;")), "A-sql");
    check(format!("A. {}", block("BEGIN UPDATE EMP SET C = 1; EXECUTE IMMEDIATE 'INSERT INTO LOG VALUES (1)'; END;")), "A>EMP A>LOG");
}

/// MINUS, START WITH and CONNECT BY of Oracle (G E-60), and LOCK TABLE of more than one (G 3-17).
#[test]
fn sql_of_oracle() {
    let sql = |s: &str| format!("A. EXEC SQL {s} END-EXEC.");
    check(&sql("SELECT C INTO :X FROM T MINUS SELECT C FROM U"), "A<T A<U");
    check(&sql("SELECT C INTO :X FROM T WHERE A = 1 START WITH B = :N CONNECT BY PRIOR C = D"), "A<T");
    check(&sql("SELECT C INTO :X FROM T CONNECT BY PRIOR C = D START WITH B IN (SELECT B FROM U)"), "A<T A<U");
    check(&sql("LOCK TABLE T, U IN ROW SHARE MODE NOWAIT"), "A-T A-U");
}

/// Pro*COBOL: EXECUTE IMMEDIATE with its text without quotes (G E-32), and with a host
/// variable without its colon (G 10-17).
#[test]
fn execute_immediate_of_pro_cobol() {
    check_for("A. EXEC SQL EXECUTE IMMEDIATE DELETE FROM T1 WHERE C = 1 END-EXEC.", &[], "A>T1", true);
    check_for("A. EXEC SQL EXECUTE IMMEDIATE BEGIN DELETE FROM T3; END; END-EXEC.", &[], "A>T3", true);
    check_for("A. MOVE 'DELETE FROM T2' TO Q. EXEC SQL EXECUTE IMMEDIATE Q END-EXEC.", &[], "A>T2", true);
}

/// [MF] The item after RETURNING of a CALL has the storage of that of the header (HRLHLHDPF602), or is the first parameter
/// (HHMXCHMIXL19): what a program does which is known tells the way of the data; one without RETURNING in its header gives it a
/// value (HRLHLHPDF804). Of a program which is not known, and in other dialects, see the first and the last case.
#[test]
fn item_after_returning_hrlhlhdpf602_hhmxchmixl19() {
    let main = |set: &str| {
        format!("{set}IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 R PIC 9(4).\nPROCEDURE DIVISION.\nA.\n    CALL 'SUB' RETURNING R.\n    STOP RUN.\nEND PROGRAM T.\n")
    };
    let sub = |header: &str, statement: &str| {
        format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. SUB.\nDATA DIVISION.\nLINKAGE SECTION.\n01 L PIC 9(4).\nPROCEDURE DIVISION{header}.\n    {statement}\n    GOBACK.\nEND PROGRAM SUB.\n")
    };
    let first = "$SET DEFAULTCALLS\"1024\"\n";
    // Reads (from the program), writes (to it), unsure.
    for (dialect, set, called, expected) in [
        (Dialect::MicroFocus, "", String::new(), (true, true, true)),
        (Dialect::MicroFocus, first, String::new(), (true, true, true)),
        (Dialect::MicroFocus, "", sub(" RETURNING L", "MOVE 1 TO L."), (true, false, false)),
        (Dialect::MicroFocus, "", sub(" RETURNING L", "DISPLAY L."), (false, true, false)),
        (Dialect::MicroFocus, first, sub(" RETURNING L", "ADD 1 TO L. DISPLAY L."), (true, true, false)),
        (Dialect::MicroFocus, "", sub(" RETURNING L", "CONTINUE."), (false, false, false)),
        (Dialect::MicroFocus, "", sub("", "MOVE 1 TO RETURN-CODE."), (true, false, false)),
        // With 1024 no page tells what a program without RETURNING gets; the item can keep its value where L gets one on some paths.
        (Dialect::MicroFocus, first, sub("", "MOVE 1 TO RETURN-CODE."), (true, true, true)),
        (Dialect::MicroFocus, "", sub(" RETURNING L", "IF RETURN-CODE = 1 MOVE 1 TO L."), (true, false, false)),
        (Dialect::Ibm, "", String::new(), (true, false, false)),
    ] {
        let m = analyze(&parse(&format!("{}{called}", main(set))), Options::of(dialect));
        let passed = calls::passed(&m, others());
        let d = dataflow::analyze(&m.programs, 0, &Context { passed: &passed[0], parse_sql: &parse_sql, executed: &[], oracle: false, varchar: m.oracle.varchar });
        let [t] = &d.transfers[..] else { panic!("{:?}", d.transfers) };
        assert_eq!((t.reads, t.writes, t.unsure), expected, "{set}{called}");
    }
}

/// The way of an argument into a program: it is there if the program may use the value from before the CALL, if only to change it, on
/// any path; not if every path gives the item another value first. [MF] The same for the item after RETURNING (HRLHLHDPF602). What
/// arithmetic does without ON SIZE ERROR is `run.division-by-zero` and `run.not-on-size-error-alone`, for GnuCOBOL measured with cobc 3.2.
#[test]
fn way_of_an_argument_into_a_program_hrlhlhdpf602() {
    let way = |dialect: Dialect, phrase: &str, linkage: &str, statements: &str| {
        let main = format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 R PIC 9(4).\nPROCEDURE DIVISION.\nA.\n    CALL 'SUB' {phrase} R.\n    STOP RUN.\nEND PROGRAM T.\n");
        // After `|` the programs which it contains.
        let program = |name: &str, linkage: &str, header: &str, statements: &str| {
            let (statements, contained) = statements.split_once('|').unwrap_or((statements, ""));
            format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. {name}.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 V PIC 9(4) VALUE 1.\n01 W PIC X(4) VALUE 'ABCD'.\nLINKAGE SECTION.\n{linkage}\nPROCEDURE DIVISION{header}.\nB.\n    {statements}\n    GOBACK.\nC.\n    MOVE 5 TO V.\n{contained}END PROGRAM {name}.\n")
        };
        let sub = program("SUB", linkage, &format!(" {phrase} L"), statements);
        // Another one, which adds to its parameter.
        let adds = program("ADDS", "01 L PIC 9(4).", " USING L", "ADD 1 TO L.");
        let m = analyze(&parse(&format!("{main}{sub}{adds}")), Options::of(dialect));
        let passed = calls::passed(&m, others());
        let d = dataflow::analyze(&m.programs, 0, &Context { passed: &passed[0], parse_sql: &parse_sql, executed: &[], oracle: false, varchar: m.oracle.varchar });
        let [t] = &d.transfers[..] else { panic!("{:?}", d.transfers) };
        let way = match (t.writes, t.reads) {
            (true, true) => "both",
            (true, false) => "in",
            (false, true) => "out",
            _ => "none",
        };
        format!("{way}{}", if t.unsure { ", unsure" } else { "" })
    };
    let number = "01 L PIC 9(4).";
    let group = "01 L.\n 03 L1 PIC 99.\n 03 L2 PIC 99.";
    let cases: &[(&str, &str, &str)] = &[
        // One path sets it.
        (number, "IF V = 1 MOVE 2 TO L. ADD 1 TO L.", "both"),
        (number, "IF V = 1 MOVE 2 TO L. SUBTRACT 1 FROM L.", "both"),
        (number, "IF V = 1 MOVE 2 TO L. MULTIPLY 2 BY L.", "both"),
        (number, "IF V = 1 MOVE 2 TO L. INSPECT W TALLYING L FOR ALL 'A'.", "both"),
        (number, "IF V = 1 MOVE 2 TO L. INSPECT L REPLACING ALL '1' BY '2'.", "both"),
        (number, "IF V = 1 MOVE 2 TO L. STRING 'A' DELIMITED BY SIZE INTO W POINTER L.", "both"),
        (number, "IF V = 1 MOVE 2 TO L. UNSTRING W DELIMITED BY 'B' INTO V TALLYING IN L.", "both"),
        (number, "IF V = 1 MOVE 2 TO L. DISPLAY L.", "both"),
        (number, "IF V = 1 MOVE 2 TO L. CALL 'ADDS' USING L.", "both"),
        (number, "IF V = 1 GO TO C. MOVE 2 TO L. ADD 1 TO L.", "out"),
        // Every path sets all of it first.
        (number, "MOVE 2 TO L. ADD 1 TO L.", "out"),
        (number, "IF V = 1 MOVE 2 TO L ELSE MOVE 3 TO L. ADD 1 TO L.", "out"),
        (number, "MOVE 2 TO L. DISPLAY L.", "out"),
        (number, "MOVE 2 TO L. CALL 'ADDS' USING L.", "out"),
        (number, "INITIALIZE L. ADD 1 TO L.", "out"),
        // Only the items of the category get a value (HRLHLHPDF90B).
        (number, "INITIALIZE L REPLACING NUMERIC DATA BY 2. ADD 1 TO L.", "out"),
        (number, "INITIALIZE L REPLACING ALPHANUMERIC DATA BY 'A'. ADD 1 TO L.", "both"),
        (number, "COMPUTE L = V + 1. ADD 1 TO L.", "out"),
        (number, "PERFORM VARYING L FROM 1 BY 1 UNTIL L > 3 DISPLAY L END-PERFORM.", "out"),
        // The value from before is the first one, or may stay.
        (number, "ADD 1 TO L. MOVE 2 TO L.", "both"),
        (number, "PERFORM VARYING L FROM L BY 1 UNTIL L > 3 CONTINUE END-PERFORM.", "both"),
        (number, "PERFORM UNTIL V > 3 ADD 1 TO L V MOVE 0 TO L END-PERFORM.", "both"),
        (number, "COMPUTE L = V * 9999 ON SIZE ERROR CONTINUE END-COMPUTE. ADD 1 TO L.", "both"),
        (number, "MOVE 1 TO L(1:1). ADD 1 TO L.", "both"),
        // A group and its fields.
        (group, "MOVE '0101' TO L. ADD 1 TO L1.", "out"),
        (group, "MOVE 1 TO L1. ADD 1 TO L1.", "out"),
        (group, "MOVE 1 TO L1. ADD 1 TO L2.", "both"),
        (group, "MOVE 1 TO L1. DISPLAY L.", "both"),
        (group, "IF V = 1 MOVE '0101' TO L. ADD 1 TO L2.", "both"),
        // It is only given a value.
        (number, "IF V = 1 MOVE 2 TO L.", "out"),
    ];
    for &(linkage, statements, expected) in cases {
        for (dialect, phrase) in [(Dialect::MicroFocus, "USING"), (Dialect::Ibm, "USING"), (Dialect::MicroFocus, "RETURNING")] {
            assert_eq!(way(dialect, phrase, linkage, statements), expected, "{dialect:?} {phrase} {linkage} {statements}");
        }
    }
    // Whether arithmetic without ON SIZE ERROR gives its target a value in any case.
    let not_alone = "COMPUTE L = V * 9999 NOT ON SIZE ERROR CONTINUE END-COMPUTE. ADD 1 TO L.";
    for (dialect, statements, expected) in [
        // A division by zero leaves the target of GnuCOBOL; the others end the program.
        (Dialect::GnuCobol, "COMPUTE L = 5 / V. ADD 1 TO L.", "both"),
        (Dialect::GnuCobol, "DIVIDE 5 BY V GIVING L. ADD 1 TO L.", "both"),
        (Dialect::GnuCobol, "COMPUTE L = V * 9999. ADD 1 TO L.", "out"),
        (Dialect::GnuCobol, "MULTIPLY 9999 BY V GIVING L. ADD 1 TO L.", "out"),
        (Dialect::Ibm, "COMPUTE L = 5 / V. ADD 1 TO L.", "out"),
        (Dialect::Ibm, "COMPUTE L = V ** 2. ADD 1 TO L.", "out"),
        (Dialect::MicroFocus, "DIVIDE 5 BY V GIVING L. ADD 1 TO L.", "out"),
        (Dialect::MicroFocus, "COMPUTE L = V ** 2. ADD 1 TO L.", "both"),
        // NOT ON SIZE ERROR alone keeps the target on overflow, but for Micro Focus.
        (Dialect::GnuCobol, not_alone, "both"),
        (Dialect::Ibm, not_alone, "both"),
        (Dialect::MicroFocus, not_alone, "out"),
    ] {
        assert_eq!(way(dialect, "USING", number, statements), expected, "{dialect:?} {statements}");
    }
    // MLB-042 and MLB-082: after flags X"80" CBL_READ_FILE leaves its buffer, so that a program which forwards its parameter to
    // it neither reads nor writes it (HRCLRHCALL3K). Of a CALL of the routine itself the handle is read and the offset written.
    let transfer = |main: &str, sub: &str| {
        let program = |name: &str, header: &str, statements: &str| {
            format!(
                "IDENTIFICATION DIVISION.\nPROGRAM-ID. {name}.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n\
                 01 H PIC X(4) COMP-5 VALUE 0.\n01 OFF PIC X(8) COMP-X VALUE 0.\n01 CNT PIC X(4) COMP-X VALUE 5.\n\
                 01 A PIC X(5).\nLINKAGE SECTION.\n01 P PIC X(5).\nPROCEDURE DIVISION{header}.\nS.\n    {statements}\nEND PROGRAM {name}.\n"
            )
        };
        let source = format!("{}{}", program("T", "", main), program("SUB", " USING P", sub));
        let m = analyze(&parse(&source), Options::of(Dialect::MicroFocus));
        let passed = calls::passed(&m, others());
        let d = dataflow::analyze(&m.programs, 0, &Context { passed: &passed[0], parse_sql: &parse_sql, executed: &[], oracle: false, varchar: m.oracle.varchar });
        let [t] = &d.transfers[..] else { panic!("{:?}", d.transfers) };
        let argument = passed[0][0].arguments[if main.contains("CBL_READ_FILE") { 4 } else { 0 }].as_ref().map(|d| (d.reads, d.writes));
        (t.reads, t.writes, t.unsure, argument)
    };
    let read_file = |flags: &str, buffer: &str| format!("CALL 'CBL_READ_FILE' USING H OFF CNT {flags} {buffer}.");
    assert_eq!(transfer(&read_file("X'80'", "A"), "GOBACK."), (true, true, false, Some((false, false))));
    assert_eq!(transfer("CALL 'SUB' USING A.", &read_file("X'80'", "P")), (false, false, false, Some((false, false))));
    assert_eq!(transfer("CALL 'SUB' USING A.", &read_file("X'00'", "P")), (true, false, false, Some((false, true))));
    // The use is in a contained program, whose order is not looked at.
    let contained = "MOVE 2 TO L. CALL 'IN-IT'.|IDENTIFICATION DIVISION.\nPROGRAM-ID. IN-IT.\nPROCEDURE DIVISION.\nA.\n    ADD 1 TO L.\nEND PROGRAM IN-IT.\n";
    // The text of a COPY is missing, so that nothing is known of the program.
    let gap = "MOVE 2 TO L. ADD 1 TO L. COPY MISSING.";
    for dialect in [Dialect::MicroFocus, Dialect::Ibm] {
        assert_eq!(way(dialect, "USING", "01 L GLOBAL PIC 9(4).", contained), "both", "{dialect:?}");
        assert_eq!(way(dialect, "USING", number, gap), "both, unsure", "{dialect:?}");
    }
}
