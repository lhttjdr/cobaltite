//! Which overload a call chooses, for each pair of data types, as Oracle Database Free 23.26.4 does (tests/measured; the manual has that
//! overloads differ by the "data type family" of their parameters, PL/SQL Language Reference 19, ch. 8, "Overloaded Subprograms", the order of
//! the numeric types, "Formal Parameters that Differ Only in Numeric Data Type", and that more than one match is PLS-00307, "Subprogram
//! Overload Errors").

use cobaltite_plsql::{run, Bind, BindKind, Failed, NoSql, Options, Session};

const VARIABLES: &str = "N NUMBER; I PLS_INTEGER; F BINARY_FLOAT; G BINARY_DOUBLE; V VARCHAR2(30); C CHAR(3); U NVARCHAR2(9); R RAW(4); W ROWID; D DATE; \
                         S TIMESTAMP; Z TIMESTAMP WITH TIME ZONE; T TIMESTAMP WITH LOCAL TIME ZONE; J INTERVAL DAY TO SECOND; Y INTERVAL YEAR TO MONTH; \
                         L CLOB; Q NCLOB; B BLOB; O BOOLEAN; ";

/// What the call gives, as the files have it: the number of the overload, `00306` or `00307`, or `ORA` for an error when it runs.
fn chosen(overloads: &[String], call: &str) -> String {
    let declared: String = overloads.iter().enumerate().map(|(i, p)| format!("PROCEDURE P({p}) IS BEGIN :1 := {}; END; ", i + 1)).collect();
    let mut binds = vec![Bind { value: None, kind: BindKind::Number }];
    match run(&format!("DECLARE {VARIABLES}{declared}BEGIN P({call}); END;"), &mut binds, &mut NoSql, &mut Session::default(), &Options::default()) {
        Ok(_) => binds[0].value.clone().unwrap_or_default(),
        Err(Failed::Database { message, .. }) => match message.split_once("PLS-") {
            Some((_, rest)) => rest[..5].to_string(),
            None => "ORA".to_string(),
        },
        Err(other) => format!("{other:?}"),
    }
}

/// What a letter of the files with one letter for each call says.
fn letter(l: char) -> String {
    match l {
        'A' => "00307".to_string(),
        'x' => "00306".to_string(),
        'R' => "ORA".to_string(),
        n => n.to_string(),
    }
}

/// The calls of a line `k k … letters`: each overload k has two of `types`, and each call q two of `arguments`.
fn line_of_letters(line: &str, types: &[&str], arguments: &[&str], count: &mut usize, wrong: &mut Vec<String>) {
    let parts: Vec<&str> = line.split(' ').collect();
    let (letters, overloads) = parts.split_last().unwrap();
    let of = types.len();
    let overloads: Vec<String> = overloads.iter().map(|k| k.parse::<usize>().unwrap()).map(|k| format!("X {}, Y {}", types[k / of], types[k % of])).collect();
    assert_eq!(letters.len(), arguments.len() * arguments.len(), "{line}");
    for (q, l) in letters.chars().enumerate() {
        *count += 1;
        let call = format!("{}, {}", arguments[q / arguments.len()], arguments[q % arguments.len()]);
        let (here, measured) = (chosen(&overloads, &call), letter(l));
        if here != measured {
            wrong.push(format!("{overloads:?} P({call}): Oracle {measured}, here {here}"));
        }
    }
}

fn none_wrong(wrong: &[String], count: usize) {
    assert!(wrong.is_empty(), "{} of {count}:\n{}", wrong.len(), wrong[..wrong.len().min(100)].join("\n"));
}

