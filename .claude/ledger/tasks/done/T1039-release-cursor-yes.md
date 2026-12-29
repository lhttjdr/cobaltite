---
id: T1039
title: Pro*COBOL: RELEASE_CURSOR=YES needs a new PREPARE before each EXECUTE, and we ignore it
short: Pro*COBOL：RELEASE_CURSOR=YES
state: merged
priority: high
size: S
estimate_h: 3
owner: procobol-engineer
worktree: /home/demo/Workspaces/koopa-rs-join-sql4-295
branch: join-sql4-295
depends: [T1024]
claims: [crates/cobaltite-description, crates/cobaltite-java]
progress: 100
commits: [9e17b6ef0]
batch: 296
---

## Brief

Page 9-4: with RELEASE_CURSOR=YES the statement is released after its execution, so that a PREPARE is needed before the next EXECUTE. We ignore the option. Search all versions and samples for what an EXECUTE without a new PREPARE gives (error number), and HOLD_CURSOR beside it; then rows, code, tests and guide.

## Cases

G = Pro*COBOL Programmer's Guide 10.2. Point USQ129 `unspecified.sql.prepared-executed-release-cursor`, refuse by default, unguaranteed `executed`, releases from 8.1.6 on, asked after USQ126 and USQ127. Rows PST-332 to PST-342; the others in sql/cases.rs (`a_prepared_statement_executed_with_release_cursor_usq129_9_4`), run and Java.

| Case | Expected | Source |
| --- | --- | --- |
| RELEASE_CURSOR=YES, PREPARE once, EXECUTE twice | the second EXECUTE is USQ129; unguaranteed: executed, with its notice | G 9-4, C-8 |
| PREPARE before each EXECUTE | 0 each time | G 9-4 |
| with HOLD_CURSOR=YES too | as without it | G C-8, C-9 |
| HOLD_CURSOR=NO alone | EXECUTE twice runs | G C-8 |
| release 8.0.5 or 8.1.5 | EXECUTE twice runs | 8.0.3; 8.0.5, 11-6; 8.1.5, 9-6 |
| option entered inline between two EXECUTE | the one in force at an EXECUTE counts for what follows it | G 14-6, 14-7, 14-26 |
| OPEN again after CLOSE of a cursor of a prepared query | USQ129 | G C-6, C-8, 14-26 |
| OPEN again without CLOSE | runs | G C-8 |
| static statements, EXECUTE IMMEDIATE | as without the option | G C-8, 14-26 |
| data definition statement | stays USQ122 (PST-342) | G 9-4 |
| COMMIT with MODE=ANSI closes the cursor, then OPEN | USQ129 | G C-6, 3-11 |
| DESCRIBE after EXECUTE | USQ129 (PST-339) | G 9-4 |
| an EXECUTE which ended with an error | counts as an execution | G C-8 |
| another runtime context | has its own statements | G 12-7 |

## Log

- 2026-12-29 14:52: in 9e17b6ef0 (branch sql-tree-295, the joined SQL tree with main f8c6d4dc7), checked, tested and green: precheck, golden full, Oracle at AL32UTF8 and JA16SJIS, ODBC. Waits for the batch.
- 2026-12-29 Search. 9-4 of 8.1.6 to 26 (ja 10.1, 10.2 too): the statement "has to be prepared again before each execution"; 8.0.3, 8.0.5, 8.1.5 and Precompilers 1.8: "parsed just once (unless you specify RELEASE_CURSOR=YES), but it can be executed many times". No guide, sample (sample6 has it only with EXECUTE IMMEDIATE), readme, Pro*C 9.2 options or Error Messages 10.2 and 19 names an error for EXECUTE without it. Pro*C 9.2 has the inline option before CLOSE, Pro*COBOL before OPEN. Web: DuckDuckGo asked for a captcha, so that part of the search is not complete, and the record in docs/evidence/README.md says so.
- 2026-12-29 Code, point USQ129, tests, rows and docs (en, zh, ja) written on top of T1040 in the worktree of the join. The version decides by `OracleOptions::of_version`, as `release` lacks the third number of 8.1.5.
- 2026-12-29 10:43 Tested on top of T1040 before the last corrections there: check without warnings, interp and Java sql, input 57 of 57, unspecified_sql, manual_pages; at the database PST-332 to PST-342 in run, compiled and Java. Taken out of batch 294; no new run after it was put on 4ae19bbb7, precheck.py text finds nothing.
- 2026-12-29 10:50 Review (return): (2) an OPEN which ended with an error counts as an execution, of a statement which is no query, of a query, and of a cursor which was open before (`open_failed`), Rust and Java, cases and PST-346; (3) the guide tells the end of a transaction and an error, case and PST-347 (FOR UPDATE, MODE=ORACLE); (4) DESCRIBE in the table of changed programs. Nothing run yet (javac clean). (1), the web search, comes from the researcher.

