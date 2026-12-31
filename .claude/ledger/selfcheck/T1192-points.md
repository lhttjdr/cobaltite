# T1192, points of the review (PM, from the brief)
P1 Every output that can show the text of a statement: ir, java (comments and SQL strings), analyze, graph, run --json, messages, traces, LSP, desktop, coverage, lint: hidden or no text there.
P2 Every statement form with a password of both references, with its page: quotes, N'…', hashed, host variable, several lines, comments, lower case, OLD_PASSWORD, REKEY, credentials, connection strings.
P3 The statement sent to the database keeps the password.
P4 A valid text that only looks like it (a column called PASSWORD) stays readable.
P5 Rust and Java from one list of rows.
P6 Guide en, zh, ja.
Added by the review of e01cda0fa (2026-12-30):
P7 `NotUnderstood::text` gives a piece of a statement to the reader: is the piece alone hidden where the clause or the call stands outside of it (`'U'; 'Secret9'` of OPENROWSET, PWD-006, in `unknown`, `format`, desktop and its index.json)? Each form of the data file through `unknown`, not one program.
P8 A text whose first word is SELECT, INSERT, UPDATE, VALUES and which has another statement in it: after `;` or without it, `INSERT ... EXEC ('...')`, the query in a literal of OPENQUERY and OPENROWSET.
P9 Every notation of a literal of the references (`U&'...'` of Db2) and of a value in a connection string (`PWD="a;b"`, `PWD='a;b'`).
P10 The query of DECLARE CURSOR with a column PASSWORD: as the same query in SELECT.
Added by the review of b3038e6fc (round 2):
P11 Row words (INSERT, UPDATE, DELETE, SELECT) which begin no query: the event of a trigger (`AFTER INSERT ON T BEGIN PKG.RUN('CREATE USER U IDENTIFIED BY p')`), a name (`DEFAULT_DATABASE = UPDATE, PASSWORD = 'p'`); and CREATE, CALL, BACKUP as a column in a query.
P12 The target of an assignment as a place: `SELECT @H = PWDENCRYPT('p')`, `UPDATE T SET @H = ...`, `WHERE @N = PWDCOMPARE('p', H)`, `SET @B += 'p'`, literal and host variable.
P13 Parameters of a dynamic text by place: `EXEC sp_executesql N'...', N'...', 'L', 'p'`, `EXEC ('EXEC sp_addlogin ?, ?', 'L', 'p') AT S`.
