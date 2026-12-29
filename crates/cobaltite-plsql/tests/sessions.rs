//! What a session keeps from block to block: the buffer of DBMS_OUTPUT (PL/SQL Packages and Types
//! Reference 23, DBMS_OUTPUT). The cases of tests/cases run each block in a session of its own
//! here, and all in one on Oracle, so these are not cases; each was measured on Oracle Database
//! Free 23.26 in one session of SQL*Plus without SET SERVEROUTPUT (docs/evidence/plsql.md, "PL/SQL:
//! DBMS_OUTPUT on Oracle Database Free 23.26").

use cobaltite_plsql::{create, run, run_block, Bind, BindKind, BlockBind, Failed, LobType, NoSql, Options, Session, TableKind};

/// The line and the status which GET_LINE gives in a block of its own.
fn get_line(session: &mut Session) -> (Option<String>, Option<String>) {
    let mut binds = vec![Bind { value: None, kind: BindKind::Text }, Bind { value: None, kind: BindKind::Number }];
    run("BEGIN DBMS_OUTPUT.GET_LINE(:1, :2); END;", &mut binds, &mut NoSql, session, &Options::default()).unwrap();
    (binds[0].value.clone(), binds[1].value.clone())
}

fn block(session: &mut Session, text: &str) {
    run(text, &mut [], &mut NoSql, session, &Options::default()).unwrap();
}

/// A locator of a LOB as a bind variable of a block is refused, with the reason: Pro*COBOL binds
/// its SQL-CLOB locator there (measured on Oracle Database Free 23.26.4: DBMS_LOB.SUBSTR(:L, 10,
/// 1) reads its text, SQLCODE 0; Pro*COBOL Programmer's Guide 10.2, 13-5 to 13-8), but the LOB
/// is of the description of the input or of the database, which the interpreter does not hold.
#[test]
fn a_locator_bind_of_a_block_is_refused() {
    let mut binds = vec![Bind { value: Some("1".into()), kind: BindKind::Locator(LobType::Clob) }];
    let err = run("BEGIN DBMS_LOB.WRITEAPPEND(:1, 1, 'a'); END;", &mut binds, &mut NoSql, &mut Session::default(), &Options::default()).unwrap_err();
    match err {
        Failed::Refused(m) => {
            assert!(m.contains("a locator of a LOB as the bind variable :1 of a block"), "{m}");
            assert!(m.contains("Pro*COBOL Programmer's Guide 10.2, 13-5 to 13-8"), "{m}");
        }
        other => panic!("{other:?}"),
    }
}

/// A new session has DBMS_OUTPUT disabled: what is put before ENABLE is not got.
#[test]
fn a_new_session_has_it_disabled() {
    let mut session = Session::default();
    block(&mut session, "BEGIN DBMS_OUTPUT.PUT_LINE('a'); END;");
    assert_eq!(get_line(&mut session), (None, Some("1".into())));
}

/// What one block puts, a later one gets; the line which PUT began is not got.
#[test]
fn lines_stay_from_block_to_block() {
    let mut session = Session::default();
    block(&mut session, "BEGIN DBMS_OUTPUT.ENABLE; DBMS_OUTPUT.PUT_LINE('one'); DBMS_OUTPUT.PUT('two'); END;");
    assert_eq!(get_line(&mut session), (Some("one".into()), Some("0".into())));
    assert_eq!(get_line(&mut session), (None, Some("1".into())));
}

/// DISABLE holds for the blocks after it, until ENABLE.
#[test]
fn disable_stays_for_the_next_blocks() {
    let mut session = Session::default();
    block(&mut session, "BEGIN DBMS_OUTPUT.ENABLE; DBMS_OUTPUT.DISABLE; END;");
    block(&mut session, "BEGIN DBMS_OUTPUT.PUT_LINE('w'); END;");
    assert_eq!(get_line(&mut session), (None, Some("1".into())));
}

/// Each session has its own buffer.
#[test]
fn sessions_are_apart() {
    let (mut one, mut two) = (Session::default(), Session::default());
    block(&mut one, "BEGIN DBMS_OUTPUT.ENABLE; DBMS_OUTPUT.PUT_LINE('x'); END;");
    assert_eq!(get_line(&mut two), (None, Some("1".into())));
    assert_eq!(get_line(&mut one), (Some("x".into()), Some("0".into())));
}

/// Stored subprograms: CREATE keeps one of the session, the blocks which follow call it, DROP
/// takes it away.
#[test]
fn stored_subprograms() {
    use cobaltite_plsql::drop_object;
    let options = Options::default();
    let mut session = Session::default();
    create("CREATE OR REPLACE PROCEDURE ADD(A IN NUMBER, B IN OUT NUMBER) IS BEGIN B := B + A; END;", &mut NoSql, &mut session, &options).unwrap();
    let mut b = vec![Bind { value: Some("5".into()), kind: BindKind::Number }, Bind { value: Some("10".into()), kind: BindKind::Number }];
    run("BEGIN ADD(:1, :2); END;", &mut b, &mut NoSql, &mut session, &options).unwrap();
    assert_eq!(b[1].value.as_deref(), Some("15"));
    create("CREATE FUNCTION TWICE(N IN NUMBER, M OUT NUMBER) RETURN NUMBER IS BEGIN M := N + 1; RETURN N * 2; END;", &mut NoSql, &mut session, &options).unwrap();
    let mut b = vec![
        Bind { value: None, kind: BindKind::Number },
        Bind { value: Some("21".into()), kind: BindKind::Number },
        Bind { value: Some("0".into()), kind: BindKind::Number },
    ];
    run("BEGIN :1 := TWICE(:2, :3); END;", &mut b, &mut NoSql, &mut session, &options).unwrap();
    assert_eq!((b[0].value.as_deref(), b[2].value.as_deref()), (Some("42"), Some("22")));
    // A name of the block hides a stored subprogram.
    let mut b = vec![Bind { value: Some("0".into()), kind: BindKind::Number }];
    run("DECLARE ADD NUMBER := 7; BEGIN :1 := ADD; END;", &mut b, &mut NoSql, &mut session, &options).unwrap();
    assert_eq!(b[0].value.as_deref(), Some("7"));
    // Without OR REPLACE, a name which is there is ORA-00955.
    let e = create("CREATE PROCEDURE ADD IS BEGIN NULL; END;", &mut NoSql, &mut session, &options).unwrap_err();
    assert!(format!("{e:?}").contains("ORA-00955"), "{e:?}");
    drop_object("DROP PROCEDURE ADD", &mut session, &options).unwrap();
    let mut b = vec![Bind { value: None, kind: BindKind::Number }];
    let e = run("BEGIN :1 := ADD(1); END;", &mut b, &mut NoSql, &mut session, &options).unwrap_err();
    assert!(format!("{e:?}").contains("PLS-00201"), "{e:?}");
    let e = drop_object("DROP PROCEDURE ADD", &mut session, &options).unwrap_err();
    assert!(format!("{e:?}").contains("ORA-04043"), "{e:?}");
}

/// Stored packages: the spec and the body of CREATE, their subprograms and variables, which
/// keep their values from block to block in the session.
#[test]
fn stored_packages() {
    use cobaltite_plsql::{create, drop_object};
    let options = Options::default();
    let mut session = Session::default();
    create(
        "CREATE OR REPLACE PACKAGE P AS FUNCTION TWICE(N NUMBER) RETURN NUMBER; PROCEDURE INC(A NUMBER, B IN OUT NUMBER); END P;",
        &mut NoSql,
        &mut session,
        &options,
    )
    .unwrap();
    create(
        "CREATE OR REPLACE PACKAGE BODY P AS R NUMBER := 1; FUNCTION TWICE(N NUMBER) RETURN NUMBER IS BEGIN R := R + 1; RETURN N * 2; END; PROCEDURE INC(A NUMBER, B IN OUT NUMBER) IS BEGIN B := B + A; END; END P;",
        &mut NoSql,
        &mut session,
        &options,
    )
    .unwrap();
    let mut b = vec![Bind { value: Some("0".into()), kind: BindKind::Number }, Bind { value: Some("0".into()), kind: BindKind::Number }];
    run("BEGIN :1 := P.TWICE(21); :2 := P.R; END;", &mut b, &mut NoSql, &mut session, &options).unwrap();
    assert_eq!((b[0].value.as_deref(), b[1].value.as_deref()), (Some("42"), Some("2")));
    let mut b = vec![Bind { value: Some("0".into()), kind: BindKind::Number }];
    run("BEGIN :1 := P.TWICE(1); END;", &mut b, &mut NoSql, &mut session, &options).unwrap();
    assert_eq!(b[0].value.as_deref(), Some("2"));
    let mut b = vec![Bind { value: Some("0".into()), kind: BindKind::Number }];
    run("BEGIN :1 := P.R; END;", &mut b, &mut NoSql, &mut session, &options).unwrap();
    assert_eq!(b[0].value.as_deref(), Some("3"));
    let mut b = vec![Bind { value: Some("5".into()), kind: BindKind::Number }, Bind { value: Some("10".into()), kind: BindKind::Number }];
    run("BEGIN P.INC(:1, :2); END;", &mut b, &mut NoSql, &mut session, &options).unwrap();
    assert_eq!(b[1].value.as_deref(), Some("15"));
    let mut b = vec![Bind { value: Some("0".into()), kind: BindKind::Number }];
    run("DECLARE X NUMBER; BEGIN X := P.TWICE(3); :1 := X + P.R; END;", &mut b, &mut NoSql, &mut session, &options).unwrap();
    assert_eq!(b[0].value.as_deref(), Some("10"));
    drop_object("DROP PACKAGE P", &mut session, &options).unwrap();
}

/// SQL inside a stored procedure and a package member (LR 23, ch. 7, "Static SQL"; ch. 15,
/// "CREATE PROCEDURE Statement", "CREATE PACKAGE BODY Statement"; Pro*COBOL Programmer's Guide
/// 23, 6-16): resolved when the CREATE runs, with the parameters and the package variables as
/// the bind variables of the answers, without a database; and the package variable written by
/// SELECT INTO is kept in the session.
#[test]
fn sql_in_stored_subprograms_and_packages() {
    use cobaltite_plsql::{create, Executed, Failed, Sql, Statement};
    struct TestSql {
        seen: Vec<(String, Vec<(String, Option<String>)>)>,
    }
    impl Sql for TestSql {
        fn parse(&mut self, _text: &str) -> cobaltite_plsql::Answered<cobaltite_plsql::Checked> {
            Err(Failed::Refused("not supported without a database: parsing a statement of SQL".into()))
        }
        fn execute(&mut self, s: &Statement) -> cobaltite_plsql::Answered<Executed> {
            self.seen.push((s.written.to_string(), s.binds.iter().map(|(n, b)| (n.clone(), b.value.clone())).collect()));
            let w = s.written.to_uppercase();
            if s.query {
                let rows = if w.contains("COUNT") {
                    vec![vec![Bind { value: Some("2".into()), kind: BindKind::Number }]]
                } else {
                    vec![vec![Bind { value: Some("x".into()), kind: BindKind::Text }]]
                };
                return Ok(Executed { rows, count: 1 });
            }
            Ok(Executed { rows: Vec::new(), count: if w.starts_with("COMMIT") { 0 } else { 1 } })
        }
    }
    let options = Options::default();
    let mut session = Session::default();
    let mut sql = TestSql { seen: Vec::new() };
    create(
        "CREATE OR REPLACE PROCEDURE P(A IN NUMBER, V OUT VARCHAR2) IS BEGIN INSERT INTO T (N) VALUES (A); SELECT S INTO V FROM T WHERE N = A; UPDATE T SET S = 'y' WHERE N = A; DELETE FROM T WHERE N = A; COMMIT; END;",
        &mut sql,
        &mut session,
        &options,
    )
    .unwrap();
    let mut b = vec![Bind { value: None, kind: BindKind::Text }];
    run("DECLARE X VARCHAR2(10); BEGIN P(5, X); :1 := X; END;", &mut b, &mut sql, &mut session, &options).unwrap();
    assert_eq!(b[0].value.as_deref(), Some("x"));
    assert!(sql.seen.iter().any(|(w, binds)| w.starts_with("INSERT INTO T ( N ) VALUES ( A )") && binds == &vec![("A".to_string(), Some("5".to_string()))]), "{:?}", sql.seen);
    assert!(sql.seen.iter().any(|(w, _)| w.contains("SELECT S INTO V FROM T WHERE N = A")), "{:?}", sql.seen);
    assert!(sql.seen.iter().any(|(w, _)| w.starts_with("UPDATE T")), "{:?}", sql.seen);
    assert!(sql.seen.iter().any(|(w, _)| w.starts_with("DELETE FROM T")), "{:?}", sql.seen);
    create("CREATE OR REPLACE PACKAGE PK AS R NUMBER := 4; PROCEDURE BUMP; END PK;", &mut sql, &mut session, &options).unwrap();
    create(
        "CREATE OR REPLACE PACKAGE BODY PK AS PROCEDURE BUMP IS BEGIN INSERT INTO T (N) VALUES (R); SELECT COUNT(*) INTO R FROM T; END; END PK;",
        &mut sql,
        &mut session,
        &options,
    )
    .unwrap();
    let mut b = vec![Bind { value: None, kind: BindKind::Number }];
    run("BEGIN PK.BUMP; :1 := PK.R; END;", &mut b, &mut sql, &mut session, &options).unwrap();
    assert_eq!(b[0].value.as_deref(), Some("2"), "{:?}", sql.seen);
    assert!(sql.seen.iter().any(|(w, binds)| w.starts_with("INSERT INTO T ( N ) VALUES ( R )") && binds == &vec![("R".to_string(), Some("4".to_string()))]), "{:?}", sql.seen);
    let mut b = vec![Bind { value: None, kind: BindKind::Number }];
    run("BEGIN :1 := PK.R; END;", &mut b, &mut sql, &mut session, &options).unwrap();
    assert_eq!(b[0].value.as_deref(), Some("2"));
}