- 2026-12-29 11:06 The web result is in docs/evidence/README.md and in `searched` of USQ129 (sql.toml, Unspecified.java); patch renewed: ~/.cobaltite/patches/batch294/t1039/t1039-on-sql2-commits.patch, applies on 251feb905. Points 1 to 4 of the return are done; cargo not run. Waits for the tip of T0912 and a machine.

- 2026-12-29 11:16 Commit 1c0b92299 on 610d76537 (T0912). Return corrected: `no_longer_open` (Rust), `noLongerOpen` (Java) is the only removal of an open cursor, so CLOSE after a COMMIT or ROLLBACK which closed it, and an OPEN which fails on a row fetched ahead, keep the release. Cases in a_prepared_statement_executed_with_release_cursor_usq129_9_4 (MODE=ORACLE with FOR UPDATE, MODE=ANSI, COMMIT and ROLLBACK), PST-360, PST-361. Test lists of USQ129 complete in en, zh, ja. javac and precheck.py text clean; cargo and Oracle NOT run.

- 2026-12-29 11:36 f954b0efc on i-072d09db42d0c121b: `cargo check --workspace --tests` has 1 error, an unused closure `ok` of T1040 in sql/cases.rs (line 15402). With it corrected: no error; rules, interp and java all pass but 2 tests of `sql`, the same two in interp (380 of 382) and java (414 of 416): ansi_dynamic_sql and errors_of_descriptors_sql_02145_to_02150, which executed a query with a descriptor (USQ133). Both now use an OPEN or a DELETE. This and the names PST360 and PST361 in databases.md (en, zh, ja) are NOT committed, as the machine ended before the rerun: patch /home/demo/.cobaltite/patches/batch295/t1091/followup-on-f954b0efc.patch, also uncommitted in koopa-rs-join-sql4-295.

- 2026-12-29 21:12 pm: pushed with batch 296 (62060e865, results 6ca964923).

## Time
- 2026-12-29 11:17 → 11:36 docs-writer (19 min, with T1091 and T0971)

## Result

Patch ~/.cobaltite/patches/batch294/t1039/t1039-on-sql2-commits.patch, staged in the worktree on 4ae19bbb7, not committed.

- Point USQ129: from 8.1.6 on, with RELEASE_CURSOR=YES, EXECUTE again or OPEN after CLOSE without another PREPARE is refused where it runs; `unguaranteed` runs it.
- USQ128 is of T0912: with both there are 95 points.
- To do: on the new main, one run of the related tests, then commit.

## Notes for others

### Research, 2026-12-29: the web part of RELEASE_CURSOR=YES

Result: still a point. Ready text for the section "EXECUTE without a new PREPARE, with RELEASE_CURSOR=YES" of `docs/evidence/README.md`, instead of its last line on the web:

- The web, in English, Japanese and Chinese, searched with WebSearch/WebFetch, no browser: `EXECUTE` again and `OPEN` after `CLOSE` with RELEASE_CURSOR=YES, with ORA-01001, ORA-01003, SQL-02114 and "no statement parsed". It gave the chapters of the guides on dynamic SQL and on the options, 8.0.4 to 26, with the two sentences above. No page of Oracle names an error for it.
- Read: a thread of comp.databases.oracle of 1996 on ORA-01003 in Pro\*C (orafaq.com), whose cause is an `OPEN` which failed and not the option.
- Not read: two threads of forums.oracle.com on ORA-01001 in Pro\*C (3269, 4583) did not answer, and the pages at chinaunix and csdn were empty or not available. By the text of the search, 3269 has "HOLD_CURSOR and RELEASE_CURSOR to YES and NO, no change", so its error does not come from the option.

## Review 1 (RETURN)

Three verdicts, by reading only; I ran nothing.

