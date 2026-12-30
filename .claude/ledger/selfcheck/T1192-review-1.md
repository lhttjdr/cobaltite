# T1192 (e01cda0fa): RETURN of design; decisions of the PM in bold
**First selfcheck/T1192-matrix.tsv: statement form x position in the text (first, behind `;`, in a literal, in EXEC or OPENQUERY, a skipped piece) x notation of the literal x output. All cells tried through the reader (the reviewer compiled password.rs alone: do that too).**
1. syntax.rs:504 `NotUnderstood::text` gives the reader only the skipped piece (OPENROWSET form, PWD-006): out in unknown, format, format --check, the desktop's list and .cobaltite/index.json. Find the places in the whole statement, then cut.
2. Only the first word of a text decides (`is_of_rows`, `can_hold_statements`): `SELECT 1; CREATE LOGIN …`, behind INSERT, UPDATE, VALUES; EXECUTE IMMEDIATE texts and VALUE of host variables; INSERT … EXEC('…'), sp_executesql; OPENQUERY(S, 'SELECT PWDENCRYPT(…)'). **Every statement in a text is looked at, wherever it stands.**
3. Notations: Db2 U&'…'; quoted values in connection strings (PWD="a;b"); sp_addlogin;1; [a]]b'c].
4. Valid text hidden: DECLARE C CURSOR FOR SELECT … WHERE PASSWORD = 'x': **a query stays readable, also in DECLARE CURSOR and OPEN FOR.**
5. DECLARE @PWD … = 'x' and @b = 'x' of sp_executesql: **hide where the name or its later use tells it (name contains PWD or PASSWORD); else a limit, told in the guide (en, zh, ja), as xp_cmdshell.** When in doubt between showing a password and hiding a text: hide.
6. PWD-023: compiled `read`, or run it.
P7 to P10 in T1192-points.md. The Db2 PDF is in S3 now.