/// Overloaded subprograms and packages (LR 23, ch. 8, "Overloading Subprogram Names" and "Overload
/// Errors"; ch. 9, "Static Subprogram References"; ch. 15, "CREATE PACKAGE BODY Statement"): the
/// package's overloads, its private ones (PLS-00302 outside), the specification's missing body
/// (PLS-00323), duplicates (PLS-00305), functions of one parameter list and return types
/// (PLS-00307), and the overloads of the session's stored subprograms.
#[test]
fn overloaded_subprograms_and_packages() {
    use cobaltite_plsql::create;
    let options = Options::default();
    let mut session = Session::default();
    create(
        "CREATE OR REPLACE PACKAGE OVP AS R VARCHAR2(20); PROCEDURE P(X NUMBER); PROCEDURE P(X VARCHAR2); FUNCTION F(X NUMBER) RETURN NUMBER; FUNCTION F(X VARCHAR2) RETURN VARCHAR2; END OVP;",
        &mut NoSql,
        &mut session,
        &options,
    )
    .unwrap();
    create(
        "CREATE OR REPLACE PACKAGE BODY OVP AS PROCEDURE P(X NUMBER) IS BEGIN R := 'pnum'; END; PROCEDURE P(X VARCHAR2) IS BEGIN R := 'pstr'; END; FUNCTION F(X NUMBER) RETURN NUMBER IS BEGIN RETURN 1; END; FUNCTION F(X VARCHAR2) RETURN VARCHAR2 IS BEGIN RETURN 'a'; END; PROCEDURE HIDDEN(X NUMBER) IS BEGIN NULL; END; END OVP;",
        &mut NoSql,
        &mut session,
        &options,
    )
    .unwrap();
    let mut b = vec![
        Bind { value: None, kind: BindKind::Text },
        Bind { value: None, kind: BindKind::Text },
        Bind { value: None, kind: BindKind::Number },
        Bind { value: None, kind: BindKind::Text },
    ];
    run("BEGIN OVP.P(1); :1 := OVP.R; OVP.P('a'); :2 := OVP.R; :3 := OVP.F(1); :4 := OVP.F('a'); END;", &mut b, &mut NoSql, &mut session, &options).unwrap();
    assert_eq!(b.iter().map(|x| x.value.as_deref()).collect::<Vec<_>>(), vec![Some("pnum"), Some("pstr"), Some("1"), Some("a")]);
    let mut b = vec![];
    let e = run("BEGIN OVP.HIDDEN(1); END;", &mut b, &mut NoSql, &mut session, &options).unwrap_err();
    assert!(format!("{e:?}").contains("PLS-00302") && format!("{e:?}").contains("component 'HIDDEN' must be declared"), "{e:?}");
    // A specification's overload without a body in the body: PLS-00323.
    create("CREATE OR REPLACE PACKAGE OVP2 AS PROCEDURE P(X NUMBER); PROCEDURE P(X VARCHAR2); END OVP2;", &mut NoSql, &mut session, &options).unwrap();
    let e = create("CREATE OR REPLACE PACKAGE BODY OVP2 AS PROCEDURE P(X NUMBER) IS BEGIN NULL; END; END OVP2;", &mut NoSql, &mut session, &options).unwrap_err();
    assert!(format!("{e:?}").contains("PLS-00323") && format!("{e:?}").contains("subprogram or cursor 'P' is declared in a package specification and must be defined in the package body"), "{e:?}");
    // Duplicates of a signature: the specification ends the compilation; the body ignores the item.
    let e = create("CREATE OR REPLACE PACKAGE OVP3 AS PROCEDURE P(X NUMBER); PROCEDURE P(X NUMBER); END OVP3;", &mut NoSql, &mut session, &options).unwrap_err();
    assert!(format!("{e:?}").contains("PLS-00305") && format!("{e:?}").contains("PLS-00305: previous use of 'P' (at line 1)"), "{e:?}");
    create("CREATE OR REPLACE PACKAGE OVP4 AS PROCEDURE P(X NUMBER); END OVP4;", &mut NoSql, &mut session, &options).unwrap();
    let e = create("CREATE OR REPLACE PACKAGE BODY OVP4 AS PROCEDURE P(X NUMBER) IS BEGIN NULL; END; PROCEDURE P(X NUMBER) IS BEGIN NULL; END; END OVP4;", &mut NoSql, &mut session, &options).unwrap_err();
    assert!(format!("{e:?}").contains("PLS-00305") && format!("{e:?}").contains("PL/SQL: Item ignored"), "{e:?}");
    // Functions which differ only in their return type: PLS-00307 at the call.
    create("CREATE OR REPLACE PACKAGE OVP5 AS FUNCTION F(X NUMBER) RETURN NUMBER; FUNCTION F(X NUMBER) RETURN VARCHAR2; END OVP5;", &mut NoSql, &mut session, &options).unwrap();
    create("CREATE OR REPLACE PACKAGE BODY OVP5 AS FUNCTION F(X NUMBER) RETURN NUMBER IS BEGIN RETURN 1; END; FUNCTION F(X NUMBER) RETURN VARCHAR2 IS BEGIN RETURN 'a'; END; END OVP5;", &mut NoSql, &mut session, &options).unwrap();
    let mut b = vec![Bind { value: None, kind: BindKind::Number }];
    let e = run("BEGIN :1 := OVP5.F(1); END;", &mut b, &mut NoSql, &mut session, &options).unwrap_err();
    assert!(format!("{e:?}").contains("PLS-00307") && format!("{e:?}").contains("too many declarations of 'F' match this call"), "{e:?}");
    // A stored subprogram has its name alone: OR REPLACE replaces it whatever its parameters, and one of another kind is ORA-00955
    // (PL/SQL Language Reference 19, "Overloaded Subprograms": only nested and packaged ones; measured on Oracle Database Free 23.26.4).
    create("CREATE OR REPLACE PROCEDURE SP(X NUMBER) IS BEGIN NULL; END;", &mut NoSql, &mut session, &options).unwrap();
    for other in ["CREATE OR REPLACE FUNCTION SP(X VARCHAR2) RETURN NUMBER IS BEGIN RETURN 5; END;", "CREATE PROCEDURE SP(X NUMBER, Y NUMBER) IS BEGIN NULL; END;", "CREATE OR REPLACE PACKAGE SP IS X NUMBER; END;"] {
        let e = create(other, &mut NoSql, &mut session, &options).unwrap_err();
        assert!(format!("{e:?}").contains("ORA-00955"), "{other}: {e:?}");
    }
    create("CREATE OR REPLACE PROCEDURE SP(X NUMBER, Y NUMBER) IS BEGIN NULL; END;", &mut NoSql, &mut session, &options).unwrap();
    let mut none: Vec<Bind> = Vec::new();
    run("BEGIN SP(1, 2); END;", &mut none, &mut NoSql, &mut session, &options).unwrap();
    let e = run("BEGIN SP(1); END;", &mut none, &mut NoSql, &mut session, &options).unwrap_err();
    assert!(format!("{e:?}").contains("PLS-00306") && format!("{e:?}").contains("wrong number or types of arguments in call to 'SP'"), "{e:?}");
}

/// A PIC N host variable of more than the 8191 characters which a bind has at least (Pro*COBOL Developer's Guide 26, 14.8.5) is as large
/// as its value, as the database path binds it.
#[test]
fn a_national_bind_has_the_size_of_its_value() {
    let mut b = vec![Bind { value: Some("\u{3042}".repeat(9000)), kind: BindKind::National }, Bind { value: None, kind: BindKind::Number }];
    run("BEGIN :1 := :1; :2 := LENGTH(:1); END;", &mut b, &mut NoSql, &mut Session::default(), &Options::default()).unwrap();
    assert_eq!((b[0].value.as_ref().map(|v| v.chars().count()), b[1].value.as_deref()), (Some(9000), Some("9000")));
}

/// The messages of the interpreter have no ids of tasks, which mean nothing to a user.
#[test]
fn messages_have_no_ids_of_tasks() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut files: Vec<_> = std::fs::read_dir(root.join("src")).unwrap().map(|f| f.unwrap().path()).collect();
    files.push(root.join("../cobaltite-description/src/sql/interpreted.rs"));
    files.push(root.join("../cobaltite-description/src/sql/sizes.rs"));
    files.push(root.join("../cobaltite-description/src/sql/oracle.rs"));
    files.push(root.join("../cobaltite-description/src/sql/to_database.rs"));
    for file in files {
        // Not the tests of the file, which are at its end.
        for (i, line) in std::fs::read_to_string(&file).unwrap().lines().enumerate().take_while(|(_, line)| line.trim() != "#[cfg(test)]") {
            let code = line.split("//").next().unwrap();
            // Not a part of a name, as of the character set RST104090.
            let bytes = code.as_bytes();
            let id = (0..bytes.len()).any(|k| bytes[k] == b'T' && (k == 0 || !bytes[k - 1].is_ascii_alphanumeric()) && bytes.get(k + 1..k + 5).is_some_and(|d| d.iter().all(u8::is_ascii_digit)));
            assert!(!id, "{}:{}: {line}", file.display(), i + 1);
        }
    }
}

