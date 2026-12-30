---
id: T0816
title: Micro Focus - DBSPACE at level 8 - the help of Microsoft COBOL 5.0 gives NODBSPACE, the code takes DBSPACE
short: DBSPACE
state: merged
priority: high
owner: runtime-engineer
size: S
estimate_h: 0.3
progress: 100
worktree: ../koopa-rs-t0651-exclusive
branch: t0651-exclusive
depends: [T0813]
claims: [default of DBSPACE]
commits: [6cebff899, ef29c73c1]
batch: 299
updated: 2026-12-30 11:07
---

## Brief

Compare the default of DBSPACE with the pages of each level up to 11 (B2433-90046, cyadir of Object COBOL 4.1, the 5.0 help), correct it or make it a point as UDI007; tests at each level, run and Java, docs en/zh/ja.

## Time

- 2026-12-29 12:06 → 12:07 runtime-engineer, read only; put aside for T1115

- 2026-12-30 08:41 → 2026-12-30 08:55 runtime-engineer

- after the return, both tasks together: 2026-12-30 08:58 → 2026-12-30 09:19 runtime-engineer

## Log

- 2026-12-27 pm: created from the report of T0813.

## Result

- 2026-12-30 09:19 after the return: ef29c73c1: VSC2 and COBOL370 with every product; no conversion of the source at level 8; row MDV-199 (new id). Precheck of ef29c73c1 ok, self-check whole.

- 2026-12-30 08:55: commit 6cebff899 on 9514ea08c (T0651). Rows MDV-190 to 198; precheck ok; self-check whole, logs in selfcheck/T0816-logs. The first unit run had one red test, a set in the list of the test itself, corrected; the log is that of the run on the commit.

## Notes for others
- 2026-12-27 10:45 manual-researcher: the user keeps the helps, so DBSPACE at level 8 may use the 5.0 help, named as what it is: "COBOL On-line Reference Version 1.3.01", (C) Micro Focus and Microsoft 1992, read in a third party's copy (tasks/T0813, "Sources").
- Against it: cyadir of Object COBOL 4.1, DBSPACE: "If integer is greater than 7, the default is DBSPACE. Otherwise, it is NODBSPACE", which is what the code does. B2433-90046 has its page at system-reference-2-35 (not yet compared). MF Details of the 5.0 help do not name DBSPACE.
- 2026-12-29 11:23 manual-researcher: research done, no code. Rows MDV-190 to 197 in `design/cases/rules-to-code.tsv`, evidence `micro-focus.md#dbspace-default-by-level`, commit ecfaad248 on t0997-mf-research. No point needed: level 8 NODBSPACE, level 9 on DBSPACE (note on release 3.1, later than the book of 1994). To change: level 8 (default, and MF"8" does not set it), and level 9, where MF"9" does not set it.