**T1039 (staged on 4ae19bbb7): RETURN, small.** I found no difference between Rust and Java: set, clear, context swap, version, order after USQ127, message and notice are the same.

1. **The web search is not done, but the point says it is.**
   - `docs/evidence/README.md` ("EXECUTE without a new PREPARE, with RELEASE_CURSOR=YES") says that four DuckDuckGo queries were cut short by a captcha.
   - `searched` of USQ129 in `crates/cobaltite-rules/unspecified/sql.toml` ends with "the web", and the program prints that to the user (`Unspecified.java` too).
   - The skill evidence-search allows no registered point without the web search. It names Google, Bing and Yahoo! JAPAN too; the record has none of them. Search there and record it, without bypassing a captcha. Until then the point should not be merged.
2. **A failed OPEN of a statement which is no query is not counted, and the next execution runs without a word.** Confirmed in the code, not run.
   - Program, with RELEASE_CURSOR=YES: `PREPARE S1 FROM 'UPDATE T SET A = 1'`, `DECLARE C1 CURSOR FOR S1`, `OPEN C1` (-1), then `EXECUTE S1` or `OPEN C1`.
   - That OPEN executes the statement (11-22), and the case table says that an EXECUTE which ended with an error counts (C-8).
   - Place: `crates/cobaltite-description/src/sql.rs`, about line 3162. `!opens` skips `released`, and `open_failed` (3871) drops the cursor with its `releases`. `CobolSql.java` does the same.
   - Correct it with a case in the USQ129 test, or give the reason with a page.
   - Doubt, same cause: a cursor of a query opened with the option, then opened again without CLOSE (MODE=ORACLE), where the second OPEN fails. `releases` is lost there too, and no case has it.
3. **The guide does not tell that the end of a transaction counts as CLOSE.**
   - The code asks USQ129 at an OPEN after a COMMIT or ROLLBACK which closed the cursor: MODE=ANSI, CLOSE_ON_COMMIT=YES, and FOR UPDATE or CURRENT OF also with MODE=ORACLE.
   - `docs/using/input/databases.md` (433-434, 460) and `docs/unspecified-behaviour.md` (USQ129) name only `CLOSE`, in en, zh and ja. Only `design/` tells it.
   - Only MODE=ANSI is tested. Missing: FOR UPDATE, COMMIT, OPEN with MODE=ORACLE.
4. **Small:** the row of changed programs (`databases.md:460`, zh, ja) leaves out DESCRIBE, which stops too (PST-339).

Still open: no test run since it was put on 4ae19bbb7, as the task file says. The related tests and PST-332 to PST-342 have to run before the commit. The count is 94 points here and 95 together with T0912.

**T1040 (4ae19bbb7): PASS.** The corrections you named are in:
- ASSIGN: `docs/{,zh/,ja/}using/input/sql.md` say the same. Both locators must be of one connection, and a target with a LOB of another one needs FREE and ALLOCATE first. What is new with a database is told as well.
- Cases in `a_locator_of_another_session_is_refused_13_3_13_7`: ASSIGN and APPEND with locators of two connections are refused; ASSIGN after FREE and ALLOCATE runs.
- PST-344 (PREFETCH in two contexts, expects -1476) and PST-345 (ASSIGN at the database, refused) have a row, a program and an expected result. By the task log they are green in run, compiled and Java.

**T1036 (054755b16): PASS.** FOR and host tables with CURRENT OF are refused at lowering, CURRENT OF is looked up in the tree, PST-321 to PST-326 are there, and en, zh and ja agree. By its log this commit was tested only with T1040 on top, so merge the two together.

I did not have the text of the last review of T1036 and T1040. I checked against your message and the task logs.

Proposed line for cases.md: "A statement which executes through another one (OPEN of a statement which is no query): its error path counts as the execution too."

## Review 2 (RETURN)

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

## Review 3 (PASS)

Verdicts: T1069 RETURN (3 points), T0987 round 2 RETURN (2 small points), T1029 round 2 PASS, T1039 round 3 (1c0b92299) PASS. All by reading; I did not compile or run any of the four. Each still needs its compile and test counts. "Old binary" below is `target/debug/cobaltite` of the main checkout. No project file changed.

