//! Files, tables, queues and programs which data comes from and goes to.

use koopa_parser::{CobolParser, ParserConfig, SourceFormat};
use koopa_semantics::dataflow::{self, Context, StoreKind};
use koopa_semantics::*;
use std::rc::Rc;
use std::sync::OnceLock;

fn parse(source: &str) -> Rc<koopa_core::trees::Tree> {
    // Reading the grammars takes much longer than parsing.
    thread_local!(static PARSER: CobolParser =
        CobolParser::new(ParserConfig { format: SourceFormat::FREE, ..Default::default() }).unwrap());
    let results = PARSER.with(|p| p.parse_string(source));
    assert!(results.valid, "{:?}\n{source}", results.errors);
    results.tree.unwrap()
}

fn parse_sql(sql: &str) -> Option<Rc<koopa_core::trees::Tree>> {
    fn first(node: &Rc<koopa_core::trees::Tree>) -> Option<Rc<koopa_core::trees::Tree>> {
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
        let source = format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. {name}.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 W PIC X.\n\
             LINKAGE SECTION.\n01 P PIC X.\nPROCEDURE DIVISION USING P.\n{statement}\nGOBACK.\n"
        );
        calls::summarize(&analyze(&parse(&source), Options::default())).iter().map(|u| u.at(&|_| ())).collect::<Vec<_>>()
    };
    let files = [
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
    let source = format!(
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n\
         SELECT F ASSIGN TO 'IN.DAT'. SELECT G ASSIGN TO OUTDD. SELECT S ASSIGN TO SORTWK. SELECT H ASSIGN TO PRT.\n\
         DATA DIVISION.\nFILE SECTION.\nFD F.\n01 F-REC.\n  05 F-KEY PIC X.\nFD G.\n01 G-REC PIC X.\nFD H REPORT IS R1.\nSD S.\n01 S-REC PIC X.\n\
         WORKING-STORAGE SECTION.\n01 N PIC 9.\n01 PGM PIC X(8).\n01 X PIC X.\n01 Q PIC X(80).\n01 V.\n  49 V-LEN PIC S9(4) COMP.\n  49 V-TEXT PIC X(80).\n\
         REPORT SECTION.\nRD R1.\n01 LINE-1 TYPE DETAIL LINE PLUS 1.\n  05 COLUMN 1 PIC X SOURCE X.\n\
         PROCEDURE DIVISION.\n{procedure}\n"
    );
    let m = analyze(&parse(&source), Options::default());
    let p = &m.programs[0];
    let passed = calls::passed(&m, others());
    let d = dataflow::analyze(&m.programs, 0, &Context { passed: &passed[0], parse_sql: &parse_sql });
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
                StoreKind::File | StoreKind::Table | StoreKind::Program => s.name.clone(),
                kind => format!("{kind:?}:{}", s.name),
            };
            let from = t.procedure.map_or("", |i| p.procedures[i].name.as_str());
            assert!(!t.statements.is_empty());
            format!("{from}{way}{name}{}{}", if t.unsure { "*" } else { "" }, if t.reached { "" } else { "?" })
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
    // One of two; or not at all.
    check(
        &format!("A. {} {} {}", move_to("DELETE FROM T1"), move_to("DELETE FROM T2"), exec("EXECUTE IMMEDIATE :Q")),
        "A>T1 A>T2",
    );
    check(&format!("A. {} ACCEPT Q. {}", move_to("DELETE FROM T1"), exec("EXECUTE IMMEDIATE :Q")), "A<terminal A-sql");
    check(&format!("A. {} {}", exec("PREPARE S3 FROM :Q"), exec("EXECUTE S3")), "A-sql");
    // A VARCHAR.
    check(&format!("A. MOVE 'DELETE FROM T1' TO V-TEXT. MOVE 14 TO V-LEN. {}", exec("EXECUTE IMMEDIATE :V")), "A>T1");
    check(&format!("A. {}", exec("COMMIT")), "");
}

#[test]
fn cics() {
    let exec = |s: &str| format!("EXEC CICS {s} END-EXEC.");
    check(&format!("A. {} {}", exec("READ FILE('CUST') INTO(X) RIDFLD(N) UPDATE"), exec("REWRITE FILE('CUST') FROM(X)")), "A<>CicsFile:CUST");
    check(&format!("A. {}\nB. {}", exec("SEND MAP('M1') MAPSET('MS')"), exec("RECEIVE MAP('M1') MAPSET('MS')")), "A>Map:M1 B<Map:M1");
    check(&format!("A. {}", exec("WRITEQ TS QUEUE(X) FROM(X)")), "A>Queue:X");
    check(&format!("A. {} {}", exec("LINK PROGRAM('SUB') COMMAREA(X)"), exec("RETURN TRANSID('T1') COMMAREA(X)")), "A<>SUB A>Transaction:T1");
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
