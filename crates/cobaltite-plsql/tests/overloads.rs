//! Which overload a call chooses, for each pair of data types, as Oracle Database Free 23.26.4 does (tests/measured; the manual has only that
//! overloads differ by the "data type family" of their parameters, PL/SQL Language Reference 19, "Overloaded Subprograms", and that more
//! than one match is PLS-00307, "Subprogram Overload Errors").

use cobaltite_plsql::{run, Bind, BindKind, Failed, NoSql, Options, Session};

const VARIABLES: &str = "N NUMBER; I PLS_INTEGER; V VARCHAR2(30); C CHAR(3); R RAW(4); W ROWID; D DATE; S TIMESTAMP; Z TIMESTAMP WITH TIME ZONE; \
                         J INTERVAL DAY TO SECOND; L CLOB; B BLOB; O BOOLEAN; ";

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

/// Whether the call is refused, or fails, for a conversion which is not done yet, whatever Oracle does.
fn not_yet(overloads: &[String], argument: &str, measured: &str, here: &str) -> bool {
    match argument {
        "L" | "B" | "R" => here.contains("whose conversion is not done yet") && measured.len() == 1,
        "'1'" => here.contains("an interval from a text, whose format is not done yet") && measured == "ORA",
        // The length of a parameter of CHAR.
        "1.5" => overloads.iter().any(|o| o == "X CHAR") && here == "ORA" && measured == "1",
        _ => false,
    }
}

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
            if not_yet(&overloads, argument, measured, &here) {
                not_yet_done += 1;
            } else if here != measured {
                wrong.push(format!("{overloads:?} P({argument}{second}): Oracle {measured}, here {here}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{} of {count}:\n{}", wrong.len(), wrong.join("\n"));
    assert_eq!((count, not_yet_done), (117 * 17, 57));
}

#[test]
fn two_parameters_as_measured() {
    const TYPES: [&str; 6] = ["NUMBER", "PLS_INTEGER", "VARCHAR2", "RAW", "DATE", "TIMESTAMP"];
    const ARGUMENTS: [&str; 7] = ["N", "I", "V", "D", "S", "1", "'1'"];
    let (mut wrong, mut count) = (Vec::new(), 0);
    for line in include_str!("measured/overloads-two.txt").lines().filter(|l| !l.starts_with('#')) {
        let parts: Vec<&str> = line.split(' ').collect();
        let overloads: Vec<String> = parts[..2].iter().map(|k| k.parse::<usize>().unwrap()).map(|k| format!("X {}, Y {}", TYPES[k / 6], TYPES[k % 6])).collect();
        for (q, letter) in parts[2].chars().enumerate() {
            count += 1;
            let measured = match letter {
                'A' => "00307".to_string(),
                'x' => "00306".to_string(),
                'R' => "ORA".to_string(),
                n => n.to_string(),
            };
            let call = format!("{}, {}", ARGUMENTS[q / 7], ARGUMENTS[q % 7]);
            let here = chosen(&overloads, &call);
            if here != measured {
                wrong.push(format!("{overloads:?} P({call}): Oracle {measured}, here {here}"));
            }
        }
    }
    assert_eq!(count, 630 * 49);
    assert!(wrong.is_empty(), "{} of {count}:\n{}", wrong.len(), wrong[..wrong.len().min(100)].join("\n"));
}