/// %ROWTYPE without a database (LR 23, ch. 14, "%ROWTYPE Attribute"; ch. 5, "Using %ROWTYPE"):
/// the columns of a table and of the query of a cursor come from what the description of the
/// input knows of a query (`Sql::describe`: an answer with `columns`); without that a %ROWTYPE
/// of a table is refused with the reason. The fields are those of the record, and SELECT INTO
/// and FETCH give a record its fields.
#[test]
fn rowtype_without_a_database() {
    use cobaltite_plsql::{Column, Executed, Failed, Sql, Statement};
    struct TestSql {
        described: Vec<String>,
        next: u64,
        rows: Vec<Vec<Bind>>,
    }
    impl TestSql {
        fn columns(&self, text: &str) -> cobaltite_plsql::Answered<Vec<Column>> {
            let number = |name: &str, precision: Option<i64>, scale: Option<i64>| Column {
                name: name.into(),
                code: 2,
                size: 22,
                precision,
                scale,
                national: false,
            };
            let text_column = |name: &str| Column { name: name.into(), code: 1, size: 10, precision: None, scale: None, national: false };
            let date = |name: &str| Column { name: name.into(), code: 12, size: 0, precision: None, scale: None, national: false };
            let key = text.to_uppercase().split_whitespace().collect::<Vec<_>>().join(" ").replace(" ,", ",");
            match key.as_str() {
                "SELECT * FROM T" => Ok(vec![number("ID", Some(8), Some(2)), text_column("NAME"), date("D")]),
                "SELECT ID AS X, NAME AS Y FROM T" => Ok(vec![number("X", None, None), text_column("Y")]),
                other => Err(Failed::Refused(format!("the test description has no columns for {other}"))),
            }
        }
    }
    impl Sql for TestSql {
        fn parse(&mut self, _text: &str) -> cobaltite_plsql::Answered<cobaltite_plsql::Checked> {
            Err(Failed::Refused("not supported without a database: parsing a statement of SQL".into()))
        }
        fn describe(&mut self, text: &str) -> cobaltite_plsql::Answered<Vec<Column>> {
            self.described.push(text.to_string());
            self.columns(text)
        }
        fn execute(&mut self, s: &Statement) -> cobaltite_plsql::Answered<Executed> {
            if s.written.to_uppercase().contains("INTO R FROM T") {
                return Ok(Executed {
                    rows: vec![vec![
                        Bind { value: Some("1".into()), kind: BindKind::Number },
                        Bind { value: Some("one".into()), kind: BindKind::Text },
                        Bind { value: Some("02-JAN-20".into()), kind: BindKind::Text },
                    ]],
                    count: 1,
                });
            }
            Err(Failed::Refused(format!("the test has no rows for {}", s.written)))
        }
        fn open(&mut self, _s: &Statement) -> cobaltite_plsql::Answered<u64> {
            self.next += 1;
            Ok(self.next)
        }
        fn fetch(&mut self, _cursor: u64) -> cobaltite_plsql::Answered<Option<Vec<Bind>>> {
            Ok(self.rows.pop().map(|row| row))
        }
        fn close(&mut self, _cursor: u64) -> cobaltite_plsql::Answered<()> {
            Ok(())
        }
    }
    let options = Options::default();
    let mut session = Session::default();
    let mut sql = TestSql { described: Vec::new(), next: 0, rows: Vec::new() };
    // The fields of table%ROWTYPE are read and written, one record is assigned to another, and
    // SELECT INTO gives the fields by position, a DATE too.
    let mut b = vec![Bind { value: None, kind: BindKind::Text }];
    run(
        "DECLARE R T%ROWTYPE; S T%ROWTYPE; BEGIN SELECT ID, NAME, D INTO R FROM T WHERE ID = 1; S := R; S.ID := S.ID + 2; :1 := S.ID || '|' || S.NAME || '|' || TO_CHAR(S.D, 'YYYY-MM-DD') || '|' || R.ID; END;",
        &mut b,
        &mut sql,
        &mut session,
        &options,
    )
    .unwrap();
    assert_eq!(b[0].value.as_deref(), Some("3|one|2020-01-02|1"));
    assert!(sql.described.iter().any(|d| d == "SELECT * FROM T"), "{:?}", sql.described);
    // cursor%ROWTYPE: the fields are the aliases of the query, and FETCH INTO the record gives
    // them its row.
    sql.rows.push(vec![Bind { value: Some("9".into()), kind: BindKind::Number }, Bind { value: Some("nine".into()), kind: BindKind::Text }]);
    let mut b = vec![Bind { value: None, kind: BindKind::Text }];
    run(
        "DECLARE CURSOR c IS SELECT ID AS X, NAME AS Y FROM T; R c%ROWTYPE; BEGIN OPEN c; FETCH c INTO R; CLOSE c; :1 := R.X || '|' || R.Y; END;",
        &mut b,
        &mut sql,
        &mut session,
        &options,
    )
    .unwrap();
    assert_eq!(b[0].value.as_deref(), Some("9|nine"));
    assert!(sql.described.iter().any(|d| d.contains("SELECT ID AS X") && d.contains("NAME AS Y FROM T")), "{:?}", sql.described);
    // cursor_variable%ROWTYPE of a strong REF CURSOR, whose row type is that of the table.
    let mut b = vec![Bind { value: None, kind: BindKind::Text }];
    run(
        "DECLARE TYPE scv IS REF CURSOR RETURN T%ROWTYPE; V scv; R V%ROWTYPE; BEGIN R.ID := 4; R.NAME := 'four'; :1 := R.ID || '|' || R.NAME; END;",
        &mut b,
        &mut sql,
        &mut session,
        &options,
    )
    .unwrap();
    assert_eq!(b[0].value.as_deref(), Some("4|four"));
    // A weak cursor variable has no row type: PLS-00320, and the compilation ends.
    let mut none: Vec<Bind> = Vec::new();
    let e = run("DECLARE TYPE w IS REF CURSOR; V w; R V%ROWTYPE; BEGIN NULL; END;", &mut none, &mut sql, &mut session, &options).unwrap_err();
    assert!(format!("{e:?}").contains("PLS-00320") && format!("{e:?}").contains("Compilation unit analysis terminated"), "{e:?}");
    // A table which the description does not know: refused with the reason.
    let e = run("DECLARE R NOSUCH%ROWTYPE; BEGIN NULL; END;", &mut none, &mut sql, &mut session, &options).unwrap_err();
    let Failed::Refused(why) = &e else { panic!("{e:?}") };
    assert!(why.contains("%ROWTYPE of NOSUCH without a database") && why.contains("no columns for SELECT * FROM NOSUCH"), "{why}");
    // A record among more than one target of SELECT INTO or FETCH: the errors of the compilation.
    let e = run("DECLARE R T%ROWTYPE; V NUMBER; BEGIN SELECT ID, NAME, D INTO R, V FROM T; END;", &mut none, &mut sql, &mut session, &options).unwrap_err();
    assert!(format!("{e:?}").contains("PLS-00494") && format!("{e:?}").contains("ORA-03056"), "{e:?}");
    let e = run("DECLARE CURSOR c IS SELECT ID FROM T; R T%ROWTYPE; V NUMBER; BEGIN FETCH c INTO R, V; END;", &mut none, &mut sql, &mut session, &options).unwrap_err();
    assert!(format!("{e:?}").contains("PLS-00597") && format!("{e:?}").contains("expression 'R' in the INTO list is of wrong type"), "{e:?}");
}

/// Stored subprograms with static SQL of DATE and RAW variables (LR 23, ch. 4, ch. 7):
/// the SQL of a stored subprogram goes the same way as that of a block, so its DATE and RAW
/// columns go into variables of those types.
#[test]
fn stored_subprogram_sql_of_date_and_raw() {
    use cobaltite_plsql::{create, Checked, Executed, Sql, Statement};
    struct Rows;
    impl Sql for Rows {
        fn parse(&mut self, text: &str) -> cobaltite_plsql::Answered<Checked> {
            if text.contains("SELECT") {
                Ok(Checked::Statement { columns: vec![12, 23] })
            } else {
                Ok(Checked::Statement { columns: Vec::new() })
            }
        }
        fn execute(&mut self, s: &Statement) -> cobaltite_plsql::Answered<Executed> {
            if s.query {
                Ok(Executed {
                    rows: vec![vec![
                        Bind { value: Some("31-JAN-24".into()), kind: BindKind::Text },
                        Bind { value: Some("A1B2C3".into()), kind: BindKind::Text },
                    ]],
                    count: 1,
                })
            } else {
                Ok(Executed { rows: Vec::new(), count: 0 })
            }
        }
    }
    let options = Options::default();
    let mut session = Session::default();
    let mut sql = Rows;
    create(
        "CREATE OR REPLACE PROCEDURE TY(O_D OUT DATE, O_R OUT RAW(3)) IS BEGIN SELECT DATE '2024-01-31', HEXTORAW('A1B2C3') INTO O_D, O_R FROM DUAL; END;",
        &mut sql,
        &mut session,
        &options,
    )
    .unwrap();
    let mut b = vec![Bind { value: None, kind: BindKind::Text }, Bind { value: None, kind: BindKind::Number }];
    run("DECLARE D DATE; R RAW(3); BEGIN TY(D, R); :1 := D; :2 := LENGTH(R); END;", &mut b, &mut sql, &mut session, &options).unwrap();
    assert_eq!((b[0].value.as_deref(), b[1].value.as_deref()), (Some("31-JAN-24"), Some("6")));
}

/// WHERE CURRENT OF in a stored subprogram (LR 23, ch. 14, UPDATE Statement Extensions;
/// ch. 7, 7-53): a stored procedure with a cursor declared FOR UPDATE resolves the
/// `WHERE CURRENT OF` at CREATE, its query gets the hidden ROWID column with a database, and the
/// UPDATE which the procedure runs has `ROWID = :1` with that row of the cursor.
#[test]
fn where_current_of_in_a_stored_subprogram() {
    use cobaltite_plsql::{create, Checked, Executed, Failed, Sql, Statement};
    struct CursorSql {
        seen: Vec<(String, Vec<(String, Option<String>)>)>,
    }
    impl Sql for CursorSql {
        fn parse(&mut self, text: &str) -> cobaltite_plsql::Answered<Checked> {
            let columns = if text.to_uppercase().contains("SELECT") { vec![2] } else { Vec::new() };
            Ok(Checked::Statement { columns })
        }
        fn execute(&mut self, s: &Statement) -> cobaltite_plsql::Answered<Executed> {
            self.seen.push((s.text.to_string(), s.binds.iter().map(|(n, b)| (n.clone(), b.value.clone())).collect()));
            Ok(Executed { rows: Vec::new(), count: 1 })
        }
        fn open(&mut self, s: &Statement) -> cobaltite_plsql::Answered<u64> {
            self.seen.push((s.text.to_string(), s.binds.iter().map(|(n, b)| (n.clone(), b.value.clone())).collect()));
            if !s.text.to_uppercase().contains("ROWID") {
                return Err(Failed::Refused("the query of the cursor has no ROWID column".into()));
            }
            Ok(1)
        }
        fn fetch(&mut self, _cursor: u64) -> cobaltite_plsql::Answered<Option<Vec<Bind>>> {
            Ok(Some(vec![
                Bind { value: Some("1".into()), kind: BindKind::Number },
                Bind { value: Some("AAAR3sAAEAAAW0lAAA".into()), kind: BindKind::Text },
            ]))
        }
        fn close(&mut self, _cursor: u64) -> cobaltite_plsql::Answered<()> {
            Ok(())
        }
    }
    let options = Options::default();
    let mut session = Session::default();
    let mut sql = CursorSql { seen: Vec::new() };
    create(
        "CREATE OR REPLACE PROCEDURE UPD_ROW(O OUT NUMBER) IS CURSOR C IS SELECT N FROM T WHERE N = 1 FOR UPDATE; VN NUMBER; BEGIN OPEN C; FETCH C INTO VN; UPDATE T SET S = 'x' WHERE CURRENT OF C; O := SQL%ROWCOUNT; CLOSE C; END;",
        &mut sql,
        &mut session,
        &options,
    )
    .unwrap();
    let mut b = vec![Bind { value: None, kind: BindKind::Number }];
    run("BEGIN UPD_ROW(:1); END;", &mut b, &mut sql, &mut session, &options).unwrap();
    assert_eq!(b[0].value.as_deref(), Some("1"));
    assert!(sql.seen.iter().any(|(text, _)| text.contains("ROWID = :1")), "{:?}", sql.seen);
    assert!(
        sql.seen.iter().any(|(text, binds)| text.contains("ROWID = :1")
            && binds == &vec![("ROWID".to_string(), Some("AAAR3sAAEAAAW0lAAA".to_string()))]),
        "{:?}",
        sql.seen
    );
}

/// The database whose session has a time zone, as ALTER SESSION SET TIME_ZONE gives it; its
/// statements of SQL it does not have.
struct ZoneSql {
    session: &'static str,
    database: &'static str,
}

impl cobaltite_plsql::Sql for ZoneSql {
    fn parse(&mut self, text: &str) -> cobaltite_plsql::Answered<cobaltite_plsql::Checked> {
        cobaltite_plsql::Sql::parse(&mut NoSql, text)
    }
    fn execute(&mut self, s: &cobaltite_plsql::Statement) -> cobaltite_plsql::Answered<cobaltite_plsql::Executed> {
        cobaltite_plsql::Sql::execute(&mut NoSql, s)
    }
    fn session_timezone(&mut self) -> cobaltite_plsql::Answered<String> {
        Ok(self.session.into())
    }
    fn database_timezone(&mut self) -> cobaltite_plsql::Answered<String> {
        Ok(self.database.into())
    }
}

