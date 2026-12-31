# T1192, round 4 (uncommitted, worktree on b3038e6fc, rows.rs 36681f3f…): RETURN, two passwords still shown; all else passes
Measure (PM): only a password still shown or an untrue sentence of the guide. No gate written, nothing was submitted.
Tried: my 259 texts and about 75 new ones through the reader compiled alone. Read: `runs`, `makes_text`, `has_clause`, guide en, zh, ja, design, rows.txt. Not run by me: Java, the product.

Passes: points 1 to 6 of round 3 for the forms named there; the narrow form; host variables; the sentence about comments. OPEN as an alias: accepted. Checksums in rust-against-java.log are those of the files.

Return
1. EXEC of a procedure without parentheses is not looked at for a clause in its arguments (`runs` returns, if the name has no sp_ and is no variable). `CALL MINE('… IDENTIFIED BY :P', 'p')` and `EXEC MINE('…', 'p')` are hidden by `makes_text`; shown are
   - `EXEC MINE 'CREATE LOGIN %s WITH PASSWORD = ''%s''', 'L', 'Secret9'`, also with :H
   - `EXEC DBO.RUN_SQL @SQL = N'ALTER LOGIN L WITH PASSWORD = @P', @VALUE = 'Secret9'`
   - `EXEC xp_sprintf @S OUTPUT, 'CREATE LOGIN %s WITH PASSWORD = ''%s''', 'L', 'Secret9'`
   The guide says of "a statement which executes a text or a procedure" that every other literal is hidden if the text has a password: untrue here. One rule: any EXEC name …: if a literal of its arguments has a clause, the others are hidden.
2. A variable which gets a literal with a clause is not taken as a text, unless the same text executes it:
   - `SET @F = 'ALTER LOGIN L WITH PASSWORD = ''#'''; SET @S = REPLACE(@F, '#', 'Secret9')` (with `; EXEC (@S)` it is hidden)
   - `SELECT @F = '…', @S = REPLACE(@F, '#', 'Secret9')`
   The guide says of a function that its values are hidden if the text has a password or is not known. A literal with a clause makes its variable `Part::Text`.

With it, no return if left, but then to be told as a limit
- Extended procedures: treat xp_… as sp_…: `EXEC xp_sprintf @S OUTPUT, @F, 'L', 'p'`, `EXEC xp_regwrite …, 'DefaultPassword', 'REG_SZ', 'p'` and the command of xp_cmdshell are hidden then, and the limit of xp_cmdshell goes from the guide. Else the guide names xp_regwrite beside it.
- PL/SQL: `DBMS_SQL.BIND_VARIABLE(C, ':P', 'p')` stands in another call than its text: beside the variables of PL/SQL in the guide.

Next: these texts are at the end of T1192-review-texts.txt (`# --- round 4` on; `told` behind a tab: a limit). After the correction I read only it, and the log of the run.
