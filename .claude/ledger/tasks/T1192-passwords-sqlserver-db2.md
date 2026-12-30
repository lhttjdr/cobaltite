---
id: T1192
title: "Passwords in statements of SQL Server and Db2 are hidden"
short: "SQL Server/Db2 语句里的密码会显示出来"
state: review
priority: high
size: S
estimate_h: 1.5
depends: []
claims: [crates/cobaltite-core/src/password.rs, crates/cobaltite-core/src/password/, crates/cobaltite-java/src/CobolSql.java (passwords), crates/cobaltite-java/src/comments.rs, crates/cobaltite-lint/src/rules/sql.rs, crates/cobaltite-parser/src/preprocessing/copy_include.rs]
commits: [e01cda0fa, b3038e6fc, 6761fa2ee, 8b1731184, add72569c]
actual_min: 394
progress: 100
batch: 302
branch: t1192-passwords
updated: 2026-12-31 03:24
---

## Brief

studies/found-2026-12-30.md section 2, No. 6, with G6 (section 4): find every output that shows the text of a statement (ir, java, analyze, run --json, messages, traces), not only the two.

## Time

- 2026-12-30 13:05 → 2026-12-30 14:04 author of T1192

- 2026-12-30 14:11 → 2026-12-30 15:01 author of T1192, return 1
- 2026-12-30 15:04 → 15:24 and 15:57 → 2026-12-30 16:04 author of T1192, return 2
- 2026-12-30 16:11 → 2026-12-30 16:39 author of T1192, round 3
- 2026-12-30 16:41 → 2026-12-30 17:51 author of T1192, round 4 and code review 1
- 2026-12-30 17:54 → 2026-12-30 18:22 author of T1192, round 5 and code review 2
- 2026-12-30 19:55 → 2026-12-30 21:05 author of T1192, comments within a statement (35 minutes of it waiting for the queue here)
- 2026-12-30 22:43 → 2026-12-30 23:08 author of T1192, resume after the pause (25 min)
- 2026-12-31 02:58 → 2026-12-31 03:24 author of T1192, U+3000 in Java comments (26 min)

## Log

- 2026-12-30 13:12 Read; pages fetched (sql-docs 28064c4c, Db2 11.5 PDF, Db2 for z/OS 12 in reference/). All outputs but `parse` and `query` go through cobaltite_core::password. Design: a second reader beside `Secrets`, driven by rows.txt.
- 2026-12-30 14:04 e01cda0fa handed over; precheck ok (890 s). Found by trying and corrected: the COPY INTO warning, lint SQL008 (columns 73 to 80), comments of the program in the Java class.
- 2026-12-30 15:01 b3038e6fc handed over, review 1 answered: selfcheck/T1192-reply-1.md. The commit was amended twice before the hand-over (153c56cdc had a red row in design_cases, 71d51b281 a red test program).
- 2026-12-30 16:04 Return 2: "in doubt hidden" written, not committed, waits for a pool machine (progress 90: the precheck is left). State, commands and message: selfcheck/T1192-reply-2.md; patch: tasks/T1192-wip.patch.
- 2026-12-30 16:39 Round 3 written, not committed, waits for a pool machine: selfcheck/T1192-reply-3.md (commands), ~/.cobaltite/patches/T1192-wip.patch.
- 2026-12-30 17:45 Round 4 and code review 1 written, not committed, waits for a pool machine: selfcheck/T1192-reply-4.md (commands), ~/.cobaltite/patches/T1192-wip.patch.
- 2026-12-30 18:22 Round 5 and code review 2 written, not committed: selfcheck/T1192-reply-5.md, patch renewed.
- 2026-12-30 21:05 6a0af79c1 committed: rounds 4 and 5, both code reviews, comments within a statement (selfcheck/T1192-reply-4.md to -6.md). NOT YET RUN in the pool.
- 2026-12-30 22:43 Resume: reds of the join run of 6761fa2ee and the precheck: json.rs test put `sql` in `[project]` instead of `[source]`, rows.rs:218 clippy single_range_in_vec_init. Corrected both in the worktree; the other reds of the 302 full run passed in the join log.
- 2026-12-30 21:22 PAUSED (user). State, in place of the 21:05 line:
  - Committed: 6761fa2ee in t1192-passwords (amends 6a0af79c1, which was red in json, graph, dynamic_statements and Java comments). NOT known to be green. Nothing is uncommitted.
  - The join: worktree koopa-rs-t1192-join, branch t1192-join, 3defcd7b0 = batch302-try2 with 6761fa2ee; conflicts resolved against the trial copy a01c0fea3.
  - Two pool runs go on, on i-077124d4fc090ed48; the core tests passed (16 of 16) in both, the rest is open. Logs in ~/.cobaltite/scratch-moved/T1192/: pool-join.log (join), pool2.log (branch, with precheck b3038e6fc); each ends with a line "exit <n>".
  - Corrected since 6a0af79c1: comments within a statement (the word before EXEC SQL hid the CONNECT), reading of comments made faster (it was linear, but slow), the 1 MB tests compare processor time of two lengths, expectations. `'***' || :Q` of dynamic_statements is only shown in the refusal, not executed.
  - Next: read both logs, correct reds, name the green commit to the PM for 302; then selfcheck (rust-against-java.log and T1192-code.tsv for the new commit), gate.py submit, remove worktree koopa-rs-t1192-join.

