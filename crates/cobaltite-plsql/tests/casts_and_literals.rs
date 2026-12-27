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

/// What the refusal of a CAST says where Oracle keeps its digits in some cases only.
const NOT_ALWAYS: &str = "Oracle does not always round it there";

/// Why a CAST in the second argument of NVL is refused though the first is not NULL.
const UNNEEDED: &str = "with some settings Oracle converts it although it is not needed";

/// What a block gives in `:1`: `=value`; `!number` of the error, for one of the compilation with how many characters after `origin` it is; or `refused`.
fn given(block: &str, kind: BindKind, origin: usize) -> String {
    let mut binds = vec![Bind { value: None, kind }];
    match run(block, &mut binds, &mut NoSql, &mut Session::default(), &Options::default()) {
        // A host variable of a number has the 0 before the point, which TO_CHAR leaves out.
        Ok(_) => {
            let value = binds[0].value.as_deref().unwrap_or_default().trim_end();
            match (kind, value.strip_prefix("0."), value.strip_prefix("-0.")) {
                (BindKind::Number, Some(rest), _) => format!("=.{rest}"),
                (BindKind::Number, _, Some(rest)) => format!("=-.{rest}"),
                _ => format!("={value}"),
            }
        }
        Err(Failed::Database { message, .. }) => match message.split_once("PLS-") {
            Some((place, rest)) => {
                let column: i64 = place.split("column ").nth(1).and_then(|c| c.split(':').next()).unwrap().parse().unwrap();
                format!("!{} {}", &rest[..5], column - 1 - origin as i64)
            }
            None => format!("!{}", &message[4..9]),
        },
        Err(Failed::Refused(what)) => format!("refused: {what}"),
    }
}

/// A CAST of a text to INTEGER beside operators and in NVL, NVL2 and TO_NUMBER, and where its value goes, at the PLSQL_OPTIMIZE_LEVEL 2, which is the default. At 0 and 1
/// Oracle rounds in each of them (the last column). Beside a literal the interpreter gives what Oracle gives; beside a variable, in those functions, in a parameter or a
/// variable of an outer subprogram, and for OTHERS it is refused. So is the second argument of NVL where the first is not NULL, in the value of a function and in a parameter,
/// if it is too long: Oracle gives an error at level 2 and the first argument at 3.
#[test]
fn casts_beside_operators_as_measured() {
    let (mut wrong, mut count, mut refused, mut unneeded) = (Vec::new(), 0, 0, 0);
    let (mut place, mut kind, mut block) = ("", BindKind::Text, "");
    for line in include_str!("measured/casts-operators.txt").lines().filter(|l| !l.starts_with('#')) {
        if let Some(head) = line.strip_prefix("& ") {
            let parts: Vec<&str> = head.splitn(3, " | ").collect();
            (place, kind, block) = (parts[0], if parts[1] == "number" { BindKind::Number } else { BindKind::Text }, parts[2]);
            continue;
        }
        count += 1;
        let parts: Vec<&str> = line.split(" | ").collect();
        let [form, expression, measured, _] = parts[..] else { panic!("{line}") };
        let text = block.replace('@', form).replace('@', &format!("CAST({expression} AS INTEGER)"));
        let here = given(&text, kind, 0);
        let not_known = ["N0", "N1", "NH", "NVL", "TO_NUMBER(@)"].iter().any(|w| form.contains(w));
        let keeps = ["@", "@ + 0", "@ - 0", "@ * 1", "@ / 1", "(@ + 0) + 0"].contains(&form);
        let outside = ["parameter", "outer variable", "field of an outer", "others"].iter().any(|w| place.starts_with(w));
        // NVL whose first argument is not NULL does not look at the second.
        let must_refuse = (not_known && form != "NVL(N0, @)") || keeps && outside;
        if here.contains(NOT_ALWAYS) {
            refused += 1;
        }
        let levels_differ = measured.contains(" / ");
        if levels_differ {
            unneeded += 1;
            if !here.contains(UNNEEDED) {
                wrong.push(format!("{place}, {form} of {expression}: Oracle {measured}, here {here}"));
            }
            continue;
        }
        if here.contains(NOT_ALWAYS) != must_refuse || !must_refuse && here != measured {
            wrong.push(format!("{place}, {form} of {expression}: Oracle {measured}, here {here}"));
        }
    }
    let shown: Vec<&String> = wrong.iter().take(60).collect();
    assert!(wrong.is_empty(), "{} of {count}:\n{}", wrong.len(), shown.iter().map(|s| s.as_str()).collect::<Vec<_>>().join("\n"));
    assert_eq!((count, refused, unneeded), (1151, 603, 2));
}

