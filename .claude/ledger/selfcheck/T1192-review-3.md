# T1192, round 3 (uncommitted, worktree on b3038e6fc): RETURN, small. The narrow form holds; the gate is not written, as nothing was submitted
Read: `git diff` of core, design, rows, guide. Tried: 254 of the 259 texts (the last 5 are variants of points 1 and 2, tried singly) of T1192-review-texts.txt (`Secret9` must not be shown, `zzz` must be, `told`: a limit) through the new reader and that of e01cda0fa, both compiled alone. Java, the product and the pool: not run by me.

Holds
- No password got out through the narrow form: about 45 texts with a second statement behind or in a plain one. P11, P12, P13 met for the forms named there.
- No text of the file is shown now which e01cda0fa hid.

To correct
1. CONCAT is a join and is not read as one: `EXEC (CONCAT('CREATE LOGIN L WITH PASSWORD = ''', 'Secret9', ''''))`, `SET S = CONCAT('SET ENCRYPTION PASSWORD = ''', 'Secret9')`, with @B or :H in the middle too (T-SQL page CONCAT). `joined` has the text already, but is only read where operands > 1 or the piece is a literal. The guide says that what is joined is found.
2. A text made by another function: REPLACE('… PASSWORD = ''#''', '#', 'Secret9'), FORMATMESSAGE, STUFF; REPLACE in EXECUTE IMMEDIATE of a block. By "in doubt hidden": if one literal of a function has a password clause, its other literals, host variables and variables are hidden.
3. Dynamic texts which are not in the rows: sp_cursoropen, sp_cursorprepexec, sp_cursorexecute, sp_prepexecrpc (pages of the system procedures); `OPEN C FOR '…' USING 'Secret9'` in a block; `EXEC @P 'L', 'Secret9'` (@module_name_var, EXECUTE page: the procedure is not known, so in doubt all its values).
4. Hidden, though the guide says shown: `UPDATE T X SET X.PASSWORD = 'a', X.SECRET = 'b'` and `SET A = 1, T.PASSWORD = 'b'`: behind a comma `is_column` wants `at == i`; allow the table before it, not the parenthesis.
5. Hidden, and the guide does not say it: a plain query with a literal which has a name of the rows anywhere in it: `B = 'PASSWORD CHANGED'`, `STATUS = 'SECRET'`, `'US34'` (S3). Either ask whether the reader finds a place in the literal (better: 'US34' is no doubt), or tell it. `START WITH PASSWORD = 'a'` too.
6. Limit to tell: a statement put together by several assignments, `SET @S = '… PASSWORD = '''; SET @S += 'Secret9'`.

The sentence about comments: enough as a limit, but not exact. A comment of the statement itself is in none of the outputs I tried (ir, unknown, format, check --for, lint, sql, run --json, java, graph of main); the Java class has it as a comment of the program, where one in quotes is hidden. Shown is a comment within a literal or in the value of a host variable: `EXECUTE IMMEDIATE 'ALTER USER A /* IDENTIFIED BY p */ PROFILE P'` in ir, sql, graph, Java. Say that; a row and a text for it.

Logs: rust-against-java.log has 25903 texts, the reply says 39385: renew it. precheck.log is of b3038e6fc.
Next: correct 1 to 6, all texts of the file as wanted (rows for 1, 3, 4), then commit and precheck. I then read only the change.
