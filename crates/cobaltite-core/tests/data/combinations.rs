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
const NOTATIONS: [(&str, &str); 17] = [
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
    ("behind the end of a line of EBCDIC", "\u{85}'Secret9'\u{85}"),
    ("behind other spaces", "\u{a0}\u{3000}\u{b}\u{c}'Secret9'"),
    ("with characters of 2 and 4 bytes in it", "'\u{2460}Secret9\u{20bb7}'"),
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

/// What can stand before a function in an expression.
const BEFORE_FUNCTIONS: [&str; 33] = [
    "",
    "SELECT ",
    "SELECT A, ",
    "SELECT @H = ",
    "SELECT @H += ",
    "UPDATE T SET A = ",
    "UPDATE T SET @H = ",
    "UPDATE T SET @H = A = ",
    "DELETE FROM T WHERE A = ",
    "SELECT A FROM T WHERE @N = ",
    "SELECT A FROM T WHERE 1 = ",
    "INSERT INTO T SELECT ",
    "INSERT INTO T VALUES (1, ",
    "SET @H = ",
    "SET :H = ",
    "DECLARE @H VARBINARY(9) = ",
    "IF 1 = ",
    "WHILE 1 = ",
    "CASE WHEN 1 = ",
    "PRINT ",
    "RETURN ",
    "EXEC P @A = ",
    "VALUES ",
    "MERGE INTO T USING S ON A = ",
    "CREATE TRIGGER R AFTER INSERT ON T BEGIN SET A = ",
    "CREATE TRIGGER R ON T FOR INSERT, UPDATE AS SELECT ",
    "SELECT CREATE, BACKUP, ",
    "DECLARE C CURSOR FOR SELECT ",
    "OPEN C FOR SELECT ",
    "BEGIN A := ",
    "SELECT A FROM T UNION SELECT ",
    "CREATE VIEW V AS SELECT ",
    "EXEC SQL AT D1 SELECT ",
];

/// A function or a query with a password.
const FUNCTIONS: [&str; 8] = [
    "PWDENCRYPT('Secret9')",
    "PWDCOMPARE('Secret9', H)",
    "ENCRYPT(A, 'Secret9')",
    "dbo.ENCRYPT_TDES(A, RTRIM('Secret9'))",
    "DECRYPT_CHAR (A, N'Secret9')",
    "CERTPRIVATEKEY(1, 'Secret9')",
    "(SELECT A FROM OPENROWSET('P', 'S'; 'U'; 'Secret9', D.S.T))",
    "(SELECT A FROM OPENDATASOURCE('P', 'UID=U;PWD=Secret9').D.S.T)",
];

/// What can stand before a statement, words of a query and of others among it.
const BEFORE_STATEMENTS: [&str; 25] = [
    "",
    "SELECT 1 ",
    "SELECT 1; ",
    "UPDATE T SET A = 1 ",
    "SELECT @H = 1 ",
    "IF 1 = 1 ",
    "ELSE ",
    "BEGIN ",
    "BEGIN TRY ",
    "WHILE 1 = 1 ",
    "INSERT INTO T ",
    "INSERT T (A) ",
    "CREATE PROCEDURE P AS ",
    "CREATE TRIGGER R ON T AFTER INSERT, UPDATE, DELETE AS ",
    "CREATE TRIGGER R ON T FOR UPDATE AS BEGIN ",
    "GOTO X; ",
    "X: ",
    "DECLARE @D INT ",
    "SET NOCOUNT ON ",
    "USE M ",
    "GO\n",
    "SELECT CALL FROM T ",
    "DELETE T ",
    "DECLARE C CURSOR FOR SELECT 1 ",
    "MERGE T USING S ON 1 = 1 WHEN MATCHED THEN DELETE; ",
];

/// A statement with a password, also with words of other statements as names.
const STATEMENTS: [&str; 20] = [
    "EXEC sp_addlogin 'L', 'Secret9'",
    "EXEC @R = M..sp_addlogin 'L', 'Secret9'",
    "EXECUTE sp_setapprole @rolename = 'R', @password = 'Secret9'",
    "EXEC MINE @PWD = 'Secret9'",
    "CREATE LOGIN L WITH PASSWORD = 'Secret9'",
    "CREATE LOGIN L WITH DEFAULT_DATABASE = UPDATE, PASSWORD = 'Secret9'",
    "CREATE CREDENTIAL SELECT WITH IDENTITY = 'U', SECRET = 'Secret9'",
    "ALTER LOGIN [INSERT] WITH PASSWORD = 'Secret9' OLD_PASSWORD = 'Secret9'",
    "SET ENCRYPTION PASSWORD = 'Secret9'",
    "SET ENCRYPTION PASSWORD 'Secret9'",
    "EXEC ('CREATE LOGIN L WITH PASSWORD = ''Secret9''')",
    "EXEC (N'EXEC sp_addlogin ''L'', ''Secret9''') AT S",
    "PKG.RUN('CREATE USER U IDENTIFIED BY Secret9')",
    "ALTER USER U IDENTIFIED BY Secret9",
    "OPEN SYMMETRIC KEY K DECRYPTION BY PASSWORD = 'Secret9'",
    "SET @PWD = 'Secret9'",
    "SET @PWD += 'Secret9'",
    "SET @PWD = CONCAT('Secret9', A)",
    "DECLARE @B SYSNAME; SET @B = 'Secret9'; SET @B += 'Secret9'; EXEC sp_addlogin 'L', @B",
    "DECLARE @B SYSNAME = 'Secret9' EXEC sp_addlogin 'L', @B",
];

/// The values of the parameters of a dynamic text, one of which is a password: by place, by name, of a text which is not known.
const DYNAMIC: [&str; 18] = [
    "EXEC sp_executesql N'EXEC sp_addlogin @a, @b', N'@a sysname, @b sysname', 'Secret9', 'Secret9'",
    "EXEC sp_executesql N'EXEC sp_addlogin ''L'', @b', N'@b sysname', @b = 'Secret9'",
    "EXEC sp_executesql @stmt = N'EXEC sp_addlogin ''L'', @b', @params = N'@b sysname', @b = 'Secret9'",
    "EXEC sp_executesql @params = N'@b sysname', @b = 'Secret9', @stmt = N'EXEC sp_addlogin ''L'', @b'",
    "EXEC sp_executesql @S, N'@b sysname', 'Secret9'",
    "EXEC sp_executesql @S, N'@b sysname', @b = 'Secret9'",
    "EXEC M.sys.sp_executesql N'SELECT PWDENCRYPT(@b)', N'@b sysname', 'Secret9'",
    "EXEC sp_executesql N'CREATE LOGIN L WITH PASSWORD = ' + QUOTENAME(@b, ''''), N'@b sysname', 'Secret9'",
    "EXEC sp_prepexec @H OUTPUT, N'@b sysname', N'EXEC sp_addlogin ''L'', @b', 'Secret9'",
    "EXEC sp_execute @H, 'Secret9'",
    "EXEC ('EXEC sp_addlogin ?, ?', 'Secret9', 'Secret9') AT S",
    "EXEC ('EXEC sp_addlogin @loginame = ?, @passwd = ?', 'Secret9', 'Secret9') AT S",
    "EXEC (@S, 'Secret9') AT S",
    "EXEC ('SELECT PWDENCRYPT(?)', 'Secret9') AT S",
    "EXEC ('CREATE LOGIN L WITH PASSWORD = ' + ?, 'Secret9') AT S",
    "EXECUTE IMMEDIATE 'BEGIN sp_addlogin(''L'', :B); END;' USING 'Secret9'",
    "EXECUTE IMMEDIATE S USING IN 'Secret9', 'Secret9'",
    "EXEC sp_executesql N'DECLARE @c sysname = @b EXEC sp_addlogin ''L'', @c', N'@b sysname', 'Secret9'",
];

/// Each function and statement behind each of what can stand before it, alone and in EXEC.
fn behind_everything() -> Vec<String> {
    let functions = BEFORE_FUNCTIONS.iter().flat_map(|b| FUNCTIONS.iter().map(move |f| format!("{b}{f}{}", if b.ends_with("(1, ") { ")" } else { "" })));
    let statements = BEFORE_STATEMENTS.iter().flat_map(|b| STATEMENTS.iter().chain(&DYNAMIC).map(move |s| format!("{b}{s}")));
    let statements: Vec<String> = statements.flat_map(|s| [format!("EXEC ('{}')", s.replace('\'', "''")), s]).collect();
    functions.chain(statements).collect()
}

/// Texts of `length` bytes with one part over and over: whatever is not read in one pass takes too long.
fn long_texts(length: usize) -> Vec<(&'static str, String)> {
    let of = |begin: &str, part: &str, end: &str| format!("{begin}{}{end}", part.repeat(length / part.len()));
    vec![
        ("list", of("SELECT A", ",A", " FROM T WHERE PASSWORD = 'x'")),
        ("IN", of("SELECT A FROM T WHERE A IN (1", ",1", ") AND PASSWORD = 'x'")),
        ("IN with literals", of("SELECT A FROM T WHERE A IN ('a'", ",'a'", ") AND PASSWORD = 'x'")),
        ("columns with a password", of("UPDATE T SET A = 1", ", PASSWORD = 'x'", "")),
        ("columns with a password in a query", of("SELECT A", ", PASSWORD = 'x'", "")),
        ("sum", of("SET @S = A", "+A", " + 'PASSWORD = '")),
        ("functions", of("SET @S = F('a')", "+F('a')", "+'PASSWORD = '")),
        ("open comments", of("PASSWORD = 'x' ", "/*", "")),
        ("comments which are not even", of("PASSWORD = 'x' ", "/* /* */ ", "")),
        ("comments", of("PASSWORD = 'x' ", "/* a */", "")),
        ("open quote", of("EXEC ('PASSWORD = ", "a", "")),
        ("quotes", of("EXEC (", "'", "")),
        ("two kinds of quotes", of("EXEC (", "'\"", "")),
        ("q quotes", of("EXEC PASSWORD ", "q'[ ", "")),
        ("brackets", of("EXEC PASSWORD ", "[", "")),
        ("brackets with words", of("EXEC ", "[SELECT PASSWORD ", "")),
        ("parentheses", of("EXEC ", "(", "PASSWORD = 'x'")),
        ("parentheses with clauses", of("SELECT ", "(PASSWORD = ", "")),
        ("variables", of("SET @A = @PWD", "; SET @A = @B", "")),
        ("procedures", of("EXEC sp_x 'a'", "; EXEC sp_addlogin 'L', 'p'", "")),
        ("dots", of("EXEC a", ".", "sp_x 'a'")),
        ("procedures with dots", of("EXEC sp_x", ".sp_x", " 'a'")),
        ("sp_executesql", of("EXEC ", "sp_executesql a ", "")),
        ("EXECUTE IMMEDIATE", of("EXEC ", "IMMEDIATE (", "")),
        ("IDENTIFIED BY", of("GRANT A TO U ", "IDENTIFIED BY p, ", "")),
        ("host variables", of("EXEC sp_x :A", ", :A", "")),
        ("colons", of("EXEC sp_x ", ": ", "")),
        ("connection string", of("CONNECT USING 'A=B", ";PWD=x", "'")),
        ("connection string without =", of("CONNECT USING 'A", ";PWD", "'")),
        ("line comments", of("PASSWORD = 'x' ", "--", "")),
        ("URLs", of("INSERT INTO T VALUES ('", "http://U:p@H/P ", "')")),
        ("URLs with nothing between", of("INSERT INTO T VALUES ('", "http://U/", "')")),
        ("cut URLs", of("INSERT INTO T VALUES ('x'", ", 'http://U:p'", ")")),
        ("CONNECT", of("CONNECT", " 'u.p' CONNECT", "")),
        ("arguments without quotes", of("EXEC sp_addlogin L", ", p", "")),
        ("names of procedures", of("EXEC sp_addlogin L", " EXEC a.b.sp_x", "")),
    ]
}