/// One parameter of each of nineteen types, two overloads of each pair, and three and four of the numeric types and of nine types.
#[test]
fn one_parameter_of_each_type_as_measured() {
    let (mut wrong, mut count, mut not_yet_done) = (Vec::new(), 0, 0);
    for line in include_str!("measured/overloads-one.txt").lines().filter(|l| !l.starts_with('#')) {
        let (head, calls) = line.split_once(": ").unwrap();
        let (form, types) = head.split_once(' ').unwrap();
        let (overloads, second): (Vec<String>, String) = match form {
            "3" => {
                let (first, y) = types.split_once(",NUMBER/VARCHAR2 y=").unwrap();
                (vec![format!("X {first}, Y NUMBER"), format!("X {first}, Y VARCHAR2")], format!(", {y}"))
            }
            _ => (types.split('/').map(|t| format!("X {t}")).collect(), String::new()),
        };
        for (argument, measured) in calls.split(' ').map(|c| c.rsplit_once('=').unwrap()) {
            count += 1;
            let measured = if measured.starts_with("ORA") { "ORA" } else { measured };
            let here = chosen(&overloads, &format!("{argument}{second}"));
            // The text for an interval is refused, whatever Oracle does.
            if argument == "'1'" && here.contains("an interval from a text, whose format is not done yet") && measured == "ORA" {
                not_yet_done += 1;
            } else if here != measured {
                wrong.push(format!("{overloads:?} P({argument}{second}): Oracle {measured}, here {here}"));
            }
        }
    }
    none_wrong(&wrong, count);
    assert_eq!((count, not_yet_done), (316 * 25, 6));
}

#[test]
fn two_parameters_as_measured() {
    let (mut wrong, mut count) = (Vec::new(), 0);
    for line in include_str!("measured/overloads-two.txt").lines().filter(|l| !l.starts_with('#')) {
        line_of_letters(line, &["NUMBER", "PLS_INTEGER", "VARCHAR2", "RAW", "DATE", "TIMESTAMP"], &["N", "I", "V", "D", "S", "1", "'1'"], &mut count, &mut wrong);
    }
    assert_eq!(count, 630 * 49);
    none_wrong(&wrong, count);
}

/// LR 19, ch. 8, "Formal Parameters that Differ Only in Numeric Data Type": PLS_INTEGER, NUMBER, BINARY_FLOAT, BINARY_DOUBLE in this order.
#[test]
fn two_numeric_parameters_as_measured() {
    let (mut wrong, mut count) = (Vec::new(), 0);
    for line in include_str!("measured/overloads-numbers.txt").lines().filter(|l| !l.starts_with('#')) {
        line_of_letters(line, &["NUMBER", "PLS_INTEGER", "BINARY_FLOAT", "BINARY_DOUBLE"], &["N", "I", "F", "G", "V", "1", "1.5", "1f", "1d", "'1'"], &mut count, &mut wrong);
    }
    assert_eq!(count, 120 * 100);
    none_wrong(&wrong, count);
}

/// NULL fits each parameter as well: the other argument chooses, and where it leaves two it is PLS-00307.
#[test]
fn null_as_an_argument_as_measured() {
    let (mut wrong, mut count) = (Vec::new(), 0);
    let mut section: (&[&str], &[&str]) = (&[], &[]);
    for line in include_str!("measured/overloads-null.txt").lines().filter(|l| !l.starts_with('#')) {
        if let Some(name) = line.strip_prefix("= ") {
            section = match name {
                "numbers" => (&["NUMBER", "PLS_INTEGER", "BINARY_FLOAT", "BINARY_DOUBLE"], &["N", "I", "F", "G", "V", "1", "1.5", "1f", "1d", "'1'"]),
                _ => (&["NUMBER", "VARCHAR2", "DATE", "PLS_INTEGER"], &["N", "I", "V", "D", "S"]),
            };
            continue;
        }
        let parts: Vec<&str> = line.split(' ').collect();
        let overloads: Vec<String> = parts[..2].iter().map(|k| k.parse::<usize>().unwrap()).map(|k| format!("X {}, Y {}", section.0[k / 4], section.0[k % 4])).collect();
        let calls: Vec<String> = section.1.iter().map(|a| format!("NULL, {a}")).chain(section.1.iter().map(|a| format!("{a}, NULL"))).chain(["NULL, NULL".to_string()]).collect();
        assert_eq!(calls.len(), parts[2].len(), "{line}");
        for (call, l) in calls.iter().zip(parts[2].chars()) {
            count += 1;
            let (here, measured) = (chosen(&overloads, call), letter(l));
            if here != measured {
                wrong.push(format!("{overloads:?} P({call}): Oracle {measured}, here {here}"));
            }
        }
    }
    none_wrong(&wrong, count);
    assert_eq!(count, 120 * 21 + 120 * 11);
}

