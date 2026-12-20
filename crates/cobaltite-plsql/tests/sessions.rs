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
