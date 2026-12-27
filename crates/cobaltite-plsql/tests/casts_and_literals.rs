//! CAST and the literals of dates, timestamps and intervals, as Oracle Database Free 23.26.4 takes them in PL/SQL (tests/measured/casts.txt,
//! literals.txt; LR 19, ch. 2, "CAST Function"; SQL Language Reference 19, ch. 7, CAST; ch. 2, "Datetime Literals", "Interval Literals").

use cobaltite_plsql::{run, Bind, BindKind, Failed, NoSql, Options, Session};

/// What a block gives in `:1`: `=value`, `!number of the error` with its text and the place for PLS-00382, or `refused`.
fn result(block: &str, origin: usize) -> String {
    let mut binds = vec![Bind { value: None, kind: BindKind::Text }];
    match run(block, &mut binds, &mut NoSql, &mut Session::default(), &Options::default()) {
        Ok(_) => format!("={}", binds[0].value.as_deref().unwrap_or_default().trim_end()),
        Err(Failed::Database { message, .. }) => match message.split_once("PLS-") {
            Some((place, rest)) => {
                let column: usize = place.split("column ").nth(1).and_then(|c| c.split(':').next()).unwrap().parse().unwrap();
                let place = if column + 5 == origin { "cast".to_string() } else { format!("{}", column as i64 - origin as i64) };
                format!("!{} {place}", &rest[..5])
            }
            None => {
                let first = message.lines().next().unwrap();
                format!("!{} {first}", &first[4..9])
            }
        },
        Err(Failed::Refused(what)) => format!("refused: {what}"),
    }
}

#[test]
fn casts_as_measured() {
    let (mut wrong, mut count, mut refused) = (Vec::new(), 0, 0);
    let mut declared: Vec<(&str, &str)> = Vec::new();
    for line in include_str!("measured/casts.txt").lines().filter(|l| !l.starts_with('#')) {
        if let Some(d) = line.strip_prefix("@ ") {
            let (name, text) = d.split_once(' ').unwrap();
            // The second part of the file declares other variables of the same names.
            if name == "VN" {
                declared.clear();
            }
            declared.push((name, text));
            continue;
        }
        count += 1;
        let parts: Vec<&str> = line.splitn(3, " | ").collect();
        let [ty, expression, measured] = parts[..] else { panic!("{line}") };
        let words: Vec<&str> = expression.split(|c: char| !c.is_ascii_alphanumeric()).collect();
        let declarations: String = declared.iter().filter(|(name, _)| words.contains(name)).map(|(_, text)| format!("{text} ")).collect();
        let fill = if expression == "E(1)" { "E(1) := 7; " } else { "" };
        let head = format!("DECLARE {declarations}BEGIN {fill}:1 := CAST(");
        let here = result(&format!("{head}{expression} AS {ty}); END;"), head.len() + 1);
        // FLOAT, REAL and LONG are no types of the interpreter.
        let not_done = matches!(ty, "FLOAT" | "REAL" | "LONG")
            || matches!(expression, "VF" | "VR") && (declarations.contains(" FLOAT") || declarations.contains(" REAL"));
        if not_done {
            refused += 1;
            if !here.starts_with("refused: ") {
                wrong.push(format!("CAST({expression} AS {ty}): to be refused, here {here}"));
            }
        } else if here != measured {
            wrong.push(format!("CAST({expression} AS {ty}): Oracle {measured}, here {here}"));
        }
    }
    assert!(wrong.is_empty(), "{} of {count}:\n{}", wrong.len(), wrong.join("\n"));
    assert_eq!((count, refused), (761, 112));
}

/// The numbers by themselves: the variables, fields, elements and values of functions of each numeric type, the functions of STANDARD, and
/// the texts with more than 38 digits, to each numeric type.
#[test]
fn casts_of_numbers_as_measured() {
    let (mut wrong, mut count, mut refused) = (Vec::new(), 0, 0);
    let (mut declarations, mut statements) = ("", "");
    for line in include_str!("measured/casts-numbers.txt").lines().filter(|l| !l.starts_with('#')) {
        if let Some(d) = line.strip_prefix('@') {
            declarations = d.trim();
            continue;
        }
        if let Some(s) = line.strip_prefix('&') {
            statements = s.trim();
            continue;
        }
        count += 1;
        let parts: Vec<&str> = line.splitn(3, " | ").collect();
        let [ty, expression, measured] = parts[..] else { panic!("{line}") };
        let head = format!("DECLARE {declarations} BEGIN {statements} :1 := CAST(");
        let here = result(&format!("{head}{expression} AS {ty}); END;"), head.len() + 1);
        // Not done yet: the functions of STANDARD of a CLOB and of the value of a binary number, and an infinite NUMBER.
        let not_done = here.starts_with("refused: ")
            && !measured.starts_with("!00382")
            && (expression.contains("(L") && here.contains("a LOB as text") || expression == "SIGN(F)" && here.contains("SIGN of a BINARY_FLOAT or a BINARY_DOUBLE") || expression == "'-1e126'" && here.contains("beyond the range of NUMBER"));
        if not_done {
            refused += 1;
        } else if here != measured {
            wrong.push(format!("CAST({expression} AS {ty}): Oracle {measured}, here {here}"));
        }
    }
    assert!(wrong.is_empty(), "{} of {count}:\n{}", wrong.len(), wrong.join("\n"));
    assert_eq!((count, refused), (2484, 81));
}