**T1069: RETURN** (/home/demo/Workspaces/koopa-rs-t1069-occurs-unbounded; Java and guide entry not counted)
1. **Wrong result without a word: OLDINDEX.** crates/cobaltite-ir/src/lower.rs:1466 refuses an index of 2 bytes only when `occurs.max` is over 65535. For UNBOUNDED `max` is `None`, so nothing is refused.
   - Failing program: `$SET OLDINDEX`, `E PIC X OCCURS 1 TO UNBOUNDED DEPENDING ON N INDEXED BY I`, N = 70000, `SET I TO N`, `DISPLAY E(I)`.
   - `I` should become 4464, and another occurrence is shown. The old binary cuts the index this way with a fixed table of 60000.
   - HRCDRHCDIR4P: at most 65535 occurrences by index. RM sets OLDINDEX too. Refuse it or check at run time, with a row.
2. **Three refusals without a test at their place** (no row, no test found):
   - `CALL ... RETURNING` of such a group, crates/cobaltite-ir/src/calls.rs:734.
   - `USE FOR DEBUGGING ON` such a group, crates/cobaltite-ir/src/debugging.rs:202.
   - "has another such table in it", crates/cobaltite-semantics/src/layout.rs:131. TABLE-480 has only the table inside another one.
3. **MF receiver with the count in it (TABLE-460) is refused before the search is finished.** docs/evidence/README.md says "Not searched yet: the web". Finish the search, then decide whether it becomes a registered unspecified point.

Notes:
- Storage that ends early is compared in run and compiled, for a parameter (TABLE-470, 471) and for an address. The address message has a general interpreter test (pointers.rs:93), but no row has it with UNBOUNDED. Add one with SET ADDRESS OF and one with storage from ALLOCATE that is too short.
- Versions agree with the pages: MF from 3.0; IBM not in 4.2. The 5.1.1 manual has the word; I did not read its rules.
- IBM INITIALIZE refused: supported by p. 360 (6.5).
- `options_dump/hashes.tsv` is still to be regenerated, by the author's log.

**T0987, round 2: RETURN, small** (t0987.patch). Both points of round 1 are answered: every sender to RETURN-CODE is compared or refused, and the warning and the group refusal are tested. ACCEPT, STRING, UNSTRING and INSPECT of RETURN-CODE and its comparison with characters were refused already (old binary).
1. **`CALL ... USING BY CONTENT RETURN-CODE` without a platform is neither refused nor told.** crates/cobaltite-ir/src/calls.rs:970 refuses only BY REFERENCE; the next branch copies 4 bytes. Missed before.
   - With `S9(9) COMP` in the called program and big-endian rules, it gets 7 where P64 gives the high bytes, 0 (your MDR-531 for BY REFERENCE). On little-endian both give the same.
   - With `S9(18)` the run stops at the parameter's end, without naming P64. Refuse it as BY REFERENCE, with a test.
2. **The guide omits programs which now stop:** `MOVE` to RETURN-CODE of characters which can be more than 31 (`PIC X(80)`) or of a character function (`FUNCTION TRIM(X)`). Only design/mf-p64.md and MDR-557 say so. Add them to docs/using/directives.md:551 (en, zh, ja) with the remedy.

Note: `cut_comp_5` is applied before the temporary for functions; run the function case in compiled too. MDR-556 has only an interpreter test, and Java has four of its senders.

**T1029, round 2: PASS** (t1029.patch, on top of T0987). TLK-027 tests the count item behind its own table with ODOSLIDE and ODOOSVS, used and unused. The guide tells the old result and the other text in en, zh and ja.

**T1039, round 3: PASS** (1c0b92299)
- `no_longer_open` / `noLongerOpen` is the only place which removes an open cursor. I searched both languages: 4 callers each, the same ones (settled CLOSE, CLOSE, failed OPEN, error of a row fetched ahead).
- A statement prepared again meanwhile is not released (`stale`).
- The returned case is tested with COMMIT and ROLLBACK, MODE=ORACLE and ANSI, each also without the option, and with PREPARE before the CLOSE. PST-360 and PST-361 cover the database.
- PST-332 to 361 are in an ignored test which needs Oracle: the count must come from a run with the database.
- Note: the row in docs/using/input/databases.md:469 (en, zh, ja) names tests up to PST347; add PST360 and PST361.

Proposed line for cases.md: "A limit asked from the greatest number of occurrences: what does it do where there is none (UNBOUNDED)?"