- 2026-12-31 02:58 Full run of 302 run 2: panics at comments.rs:59 on U+3000 (data_cases, directive_cases, three_ways). Fixed the cut in Statement::takes by characters; test double_byte_spaces_in_comments_of_a_statement_are_read_as_characters (UTF-8 and Shift_JIS, literal, before statement, *, D, *> comments) passed. Committed add72569c; join d1e78abfe. - 2026-12-31 03:24 add72569c green: precheck against 8b1731184 ok (257 s): check, clippy, rules, tests (rules 45 passed; cobaltite-java lib+sql 528 passed). Join d1e78abfe. Affected tests on the join: parser issues github_30_full_width_characters 1 passed; dialects a_comma_ends_a_picture_hrlhlhclanu904 1 passed; data_cases a_double_byte_space_behind_a_picture_hrlhlhclanu904 1 passed; directive_cases 8 of 926 cases (mdv-198a/b/c/e, 278a, 279a/b, 280d) 4 tests passed; three_ways selected 4 tests 311 programs, 0 differ, 1 passed. Logs: selfcheck/T1192-logs/tests.log, precheck.log. Coordinator merged add72569c into trial 302 tree 2177dccf2.

## Pool command

```
/home/demo/Workspaces/koopa-rs/tools/dev/pool-run.sh any /home/demo/Workspaces/koopa-rs-t1192-passwords 'tools/dev/precheck.sh b3038e6fc; cargo test --locked --no-fail-fast -p cobaltite-java --test sql --test descriptions; cargo test --locked --no-fail-fast -p cobaltite-interp --test sql password; cargo test --locked --no-fail-fast -p cobaltite-lint --test sql; cargo test --locked --no-fail-fast -p cobaltite-cli --test graph --test json'
```

Output to selfcheck/T1192-logs/precheck.log. Green: `python3 -I gate.py submit T1192 design T1192-author "small: 6a0af79c1, ..."`.

- 2026-12-30 23:08 8b1731184 green: precheck against 6761fa2ee ok (578 s): check, clippy, rules, results, tests (cobaltite-cli json 33 passed; cobaltite-core lib 80 passed). Join ca3947d36 = 3defcd7b0 + 8b1731184. On the join tests of 302 reds green: json 33 passed (comment_lines_within_a_statement_show_no_password, commands_show_no_password_of_sql_server_and_db2); graph passwords_of_statements_of_sql_server_and_db2_are_not_in_the_graph 1 passed; interp sql dynamic_statements 1 passed; java sql comments_have_no_password_of_statements_of_sql_server_and_db2 1 passed; java descriptions long_texts_are_hidden_as_in_rust 1 passed (257 s); core lib password::tests::long_texts_take_no_long_time 1 passed. Logs: selfcheck/T1192-logs/precheck.log, tests.log. The three "GI is ambiguous" reds of cobaltite-java/--test sql are T1212.

## Result

Green commit add72569c (t1192-passwords), join d1e78abfe (t1192-join; also in 302 trial 2177dccf2).

Passwords of 59 kinds of cases (PWD-001 to 059) of SQL Server and Db2 are `***` wherever the text of a statement is shown; the database gets the statement as it is. One list, `password/rows.txt`, for Rust and Java. Page: design/openesql-passwords.md; self-check: selfcheck/T1192-code.tsv.

## Notes for others

- Not looked up: PostgreSQL, MySQL, Db2 for i.
- reference/ibm/db2-11.5-sql-reference.pdf is new in the main checkout (README and SHA256SUMS in the commit). tools/dev/editions.py was not run.
- The precheck asks to look at PWD-018, 019 and 036 (java yes): cobaltite-java/tests/sql.rs runs that test of cases.rs in Java too.
- Not run: golden full, Oracle suites.