/// The numeric type of the functions of STANDARD (SQL Language Reference 19, ch. 7), of attributes, methods and operators, as it chooses
/// between the four numeric types.
#[test]
fn the_numeric_type_of_an_expression_as_measured() {
    let declared = "N NUMBER; I PLS_INTEGER; F BINARY_FLOAT; G BINARY_DOUBLE; V VARCHAR2(30) := '7'; D DATE; VZ INTEGER := 7; TYPE TT IS TABLE OF NUMBER INDEX BY PLS_INTEGER; TA TT; \
                    TYPE TV IS TABLE OF NUMBER INDEX BY VARCHAR2(9); TB TV; L CLOB := 'abc'; R RAW(4) := HEXTORAW('4142'); VT NATURAL := 1; VI5 NUMBER(5,2) := 1; VN NATURAL := 1; \
                    VP POSITIVE := 1; VS SIMPLE_INTEGER := 1; VB BINARY_INTEGER := 1; VQ SIGNTYPE := 1; ";
    let overloads: String = [("NUMBER", "N"), ("PLS_INTEGER", "I"), ("BINARY_FLOAT", "F"), ("BINARY_DOUBLE", "G")]
        .iter()
        .map(|(ty, l)| format!("FUNCTION K(X {ty}) RETURN VARCHAR2 IS BEGIN RETURN '{l}'; END; "))
        .collect();
    let (mut wrong, mut count, mut not_done) = (Vec::new(), 0, 0);
    for line in include_str!("measured/overloads-functions.txt").lines().filter(|l| !l.starts_with('#')) {
        count += 1;
        let (expression, measured) = line.rsplit_once(" | ").unwrap();
        let mut binds = vec![Bind { value: None, kind: BindKind::Text }];
        let here = match run(&format!("DECLARE {declared}{overloads}BEGIN :1 := K({expression}); END;"), &mut binds, &mut NoSql, &mut Session::default(), &Options::default()) {
            Ok(_) => binds[0].value.clone().unwrap_or_default(),
            Err(Failed::Database { message, .. }) => message.split_once("PLS-").map_or("ORA".to_string(), |(_, rest)| rest[..5].to_string()),
            Err(other) => format!("{other:?}"),
        };
        // Not done yet: arithmetic with a text, and these functions of a CLOB and of the value of a binary number. That of a variable without a value is NULL, and chooses.
        if here.contains("a LOB as text") && expression.contains("(L")
            || here.contains("arithmetic on operands which are not both numeric") && expression.contains('V')
            || here.contains("of a BINARY_FLOAT or a BINARY_DOUBLE") && (expression.contains("(1.5f") || expression.contains("(1.5d"))
        {
            not_done += 1;
        } else if here != measured {
            wrong.push(format!("{expression}: Oracle {measured}, here {here}"));
        }
    }
    none_wrong(&wrong, count);
    assert_eq!((count, not_done), (1458, 52));
}

