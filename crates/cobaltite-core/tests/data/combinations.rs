// Statements with a password in every place a text has for one, and in every notation: read by the tests of cobaltite-core (password) and
// cobaltite-java (descriptions) with `include!`. Secret9 is the password.

/// Where a statement stands, with `{}` for it. `doubled`: how often each quote of the statement is written twice.
const PLACES: [(&str, &str, u32); 25] = [
    ("first", "{}", 0),
    ("behind EXEC SQL", "EXEC SQL AT D1 {} END-EXEC", 0),
    ("behind a query and ;", "SELECT A FROM T WHERE B = 'c'; {}", 0),
    ("behind a query", "SELECT A FROM T WHERE B = 'c' {}", 0),
    ("behind INSERT and ;", "INSERT INTO T VALUES ('a'); {}", 0),
    ("behind INSERT", "INSERT INTO T VALUES ('a') {}", 0),
    ("behind UPDATE", "UPDATE T SET A = 'b' {}", 0),
    ("behind DELETE and ;", "DELETE FROM T WHERE A = 'b'; {}", 0),
    ("behind VALUES and ;", "VALUES ('a'); {}", 0),
    ("behind a common table expression", "WITH C AS (SELECT 1 AS A) SELECT A FROM C; {}", 0),
    ("behind IF with a query", "IF EXISTS (SELECT 1 FROM T WHERE A = 'b') {}", 0),
    ("in a block", "BEGIN SELECT A INTO B FROM T; {}; END;", 0),
    ("before a query", "{}; SELECT A FROM T WHERE B = 'c'", 0),
    ("in EXEC", "EXEC ('{}')", 1),
    ("in EXEC behind a query", "SELECT 1; EXEC ('{}')", 1),
    ("in EXEC of INSERT", "INSERT INTO T EXEC ('{}')", 1),
    ("in EXEC in EXEC", "EXEC ('EXEC (''{}'')')", 2),
    ("in EXEC, joined", "EXEC ('SET NOCOUNT ON; ' + '{}' + ' ')", 1),
    ("in sp_executesql", "EXEC sp_executesql N'{}'", 1),
    ("in sp_executesql of INSERT", "INSERT INTO T EXECUTE sp_executesql N'{}'", 1),
    ("in EXECUTE IMMEDIATE", "EXECUTE IMMEDIATE '{}'", 1),
    ("in EXECUTE IMMEDIATE of a block", "BEGIN INSERT INTO T VALUES ('a'); EXECUTE IMMEDIATE '{}'; END;", 1),
    ("in PREPARE", "PREPARE S1 FROM '{}'", 1),
    ("in OPENQUERY", "SELECT A FROM OPENQUERY(S, '{}')", 1),
    ("in OPENROWSET", "SELECT A FROM OPENROWSET('P', 'S'; 'U'; 'Secret9', '{}')", 1),
];

/// How a literal with the password is written.
const NOTATIONS: [(&str, &str); 14] = [
    ("'...'", "'Secret9'"),
    ("N'...'", "N'Secret9'"),
    ("U&'...'", "U&'Secret9'"),
    ("u&'...'", "u&'Secret9'"),
    ("two literals with +", "'Secret9' + 'Secret9'"),
    ("two literals with ||", "'Secret9'||N'Secret9'"),
    ("in a function", "RTRIM('Secret9')"),
    ("in a function which adds quotes", "QUOTENAME('Secret9', '''')"),
    ("in parentheses", "('Secret9')"),
    ("behind a comment", "/* PASSWORD = 1 */ 'Secret9'"),
    ("behind a comment in a comment", "/* a /* b */ c */ 'Secret9'"),
    ("behind a line comment", "-- it's\n 'Secret9'"),
    ("over two lines", "'Secret9\nSecret9'"),
    ("with quotes and marks in it", "'Secret9''Secret9; Secret9'"),
];

/// Each form of `forms` at each place in each notation it can have, with the names of both.
fn combinations(forms: &str, is_oracle: bool) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for form in forms.lines().filter(|l| !l.starts_with('#') && !l.is_empty()) {
        for (place, around, doubled) in PLACES {
            for (notation, literal) in NOTATIONS {
                // Oracle takes one literal there, and has no comment in a comment; an argument of EXEC is in no parentheses.
                let is_other = notation.contains("two literals") || notation.contains("function") || notation.contains("&") || notation.contains("comment in") || notation == "in parentheses";
                if is_oracle && is_other || form.starts_with("EXEC ") && notation == "in parentheses" {
                    continue;
                }
                // A connection string, a word without quotes, and a statement in a text have the password in their own way.
                let text = match (form.contains("'Secret9'") && !form.contains("''"), notation) {
                    (true, _) => form.replace("N'Secret9'", "'Secret9'").replace("'Secret9'", literal),
                    (false, "'...'") => form.to_string(),
                    _ => continue,
                };
                let text = text.replace('\'', &"'".repeat(1 << doubled));
                out.push((format!("{form}\t{place}\t{notation}"), around.replace("{}", &text)));
            }
        }
    }
    out
}