/// A session at +02:00 and a database at +00:00, measured after ALTER SESSION SET TIME_ZONE =
/// '+02:00' on Oracle Database Free 23.26.4 (docs/evidence/plsql.md#plsql-time-zones): TZR of a TIMESTAMP
/// is +00:00 whatever the session's zone, and a text compared with a TIMESTAMP WITH LOCAL TIME ZONE
/// is the session's wall clock.
#[test]
fn time_zones_of_the_session_and_the_database_in_a_block() {
    let text = "DECLARE
  a TIMESTAMP WITH TIME ZONE := TIMESTAMP '2024-03-10 01:30:00 +05:30';
  l TIMESTAMP WITH LOCAL TIME ZONE := TIMESTAMP '2024-03-10 01:30:00 +00:00';
  t TIMESTAMP := TIMESTAMP '2024-03-10 01:30:00';
  d DATE := DATE '2024-03-10';
  z TIMESTAMP WITH TIME ZONE;
  w TIMESTAMP WITH LOCAL TIME ZONE;
  q DATE;
BEGIN
  :1 := SESSIONTIMEZONE || '|' || DBTIMEZONE || '|' || TZ_OFFSET(SESSIONTIMEZONE) || '|' || TO_CHAR(CURRENT_TIMESTAMP, 'TZR') || '|' || TO_CHAR(SYSTIMESTAMP, 'TZR');
  :2 := EXTRACT(TIMEZONE_HOUR FROM l) || '|' || EXTRACT(HOUR FROM l) || '|' || EXTRACT(HOUR FROM a) || '|' || EXTRACT(DAY FROM a) || '|' || EXTRACT(TIMEZONE_HOUR FROM CURRENT_TIMESTAMP) || '|' || EXTRACT(TIMEZONE_HOUR FROM SYSTIMESTAMP);
  :3 := l;
  :4 := TO_CHAR(l, 'TZR');
  w := a; :5 := w;
  w := t; :6 := w;
  z := w; :7 := z;
  q := l; :8 := TO_CHAR(q, 'YYYY-MM-DD HH24:MI:SS');
  q := a; :9 := TO_CHAR(q, 'YYYY-MM-DD HH24:MI:SS');
  :10 := t AT LOCAL;
  :11 := a AT TIME ZONE '-05:00';
  :12 := FROM_TZ(l, '+01:00');
  :13 := CAST(l AS TIMESTAMP) || '|' || CAST(t AS TIMESTAMP WITH TIME ZONE) || '|' || CAST(d AS TIMESTAMP WITH TIME ZONE);
  :14 := SYS_EXTRACT_UTC(t) || '|' || (a - l);
  :15 := TO_CHAR(TRUNC(a), 'YYYY-MM-DD');
  :16 := TO_CHAR(t, 'TZR') || '[' || TO_CHAR(l, 'TZR') || '][' || TO_CHAR(l, 'TZD') || ']';
  :17 := CASE WHEN l = '10-MAR-24 03.30.00.000000 AM' THEN 'T' ELSE 'F' END;
END;";
    let mut binds: Vec<Bind> = (1..=17).map(|_| Bind { value: None, kind: BindKind::Text }).collect();
    run(text, &mut binds, &mut ZoneSql { session: "+02:00", database: "+00:00" }, &mut Session::default(), &Options::default()).unwrap();
    let got: Vec<&str> = binds.iter().map(|b| b.value.as_deref().unwrap_or("NULL")).collect();
    assert_eq!(
        got,
        [
            "+02:00|+00:00|+02:00|+02:00|+00:00",
            "2|3|20|9|2|0",
            "10-MAR-24 03.30.00.000000 AM",
            "+02:00",
            "09-MAR-24 10.00.00.000000 PM",
            "10-MAR-24 01.30.00.000000 AM",
            "10-MAR-24 01.30.00.000000 AM +02:00",
            "2024-03-10 03:30:00",
            "2024-03-10 01:30:00",
            "10-MAR-24 01.30.00.000000000 AM +02:00",
            "09-MAR-24 03.00.00.000000000 PM -05:00",
            "10-MAR-24 03.30.00.000000000 AM +01:00",
            "10-MAR-24 03.30.00.000000000 AM|10-MAR-24 01.30.00.000000000 AM +02:00|10-MAR-24 12.00.00.000000000 AM +02:00",
            "09-MAR-24 11.30.00.000000000 PM|-000000000 05:30:00.000000000",
            "2024-03-10",
            "+00:00[+02:00][]",
            "T",
        ]
    );
}

/// A session at -03:30, measured after ALTER SESSION SET TIME_ZONE = '-03:30' on Oracle Database
/// Free 23.26.4 (docs/evidence/plsql.md#plsql-time-zones): a text without a zone takes the session's,
/// the difference of a TIMESTAMP WITH LOCAL TIME ZONE and a TIMESTAMP is of their instants, and
/// AT TIME ZONE keeps the instant.
#[test]
fn time_zones_in_a_session_west_of_utc() {
    let text = "DECLARE
  a TIMESTAMP WITH TIME ZONE := TIMESTAMP '2024-03-10 01:30:00 +05:30';
  l TIMESTAMP WITH LOCAL TIME ZONE := TIMESTAMP '2024-03-10 01:30:00 +00:00';
  t TIMESTAMP := TIMESTAMP '2024-03-10 01:30:00';
  z TIMESTAMP WITH TIME ZONE;
BEGIN
  z := '10-MAR-24 01.30.00.000000 AM'; :1 := z;
  :2 := l - t;
  :3 := t AT TIME ZONE '+01:00';
  :4 := a AT TIME ZONE SESSIONTIMEZONE;
  :5 := a AT TIME ZONE DBTIMEZONE;
END;";
    let mut binds: Vec<Bind> = (1..=5).map(|_| Bind { value: None, kind: BindKind::Text }).collect();
    run(text, &mut binds, &mut ZoneSql { session: "-03:30", database: "+00:00" }, &mut Session::default(), &Options::default()).unwrap();
    let got: Vec<&str> = binds.iter().map(|b| b.value.as_deref().unwrap_or("NULL")).collect();
    assert_eq!(
        got,
        [
            "10-MAR-24 01.30.00.000000 AM -03:30",
            "-000000000 03:30:00.000000000",
            "10-MAR-24 06.00.00.000000000 AM +01:00",
            "09-MAR-24 04.30.00.000000000 PM -03:30",
            "09-MAR-24 08.00.00.000000000 PM +00:00",
        ]
    );
}

/// A time zone region of the session is refused where a conversion needs its offset, with the
/// reason: the offsets of a region are those of the time zone file of the database which the
/// interpreter does not have (measured on Oracle Database Free 23.26.4: timezlrg_46.dat).
#[test]
fn a_session_time_zone_region_is_refused() {
    let mut binds = vec![Bind { value: None, kind: BindKind::Text }];
    run("BEGIN :1 := SESSIONTIMEZONE; END;", &mut binds, &mut ZoneSql { session: "Europe/Paris", database: "+00:00" }, &mut Session::default(), &Options::default()).unwrap();
    assert_eq!(binds[0].value.as_deref(), Some("Europe/Paris"));
    let mut binds = vec![Bind { value: None, kind: BindKind::Text }];
    let err = run(
        "DECLARE l TIMESTAMP WITH LOCAL TIME ZONE := TIMESTAMP '2024-01-01 00:00:00 +00:00'; BEGIN :1 := l; END;",
        &mut binds,
        &mut ZoneSql { session: "Europe/Paris", database: "+00:00" },
        &mut Session::default(),
        &Options::default(),
    )
    .unwrap_err();
    match err {
        Failed::Refused(m) => {
            assert!(m.contains("the time zone of the session Europe/Paris: a time zone region"), "{m}");
            assert!(m.contains("time zone file of the database"), "{m}");
        }
        other => panic!("{other:?}"),
    }
}

/// A CHARF bind variable (`BindKind::Char`, a PIC X with PICX=CHARF) is a CHAR of the bytes of its
/// host variable in a block, as the database path binds it (Pro*COBOL Programmer's Guide 19c,
/// 4.1.2.2 GUID-C6E97CC3; T0387, T0391), as measured on Oracle Database Free 23.26.4 (ledger
/// T0384-afc.out, a PIC X(4)): the value as it came, with its blanks (LENGTH 4); what the block
/// gives it padded to the bytes (LENGTH 4 after := 'Q'); compared blank-padded; a longer value
/// ORA-06502 "character string buffer too small", which a handler takes.
#[test]
fn a_charf_bind_is_a_char_of_its_bytes_guid_c6e97cc3() {
    let char4 = |v: &str| Bind { value: Some(v.into()), kind: BindKind::Char(4) };
    let number = || Bind { value: None, kind: BindKind::Number };
    let mut binds = vec![number(), char4("AB  "), number(), number()];
    let text = "BEGIN :1 := LENGTH(:2); :3 := CASE WHEN :2 = 'AB' THEN 1 ELSE 0 END; :2 := 'Q'; :4 := LENGTH(:2); END;";
    run(text, &mut binds, &mut NoSql, &mut Session::default(), &Options::default()).unwrap();
    let values: Vec<Option<&str>> = binds.iter().map(|b| b.value.as_deref()).collect();
    assert_eq!(values, [Some("4"), Some("Q   "), Some("1"), Some("4")]);
    let mut binds = vec![char4("AB  ")];
    let e = run("BEGIN :1 := 'ABCDEF'; END;", &mut binds, &mut NoSql, &mut Session::default(), &Options::default()).unwrap_err();
    assert!(matches!(&e, Failed::Database { code: 6502, message } if message.starts_with("ORA-06502: PL/SQL: value or conversion error: character string buffer too small")), "{e:?}");
    assert_eq!(binds[0].value.as_deref(), Some("AB  "));
    let mut binds = vec![char4("AB  "), number()];
    run("BEGIN :1 := 'ABCDEF'; EXCEPTION WHEN VALUE_ERROR THEN :2 := 9; END;", &mut binds, &mut NoSql, &mut Session::default(), &Options::default()).unwrap();
    assert_eq!((binds[0].value.as_deref(), binds[1].value.as_deref()), (Some("AB  "), Some("9")));
}

/// A host table of EXEC SQL VAR ... IS RAW, VARRAW or LONG VARRAW (`TableKind::Raw`) is a PL/SQL table of RAW
/// (Pro*COBOL Programmer's Guide 10.2, 6-11, Table 6-1; T0656): the block reads and gives bytes, a value of no
/// bytes is NULL, and an element which it does not name stays.
#[test]
fn a_raw_host_table_is_a_table_of_raw_table_6_1() {
    let table = BlockBind::Table { kind: TableKind::Raw, elements: vec![Some("82A0FF00".into()), Some("41".into()), Some(String::new()), Some("0102".into())] };
    let mut binds = vec![BlockBind::One(Bind { value: None, kind: BindKind::Number }), table];
    let text = "BEGIN :1 := UTL_RAW.LENGTH(:2(1)); :2(2) := UTL_RAW.REVERSE(:2(1)); IF :2(3) IS NULL THEN :1 := :1 + 10; END IF; :2(1) := NULL; END;";
    run_block(text, &mut binds, &mut NoSql, &mut Session::default(), &Options::default()).unwrap();
    assert!(matches!(&binds[0], BlockBind::One(b) if b.value.as_deref() == Some("14")), "{:?}", binds[0]);
    assert!(matches!(&binds[1], BlockBind::Table { elements, .. } if elements == &[None, Some("00FFA082".to_string()), None, Some("0102".to_string())]), "{:?}", binds[1]);
}

/// An element of a host table of RAW is a RAW as an argument, also of an overloaded procedure (Pro*COBOL Programmer's Guide 10.2, 6-11, Table 6-1;
/// PL/SQL Language Reference 19, ch. 8, "Overloaded Subprograms"), and converts to a text (PL/SQL User's Guide 10.2, Table 3-1). At a database:
/// `a_host_table_which_a_block_only_gives_values_t0656` of cobaltite-cli.
#[test]
fn an_element_of_a_raw_host_table_is_a_raw_argument_table_6_1() {
    for (procedures, length) in [
        ("PROCEDURE P(A RAW) AS BEGIN :1 := UTL_RAW.LENGTH(A); END;", "4"),
        ("PROCEDURE P(A RAW) AS BEGIN :1 := UTL_RAW.LENGTH(A); END; PROCEDURE P(A RAW, B NUMBER) AS BEGIN NULL; END;", "4"),
        ("PROCEDURE P(A RAW) AS BEGIN :1 := UTL_RAW.LENGTH(A); END; PROCEDURE P(A NUMBER) AS BEGIN :1 := A; END;", "4"),
        ("PROCEDURE P(A VARCHAR2) AS BEGIN :1 := LENGTH(A); END;", "8"),
    ] {
        let table = BlockBind::Table { kind: TableKind::Raw, elements: vec![Some("82A0FF00".into())] };
        let mut binds = vec![BlockBind::One(Bind { value: None, kind: BindKind::Number }), table];
        let text = format!("DECLARE {procedures} BEGIN P(:2(1)); END;");
        run_block(&text, &mut binds, &mut NoSql, &mut Session::default(), &Options::default()).unwrap_or_else(|e| panic!("{text}: {e:?}"));
        assert!(matches!(&binds[0], BlockBind::One(b) if b.value.as_deref() == Some(length)), "{text}: {:?}", binds[0]);
    }
}