/// The second argument of an NVL whose first is not NULL, in the value of a function: the first argument where the CAST gives a number, also one of a function of Oracle;
/// refused where the text is too long or no number, and where it is of a function of the program, which must not run for it.
#[test]
fn casts_which_nvl_does_not_need() {
    let block = |x: &str| format!("DECLARE T VARCHAR2(9) := '12'; FUNCTION G RETURN VARCHAR2 IS BEGIN RETURN '12'; END; FUNCTION F RETURN NUMBER IS BEGIN RETURN NVL(5, {x}); END; BEGIN :1 := F; END;");
    for (x, wanted) in [
        ("CAST(T AS INTEGER)", None),
        ("CAST('12.5' AS INTEGER)", None),
        ("CAST(NULL AS INTEGER)", None),
        ("CAST(SUBSTR(T, 1, 1) AS INTEGER)", None),
        ("CAST('1e40' AS NUMBER)", None),
        ("CAST('1e40' AS INTEGER)", Some(UNNEEDED)),
        ("CAST('x' AS INTEGER)", Some(UNNEEDED)),
        ("CAST(G AS INTEGER)", Some(UNNEEDED)),
        ("CAST('1e40' AS INTEGER) + 0", Some(UNNEEDED)),
        ("CAST('1e40' AS INTEGER) + 1", Some(UNNEEDED)),
        ("T + CAST('1e40' AS INTEGER)", Some(UNNEEDED)),
    ] {
        let here = given(&block(x), BindKind::Number, 0);
        match wanted {
            None => assert_eq!(here, "=5", "{x}"),
            Some(why) => assert!(here.contains(why), "{x}: {here}"),
        }
    }
    // Into a host variable the NVL gives its first argument, also beside an operator and in another NVL (Oracle Database Free 23.26.4 at the PLSQL_OPTIMIZE_LEVEL 1 to 3;
    // at 0 it is ORA-06502). In NVL2 and TO_NUMBER it was not measured.
    for (x, wanted) in [
        ("NVL(0, CAST('1e40' AS INTEGER))", Some("=0")),
        ("NVL(0, CAST('1e40' AS INTEGER)) + 0", Some("=0")),
        ("NVL(0, CAST('12' AS INTEGER)) + 1", Some("=1")),
        ("NVL(NVL(0, CAST('12' AS INTEGER)), 1)", Some("=0")),
        ("NVL(0, CAST('1e40' AS INTEGER)) + 1", Some("=1")),
        ("NVL(NVL(0, CAST('1e40' AS INTEGER)), 1)", Some("=0")),
        ("NVL2(NVL(0, CAST('1e40' AS INTEGER)), 1, 2)", None),
        ("TO_NUMBER(NVL(0, CAST('1e40' AS INTEGER)))", None),
    ] {
        let here = given(&format!("BEGIN :1 := {x}; END;"), BindKind::Number, 0);
        match wanted {
            Some(value) => assert_eq!(here, value, "{x}"),
            None => assert!(here.contains(UNNEEDED), "{x}: {here}"),
        }
    }
    // The guide quotes the message.
    for guide in [
        include_str!("../../../docs/using/input/interpreters.md"),
        include_str!("../../../docs/zh/using/input/interpreters.md"),
        include_str!("../../../docs/ja/using/input/interpreters.md"),
    ] {
        let here = given(&block("CAST('1e40' AS INTEGER)"), BindKind::Number, 0);
        let quoted = guide.split('`').find(|q| q.contains(UNNEEDED)).expect("the message in the guide");
        assert!(quoted.split(" … ").all(|part| here.contains(part)), "{quoted}\n{here}");
    }
}

