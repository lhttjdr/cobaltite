---
id: T1174
title: Micro Focus: which directives set DBCS and DBSPACE, by version
short: MF：哪些指令会连带设置 DBCS 和 DBSPACE
state: merged
priority: high
size: S
estimate_h: 1.5
owner: runtime-engineer
worktree: ../koopa-rs-t0651-exclusive
branch: t0651-exclusive
depends: [T0816]
claims: []
progress: 100
batch: 299
commits: [8be354700, e6e02954c]
updated: 2026-12-30 11:07
---

## Brief

ENTCOBOL, OS390 and MVS set DBSPACE and DBCS"3" by cyadir of Server Express 4.0 SP2 on, and dbspace_by does not have them; VSC2 without a value and VSC2"4" set DBCS"2" (HRCDRHCDIR76), take_dbcs has only 2 and 3: a wrong result without a word. Table first: every directive whose page (or cyadir/cyadset table) says it sets DBCS or DBSPACE x version, then one table in the code for both readers.

## Log

- 2026-12-30 09:26 runtime-engineer: every directive page in reference/ searched for DBCS and DBSPACE; table in design/mf-directive-values.md; code, rows and docs written. MDV-200 to 219 are rows of the table already (T1001, merged): the rows are MDV-270 to 280.
- The topic list of the 4.5 help was not read: the file is only on the disc image of a "warez" collection (T0813), beyond the help pages which the user kept. Level 7 is inferred from level 8.

## Time

- 2026-12-30 09:20 → 2026-12-30 09:48 runtime-engineer

## Result

- 2026-12-30 10:09 after the return: e6e02954c. What a book lacks is refused by `since`, each with what to write; rows MDV-274 changed, 281 to 283 new. Session 09:52 to 10:09.

- 2026-12-30 09:48: commit 8be354700 on ef29c73c1. Rows MDV-270 to 280. Precheck ok, self-check whole, logs in selfcheck/T1174-logs. The first control of CONVSPACE broke the directive file and proved nothing; it was repeated with the first level moved by one.

## Notes for others
