# T1192, reply to review 3: written, NOT YET RUN in the pool, not committed
Worktree koopa-rs-t1192-passwords on b3038e6fc; the same as ~/.cobaltite/patches/T1192-wip.patch. It replaces reply-2 where they differ.

1 to 3. One rule (`runs`, `makes_text` of rows.rs; `runs`, `makesText` in Java): a statement which executes a text or a procedure, and a function which is given a clause with a password, hide each other literal and host variable, if the text has a password or is not known. No name of a function is in the code but QUOTENAME and CHAR, for the quotes. The rows say only what may be shown: 30 procedures without a password (`harmless`), and which argument of sp_executesql and sp_prepexec is the text (PWD-040, 041, 042).
4. Shown: a column behind its table, also behind a comma; START WITH too (PWD-020).
5. Not whole words but clauses: `PASSWORD =`, `IDENTIFIED BY` and the like in a literal count, the word alone does not: 'PASSWORD CHANGED', 'SECRET', 'IDENTIFIED', 'US34' leave the value beside them shown. The guide tells the rest.
6. Hidden by the same rule for a variable (PWD-034); no limit left there.
- Comments: guide exact, PWD-043.
- Found beside it: a SET behind INSERT ... VALUES begins another statement: hidden.
- Texts of the reviewer: selfcheck/T1192-logs/review-texts.log. 259, one not as wanted: `SELECT A FROM T AS OPEN WHERE PASSWORD = 'zzz'` is hidden, as OPEN is a word of another statement (told in the guide for columns). They are in the test data now.
- disappeared.log: 69318 texts against e01cda0fa, b3038e6fc and the reader of review 3; each part has its reason. rust-against-java.log: on the final reader, with the checksums of the files.

More is hidden than before, by the rule: what is joined beside a password (`:U` in `'ALTER USER '||:U||' IDENTIFIED BY '||:P`), all values of a procedure sp_... of the program itself. Expectations changed for it in tests which are on main: passwords_in_host_variables_of_dynamic_statements, passwords_of_statements_of_oracle_and_what_is_none (core), passwords_of_statements_of_oracle_are_not_shown (interp: the user's name in a block is hidden too).

Run here: reader alone 15/15; Rust against Java on 110211 texts, the same; controls (controls-return3.log); docs tests; core compiled without warnings. NOT run with this code: cargo check of the other crates (the queue here was full), interp, Java, json, graph, precheck. wip-run-2.log and precheck.log are of earlier code.

## Tomorrow
1. `cd /home/demo/Workspaces/koopa-rs-t1192-passwords && git add -A && git commit`, message "Passwords of SQL Server and Db2: in doubt a value is hidden", trailer Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
2. `/home/demo/Workspaces/koopa-rs/tools/dev/pool-run.sh any /home/demo/Workspaces/koopa-rs-t1192-passwords 'tools/dev/precheck.sh b3038e6fc; cargo test --locked --no-fail-fast -p cobaltite-java --test sql; cargo test --locked --no-fail-fast -p cobaltite-cli --test graph --test json'`, output to selfcheck/T1192-logs/precheck.log
3. Green: `python3 -I gate.py submit T1192 design T1192-author "small: <sha>, reviews 2 and 3 answered (selfcheck/T1192-reply-3.md)"`. Red: amend first.
