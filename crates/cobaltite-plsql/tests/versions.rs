//! The interpreter of PL/SQL for Oracle Database 19, 21, 23 and 26: the texts of the errors and
//! the features of PL/SQL which came after Oracle Database 19. The texts of 19 and 21 are those of
//! the 19c and 21c tabs of the error help pages (docs/evidence/plsql.md, "PL/SQL: the messages of the
//! other releases"); the texts of 23 and 26 are those of 26ai, measured on Oracle AI Database 26ai
//! Free 23.26.4. The extended iterators of FOR and the OTHERS selector of a qualified expression
//! came with Oracle Database 21c (PL/SQL Language Reference 21, 1.1.1, 1.1.2 and 5.2.2; 19, FOR
//! LOOP Statement, Cursor FOR LOOP Statement, qualified_expression ::= and "Restrictions on
//! Cursor Variables"). A block which uses a feature of a later release is refused for 19.

use cobaltite_plsql::{drop_object, run, Bind, BindKind, Failed, NoSql, Options, Session};

fn options(version: &str) -> Options {
    Options { version: version.to_string(), charset: None, text_bind: 32764, ..Options::default() }
}

fn run_in(version: &str, block: &str, binds: &mut [Bind]) -> Result<(), Failed> {
    run(block, binds, &mut NoSql, &mut Session::default(), &options(version)).map(|_| ())
}

fn message(result: Result<(), Failed>) -> String {
    match result {
        Err(Failed::Database { message, .. }) => message,
        other => panic!("not an error of the database: {other:?}"),
    }
}

fn sqlerrm(version: &str, code: i32) -> String {
    let mut binds = vec![Bind { value: None, kind: BindKind::Text }];
    run_in(version, &format!("BEGIN :1 := SQLERRM({code}); END;"), &mut binds).unwrap_or_else(|e| panic!("{e:?}"));
    binds[0].value.clone().unwrap()
}

/// ORA-06502 and the other errors whose texts the 19c and 21c error help pages give differently
/// from 26ai; the `Help:` line is only of 23 and 26.
#[test]
fn error_texts_of_each_release() {
    let block = "DECLARE X NUMBER NOT NULL := 1; Y NUMBER; BEGIN X := Y; END;";
    for version in ["19", "21"] {
        assert_eq!(message(run_in(version, block, &mut [])), "ORA-06502: PL/SQL: numeric or value error\nORA-06512: at line 1", "{version}");
    }
    for version in ["23", "26"] {
        assert_eq!(
            message(run_in(version, block, &mut [])),
            "ORA-06502: PL/SQL: value or conversion error\nORA-06512: at line 1\nHelp: https://docs.oracle.com/error-help/db/ora-06502/",
            "{version}"
        );
    }
    // SQLERRM of the predefined exceptions and of other errors which differ.
    let cases: &[(i32, &str, &str)] = &[
        (1, "ORA-00001: unique constraint (.) violated", "ORA-00001: unique constraint (.) violated on table . columns ()"),
        (1001, "ORA-01001: invalid cursor", "ORA-01001: cursor number is invalid or does not exist"),
        (1017, "ORA-01017: invalid username/password; logon denied", "ORA-01017: invalid credential or not authorized; logon denied"),
        (1410, "ORA-01410: invalid ROWID", "ORA-01410: The ROWID is invalid."),
        (1422, "ORA-01422: exact fetch returns more than requested number of rows", "ORA-01422: exact fetch returned more than the requested number of rows "),
        (1722, "ORA-01722: invalid number", "ORA-01722: unable to convert string value containing  to a number: "),
        (6502, "ORA-06502: PL/SQL: numeric or value error", "ORA-06502: PL/SQL: value or conversion error"),
        (6503, "ORA-06503: PL/SQL: Function returned without value", "ORA-06503: PL/SQL: function returned without value"),
        (6513, "ORA-06513: PL/SQL: index for PL/SQL table out of range for host language array", "ORA-06513: PL/SQL: index for PL/SQL table out-of-range for host language array"),
        (6532, "ORA-06532: Subscript outside of limit", "ORA-06532: subscript outside of limit"),
    ];
    for &(code, old, new) in cases {
        for version in ["19", "21"] {
            assert_eq!(sqlerrm(version, -code), old, "{version} {code}");
        }
        for version in ["23", "26"] {
            assert_eq!(sqlerrm(version, -code), new, "{version} {code}");
        }
    }
}

