---
id: T1173
title: Java: SUM of a report whose RD is in a copybook is 0
short: Java：RD 在 COPY 里时合计为 0
state: merged
priority: high
size: S
estimate_h: 1.5
owner: runtime-engineer
worktree: ../koopa-rs-t1173-java-report-copy
branch: t1173-java-report-copy
depends: [T1172]
claims: []
progress: 100
actual_min: 17
batch: 300
updated: 2026-12-30 12:14
---

## Brief

crates/cobaltite-java/src/reports.rs:262 looks for what GENERATE adds only in the file of the statement; run and compiled are right (HRLHLHRWRI10, ED 2.1 en). REPORT-068. Rule: where Java asks for the file of a statement or an item, search every such place of crates/cobaltite-java (USE, SUM, CONTROL, groups, EXEC, SORT procedures) with the item, the statement or both in a copybook.

## Log
- 2026-12-30 09:16 runtime-engineer: started; points, reports.rs of java and ir read. Rule: what GENERATE adds is at entries of the REPORT SECTION of the program, by their place with the chain of COPY
- 2026-12-30 09:56 runtime-engineer: 34e44faf0; 11 rows red before in Java alone, green now; precheck ok against afa560d4f. progress 100
- 2026-12-30 10:05 runtime-engineer: guide names the programs which stop now (error 163), EXEC SQL in two copybooks tested; a0193e60b, changed tests and docs tests green

## Time
- 2026-12-30 09:39 → 2026-12-30 09:56 runtime-engineer (17 min; the 24 min before are with T1170)
- 2026-12-30 09:58 → 2026-12-30 10:09 runtime-engineer (counted with T1170)

## Result
- 34e44faf0 in t1173-java-report-copy (on afa560d4f of T1172, whose branch goes on). Rows REPORT-068, 070 to 079 in apps/cobaltite-cli/tests/report_copy_cases.txt; guide other-results.md, java.md in three languages; design/reports.md.
- Self-check selfcheck/T1173-code.tsv, logs in selfcheck/T1173-logs.
- Found, not changed: Java names no place in its message for error 163, with or without a copybook, where run does.

## Notes for others