/// A CAST to BOOLEAN whose value goes straight into a text is TRUE or FALSE there, and into a number 1 or 0, as a BOOLEAN variable does not. Refused: as an argument of UPPER
/// or NVL, beside + and = with a text, and of NULL in a constructor.
#[test]
fn casts_to_boolean_as_measured() {
    let (mut wrong, mut count) = (Vec::new(), 0);
    let (mut place, mut kind, mut block) = ("", BindKind::Text, "");
    for line in include_str!("measured/casts-boolean.txt").lines().filter(|l| !l.starts_with('#')) {
        if let Some(head) = line.strip_prefix("& ") {
            let parts: Vec<&str> = head.splitn(3, " | ").collect();
            (place, kind, block) = (parts[0], if parts[1] == "number" { BindKind::Number } else { BindKind::Text }, parts[2]);
            continue;
        }
        count += 1;
        let (expression, measured) = line.split_once(" | ").unwrap();
        let here = given(&block.replace('@', &format!("CAST({expression} AS BOOLEAN)")), kind, block.find('@').unwrap());
        let may_refuse = ["UPPER", "NVL", "plus", "compared with a text"].contains(&place) || place == "constructor" && expression == "NULL";
        if here != measured && !(may_refuse && here.starts_with("refused: not supported yet in PL/SQL: ")) {
            wrong.push(format!("{place}, {expression}: Oracle {measured}, here {here}"));
        }
    }
    assert!(wrong.is_empty(), "{} of {count}:\n{}", wrong.len(), wrong.join("\n"));
    assert_eq!(count, 293);
}

/// A CAST of a text to VARCHAR2 or NVARCHAR2 goes for what gives a VARCHAR2, as a function or ||, and one to CHAR for what gives a CHAR; for a variable or a literal
/// none of them does.
#[test]
fn casts_of_texts_as_measured() {
    let (mut wrong, mut count) = (Vec::new(), 0);
    let mut block = "";
    for line in include_str!("measured/casts-texts.txt").lines().filter(|l| !l.starts_with('#')) {
        if let Some(head) = line.strip_prefix("& ") {
            block = head;
            continue;
        }
        count += 1;
        let parts: Vec<&str> = line.rsplitn(3, " | ").collect();
        let [measured, ty, expression] = parts[..] else { panic!("{line}") };
        let here = given(&block.replacen('@', &format!("CAST({expression} AS {ty})"), 1), BindKind::Text, block.find('@').unwrap() + 5);
        // Those of the session, which there is none of here; and the other types of what was not measured before.
        let may_refuse = ["USER", "SYS_CONTEXT", "DBTIMEZONE", "SESSIONTIMEZONE", "TZ_OFFSET('Asia"].iter().any(|w| expression.starts_with(w))
            || ["COALESCE", "NVL", "NULLIF", "GREATEST", "CASE", "HEXTORAW", "CAST('1' AS CLOB)"].iter().any(|w| expression.starts_with(w)) && !["VARCHAR2", "NVARCHAR2"].contains(&ty)
            || expression == "CAST('1' AS CLOB)";
        if here != measured && !(may_refuse && here.starts_with("refused: ")) {
            wrong.push(format!("CAST({expression} AS {ty}): Oracle {measured}, here {here}"));
        }
    }
    assert!(wrong.is_empty(), "{} of {count}:\n{}", wrong.len(), wrong.join("\n"));
    assert_eq!(count, 261);
}

/// The conversion of a text with a format (SQL Language Reference 23, ch. 2, "String-to-Date Conversion Rules": other punctuation, or none where all digits are there,
/// and the name of a month for MM): what is out of its range is an error at once, before what comes after it. Without FX "Oracle ignores extra blanks" (ch. 2, "Format Model
/// Modifiers", FX), and fewer characters than the format has are measured. Refused: a month which is that of the current date.
#[test]
fn dates_of_texts_as_measured() {
    let (mut wrong, mut count, mut refused) = (Vec::new(), 0, Vec::new());
    for line in include_str!("measured/dates-of-texts.txt").lines().filter(|l| !l.starts_with('#')) {
        count += 1;
        let [text, format, measured] = line.splitn(3, " | ").collect::<Vec<_>>()[..] else { panic!("{line}") };
        let here = given(&format!("BEGIN :1 := TO_CHAR(TO_DATE('{text}', '{format}'), 'YYYY-MM-DD HH24:MI:SS'); END;"), BindKind::Text, 0);
        if here.starts_with("refused: ") {
            refused.push(format!("{text} | {format}"));
        } else if here != measured {
            wrong.push(format!("{text} | {format}: Oracle {measured}, here {here}"));
        }
    }
    assert!(wrong.is_empty(), "{} of {count}:\n{}", wrong.len(), wrong.join("\n"));
    assert_eq!((count, refused.join(", ").as_str()), (300, "+1 | FXDD, 2024 -1 | YYYY HH24, -0 | RR"));
}