/// SQLERRM in a handler gives the text of the release of the interpreter.
#[test]
fn sqlerrm_in_a_handler_of_each_release() {
    let block = "DECLARE X NUMBER NOT NULL := 1; Y NUMBER; BEGIN X := Y; EXCEPTION WHEN OTHERS THEN :1 := SQLERRM; END;";
    for version in ["19", "21"] {
        let mut binds = vec![Bind { value: None, kind: BindKind::Text }];
        run_in(version, block, &mut binds).unwrap();
        assert_eq!(binds[0].value.as_deref(), Some("ORA-06502: PL/SQL: numeric or value error"), "{version}");
    }
    for version in ["23", "26"] {
        let mut binds = vec![Bind { value: None, kind: BindKind::Text }];
        run_in(version, block, &mut binds).unwrap();
        assert_eq!(binds[0].value.as_deref(), Some("ORA-06502: PL/SQL: value or conversion error"), "{version}");
    }
}

/// The other errors whose texts differ between 19/21 and 23/26, raised where they are raised.
#[test]
fn other_errors_of_each_release() {
    let cases: &[(&str, &str, &str, &str)] = &[
        (
            "BEGIN :1 := REGEXP_SUBSTR('abc','b',0); END;",
            "ORA-01428: argument '0' is out of range\nORA-06512: at line 1",
            "ORA-01428: Argument 0 is out of range.\nORA-06512: at line 1\nHelp: https://docs.oracle.com/error-help/db/ora-01428/",
            "text",
        ),
        (
            "DECLARE D DATE; BEGIN D := TO_DATE('2024-13-01', 'YYYY-MM-DD'); END;",
            "ORA-01843: not a valid month\nORA-06512: at line 1",
            "ORA-01843: An invalid month was specified.\nORA-06512: at line 1\nHelp: https://docs.oracle.com/error-help/db/ora-01843/",
            "",
        ),
        (
            "DECLARE D DATE; BEGIN D := TO_DATE('31-JAN-24 10:20:30', 'DD-MON-RR'); END;",
            "ORA-01830: date format picture ends before converting entire input string\nORA-06512: at line 1",
            "ORA-01830: Date format picture ends before converting entire input string.\nORA-06512: at line 1\nHelp: https://docs.oracle.com/error-help/db/ora-01830/",
            "",
        ),
        (
            "DECLARE c CHAR(4) := 'MM'; BEGIN :1 := TRUNC(DATE '2020-05-21', c); END;",
            "ORA-01898: too many precision specifiers\nORA-06512: at line 1",
            "ORA-01898: too many precision specifiers in date format model\nORA-06512: at line 1\nHelp: https://docs.oracle.com/error-help/db/ora-01898/",
            "text",
        ),
        (
            "BEGIN EXECUTE IMMEDIATE 'UPDATE T SET A = :1'; END;",
            "ORA-01008: not all variables bound\nORA-06512: at line 1",
            "ORA-01008: value for bind variable placeholder 1 was not provided\nORA-06512: at line 1\nHelp: https://docs.oracle.com/error-help/db/ora-01008/",
            "",
        ),
        (
            "BEGIN EXECUTE IMMEDIATE 'UPDATE T' USING 1; END;",
            "ORA-01006: bind variable does not exist\nORA-06512: at line 1",
            "ORA-01006: Bind variable does not exist.\nORA-06512: at line 1\nHelp: https://docs.oracle.com/error-help/db/ora-01006/",
            "",
        ),
        (
            "DECLARE FUNCTION f RETURN NUMBER IS BEGIN NULL; END; BEGIN :1 := f; END;",
            "ORA-06503: PL/SQL: Function returned without value\nORA-06512: at line 1\nORA-06512: at line 1",
            "ORA-06503: PL/SQL: function returned without value\nORA-06512: at line 1\nORA-06512: at line 1\nHelp: https://docs.oracle.com/error-help/db/ora-06503/",
            "number",
        ),
    ];
    for &(block, old, new, kind) in cases {
        let mut binds = match kind {
            "text" => vec![Bind { value: None, kind: BindKind::Text }],
            "number" => vec![Bind { value: None, kind: BindKind::Number }],
            _ => Vec::new(),
        };
        for version in ["19", "21"] {
            assert_eq!(message(run_in(version, block, &mut binds)), old, "{version}: {block}");
        }
        for version in ["23", "26"] {
            assert_eq!(message(run_in(version, block, &mut binds)), new, "{version}: {block}");
        }
    }
    // ORA-04043 of DROP of a name which is not there.
    for version in ["19", "21"] {
        let e = drop_object("DROP PROCEDURE NOPE", &mut Session::default(), &options(version)).unwrap_err();
        assert!(matches!(e, Failed::Database { code: 4043, ref message } if message == "ORA-04043: object NOPE does not exist"), "{version}: {e:?}");
    }
    for version in ["23", "26"] {
        let e = drop_object("DROP PROCEDURE NOPE", &mut Session::default(), &options(version)).unwrap_err();
        assert!(
            matches!(e, Failed::Database { code: 4043, ref message } if message == "ORA-04043: Object NOPE does not exist.\nHelp: https://docs.oracle.com/error-help/db/ora-04043/"),
            "{version}: {e:?}"
        );
    }
}

