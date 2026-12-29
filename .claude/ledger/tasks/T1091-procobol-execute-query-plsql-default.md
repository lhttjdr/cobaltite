---
id: T1091
title: Pro*COBOL - EXECUTE and EXECUTE IMMEDIATE of a query, which the guides forbid (point USQ130)
short: Pro*COBOL：EXECUTE 查询语句
state: running
priority: high
size: S
estimate_h: 2
owner: docs-writer
worktree: /home/demo/Workspaces/koopa-rs-join-sql4-295
branch: join-sql4-295
depends: [T1040]
claims: [crates/cobaltite-description/src/sql.rs]
progress: 90
batch: 295
---

## Brief

Two findings of T1024/T1040. (1) The guide 9-8 says a statement of EXECUTE cannot be a query: what the database answers, and one behaviour in run, compiled and Java. (2) := is a valid default of a parameter (PL/SQL Language Reference); only DEFAULT is understood. Rows, tests at Oracle.

## Log
- Finding 2 (`:=` as default of a parameter) is no defect: every form is accepted by `check --for run` (fixed format), and `crates/cobaltite-parser/tests/plsql.rs` has `PROCEDURE P (A IN NUMBER := 1, ...)`. My check had a line of 96 columns, cut at 72; the red test probably had a variable after a subprogram, which declare_section does not allow. No change of the grammar.
- Finding 1, cases: (1) EXECUTE of a prepared SELECT, WITH or `(SELECT`: refused, new point USQ130; (2) EXECUTE IMMEDIATE of one: same; (3) `unguaranteed`: executed, rows discarded, SQLCODE 0; (4) `measured`: refused; (5) no connection: -1012; (6) PREPARE failed: -1003 first; (7) other connection: USQ126 first; (8) FOR or host tables: refused at every level; (9) OPEN of a query, EXECUTE of an INSERT, OpenESQL (USQ063): as before. Run, compiled, Java; with answers and at Oracle. Places: `executes_query` after `not_parsed` in sql.rs, `executesQuery` in CobolSql.java, open and close of the query in to_database.rs. 
- 2026-12-29 11:06 Searched: guides, readme files and release notes, samples 6, 7, 8, 10 and 12, Database Error Messages, the web (Yahoo! JAPAN gave hits; Bing unrelated, Google nothing to read, DuckDuckGo a captcha). Nothing settles it; record in docs/evidence/README.md, "EXECUTE and EXECUTE IMMEDIATE of a query".
- 2026-12-29 11:06 Code, tests, rows and docs are staged in the worktree on 251feb905, not committed: Rust and Java, `execute_of_a_query_usq130_9_3_9_6`, `a_prepared_statement_elsewhere_or_after_commit_3_6_9_10`, PST-348 to PST-355 (cases 1 to 9). OpenESQL (case 10) has no new test: the places ask only with Pro*COBOL. Java opens and closes the query as Rust does, so that the logs of the two are equal. Patch: ~/.cobaltite/patches/batch295/t1091/t1091-on-251feb905.patch. javac clean, `precheck.py text` clean; cargo not run. It meets T1039 in 18 files, neighbouring lines, to be joined on the tip of T0912.

- 2026-12-29 For the joining: enter in docs/evidence/README.md and in `searched` of USQ130 (sql.toml, Unspecified.java) the web search repeated by the PM with WebSearch, 2026-12-29, three queries (two English, one Japanese: EXECUTE IMMEDIATE and prepared EXECUTE of a SELECT, SQLCODE, methods 1 and 2): only the guides of Oracle (Pro*C 8.1.5 to 26, Pro*COBOL 8.0 to 26, Oracle Precompilers 21, Japanese 12.1), all with the rule and none with what happens; no forum thread. The point stays refused by default.

- 2026-12-29 The point is USQ133, not USQ130: the OpenESQL branch (openesql-on-join, bb1c30b50) has USQ130 and USQ131, T0912 USQ132. Code, tests, docs and patch are renumbered.

- 2026-12-29 11:16 Commit f954b0efc on 1c0b92299. 97 points. Notes of the review done: doc comment of `decide` back, executed_by_open uses is_query (Java too), cases for FOR n, for USQ129 before USQ133, and for a query after COMMIT with MODE=ANSI, of which USQ127 is not asked. Web search of the PM entered. javac and precheck.py text clean; cargo and Oracle NOT run.

