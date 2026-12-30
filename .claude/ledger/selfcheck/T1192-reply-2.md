# T1192, reply to review 2: written, NOT YET RUN AS A WHOLE in the pool, not committed
In the worktree koopa-rs-t1192-passwords on b3038e6fc; the same as tasks/T1192-wip.patch.

Common cause taken away: in doubt a value is hidden. `begins` and its states are gone. Shown is one narrow form (`is_plain`, `is_column` of rows.rs, `isPlain`, `isColumn` of CobolSql.java).

- P11: what stands before a value decides nothing (PWD-039). A query with a column BACKUP or CALL is hidden without need (PWD-038, told in the guide).
- P12: a function behind the target of an assignment is read; each literal which a password variable gets, by = and +=, in CASE and CONCAT (PWD-034, 039).
- P13: all values given with a dynamic text, if a password in it is a parameter or the text is not known (PWD-040): sp_executesql, sp_prepexec, sp_execute, EXEC (...) AT, EXECUTE IMMEDIATE ... USING.
- Matrix: 912 lines; what stands before, parameters by place and name, other meanings of the words.
- Trial texts: 52661 through e01cda0fa, b3038e6fc and the new reader, selfcheck/T1192-logs/disappeared.log. No value disappeared from the hidden ones but in the query of a cursor. The reviewer's about 210 texts are in no file I found: only those named in the review and the points are among them.
- The code did not get smaller: the states went, the parameters of dynamic texts came (rows.rs 720 to about 840 lines).

Changed against main, by the rule: a literal of INSERT or a query, and any host variable, whose value looks like a statement is hidden (`INSERT INTO T VALUES ('IDENTIFIED BY x')`); two expectations of the older tests for Oracle were changed for it.

Run so far: the reader alone (rustc, 15 tests ok); Rust against Java on 39385 texts, the same; docs, rules check and cargo check here. In the pool before it closed, with all code of the product as it is now (wip-run-2.log): interp sql 473/473, descriptions 7/7, java sql password 7/7, json and graph password 4/4 each. After that only texts for the tests, rows, docs changed. precheck.log is still of b3038e6fc.

## Tomorrow
1. In the worktree: `git add -A && git commit` (message below), then
2. `/home/demo/Workspaces/koopa-rs/tools/dev/pool-run.sh any /home/demo/Workspaces/koopa-rs-t1192-passwords 'tools/dev/precheck.sh b3038e6fc; cargo test --locked --no-fail-fast -p cobaltite-java --test sql; cargo test --locked --no-fail-fast -p cobaltite-cli --test graph --test json'`; its output to selfcheck/T1192-logs/precheck.log.
3. Green: `python3 -I gate.py submit T1192 design T1192-author "small: <sha>, review 2 answered (selfcheck/T1192-reply-2.md)"`. Red: amend before the hand-over.

Message: "Passwords of SQL Server and Db2: in doubt a value is hidden", with the trailer Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>.
