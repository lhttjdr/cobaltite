# T1192, round 5 (uncommitted, worktree on b3038e6fc, rows.rs aece960a…): RETURN, one gap: arguments of a procedure without quotes
Measure (PM): a password still shown and not named as a limit, or an untrue sentence of the guide. No gate written, nothing was submitted.
Tried: the 341 texts and about 85 new ones through the reader compiled alone; the new ones for point 1 also through e01cda0fa and b3038e6fc. Read: rows.rs, `in_values`, guide (en whole, zh and ja the change), design. Not run by me: Java, the product. `find_answer`, descriptors, COPY/REPLACE: of the code review.

Passes: rule of the whole text; all of round 4; the forms of both data files; 20 clauses of Oracle without quotes; host variables; limits named (PL/SQL, SQL PL, BIND_VARIABLE, comments, ir with a host variable). Of my 341 only the alias OPEN is hidden (accepted). Checksums of rust-against-java.log are those of the files.

Return
1. Arguments without quotes. The EXECUTE page of Transact-SQL: a single word without `@` and quotation marks "is treated as an nvarchar string". Shown now, hidden at e01cda0fa and b3038e6fc (but `;1`, which only b3038e6fc hid):
   - a word with something behind it: `EXEC sp_addlogin L, Secret9 WITH RECOMPILE`, `… L, Secret9 SELECT 1`, `… Secret9 END`, `… Secret9 ELSE …`, `… Secret9` and GO on the next line, `@passwd = Secret9 SELECT 1`
   - a name in brackets: `EXEC sp_addlogin 'L', [Secret9]`, `EXEC sp_password [Secret9], [Secret9], [L]`, `@passwd = [Secret9]`, `EXEC MINE @PWD = [Secret9]`, also within EXEC ('…')
   - `EXEC sp_addlogin;1 L, Secret9`
   Cause: `is_whole` asks for `,`, `;` or the end behind the word; PieceKind::Name is not hidden in an open text; the number of the procedure ends `is_executed`. By the rule "in doubt hidden": behind the name of the procedure each word and each name in brackets is hidden, but `@…`, NO_VALUES and the words of OTHERS; `;` with a number behind it ends nothing.
   Guide untrue for it: "the parameters of the system stored procedures … by their place or name".

Not a return, one word in the guide or one line in the reader
- The name of a procedure or function as the whole literal: `EXEC P 'sp_addlogin', 'L', 'Secret9'`. The guide says "is in it", which can be read to have this. Shown at the older commits too. I know no real program of this kind.

Next: the texts are at the end of T1192-review-texts.txt (`# --- round 5` on; now 424). When point 1 is corrected and all of them are as wanted, I read that change and the log of the run, nothing else.