## Time
- 2026-12-29 11:17 → (open) docs-writer
- 2026-12-29 11:07 → 11:17 docs-writer (10 min, join with T1039)
- 2026-12-29 10:44 → 11:06 docs-writer (22 min, with the rebase of T1024, T1036 and T1040 in it)

## Result

## Notes for others

## Review 1 (PASS)

T1091: PASS by reading, small notes. T1039, second round: RETURN, one point. I read the code only and ran nothing. Both patches still have to compile and run their tests. I changed nothing in any repository.

**T1039: RETURN**
1. **CLOSE after a COMMIT which closed the cursor loses the release, and the next OPEN runs without a word.** Confirmed in the code. Missed before.
   - Program, RELEASE_CURSOR=YES, MODE=ORACLE: PREPARE S1 (query with FOR UPDATE), `OPEN C1`, `FETCH`, `COMMIT`, `CLOSE C1`, `OPEN C1`. With MODE=ANSI any query does it, and its CLOSE gives -2114. This is an ordinary loop.
   - Cause: that CLOSE is settled in `not_closed`, which calls `closed_settled` (crates/cobaltite-description/src/sql.rs:3603 with the patch applied). It removes the open cursor without putting its statement into `released`, and `not_parsed` then finds neither. `closedSettled` in CobolSql.java (about line 7132) does the same.
   - Without the CLOSE the same OPEN is USQ129 (PST-347). The guide says that both CLOSE and such a COMMIT count.
   - Correct it in both languages, with cases for MODE=ORACLE and MODE=ANSI.
2. **Same cause, narrow; correct it with 1.** An OPEN which fails on a row fetched ahead removes the cursor itself, before `open_failed` can read `releases` (to_database.rs:1001 in the T1091 worktree, CobolSql.java:9436 with the patch). It shows only with the inline option: OPEN with YES, OPEN again with NO which ends so, then a third OPEN. One helper for every removal of an open cursor would cover 1 and 2.
3. **Small:** the test lists for USQ129 in docs/unspecified-behaviour.md (en, zh, ja) end at PST-342; PST-346 and PST-347 are missing.

The four points of the first round:
- Web search: done. The record names what was read and what was not, and `searched` agrees with it.
- OPEN with an error: counted for a statement which is no query, for a query, and for a cursor open before, in Rust and Java. PST-346 and cases.
- End of a transaction in the guide: in, in three languages, with PST-347 and a case.
- DESCRIBE in the table of changed programs: in.

**T1091: PASS**
- The refusal comes before anything is executed, in Rust and Java alike, after -1003, -1012 and USQ126. It is tested at its place at the default, `measured` and `unguaranteed`.
- Host tables are refused at every level. OPEN of a query and statements which only contain one still run, with tests.
- The search is recorded. The guide tells old and new behaviour and the remedy in en, zh and ja.

Notes:
1. sql.rs:1616: `is_query` was inserted between `decide` and its doc comment, so "[`decide_at`] with the levels of `s`" now describes `is_query`. Move it.
2. `executed_by_open` (sql.rs:3182) keeps its own copy of the same rule; use `is_query` there too.
3. FOR n with EXECUTE of a query goes through the same branch as host tables, but no case has it. One line in the test is enough.

**For joining the patches**
- Number of points: 251feb905 has 93. T0912 adds two (USQ128 and USQ132), T1039 one and T1091 one, so all together are **97**. The "95 with T0912" in T1039's task file is out of date.
- T1039 renames `a_prepared_statement_elsewhere_or_after_commit_3_6_9_10` to `a_prepared_statement_elsewhere_after_commit_or_released_3_6_9_4_9_10`. T1091's new text on USQ130 (en, zh, ja) names the old one.
- Both patches change the same lines of `not_parsed`. Keep T1091's `is_query` there and T1039's USQ129 block after it, so that USQ129 is asked before USQ130. design/procobol-statements.md and the USQ130 text should then name USQ127 and USQ129 among what comes first.
- The PST numbers do not clash: 332 to 342, 346 and 347 in T1039, 348 to 355 in T1091.

Proposed line for cases.md: "A mark kept with an open cursor (option, statement, connection): go through every place which removes the cursor, also the settled CLOSE after COMMIT and the OPEN which fails."
