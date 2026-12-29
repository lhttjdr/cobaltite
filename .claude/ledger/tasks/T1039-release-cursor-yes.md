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
branch: none (patch join-sql/11-t1039.patch)
depends: [T1024]
claims: [crates/cobaltite-description, crates/cobaltite-java]
progress: 70
batch: 294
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

## Time

## Result

## Notes for others