/// The extended iterators of FOR and the OTHERS selector of a qualified expression are refused for
/// Oracle Database 19, where they do not exist; 21, 23 and 26 take them.
#[test]
fn iterators_and_others_of_21_not_in_19() {
    let extended = [
        "BEGIN FOR i IN 1..3 BY 2 LOOP NULL; END LOOP; END;",
        "BEGIN FOR i IN 1..3 WHEN MOD(i, 2) = 0 LOOP NULL; END LOOP; END;",
        "BEGIN FOR i IN 1..3 WHILE i < 2 LOOP NULL; END LOOP; END;",
        "BEGIN FOR i IN 1, REPEAT i * 2 WHILE i < 8 LOOP NULL; END LOOP; END;",
        "BEGIN FOR i NUMBER IN 1..3 LOOP NULL; END LOOP; END;",
        "BEGIN FOR i MUTABLE IN 1..3 LOOP NULL; END LOOP; END;",
        "DECLARE TYPE t IS TABLE OF NUMBER INDEX BY PLS_INTEGER; v t; BEGIN FOR x IN VALUES OF v LOOP NULL; END LOOP; END;",
        "DECLARE cv SYS_REFCURSOR; BEGIN FOR x IN cv LOOP NULL; END LOOP; END;",
    ];
    for block in extended {
        match run_in("19", block, &mut []) {
            Err(Failed::Refused(why)) => assert!(why.contains("Oracle Database 19"), "{block}: {why}"),
            other => panic!("{block} in 19: {other:?}"),
        }
    }
    // The FOR loops of Oracle Database 19 still run.
    run_in("19", "BEGIN FOR i IN 1..3 LOOP NULL; END LOOP; END;", &mut []).unwrap();
    run_in("19", "BEGIN FOR i IN REVERSE 1..3 LOOP NULL; END LOOP; END;", &mut []).unwrap();
    // 21, 23 and 26 take the extended iterators.
    for version in ["21", "23", "26"] {
        for block in [
            "BEGIN FOR i IN 1..5 BY 2 LOOP NULL; END LOOP; END;",
            "BEGIN FOR i IN 1..5 WHEN MOD(i, 2) = 0 LOOP NULL; END LOOP; END;",
            "BEGIN FOR i IN 1..5 WHILE i < 3 LOOP NULL; END LOOP; END;",
            "BEGIN FOR i NUMBER IN 1..3 LOOP NULL; END LOOP; END;",
        ] {
            run_in(version, block, &mut []).unwrap_or_else(|e| panic!("{version} {block}: {e:?}"));
        }
    }
    // OTHERS in a qualified expression: 21c, release 21.3.
    let others = "DECLARE TYPE r IS RECORD (a NUMBER, b NUMBER); x r; BEGIN x := r(a => 1, OTHERS => 2); END;";
    match run_in("19", others, &mut []) {
        Err(Failed::Refused(why)) => assert!(why.contains("OTHERS") && why.contains("Oracle Database 19"), "{why}"),
        other => panic!("{other:?}"),
    }
    for version in ["21", "23", "26"] {
        run_in(version, others, &mut []).unwrap_or_else(|e| panic!("{version}: {e:?}"));
    }
}
