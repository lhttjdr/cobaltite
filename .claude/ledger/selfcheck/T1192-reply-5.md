# T1192, reply to round 5 and code review 2: written, NOT YET RUN in the pool, not committed
Adds to reply-4, whose commands stay. Worktree koopa-rs-t1192-passwords on b3038e6fc = ~/.cobaltite/patches/T1192-wip.patch.

1. Arguments (`Place`, `ENDS` of rows.rs, `Place` in Java): behind the name of the procedure each word and each name in brackets is hidden, but `@...`, NULL, OUTPUT and the like; a word which begins another statement ends them, `;1` does not. `EXEC P 'sp_addlogin', ...`: one line for the whole text (`names_secret`), also `'PWDENCRYPT'`; a plain query with such a value stays (PWD-053, 056). GO is hidden: it can be a name.
   Beside it: `MINE @PWD = Secret9` without EXEC.
2. URL (`in_urls`): the password alone, in every literal, in values and in CONNECT. A URL which is cut or put together from several literals or host variables hides every literal and value of the text. Ports, IPv6 and a user alone stay (PWD-054). Guide in three languages; line 397 of the data turned round.
3. The two sentences of the design are corrected; no other name of the old reader found in design, docs and comments.
- in_comment: no limit by the clause any more. It reads to 512 bytes of the literal; if that is not all, everything behind its begin is hidden (PWD-055).
- Java test of 1 MB: a limit for each text (60 s) and not for all; lower it after the first run. It found a slow place in the new Java code (cut URLs, 26 s, now below 2 s).

Texts of the reviewer, 424: two not as wanted, both known: the alias OPEN, and the variable of SQL PL (`DECLARE P ... DEFAULT 'Secret9'`), a limit named in the guide.
More than before is hidden: in `EXEC sp_setapprole 'R', {ENCRYPT N'p'}` the word ENCRYPT, and WITH RECOMPILE shows `WITH ***`.
rows.rs has 546 lines (494 in round 4): the place of an argument, the URL and the name as a literal.
Not run with this code: as in reply-4.