/// What the block `text` leaves in the elements of its host table `:1`, a table of texts which were `before`; `:2`, where it is there, is a number.
fn table_after(text: &str, before: &[&str]) -> Vec<Option<String>> {
    let table = BlockBind::Table { kind: TableKind::Varchar2, elements: before.iter().map(|e| Some(e.to_string())).collect() };
    let mut binds = vec![table];
    // In the order of their first places in the text.
    let first = text.find(":2").is_some_and(|n| n < text.find(":1").unwrap());
    if text.contains(":2") {
        binds.insert(usize::from(!first), BlockBind::One(Bind { value: Some("1".into()), kind: BindKind::Number }));
    }
    run_block(text, &mut binds, &mut NoSql, &mut Session::default(), &Options::default()).unwrap_or_else(|e| panic!("{text}: {e:?}"));
    match binds.swap_remove(usize::from(first)) {
        BlockBind::Table { elements, .. } => elements,
        other => panic!("{other:?}"),
    }
}

/// A host table whose elements a block only gives values is OUT (Pro*COBOL Programmer's Guide 10.2, 6-10 to 6-13): those before the
/// last which gets one come back NULL, and those after it, which the PL/SQL table does not have, are not given back, so that they stay in the
/// program; with none all stay. One which the block reads somewhere is IN OUT, and each stays; one which it only reads is IN, also
/// with an empty text, which is NULL in the block. Measured on Oracle Database Free 23.26.4 (T0656, T0662,
/// T0686). At a database: `a_host_table_which_a_block_only_gives_values_t0656` of cobaltite-cli.
#[test]
fn a_host_table_which_a_block_only_gives_values_6_10() {
    let some = |t: &str| Some(t.to_string());
    let given = |text: &str, expected: &[Option<String>]| assert_eq!(table_after(text, &["a", "b", "c"]), expected, "{text}");
    given("BEGIN :1(1) := 'X'; END;", &[some("X")]);
    given("BEGIN :1(2) := 'X'; END;", &[None, some("X")]);
    given("BEGIN :1(3) := 'X'; END;", &[None, None, some("X")]);
    given("BEGIN :1(3) := 'X'; :1(1) := 'Y'; END;", &[some("Y"), None, some("X")]);
    given("BEGIN FOR J IN 1 .. 2 LOOP :1(J) := 'X'; END LOOP; END;", &[some("X"), some("X")]);
    given("BEGIN EXECUTE IMMEDIATE 'BEGIN :A := ''X''; END;' USING OUT :1(2); END;", &[None, some("X")]);
    given("BEGIN IF :2 = 0 THEN :1(2) := 'X'; END IF; END;", &[]);
    // Read, also in a branch which is not taken.
    let all = |second: &str| [some("a"), some(second), some("c")];
    given("BEGIN IF :2 = 0 AND :1(3) = 'c' THEN NULL; END IF; :1(2) := 'X'; END;", &all("X"));
    given("BEGIN :1(2) := :1(1) || 'X'; END;", &all("aX"));
    given("BEGIN EXECUTE IMMEDIATE 'BEGIN :A := ''X''; END;' USING IN OUT :1(2); END;", &all("X"));
    given("BEGIN :2 := LENGTH(:1(1)); END;", &all("b"));
    assert_eq!(table_after("BEGIN :2 := NVL(LENGTH(:1(1)), 0); END;", &["", "b"]), [some(""), some("b")]);
    assert_eq!(table_after("BEGIN :2 := NVL(LENGTH(:1(1)), 0); :1(2) := 'X'; END;", &["", "b"]), [None, some("X")]);
}

/// A CHARF host table (`TableKind::Charf`) is a PL/SQL table of CHAR of the bytes of its element
/// (Pro*COBOL Programmer's Guide 19c, 6.6 GUID-F737A34F; T0387, T0391), as measured on Oracle
/// Database Free 23.26.4 (ledger T0384-afc.out, PIC X(4) OCCURS 3): an element as it came; one
/// which the block gives padded to the bytes; a copy keeps them; a longer value ORA-06502. A table
/// of the other texts which go as CHAR (`TableKind::Char`, of EXEC SQL VAR such as STRING) stays
/// CHAR(2000).
#[test]
fn a_charf_host_table_is_a_table_of_char_of_its_bytes_guid_f737a34f() {
    let table = |kind| BlockBind::Table { kind, elements: vec![Some("AB  ".into()), Some("CDEF".into()), Some("XY  ".into())] };
    let number = || BlockBind::One(Bind { value: None, kind: BindKind::Number });
    let mut binds = vec![number(), table(TableKind::Charf(4)), number(), number()];
    let text = "BEGIN :1 := LENGTH(:2(1)); :2(2) := 'ZZ'; :3 := LENGTH(:2(2)); :2(3) := :2(1); :4 := LENGTH(:2(3)); END;";
    run_block(text, &mut binds, &mut NoSql, &mut Session::default(), &Options::default()).unwrap();
    let number_of = |b: &BlockBind| match b {
        BlockBind::One(b) => b.value.clone(),
        other => panic!("{other:?}"),
    };
    assert_eq!((number_of(&binds[0]), number_of(&binds[2]), number_of(&binds[3])), (Some("4".into()), Some("4".into()), Some("4".into())));
    assert!(matches!(&binds[1], BlockBind::Table { elements, .. } if elements == &[Some("AB  ".to_string()), Some("ZZ  ".into()), Some("AB  ".into())]), "{:?}", binds[1]);
    let mut binds = vec![table(TableKind::Charf(4))];
    let e = run_block("BEGIN :1(3) := 'ABCDE'; END;", &mut binds, &mut NoSql, &mut Session::default(), &Options::default()).unwrap_err();
    assert!(matches!(&e, Failed::Database { code: 6502, .. }), "{e:?}");
    let mut binds = vec![table(TableKind::Char), number()];
    run_block("BEGIN :1(2) := 'ZZ'; :2 := LENGTH(:1(2)); END;", &mut binds, &mut NoSql, &mut Session::default(), &Options::default()).unwrap();
    assert_eq!(number_of(&binds[1]), Some("2000".into()));
}

/// The length of a parameter OUT or IN OUT of CHAR or NCHAR whose argument is a text of another type, which no manual tells
/// (docs/evidence/plsql.md, plsql-char-parameters; PL/SQL Language Reference 19, ch. 13, "Formal Parameter Declaration"): refused before the
/// block runs by default, and with `out_char` None that of the argument, as measured on Oracle Database Free 23.26.4, with a sign of it.
#[test]
fn the_length_of_a_char_parameter_out() {
    let measured = Options { out_char: None, ..Options::default() };
    let run_with = |options: &Options, kind: &str, mode: &str, ty: &str, value: &str| {
        let text = format!("DECLARE V {ty}; PROCEDURE P(X {mode} {kind}) IS BEGIN :1 := LENGTH(X); X := {value}; :2 := LENGTH(X); END; BEGIN V := 'abc'; P(V); :3 := LENGTHB(V); END;");
        let mut binds = vec![Bind { value: None, kind: BindKind::Number }; 3];
        let mut session = Session::default();
        let done = run(&text, &mut binds, &mut NoSql, &mut session, options).map(|_| binds.iter().map(|b| b.value.clone().unwrap_or("NULL".into())).collect::<Vec<_>>().join(" "));
        (done, session.out_char_taken)
    };
    for (kind, mode, ty, value, lengths) in [
        ("CHAR", "OUT", "VARCHAR2(10)", "'AB'", "NULL 10 10"),
        ("CHAR", "IN OUT", "VARCHAR2(10)", "'AB'", "10 10 10"),
        ("CHAR", "OUT", "VARCHAR2(32767)", "'AB'", "NULL 32767 32767"),
        ("CHAR", "OUT", "VARCHAR2(10)", "'\u{3042}'", "NULL 8 10"),
        ("CHAR", "OUT", "VARCHAR2(10 CHAR)", "'\u{3042}'", "NULL 10 12"),
        ("CHAR", "OUT", "NVARCHAR2(7)", "'\u{3042}'", "NULL 7 14"),
        ("NCHAR", "OUT", "VARCHAR2(10)", "'AB'", "NULL 10 10"),
        ("NCHAR", "OUT", "NVARCHAR2(7)", "'AB'", "NULL 7 14"),
    ] {
        let of = format!("{kind} {mode} {ty} {value}");
        assert_eq!(run_with(&measured, kind, mode, ty, value), (Ok(lengths.to_string()), true), "{of}");
        let (done, taken) = run_with(&Options::default(), kind, mode, ty, value);
        assert!(matches!(&done, Err(Failed::Refused(m)) if m.contains(cobaltite_plsql::OUT_CHAR)) && !taken, "{of}: {done:?}");
    }
    // Through a parameter without a length: that of the outermost argument. A longer value is ORA-06502 in the subprogram.
    for (argument, between, value, given) in [
        ("VARCHAR2(10)", "VARCHAR2", "'AB'", "10 10"),
        ("NVARCHAR2(7)", "VARCHAR2", "'AB'", "7 7"),
        ("VARCHAR2(10 CHAR)", "NVARCHAR2", "'AB'", "10 10"),
        ("VARCHAR2(4)", "VARCHAR2", "'abcde'", "in P 4"),
    ] {
        let text = format!(
            "DECLARE V {argument}; A VARCHAR2(20); PROCEDURE P(X OUT CHAR) IS BEGIN X := {value}; A := LENGTH(X); EXCEPTION WHEN VALUE_ERROR THEN A := 'in P'; X := 'z'; END; \
             PROCEDURE O(Y OUT {between}) IS BEGIN P(Y); END; BEGIN O(V); :1 := A || ' ' || LENGTH(V); END;"
        );
        let mut binds = vec![Bind { value: None, kind: BindKind::Text }];
        let mut session = Session::default();
        run(&text, &mut binds, &mut NoSql, &mut session, &measured).unwrap_or_else(|e| panic!("{text}: {e:?}"));
        assert_eq!((binds[0].value.as_deref(), session.out_char_taken), (Some(given), true), "{text}");
        let refused = run(&text, &mut binds, &mut NoSql, &mut Session::default(), &Options::default());
        assert!(matches!(&refused, Err(Failed::Refused(m)) if m.contains(cobaltite_plsql::OUT_CHAR)), "{text}: {refused:?}");
    }
    // An argument of the same type has a length of its own, by the manual.
    assert_eq!(run_with(&Options::default(), "CHAR", "OUT", "CHAR(5)", "'AB'"), (Ok("NULL 5 5".into()), false));
}

/// A parameter OUT and IN OUT without a length of a stored subprogram, which it passes to another stored one, has the length of the first
/// argument there too: LR 19, ch. 13, "Formal Parameter Declaration"; ch. 8, "Formal Parameters of Constrained Subtypes".
#[test]
fn the_length_of_an_argument_goes_from_one_stored_subprogram_to_another() {
    let (mut session, options) = (Session::default(), Options::default());
    let mut stored = |text: &str| create(text, &mut NoSql, &mut session, &options).unwrap_or_else(|e| panic!("{text}: {e:?}"));
    stored("CREATE OR REPLACE PROCEDURE GIVE(X OUT VARCHAR2, HOW OUT VARCHAR2) IS BEGIN X := 'abcd'; HOW := 'fits'; X := 'abcde'; HOW := 'longer'; EXCEPTION WHEN VALUE_ERROR THEN X := 'v'; HOW := HOW || ' then too long'; END;");
    stored("CREATE OR REPLACE PROCEDURE OUTER_GIVE(Y OUT VARCHAR2, HOW OUT VARCHAR2) IS BEGIN GIVE(Y, HOW); END;");
    stored("CREATE OR REPLACE PROCEDURE PAD(X IN OUT CHAR, N OUT NUMBER) IS BEGIN X := 'q'; N := LENGTH(X); END;");
    stored("CREATE OR REPLACE PACKAGE LENS AS PROCEDURE PASS(Y IN OUT CHAR, N OUT NUMBER); END LENS;");
    stored("CREATE OR REPLACE PACKAGE BODY LENS AS PROCEDURE PASS(Y IN OUT CHAR, N OUT NUMBER) IS BEGIN PAD(Y, N); END; END LENS;");
    let mut binds = vec![Bind { value: None, kind: BindKind::Text }];
    let text = "DECLARE V VARCHAR2(4); W VARCHAR2(5); H VARCHAR2(40); C CHAR(6); N NUMBER; BEGIN OUTER_GIVE(V, H); :1 := V || ' ' || H; OUTER_GIVE(W, H); :1 := :1 || ', ' || W || ' ' || H; LENS.PASS(C, N); :1 := :1 || ', ' || N || '[' || C || ']'; END;";
    run(text, &mut binds, &mut NoSql, &mut session, &options).unwrap();
    assert_eq!(binds[0].value.as_deref(), Some("v fits then too long, abcde longer, 6[q     ]"));
}