/// Where the value of a CAST goes: Oracle gives that of a text to INTEGER and the like with its digits after the point in some places. There the
/// block is refused, and nowhere is another value given.
#[test]
fn the_value_of_a_cast_by_where_it_goes_as_measured() {
    let (mut wrong, mut count, mut refused, mut rounded) = (Vec::new(), 0, 0, 0);
    let (mut kind, mut block) = (BindKind::Text, "");
    for line in include_str!("measured/casts-targets.txt").lines().filter(|l| !l.starts_with('#')) {
        if let Some(head) = line.strip_prefix("& ") {
            let (of, text) = head.split_once(" | ").unwrap();
            (kind, block) = (if of == "number" { BindKind::Number } else { BindKind::Text }, text);
            continue;
        }
        count += 1;
        let parts: Vec<&str> = line.splitn(3, " | ").collect();
        let [ty, expression, measured] = parts[..] else { panic!("{line}") };
        let mut binds = vec![Bind { value: None, kind }];
        let text = block.replace('@', &format!("CAST({expression} AS {ty})"));
        let here = match run(&text, &mut binds, &mut NoSql, &mut Session::default(), &Options::default()) {
            // A host variable of a number has the 0 before the point, which TO_CHAR leaves out.
            Ok(_) => {
                let value = binds[0].value.as_deref().unwrap_or_default().trim_end();
                format!("={}", value.strip_prefix('0').filter(|v| v.starts_with('.')).unwrap_or(value))
            }
            Err(Failed::Database { message, .. }) => format!("!{}", message.split_once("PLS-").map_or(&message[4..9], |(_, rest)| &rest[..5])),
            Err(Failed::Refused(what)) => what,
        };
        if here.contains("Oracle does not round it there") {
            refused += 1;
            rounded += usize::from(measured == "=13" || measured == "!06502");
        } else if here != measured {
            wrong.push(format!("{text}: Oracle {measured}, here {here}"));
        }
    }
    let shown: Vec<&String> = wrong.iter().take(60).collect();
    assert!(wrong.is_empty(), "{} of {count}:\n{}", wrong.len(), shown.iter().map(|s| s.as_str()).collect::<Vec<_>>().join("\n"));
    // The last: rounded at Oracle, where an operator was measured in both ways.
    assert_eq!((count, refused, rounded), (2897, 438, 54));
}

/// A host variable of a number is a NUMBER for CAST and for overloads, whatever its picture, and one of a text a text (measured).
#[test]
fn casts_of_bind_variables_as_measured() {
    for (kind, ty, expected) in [
        (BindKind::Number, "INTEGER", "PLS-00382"),
        (BindKind::Number, "DECIMAL", "PLS-00382"),
        (BindKind::Number, "NUMBER", "1"),
        (BindKind::Number, "PLS_INTEGER", "1"),
        (BindKind::Number, "NATURAL", "1"),
        (BindKind::Text, "INTEGER", "1"),
        (BindKind::Text, "SMALLINT", "1"),
        (BindKind::Text, "NUMBER", "1"),
        (BindKind::Text, "VARCHAR2", "PLS-00382"),
    ] {
        let mut binds = vec![Bind { value: None, kind: BindKind::Text }, Bind { value: Some("1".into()), kind }];
        let given = run(&format!("BEGIN :1 := CAST(:2 AS {ty}); END;"), &mut binds, &mut NoSql, &mut Session::default(), &Options::default());
        match given {
            Ok(_) => assert_eq!(binds[0].value.as_deref(), Some(expected), "{kind:?} {ty}"),
            Err(Failed::Database { message, .. }) => assert!(message.contains(expected), "{kind:?} {ty}: {message}"),
            Err(other) => panic!("{kind:?} {ty}: {other:?}"),
        }
    }
}

#[test]
fn literals_as_measured() {
    let (mut wrong, mut count) = (Vec::new(), 0);
    for line in include_str!("measured/literals.txt").lines().filter(|l| !l.starts_with('#')) {
        count += 1;
        let (literal, measured) = line.rsplit_once(" | ").unwrap();
        let literal = literal.replace("\\t", "\t").replace("\\n", "\n");
        let expression = if literal.starts_with("DATE") { format!("TO_CHAR({literal}, 'YYYY-MM-DD')") } else { literal.clone() };
        let here = result(&format!("BEGIN :1 := {expression}; END;"), 0);
        let here = if here.starts_with("!00166") { "!00166".to_string() } else { here };
        if here != measured {
            wrong.push(format!("{literal:?}: Oracle {measured}, here {here}"));
        }
    }
    assert!(wrong.is_empty(), "{} of {count}:\n{}", wrong.len(), wrong.join("\n"));
    assert_eq!(count, 59);
}

/// What was not measured is refused, not PLS-00382 and no value.
#[test]
fn casts_which_were_not_measured_are_refused() {
    for (declarations, cast) in [
        ("V SIMPLE_INTEGER := 7;", "CAST(ROUND(V) AS PLS_INTEGER)"),
        ("V SIMPLE_INTEGER := 7;", "CAST(NVL(V, 1) AS BINARY_INTEGER)"),
        ("", "CAST('7' AS NATURALN)"),
        ("", "CAST('7' AS POSITIVEN)"),
        ("", "CAST('7' AS SIMPLE_FLOAT)"),
        ("", "CAST('7' AS NCLOB)"),
        ("V CLOB := '7';", "CAST(V AS DATE)"),
        ("V TIMESTAMP := TIMESTAMP '2020-01-02 03:04:05';", "CAST(V AS PLS_INTEGER)"),
        ("", "CAST(1.5d AS VARCHAR2)"),
        ("", "CAST(1.5f AS BOOLEAN)"),
    ] {
        let here = result(&format!("DECLARE {declarations} W VARCHAR2(9); BEGIN W := {cast}; :1 := W; END;"), 0);
        assert!(here.starts_with("refused: ") && here.contains("CAST"), "{cast}: {here}");
    }
    let here = result("BEGIN :1 := DATE '+ 2020-01-02'; END;", 0);
    assert!(here.contains("a blank after the sign of a year in a literal"), "{here}");
}
