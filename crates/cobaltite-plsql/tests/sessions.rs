//! What a session keeps from block to block: the buffer of DBMS_OUTPUT (PL/SQL Packages and Types
//! Reference 23, DBMS_OUTPUT). The cases of tests/cases run each block in a session of its own
//! here, and all in one on Oracle, so these are not cases; each was measured on Oracle Database
//! Free 23.26 in one session of SQL*Plus without SET SERVEROUTPUT (docs/evidence.md, "PL/SQL:
//! DBMS_OUTPUT on Oracle Database Free 23.26").

use cobaltite_plsql::{run, Bind, BindKind, NoSql, Options, Session};

/// The line and the status which GET_LINE gives in a block of its own.
fn get_line(session: &mut Session) -> (Option<String>, Option<String>) {
    let mut binds = vec![Bind { value: None, kind: BindKind::Text }, Bind { value: None, kind: BindKind::Number }];
    run("BEGIN DBMS_OUTPUT.GET_LINE(:1, :2); END;", &mut binds, &mut NoSql, session, &Options::default()).unwrap();
    (binds[0].value.clone(), binds[1].value.clone())
}

fn block(session: &mut Session, text: &str) {
    run(text, &mut [], &mut NoSql, session, &Options::default()).unwrap();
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
    use cobaltite_plsql::{create, drop_object};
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
