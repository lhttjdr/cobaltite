---
id: T1039
title: Pro*COBOL: RELEASE_CURSOR=YES needs a new PREPARE before each EXECUTE, and we ignore it
short: Pro*COBOL：RELEASE_CURSOR=YES
state: running
priority: high
size: S
estimate_h: 3
owner: procobol-engineer
worktree: /home/demo/Workspaces/koopa-rs-join-sql2-294
branch: join-sql2-294
depends: [T1024]
claims: [crates/cobaltite-description, crates/cobaltite-java]
progress: 90
batch: 295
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
- 2026-12-29 Search. 9-4 of 8.1.6 to 26 (ja 10.1, 10.2 too): the statement "has to be prepared again before each execution"; 8.0.3, 8.0.5, 8.1.5 and Precompilers 1.8: "parsed just once (unless you specify RELEASE_CURSOR=YES), but it can be executed many times". No guide, sample (sample6 has it only with EXECUTE IMMEDIATE), readme, Pro*C 9.2 options or Error Messages 10.2 and 19 names an error for EXECUTE without it. Pro*C 9.2 has the inline option before CLOSE, Pro*COBOL before OPEN. Web: DuckDuckGo asked for a captcha, so that part of the search is not complete, and the record in docs/evidence/README.md says so.
- 2026-12-29 Code, point USQ129, tests, rows and docs (en, zh, ja) written on top of T1040 in the worktree of the join. The version decides by `OracleOptions::of_version`, as `release` lacks the third number of 8.1.5.
- 2026-12-29 10:43 Tested on top of T1040 before the last corrections there: check without warnings, interp and Java sql, input 57 of 57, unspecified_sql, manual_pages; at the database PST-332 to PST-342 in run, compiled and Java. Taken out of batch 294; no new run after it was put on 4ae19bbb7, precheck.py text finds nothing.
- 2026-12-29 10:50 Review (return): (2) an OPEN which ended with an error counts as an execution, of a statement which is no query, of a query, and of a cursor which was open before (`open_failed`), Rust and Java, cases and PST-346; (3) the guide tells the end of a transaction and an error, case and PST-347 (FOR UPDATE, MODE=ORACLE); (4) DESCRIBE in the table of changed programs. Nothing run yet (javac clean). (1), the web search, comes from the researcher.

## Time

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