/// PLS-00616 of a CASE of a number and a DATE has the first result as Oracle writes it (measured on Oracle Database Free 23.26.4), at its
/// place, a method at its name.
#[test]
fn a_case_of_a_number_and_a_date_names_its_first_result() {
    let declared = "N NUMBER; D DATE; TYPE TT IS TABLE OF NUMBER INDEX BY PLS_INTEGER; TA TT; FUNCTION FA(X NUMBER) RETURN NUMBER IS BEGIN RETURN X; END; ";
    let given_by = |first: &str, second: &str| {
        let head = format!("DECLARE {declared}BEGIN :1 := CASE WHEN 1 = 1 THEN ");
        let mut binds = vec![Bind { value: None, kind: BindKind::Text }];
        let given = run(&format!("{head}{first} ELSE {second} END; END;"), &mut binds, &mut NoSql, &mut Session::default(), &Options::default());
        (head.len() + 1, given)
    };
    for (first, shown) in [
        ("1", "1"),
        ("1.5", "1.5"),
        ("1e3", "1E3"),
        ("1f", "1f"),
        ("N", "N"),
        ("N + 1", "+(N, 1)"),
        ("-1", "-(1)"),
        ("-N", "-(N)"),
        ("(N)", "(N)"),
        ("(N + 1)", "(+(N, 1))"),
        ("LENGTH('a')", "LENGTH(a)"),
        ("SQLCODE", "SQLCODE()"),
        ("SQL%ROWCOUNT", "%ROWCOUNT"),
        ("TA.COUNT", "COUNT(TA)"),
        ("TA(1)", "TA(1)"),
        ("CASE WHEN TRUE THEN 1 END", "CASE expression"),
        ("CAST('1' AS NUMBER)", "NUMBER"),
        ("EXTRACT(YEAR FROM D)", " SYS$EXTRACT_FROM(D, YEAR)"),
        ("D - D", "-(D, D)"),
        ("NVL(N, 1)", "NVL(N, 1)"),
        ("COALESCE(N, 1)", "<expression>"),
        ("NULLIF(N, 1)", "<expression>"),
        ("FA(X => 1)", "FA(1)"),
        ("FA(1)", "FA(1)"),
        ("ROUND(1.5)", "ROUND(1.5)"),
        ("SQL%BULK_ROWCOUNT(1)", "%BULK_ROWCOUNT"),
        ("D", "D"),
        ("D + 1", "+(D, 1)"),
        ("DATE '2020-01-02'", "SYS_LITERALTODATE(2020-01-02)"),
        ("TO_DATE('1', 'DD')", "TO_DATE(1, DD)"),
        ("SYSDATE", "SYSDATE()"),
        ("TRUNC(D)", "TRUNC(D)"),
        ("CAST(D AS DATE)", "DATE"),
    ] {
        let of_date = first.starts_with('D') && first != "D - D" || first.starts_with("TO_DATE") || first == "SYSDATE" || first == "TRUNC(D)" || first.ends_with("AS DATE)");
        let (place, given) = given_by(first, if of_date { "N" } else { "D" });
        let Err(Failed::Database { message, .. }) = given else { panic!("{first}: {given:?}") };
        let place = place + if first == "TA.COUNT" { 3 } else { 0 };
        assert!(message.contains(&format!("line 1, column {place}:\nPLS-00616: type mismatch found at '{shown}' among result expressions in a CASE expression")), "{first}: {message}");
    }
}

#[test]
fn three_overloads_as_measured() {
    let (mut wrong, mut count) = (Vec::new(), 0);
    let mut numbers = true;
    for line in include_str!("measured/overloads-three.txt").lines().filter(|l| !l.starts_with('#')) {
        if let Some(section) = line.strip_prefix("= ") {
            numbers = section == "numbers";
        } else if numbers {
            line_of_letters(line, &["NUMBER", "PLS_INTEGER", "BINARY_FLOAT", "BINARY_DOUBLE"], &["N", "I", "F", "G"], &mut count, &mut wrong);
        } else {
            line_of_letters(line, &["NUMBER", "VARCHAR2", "DATE"], &["N", "I", "V", "D", "S"], &mut count, &mut wrong);
        }
    }
    assert_eq!(count, 560 * 16 + 84 * 25);
    none_wrong(&wrong, count);
}