/// What TO_DATE does not do, by the table of the guide: each call ends the block with the message there, and the call beside it runs. The defaults are those of the SQL Language
/// Reference 19, ch. 2, "Datetime Format Elements", and ch. 7, TO_DATE: the current century, year and month.
#[test]
fn dates_of_texts_which_the_guide_has_as_refused() {
    let guides = [
        include_str!("../../../docs/using/input/interpreters.md"),
        include_str!("../../../docs/zh/using/input/interpreters.md"),
        include_str!("../../../docs/ja/using/input/interpreters.md"),
    ];
    let rows = [
        ("TO_DATE('31-01-24', 'DD-MM-YY')", "YY in TO_DATE, whose century is that of the current year", "TO_DATE('31-01-24', 'DD-MM-RR')", "2024-01-31 00:00"),
        ("TO_DATE('31-01', 'DD-MM')", "a date without a year in TO_DATE, whose year is that of the current date", "TO_DATE('31-01-2024', 'DD-MM-YYYY')", "2024-01-31 00:00"),
        ("TO_DATE('2024', 'YYYY')", "a date without a month in TO_DATE, whose month is that of the current date", "TO_DATE('2024-01', 'YYYY-MM')", "2024-01-01 00:00"),
    ];
    let result = |call: &str| given(&format!("BEGIN :1 := TO_CHAR({call}, 'YYYY-MM-DD HH24:MI'); END;"), BindKind::Text, 0);
    for (call, message, instead, value) in rows {
        assert!(result(call).starts_with(&format!("refused: not supported yet in PL/SQL: {message}")), "{call}: {}", result(call));
        assert_eq!(result(instead), format!("={value}"), "{instead}");
        for guide in guides {
            assert!(guide.contains(&format!("| `{call}` | `{message}` | `{instead}` |")), "{call}");
        }
    }
    // Each row of the guides is one of these.
    for guide in guides {
        assert_eq!(guide.lines().filter(|l| l.starts_with("| `TO_DATE(")).count(), rows.len());
    }
}

/// Oracle computes a CAST which is there twice, or in a loop, once: its first use has 12.5, and the others 13 (measured at the PLSQL_OPTIMIZE_LEVEL 2 and 3). So
/// it is refused where the unit has another one which can be of the same text, a loop around it or a GOTO; and goes on where nothing would be rounded.
#[test]
fn the_same_cast_twice_is_refused() {
    let refused = |block: &str| {
        let here = given(block, BindKind::Number, 0);
        assert!(here.starts_with("refused: ") && here.contains("Oracle computes it once"), "{block}: {here}");
    };
    for block in [
        "DECLARE N NUMBER; BEGIN N := CAST('12.5' AS INTEGER) + 1; :1 := CAST('12.5' AS INTEGER); END;",
        "DECLARE N NUMBER; BEGIN N := CAST('12.5' AS SMALLINT); :1 := CAST('12.5' AS INTEGER) + 0; END;",
        "BEGIN IF CAST('12.5' AS INTEGER) > 12.6 THEN :1 := CAST('12.5' AS INTEGER); END IF; END;",
        "DECLARE X VARCHAR2(9) := '12.5'; Y VARCHAR2(9) := X; N NUMBER; BEGIN N := CAST(X AS INTEGER) + 1; :1 := CAST(Y AS INTEGER); END;",
        "BEGIN FOR I IN 1..3 LOOP :1 := CAST('12.5' AS INTEGER); END LOOP; END;",
        "BEGIN <<A>> NULL; :1 := CAST('12.5' AS INTEGER); IF 1 = 2 THEN GOTO A; END IF; END;",
    ] {
        refused(block);
    }
    for (block, value) in [
        ("DECLARE N NUMBER; BEGIN N := CAST('7.5' AS INTEGER) + 1; :1 := CAST('12.5' AS INTEGER); END;", "=12.5"),
        ("DECLARE N NUMBER; BEGIN N := CAST('12.5' AS NUMBER); :1 := CAST('12.5' AS INTEGER); END;", "=12.5"),
        ("BEGIN FOR I IN 1..3 LOOP NULL; END LOOP; :1 := CAST('12.5' AS INTEGER); END;", "=12.5"),
        ("BEGIN FOR I IN 1..3 LOOP :1 := CAST('12' AS INTEGER); END LOOP; END;", "=12"),
        ("DECLARE N NUMBER; BEGIN N := CAST('12' AS INTEGER) + 1; :1 := CAST('12' AS INTEGER); END;", "=12"),
    ] {
        assert_eq!(given(block, BindKind::Number, 0), value, "{block}");
    }
}