/// A database whose system is at +09:00, with a session at -03:30 and DBTIMEZONE +00:00.
struct ClockSql(&'static str);

impl cobaltite_plsql::Sql for ClockSql {
    fn parse(&mut self, text: &str) -> cobaltite_plsql::Answered<cobaltite_plsql::Checked> {
        cobaltite_plsql::Sql::parse(&mut NoSql, text)
    }
    fn execute(&mut self, s: &cobaltite_plsql::Statement) -> cobaltite_plsql::Answered<cobaltite_plsql::Executed> {
        cobaltite_plsql::Sql::execute(&mut NoSql, s)
    }
    fn session_timezone(&mut self) -> cobaltite_plsql::Answered<String> {
        Ok("-03:30".into())
    }
    fn system_time(&mut self) -> cobaltite_plsql::Answered<Option<String>> {
        Ok(Some(self.0.into()))
    }
}

/// SYSDATE and SYSTIMESTAMP are the clock of the system of the database, not in DBTIMEZONE, and CURRENT_DATE, CURRENT_TIMESTAMP and
/// LOCALTIMESTAMP the same instant in the time zone of the session (SQL Language Reference 19, ch. 7), also in a stored subprogram.
#[test]
fn the_time_is_that_of_the_system_of_the_database() {
    let clock = || ClockSql("2024-03-10 01:30:59.987654321 +09:00");
    let (mut session, options) = (Session::default(), Options::default());
    let expression = "TO_CHAR(SYSDATE, 'YYYY-MM-DD HH24:MI:SS') || '|' || SYSTIMESTAMP || '|' || TO_CHAR(CURRENT_DATE, 'YYYY-MM-DD HH24:MI:SS') || '|' || CURRENT_TIMESTAMP || '|' || LOCALTIMESTAMP";
    let expected = "2024-03-10 01:30:59|10-MAR-24 01.30.59.987654321 AM +09:00|2024-03-09 13:00:59|09-MAR-24 01.00.59.987654321 PM -03:30|09-MAR-24 01.00.59.987654321 PM";
    create(&format!("CREATE FUNCTION NOWS RETURN VARCHAR2 IS BEGIN RETURN {expression}; END;"), &mut clock(), &mut session, &options).unwrap();
    for text in [expression, "NOWS"] {
        let mut binds = vec![Bind { value: None, kind: BindKind::Text }];
        run(&format!("BEGIN :1 := {text}; END;"), &mut binds, &mut clock(), &mut session, &options).unwrap();
        assert_eq!(binds[0].value.as_deref(), Some(expected), "{text}");
    }
}

/// An answer of the database which is no time with an offset is refused, and no other time is taken for it.
#[test]
fn a_time_of_the_database_without_an_offset_is_refused() {
    for answer in ["2024-03-10 01:30:59", "2024-03-10 01:30:59.000000000 Asia/Tokyo", ""] {
        for function in ["SYSDATE", "SYSTIMESTAMP", "CURRENT_DATE"] {
            let mut binds = vec![Bind { value: None, kind: BindKind::Text }];
            let given = run(&format!("BEGIN :1 := {function}; END;"), &mut binds, &mut ClockSql(answer), &mut Session::default(), &Options::default());
            let Err(Failed::Refused(why)) = given else { panic!("{answer} {function}: {given:?}") };
            assert!(why.contains(&format!("SYSTIMESTAMP of the database as {answer}, which is no time with an offset")), "{why}");
        }
    }
}

/// OPEN FOR takes a string of the type "CHAR, VARCHAR2, or CLOB" (PL/SQL Language Reference 19, ch. 14, "OPEN FOR Statement"), so that it can
/// be longer than a VARCHAR2, and a CLOB goes into a parameter VARCHAR2 of a cursor (PL/SQL User's Guide 10.2, Table 3-1).
#[test]
fn a_clob_opens_a_cursor() {
    use cobaltite_plsql::{Answered, Checked, Executed, Sql, Statement};
    struct Opened(Vec<(String, Vec<Option<String>>)>);
    impl Sql for Opened {
        fn parse(&mut self, text: &str) -> Answered<Checked> {
            // P is no column of T.
            if let Some(offset) = text.find("S = P") {
                return Ok(Checked::Error { code: 904, message: "ORA-00904: \"P\": invalid identifier".into(), offset: offset + 4 });
            }
            Ok(Checked::Statement { columns: vec![2] })
        }
        fn execute(&mut self, s: &Statement) -> Answered<Executed> {
            Err(Failed::Refused(format!("no statement is executed here: {}", s.text)))
        }
        fn open(&mut self, s: &Statement) -> Answered<u64> {
            self.0.push((s.text.to_string(), s.binds.iter().map(|(_, b)| b.value.clone()).collect()));
            Ok(self.0.len() as u64)
        }
        fn fetch(&mut self, _cursor: u64) -> Answered<Option<Vec<Bind>>> {
            Ok(Some(vec![Bind { value: Some("7".into()), kind: BindKind::Number }]))
        }
        fn close(&mut self, _cursor: u64) -> Answered<()> {
            Ok(())
        }
    }
    let mut sql = Opened(Vec::new());
    let mut binds = vec![Bind { value: None, kind: BindKind::Text }];
    let text = "DECLARE C CLOB := 'SELECT N FROM T'; R SYS_REFCURSOR; V NUMBER; CURSOR K(P VARCHAR2 DEFAULT C) IS SELECT N FROM T WHERE S = P; BEGIN \
                OPEN K(C || '!'); CLOSE K; OPEN K; CLOSE K; OPEN R FOR C || RPAD(' ', 32767) || 'WHERE N > 0'; FETCH R INTO V; CLOSE R; :1 := V; END;";
    run(text, &mut binds, &mut sql, &mut Session::default(), &Options::default()).unwrap();
    assert_eq!(binds[0].value.as_deref(), Some("7"));
    let [(_, given), (_, default), (dynamic, _)] = sql.0.as_slice() else { panic!("{:?}", sql.0.len()) };
    assert_eq!((given.as_slice(), default.as_slice()), ([Some("SELECT N FROM T!".to_string())].as_slice(), [Some("SELECT N FROM T".to_string())].as_slice()));
    assert!(dynamic.len() == 15 + 32767 + 11 && dynamic.starts_with("SELECT N FROM T ") && dynamic.ends_with(" WHERE N > 0"), "{}", dynamic.len());
    // An NCLOB opens one too, and a freed CLOB is ORA-22275 (measured).
    run("DECLARE Q NCLOB := 'SELECT N FROM T'; R SYS_REFCURSOR; BEGIN OPEN R FOR Q; CLOSE R; END;", &mut [], &mut sql, &mut Session::default(), &Options::default()).unwrap();
    let freed = run("DECLARE Q CLOB := 'SELECT N FROM T'; R SYS_REFCURSOR; BEGIN DBMS_LOB.FREETEMPORARY(Q); OPEN R FOR Q; END;", &mut [], &mut sql, &mut Session::default(), &Options::default());
    assert!(matches!(&freed, Err(Failed::Database { code: 22275, .. })), "{freed:?}");
}

/// Rows for each statement, by a word in it.
struct Rows(Vec<(&'static str, Vec<Vec<Bind>>)>, usize);

impl Rows {
    fn of(&self, text: &str) -> Vec<Vec<Bind>> {
        self.0.iter().find(|(word, _)| text.to_uppercase().contains(word)).map(|(_, rows)| rows.clone()).unwrap_or_default()
    }
}

impl cobaltite_plsql::Sql for Rows {
    fn parse(&mut self, text: &str) -> cobaltite_plsql::Answered<cobaltite_plsql::Checked> {
        // The queries of Example 12-3, each with a column of VARCHAR2.
        if text.to_uppercase().contains("FROM USER_") {
            return Ok(cobaltite_plsql::Checked::Statement { columns: vec![1] });
        }
        Err(Failed::Refused("not supported without a database: parsing a statement of SQL".into()))
    }
    fn execute(&mut self, s: &cobaltite_plsql::Statement) -> cobaltite_plsql::Answered<cobaltite_plsql::Executed> {
        let rows = self.of(s.written);
        let count = rows.len() as u64;
        Ok(cobaltite_plsql::Executed { rows, count })
    }
    fn execute_returning(&mut self, s: &cobaltite_plsql::Statement, _: &[cobaltite_plsql::ReturnKind], _: u64) -> cobaltite_plsql::Answered<(u64, Vec<Vec<Bind>>)> {
        let rows = self.of(s.written);
        Ok((rows.len() as u64, rows))
    }
    fn open(&mut self, _: &cobaltite_plsql::Statement) -> cobaltite_plsql::Answered<u64> {
        self.1 = 0;
        Ok(1)
    }
    fn fetch(&mut self, _: u64) -> cobaltite_plsql::Answered<Option<Vec<Bind>>> {
        self.1 += 1;
        Ok(self.of("CURSOR").get(self.1 - 1).cloned())
    }
    fn close(&mut self, _: u64) -> cobaltite_plsql::Answered<()> {
        Ok(())
    }
}

/// PL/SQL Language Reference 23, 7-2: "After a FETCH or SELECT statement raises an exception, the values of the define variables after that
/// statement are undefined. After a DML statement that affects zero rows, the values of the OUT bind variables are undefined, unless the DML
/// statement is a BULK or multiple-row operation." The block ends where it reads one, by default; with `undefined_into` None it takes
/// what was left, with a sign of it (UPL002). One which gets a value first, or is never read, is no matter.
#[test]
fn variables_of_into_undefined_7_2() {
    let measured = Options { undefined_into: None, ..Options::default() };
    let text = |t: &str| vec![Bind { value: Some(t.into()), kind: BindKind::Text }];
    let run_with = |options: &Options, block: &str| {
        let mut sql = Rows(vec![("NONE", vec![]), ("TWO", vec![text("one"), text("two")]), ("LONG", vec![text("too long")]), ("CURSOR", vec![text("a"), text("too long")])], 0);
        let mut binds = vec![Bind { value: Some("before".into()), kind: BindKind::Text }];
        let mut session = Session::default();
        let done = run(block, &mut binds, &mut sql, &mut session, options);
        (done.map(|_| binds[0].value.clone().unwrap_or("NULL".into())), session.undefined_taken, session.undefined_binds.clone())
    };
    let reads = |declared: &str, statement: &str, read: &str| format!("DECLARE V VARCHAR2(3) := 'x'; {declared} BEGIN BEGIN {statement}; EXCEPTION WHEN OTHERS THEN NULL; END; :1 := {read}; END;");
    let record = "TYPE R IS RECORD (A VARCHAR2(3) := 'x', B VARCHAR2(3) := 'b'); W R; TYPE L IS TABLE OF VARCHAR2(3) INDEX BY PLS_INTEGER; C L; TYPE X IS TABLE OF PLS_INTEGER INDEX BY PLS_INTEGER; IDX X; I PLS_INTEGER := 1; CURSOR K IS SELECT S FROM CURSOR_T;";
    for (statement, read, left) in [
        ("SELECT S INTO V FROM TWO", "V", "one"),
        ("SELECT S INTO V FROM LONG", "V", "x"),
        ("SELECT S INTO V FROM LONG", "NVL(V, 'null') || '!'", "x!"),
        ("SELECT S INTO W.A FROM LONG", "W.A", "x"),
        ("C(1) := 'c'; SELECT S INTO C(I) FROM LONG", "C(1)", "c"),
        ("SELECT S INTO C(1) FROM TWO", "C(1)", "one"),
        ("EXECUTE IMMEDIATE 'SELECT S FROM TWO' INTO V", "V", "one"),
        ("OPEN K; FETCH K INTO V; FETCH K INTO V", "V", "a"),
        // NO_DATA_FOUND of a subscript is none of a SELECT without a row, also where the statement before it found none (SQL%ROWCOUNT 0).
        ("C(1) := 'c'; OPEN K; UPDATE NONE SET S = 'x'; FETCH K INTO C(IDX(9))", "C(1)", "c"),
        ("C(1) := 'c'; UPDATE NONE SET S = 'x'; SELECT S INTO C(IDX(9)) FROM TWO", "C(1)", "c"),
        ("C(1) := 'c'; UPDATE NONE SET S = 'x'; EXECUTE IMMEDIATE 'SELECT S FROM TWO' INTO C(IDX(9))", "C(1)", "c"),
        ("UPDATE NONE SET S = 'x' RETURNING S INTO V", "V", "x"),
        ("EXECUTE IMMEDIATE 'UPDATE NONE SET S = 1 RETURNING S INTO :V' RETURNING INTO V", "V", "x"),
    ] {
        let block = reads(record, statement, read);
        assert_eq!(run_with(&measured, &block), (Ok(left.into()), true, vec![]), "{block}");
        let (done, taken, _) = run_with(&Options::default(), &block);
        assert!(matches!(&done, Err(Failed::Refused(m)) if m.contains("not supported: the block reads ") && m.contains(cobaltite_plsql::UNDEFINED_INTO)) && !taken, "{block}: {done:?}");
    }
    // Without a row a SELECT leaves what the variable had (Example 12-3, 12-8). Not read at all, another part of the same variable, and
    // what is no such statement: no point.
    for (statement, read, value) in [
        ("SELECT S INTO V FROM NONE", "V", "x"),
        ("SELECT S INTO W.A FROM NONE", "W.A", "x"),
        ("C(1) := 'c'; SELECT S INTO C(I) FROM NONE", "C(1)", "c"),
        ("EXECUTE IMMEDIATE 'SELECT S FROM NONE' INTO V", "V", "x"),
        ("SELECT S INTO V FROM LONG", "'done'", "done"),
        ("SELECT S INTO W.A FROM LONG", "W.B", "b"),
        ("C(1) := 'c'; C(2) := 'd'; SELECT S INTO C(1) FROM LONG", "C(2) || C.COUNT", "d2"),
        ("OPEN K; FETCH K INTO V", "V", "a"),
        ("UPDATE TWO SET S = 'x'", "V", "x"),
    ] {
        let block = reads(record, statement, read);
        assert_eq!(run_with(&Options::default(), &block), (Ok(value.into()), false, vec![]), "{block}");
    }
    let assigned = "DECLARE V VARCHAR2(3); BEGIN SELECT S INTO V FROM TWO; EXCEPTION WHEN TOO_MANY_ROWS THEN V := 'new'; :1 := V; END;";
    assert_eq!(run_with(&Options::default(), assigned), (Ok("new".into()), false, vec![]));
    // An OUT parameter hands it on without a look at it; the caller ends where it reads it.
    let out = |rest: &str| {
        format!(
            "DECLARE N VARCHAR2(3); F BOOLEAN; PROCEDURE P(X OUT VARCHAR2, FOUND OUT BOOLEAN) IS BEGIN FOUND := TRUE; SELECT S INTO X FROM LONG; \
             EXCEPTION WHEN OTHERS THEN FOUND := FALSE; END; BEGIN P(N, F); {rest} END;"
        )
    };
    let guarded = out("IF F THEN :1 := N; ELSE :1 := 'none'; END IF;");
    assert_eq!(run_with(&Options::default(), &guarded), (Ok("none".into()), false, vec![]));
    let (done, ..) = run_with(&Options::default(), &out(":1 := N;"));
    assert!(matches!(&done, Err(Failed::Refused(m)) if m.contains("the block reads N, but ")), "{done:?}");
    // A bind variable: the caller is told which one is undefined at the end.
    let bind = "BEGIN SELECT S INTO :1 FROM TWO; EXCEPTION WHEN TOO_MANY_ROWS THEN NULL; END;";
    assert_eq!(run_with(&Options::default(), bind), (Ok("before".into()), false, vec![0]));
    // Without a row it is known: what it had.
    let bind = "BEGIN SELECT S INTO :1 FROM NONE; EXCEPTION WHEN NO_DATA_FOUND THEN :1 := :1 || '!'; END;";
    assert_eq!(run_with(&Options::default(), bind), (Ok("before!".into()), false, vec![]));
    // After TOO_MANY_ROWS it is as it was, also where the block reads it (measured: cases/sql.toml).
    for into in ["SELECT S INTO :1 FROM TWO", "EXECUTE IMMEDIATE 'SELECT S FROM TWO' INTO :1"] {
        let block = format!("DECLARE V VARCHAR2(9); BEGIN {into}; EXCEPTION WHEN TOO_MANY_ROWS THEN V := :1; :1 := V || '!'; END;");
        assert_eq!(run_with(&measured, &block), (Ok("before!".into()), true, vec![]), "{block}");
        // An element of a host table was not measured: refused at `measured`, undefined at the default.
        for (options, refused) in [(&measured, true), (&Options::default(), false)] {
            let mut sql = Rows(vec![("TWO", vec![text("one"), text("two")])], 0);
            let mut binds = vec![BlockBind::Table { kind: TableKind::Varchar2, elements: vec![Some("a".into())] }];
            let block = format!("BEGIN {}; EXCEPTION WHEN TOO_MANY_ROWS THEN NULL; END;", into.replace(":1", ":1(1)"));
            let done = run_block(&block, &mut binds, &mut sql, &mut Session::default(), options);
            let told = matches!(&done, Err(Failed::Refused(m)) if m.contains("TOO_MANY_ROWS of a SELECT INTO an element of a bind variable"));
            assert_eq!((told, done.is_ok()), (refused, !refused), "{block}: {done:?}");
        }
    }
}

/// PL/SQL Language Reference 23, Example 12-3 "Single Exception Handler for Multiple Exceptions", 12-8 (12-7 of 21; Example 11-3 of 11.2,
/// 11-6): the handler of NO_DATA_FOUND displays the variable of INTO, which the results of the page show with the value it had before. Without its
/// AUTHID DEFINER, the default, which is not supported yet.
#[test]
fn single_handler_for_multiple_exceptions_12_8() {
    let mut sql = Rows(vec![], 0);
    let mut session = Session::default();
    let example = "CREATE OR REPLACE PROCEDURE select_item (t_column VARCHAR2, t_name VARCHAR2) IS temp VARCHAR2(30); BEGIN \
        temp := t_column; SELECT COLUMN_NAME INTO temp FROM USER_TAB_COLS WHERE TABLE_NAME = UPPER(t_name) AND COLUMN_NAME = UPPER(t_column); \
        temp := t_name; SELECT OBJECT_NAME INTO temp FROM USER_OBJECTS WHERE OBJECT_NAME = UPPER(t_name) AND OBJECT_TYPE = 'TABLE'; \
        EXCEPTION WHEN NO_DATA_FOUND THEN DBMS_OUTPUT.PUT_LINE ('No Data found for SELECT on ' || temp); \
        WHEN OTHERS THEN DBMS_OUTPUT.PUT_LINE ('Unexpected error'); RAISE; END;";
    create(example, &mut sql, &mut session, &Options::default()).unwrap();
    for (item, printed) in [("departments", "No Data found for SELECT on departments"), ("emp", "No Data found for SELECT on emp")] {
        let block = format!("BEGIN DBMS_OUTPUT.ENABLE; select_item('{item}', 'last_name'); END;");
        run(&block, &mut [], &mut sql, &mut session, &Options::default()).unwrap_or_else(|e| panic!("{item}: {e:?}"));
        assert_eq!(get_line(&mut session), (Some(printed.into()), Some("0".into())));
    }
}

/// A database of one row with one column, which tells the formats of its session, a table T and a procedure P of its own, and counts what it executes.
struct OfOne {
    column: Bind,
    timestamp_tz: &'static str,
    executed: usize,
}

impl cobaltite_plsql::Sql for OfOne {
    fn parse(&mut self, text: &str) -> cobaltite_plsql::Answered<cobaltite_plsql::Checked> {
        Ok(cobaltite_plsql::Checked::Statement { columns: if text.starts_with("SELECT") { vec![181] } else { Vec::new() } })
    }
    fn execute(&mut self, _: &cobaltite_plsql::Statement) -> cobaltite_plsql::Answered<cobaltite_plsql::Executed> {
        self.executed += 1;
        Ok(cobaltite_plsql::Executed { rows: vec![vec![self.column.clone()]], count: 1 })
    }
    fn execute_returning(&mut self, _: &cobaltite_plsql::Statement, _: &[cobaltite_plsql::ReturnKind], _: u64) -> cobaltite_plsql::Answered<(u64, Vec<Vec<Bind>>)> {
        self.executed += 1;
        Ok((1, vec![vec![self.column.clone()]]))
    }
    fn formats(&mut self) -> cobaltite_plsql::Answered<Option<cobaltite_plsql::SessionFormats>> {
        Ok(Some(cobaltite_plsql::SessionFormats { timestamp_tz: self.timestamp_tz.into(), ..Default::default() }))
    }
    fn owns(&mut self, name: &str) -> cobaltite_plsql::Answered<Option<String>> {
        Ok(match name {
            "T" => Some("TABLE".into()),
            "P" => Some("PROCEDURE".into()),
            "K" => Some("PACKAGE".into()),
            _ => None,
        })
    }
}

/// A column with a time zone comes from a database as the text of NLS_TIMESTAMP_TZ_FORMAT (Database Reference 19), by default with a year of two
/// digits: into a TIMESTAMP or DATE it is refused where the format leaves out a part, into a VARCHAR2 it is the text, as the database gives it.
#[test]
fn a_column_with_a_time_zone_keeps_its_century_or_is_refused() {
    use cobaltite_plsql::{clock_columns, Zoned};
    const DEFAULT: &str = "DD-MON-RR HH.MI.SSXFF AM TZR";
    const WHOLE: &str = "SYYYY-MM-DD HH24:MI:SS.FF TZR";
    let run_in = |timestamp_tz: &'static str, value: Option<&str>, of: Zoned, block: &str| {
        let mut sql = OfOne { column: Bind { value: value.map(String::from), kind: BindKind::Zoned(of) }, timestamp_tz, executed: 0 };
        let mut binds = vec![Bind { value: None, kind: BindKind::Text }];
        let done = run(block, &mut binds, &mut sql, &mut Session::default(), &Options::default());
        (done.map(|_| binds[0].value.clone()), sql.executed)
    };
    let short = Some("05-MAR-24 01.02.03.456 AM +05:30");
    let into = |ty: &str| format!("DECLARE T {ty}; BEGIN EXECUTE IMMEDIATE 'SELECT C FROM X' INTO T; :1 := NVL(TO_CHAR(T, 'YYYY-MM-DD'), 'none'); END;");
    for ty in ["TIMESTAMP WITH TIME ZONE", "TIMESTAMP", "DATE"] {
        for format in [DEFAULT, "YYYY-MM-DD HH24:MI:SS.FF TZR", "RRRR-MM-DD HH24:MI:SS.FF TZR", "SYYYY-MM-DD HH24:MI:SS TZR", "SYYYY-MM-DD HH.MI.SS.FF TZR", "SYYYY-MM-DD HH24:MI:SS.FF", "SYYYY-MM-DD HH24:MI:SS.FF3 TZR", "SYYYY HH24:MI:SS.FF TZR"] {
            let (done, _) = run_in(format, short, Zoned::Zone, &into(ty));
            let why = format!("(NLS_TIMESTAMP_TZ_FORMAT = '{format}') does not tell the year with its century and era (SYYYY)");
            assert!(matches!(&done, Err(Failed::Refused(m)) if m.contains(&why) && m.contains("plsql = \"database\"")), "{ty} {format}: {done:?}");
        }
        assert_eq!(run_in(DEFAULT, None, Zoned::Zone, &into(ty)).0, Ok(Some("none".into())), "{ty}");
    }
    let before_christ = run_in(WHOLE, Some("-0044-03-15 01:02:03.456 +05:30"), Zoned::Zone, &into("TIMESTAMP WITH TIME ZONE")).0;
    assert!(matches!(&before_christ, Err(Failed::Refused(m)) if m.contains("a year before the year 1")), "{before_christ:?}");
    let whole = Some(" 1924-03-05 01:02:03.456 +05:30");
    for ty in ["TIMESTAMP WITH TIME ZONE", "TIMESTAMP", "DATE", "VARCHAR2(99)"] {
        let block = if ty.starts_with('V') { into(ty).replace("TO_CHAR(T, 'YYYY-MM-DD')", "SUBSTR(T, 2, 10)") } else { into(ty) };
        assert_eq!(run_in(WHOLE, whole, Zoned::Zone, &block).0, Ok(Some("1924-03-05".into())), "{ty}");
    }
    // The time of now, whose century is known, but not without the time of day.
    assert_eq!(run_in(DEFAULT, short, Zoned::Now, &into("TIMESTAMP WITH TIME ZONE")).0, Ok(Some("2024-03-05".into())));
    assert!(run_in("DD-MON-RR TZR", short, Zoned::Now, &into("TIMESTAMP WITH TIME ZONE")).0.is_err());
    // With local time zone it is NLS_TIMESTAMP_FORMAT.
    let (done, _) = run_in(WHOLE, short, Zoned::Local, &into("TIMESTAMP WITH LOCAL TIME ZONE"));
    assert!(matches!(&done, Err(Failed::Refused(m)) if m.contains("(NLS_TIMESTAMP_FORMAT = 'DD-MON-RR HH.MI.SSXFF AM')")), "{done:?}");
    let text = "DECLARE V VARCHAR2(99); BEGIN EXECUTE IMMEDIATE 'SELECT C FROM X' INTO V; :1 := V; END;";
    assert_eq!(run_in(DEFAULT, short, Zoned::Zone, text).0, Ok(short.map(String::from)));
    // RETURNING INTO tells no type of the column: nothing is executed.
    for block in [
        "DECLARE T TIMESTAMP; BEGIN UPDATE X SET N = 1 RETURNING D INTO T; END;",
        "DECLARE T TIMESTAMP; BEGIN EXECUTE IMMEDIATE 'UPDATE X SET N = 1 RETURNING D INTO :A' RETURNING INTO T; END;",
        "DECLARE T TIMESTAMP; BEGIN EXECUTE IMMEDIATE 'UPDATE X SET N = 1 RETURNING D INTO :A' USING OUT T; END;",
    ] {
        let mut sql = OfOne { column: Bind { value: short.map(String::from), kind: BindKind::Text }, timestamp_tz: WHOLE, executed: 0 };
        let done = run(block, &mut [], &mut sql, &mut Session::default(), &Options::default());
        assert!(matches!(&done, Err(Failed::Refused(m)) if m.contains("RETURNING INTO a TIMESTAMP variable") && m.contains("(NLS_DATE_FORMAT = 'DD-MON-RR')")), "{block}: {done:?}");
        assert_eq!(sql.executed, 0, "{block}");
    }
    assert_eq!(clock_columns("SELECT SYSTIMESTAMP, SYSTIMESTAMP + 1, NVL(CURRENT_TIMESTAMP, X), current_timestamp FROM DUAL"), [true, false, false, true]);
    assert_eq!(clock_columns("SELECT DISTINCT SYSTIMESTAMP FROM DUAL"), [false]);
    assert_eq!(clock_columns("SELECT SYSTIMESTAMP FROM (SELECT A FROM T UNION SELECT A FROM U)"), [true]);
    for operator in ["UNION ALL", "UNION", "INTERSECT", "MINUS", "EXCEPT"] {
        assert!(clock_columns(&format!("SELECT SYSTIMESTAMP FROM DUAL {operator} SELECT TS FROM T")).is_empty(), "{operator}");
    }
    assert!(clock_columns("WITH A AS (SELECT 1 FROM DUAL) SELECT SYSTIMESTAMP FROM A").is_empty());
}

/// A host variable in USING IN OUT: the manual returns its new value (PL/SQL Language Reference 23, EXECUTE IMMEDIATE Statement), and Oracle Database Free
/// 23.26.4 leaves the old one in the program (UPL005), and so in the variable of USING of the block around a block of EXECUTE IMMEDIATE. Refused before the block runs, or
/// as the caller decides; with a variable of the block, OUT, and an element of a host table it runs.
#[test]
fn a_host_variable_in_using_in_out() {
    use cobaltite_plsql::UsingInOut;
    let given_at = |using_in_out: UsingInOut, block: &str| {
        let mut sql = OfOne { column: Bind { value: None, kind: BindKind::Text }, timestamp_tz: "", executed: 0 };
        let mut binds = vec![Bind { value: Some("abc".into()), kind: BindKind::Text }];
        let mut session = Session::default();
        let done = run(block, &mut binds, &mut sql, &mut session, &Options { using_in_out, ..Options::default() }).map(|_| binds[0].value.clone());
        (done, session.using_in_out_taken)
    };
    let given = |block: &str| given_at(Options::default().using_in_out, block).0;
    for block in [
        "BEGIN EXECUTE IMMEDIATE 'BEGIN :A := NVL(:A, ''none'') || ''!''; END;' USING IN OUT :1; END;",
        "BEGIN EXECUTE IMMEDIATE 'BEGIN :A := ''x''; END;' USING IN OUT :1; :1 := 'after'; END;",
    ] {
        let done = given(block);
        assert!(matches!(&done, Err(Failed::Refused(m)) if m.contains("line 1, column ") && m.contains(cobaltite_plsql::USING_IN_OUT)), "{block}: {done:?}");
    }
    // The old value until a statement gives the variable one elsewhere, or the new one (UPL005): as the database has them, by
    // crates/cobaltite-description/src/sql/oracle.rs `a_host_variable_in_using_in_out_upl005`.
    let in_out = "EXECUTE IMMEDIATE 'BEGIN :A := :A || ''!''; END;' USING IN OUT :1;";
    let nothing = "PROCEDURE P(X IN OUT VARCHAR2) IS BEGIN NULL; END;";
    for (block, old, new) in [
        (format!("BEGIN {in_out} END;"), "abc", "abc!"),
        (format!("BEGIN {in_out} IF :1 <> 'abc!' THEN RAISE NO_DATA_FOUND; END IF; END;"), "abc", "abc!"),
        (format!("BEGIN {in_out} {in_out} END;"), "abc", "abc!!"),
        (format!("BEGIN {in_out} :1 := 'after'; END;"), "after", "after"),
        (format!("BEGIN {in_out} :1 := :1 || '?'; END;"), "abc!?", "abc!?"),
        (format!("BEGIN :1 := :1; {in_out} END;"), "abc!", "abc!"),
        (format!("BEGIN IF 1 = 0 THEN :1 := 'never'; END IF; {in_out} END;"), "abc", "abc!"),
        (format!("BEGIN {in_out} EXCEPTION WHEN OTHERS THEN :1 := 'never'; END;"), "abc", "abc!"),
        (format!("BEGIN BEGIN :1 := 'x' || 1 / 0; EXCEPTION WHEN OTHERS THEN NULL; END; {in_out} END;"), "abc", "abc!"),
        (format!("BEGIN FOR I IN 1..2 LOOP IF I = 2 THEN :1 := :1 || I; END IF; {in_out} END LOOP; END;"), "abc!2!", "abc!2!"),
        (format!("DECLARE {nothing} BEGIN {in_out} P(:1); END;"), "abc!", "abc!"),
        (format!("DECLARE {nothing} BEGIN IF 1 = 0 THEN P(:1); END IF; {in_out} END;"), "abc", "abc!"),
        (format!("BEGIN {in_out} EXECUTE IMMEDIATE 'BEGIN :A := ''o''; END;' USING OUT :1; END;"), "o", "o"),
    ] {
        assert_eq!(given_at(UsingInOut::Old, &block), (Ok(Some(old.into())), true), "{block}");
        assert_eq!(given_at(UsingInOut::New, &block), (Ok(Some(new.into())), true), "{block}");
        // The same block as the text of an EXECUTE IMMEDIATE: the variable of the block around it has what the host variable had.
        let text = block.replace(":1", ":Q").replace('\'', "''");
        let nested = format!("DECLARE V VARCHAR2(99) := :1; BEGIN EXECUTE IMMEDIATE '{text}' USING IN OUT V; :1 := V; END;");
        assert_eq!(given_at(UsingInOut::Old, &nested), (Ok(Some(old.into())), true), "{nested}");
        assert_eq!(given_at(UsingInOut::New, &nested), (Ok(Some(new.into())), true), "{nested}");
        let done = given(&nested);
        assert!(matches!(&done, Err(Failed::Refused(m)) if m.contains(cobaltite_plsql::USING_IN_OUT)), "{nested}: {done:?}");
    }
    // The bind variable of the text in USING OUT is an OUT position of it, and in USING IN OUT an IN position too: ORA-06536 for an IN
    // argument, ORA-06537 for an OUT one of the second (the same test).
    for (inner, mode, expected) in [("OUT", "IN OUT", Ok("o")), ("OUT", "OUT", Ok("o")), ("OUT", "IN", Err(6536)), ("IN OUT", "OUT", Err(6537)), ("IN OUT", "IN", Err(6536))] {
        let block = format!("DECLARE V VARCHAR2(99) := :1; BEGIN EXECUTE IMMEDIATE 'BEGIN EXECUTE IMMEDIATE ''BEGIN :B := ''''o''''; END;'' USING {inner} :A; END;' USING {mode} V; :1 := V; END;");
        let done = given_at(UsingInOut::Old, &block).0;
        let right = match (&done, expected) {
            (Ok(_), Ok(e)) => done == Ok(Some(e.into())),
            (Err(Failed::Database { code, .. }), Err(e)) => *code == e,
            _ => false,
        };
        assert!(right, "{block}: {done:?}");
    }
    let by_variable = "DECLARE V VARCHAR2(99) := :1; BEGIN EXECUTE IMMEDIATE 'BEGIN :A := NVL(:A, ''none'') || ''!''; END;' USING IN OUT V; :1 := V; END;";
    assert_eq!(given(by_variable), Ok(Some("abc!".into())));
    assert_eq!(given("BEGIN EXECUTE IMMEDIATE 'BEGIN :A := ''x''; END;' USING OUT :1; END;"), Ok(Some("x".into())));
}

/// SYYYY (SQL Language Reference 19, Table 2-17: "S prefixes BC dates with a minus sign"): a blank before a year after Christ. TO_DATE takes a
/// sign; the interpreter has no years before 1, and SYYYY with FX in TO_DATE is not done.
#[test]
fn years_with_a_sign() {
    let given = |expression: &str| {
        let mut sql = OfOne { column: Bind { value: None, kind: BindKind::Text }, timestamp_tz: "", executed: 0 };
        let mut binds = vec![Bind { value: None, kind: BindKind::Text }];
        run(&format!("BEGIN :1 := {expression}; END;"), &mut binds, &mut sql, &mut Session::default(), &Options::default()).map(|_| binds[0].value.clone())
    };
    assert_eq!(given("TO_CHAR(DATE '2024-01-31', 'SYYYY-MM-DD') || TO_CHAR(DATE '0044-01-31', 'FMSYYYY') || TO_CHAR(DATE '0044-01-31', 'FMYYYY')"), Ok(Some(" 2024-01-31 4444".into())));
    // FM takes the zeros of every year away (measured on Oracle Database Free 23.26.4).
    assert_eq!(given("TO_CHAR(DATE '0044-01-31', 'FMRRRR') || '/' || TO_CHAR(DATE '2004-01-31', 'FMYY') || '/' || TO_CHAR(DATE '2004-01-31', 'FMRR')"), Ok(Some("44/4/4".into())));
    assert_eq!(given("TO_CHAR(TO_DATE('+2024-01-31', 'SYYYY-MM-DD'), 'YYYYMMDD')"), Ok(Some("20240131".into())));
    for (text, format, why) in [("-0044-03-15", "SYYYY-MM-DD", "a year before the year 1"), (" 2024-03-15", "FXSYYYY-MM-DD", "SYYYY in a format with FX in TO_DATE")] {
        let done = given(&format!("TO_CHAR(TO_DATE('{text}', '{format}'), 'YYYY')"));
        assert!(matches!(&done, Err(Failed::Refused(m)) if m.contains(why)), "{text}: {done:?}");
    }
}

/// CREATE of a name which the schema of the database has and the program did not create: ORA-00955 as from the database (SQL Language Reference 19,
/// CREATE PROCEDURE; "Database Object Naming Rules"), but OR REPLACE of one of its kind, which would leave that of the database as it is, is refused.
#[test]
fn a_create_of_a_name_which_the_database_has() {
    let mut sql = OfOne { column: Bind { value: None, kind: BindKind::Text }, timestamp_tz: "", executed: 0 };
    let mut created = |text: &str| create(text, &mut sql, &mut Session::default(), &Options::default());
    for text in ["CREATE PROCEDURE P IS BEGIN NULL; END;", "CREATE OR REPLACE FUNCTION P RETURN NUMBER IS BEGIN RETURN 1; END;", "CREATE OR REPLACE PROCEDURE T IS BEGIN NULL; END;"] {
        let done = created(text);
        assert!(matches!(&done, Err(Failed::Database { code: 955, message }) if message.starts_with("ORA-00955: ")), "{text}: {done:?}");
    }
    for (text, name) in [
        ("CREATE OR REPLACE PROCEDURE P IS BEGIN NULL; END;", "P"),
        ("CREATE OR REPLACE PACKAGE K IS X NUMBER; END;", "K"),
        ("CREATE PACKAGE BODY K IS X NUMBER; END;", "K"),
    ] {
        let done = created(text);
        assert!(matches!(&done, Err(Failed::Refused(m)) if m.contains(&format!("{name}, which the database has"))), "{text}: {done:?}");
    }
    let done = created("CREATE PROCEDURE Q IS BEGIN NULL; END;");
    assert!(done.is_ok(), "{done:?}");
}