/// What the compilation tells of a name which is not declared: PLS-00201 with the first two names, PLS-00302 for what a package does not have, PLS-00225 for a name after
/// that of a function or a procedure.
#[test]
fn unknown_names_as_measured() {
    let (mut wrong, mut count) = (Vec::new(), 0);
    let (mut place, mut block) = ("", "");
    for line in include_str!("measured/unknown-names.txt").lines().filter(|l| !l.starts_with('#')) {
        if let Some(head) = line.strip_prefix("& ") {
            (place, block) = head.split_once(" | ").unwrap();
            continue;
        }
        count += 1;
        let (name, measured) = line.split_once(" | ").unwrap();
        let text = block.replace('@', name);
        let mut binds = vec![Bind { value: None, kind: BindKind::Text }];
        let here = match run(&text, &mut binds, &mut NoSql, &mut Session::default(), &Options::default()) {
            Ok(_) => "a value".to_string(),
            Err(Failed::Database { message, .. }) => {
                let lines: Vec<&str> = message.lines().collect();
                let column: usize = lines[0].split("column ").nth(1).unwrap().trim_end_matches(':').parse().unwrap();
                let shown = lines[1].split('\'').nth(1).unwrap_or_default();
                // "Statement ignored" at the statement, or the end of the compilation in a declaration, and no second error.
                assert_eq!(lines.iter().filter(|l| l.starts_with("PLS-")).count(), 1, "{text}: {message}");
                format!("!{} {} {shown}", &lines[1][4..9], column - 1 - block.find('@').unwrap())
            }
            Err(Failed::Refused(what)) => format!("refused: {what}"),
        };
        // A call of what is in no package known here, as a value or a target, and a name after the value of a call.
        let may_refuse = name.contains(").") || name.contains("(1)") && name.starts_with("NOPE");
        if here.trim_end() != measured && !(may_refuse && here.starts_with("refused: ")) {
            wrong.push(format!("{place}, {name}: Oracle {measured}, here {here}"));
        }
    }
    assert!(wrong.is_empty(), "{} of {count}:\n{}", wrong.len(), wrong.join("\n"));
    assert_eq!(count, 212);
}

/// Of the errors of a block Oracle tells the first 20, "Statement ignored" counted as well (measured on Oracle Database Free 23.26.4 for 9 to 30 errors).
#[test]
fn the_first_twenty_errors_of_a_block_as_measured() {
    for errors in [9, 10, 11, 30] {
        let block = format!("BEGIN\n{}END;", (1..=errors).map(|i| format!("A{i} := 1;\n")).collect::<String>());
        let Err(Failed::Database { code, message }) = run(&block, &mut [], &mut NoSql, &mut Session::default(), &Options::default()) else { panic!("{block}") };
        let told = errors.min(10);
        let mut expected: String = (1..=told)
            .map(|i| format!("ORA-06550: line {0}, column 1:\nPLS-00201: identifier 'A{i}' must be declared\nORA-06550: line {0}, column 1:\nPL/SQL: Statement ignored\n", i + 1))
            .collect();
        expected.push_str("Help: https://docs.oracle.com/error-help/db/ora-06550/");
        assert_eq!((code, message.trim_end()), (6550, expected.as_str()), "{errors}");
    }
}

/// Where the value of a CAST goes: Oracle gives that of a text to INTEGER and the like with its digits after the point in some places, at the PLSQL_OPTIMIZE_LEVEL 2, the
/// default. It does so here for the CAST alone and beside a literal without effect, as `+ 0`, into a host variable, as the value of a function or in a constructor; beside
/// another literal it is rounded; in the others the block is refused, and nowhere is another value given.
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
        // A function with a CAST which the block does not call: Oracle gives the same without it, but here another CAST can be of the same text
        // (see `the_same_cast_twice_is_refused`).
        let unused = "FUNCTION FR(P VARCHAR2) RETURN NUMBER IS BEGIN RETURN CAST(P AS INTEGER); END; ";
        let block = if block.matches("FR(").count() == 1 { block.replace(unused, "") } else { block.to_string() };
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
        if here.contains(NOT_ALWAYS) {
            refused += 1;
            rounded += usize::from(measured == "=13" || measured == "!06502");
        } else if here != measured {
            wrong.push(format!("{text}: Oracle {measured}, here {here}"));
        }
    }
    let shown: Vec<&String> = wrong.iter().take(60).collect();
    assert!(wrong.is_empty(), "{} of {count}:\n{}", wrong.len(), shown.iter().map(|s| s.as_str()).collect::<Vec<_>>().join("\n"));
    // The last: rounded at Oracle, where a variable operand, NVL or a parameter was measured in both ways.
    assert_eq!((count, refused, rounded), (2897, 144, 22));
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
