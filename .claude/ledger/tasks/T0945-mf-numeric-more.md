---
id: T0945
title: Micro Focus numbers - unused half byte not zero, BINARY-LONG to PIC X, false remark of check, rows accepted without a registered point
short: MF 数值遗留 4 项
state: running
priority: high
size: M
estimate_h: 3
owner: runtime-engineer
depends: [T0915]
claims: []
progress: 0
---

## Brief

From the review of T0915 (its Review section, "Later"): run accepts a non-zero unused half byte of COMP-3 (9(4) x"12345F") and Java stops; MOVE of BINARY-LONG to PIC X runs against HRLHLHPDFA02; `check` makes a false remark for Micro Focus comparisons; Java messages name no item; rows 262, 264 and 265 of design/cases/move-arithmetic.tsv look only for "163"; rows 272, 291, 228 and 103 are accepted without a word and have no registered point.

## Time

- 2026-12-29 10:04 → (open) runtime-engineer

## Log

- 2026-12-29 10:04 runtime-engineer: started; read brief, Research and the decided rows

- 2026-12-29 10:04 runtime-engineer: codes taken: UAR020 (COMP-3 with an unused half byte which is not zero), UAR021 (X(8) COMP-X to characters with 18 or 19 digits), UAR022 (a negative zero moved on). Rows new-1 to new-6 become NUM-370 to NUM-375

- 2026-12-29 10:22 runtime-engineer: the PM moved T0945 and T0947 to batch 295; no runs on the pool until told (about 11:40). Own run stopped. Code, cases and most docs of T0945 are written in the worktree, not committed and not yet tested; the workspace was checked with the tests once, before the last edits

- 2026-12-29 10:34 runtime-engineer: waiting for the pool; Unspecified.java and design/cases/move-arithmetic.tsv are still to be generated there

## Cases

Gone through cases.md, common part and files/numbers. Each row is a case with its page in run, compiled and Java.

| Case | Row |
| --- | --- |
| zero with a sign: edited, S9 DISPLAY, COMP-3, arithmetic, SIZE ERROR and ROUNDED | NUM-262, 264, 265, 370 to 382 |
| such a zero moved on, to and from edited items, default and accepted | UAR022, NUM-370 to 382 |
| BINARY-LONG, SHORT, CHAR, DOUBLE to characters, group, edited | binary_types_are_only_moved_to_numbers_hrlhlhpdfa02 |
| half byte not zero: read, NUMERIC test, default and accepted | UAR020, NUM-370 to 382 |
| X(8) COMP-X by version | eight_bytes_by_version_hrlhlhpdf40q |
| rows where run was right | NUM-228, 272, 291 |
| other dialects unchanged | the rows of the other dialects in arithmetic_cases |

## Result

## Notes for others

## Research (manual-researcher, 2026-12-29, 09:32 to 10:02 for T1000, T1001, T0929, T0947 and T0945 together)

- Evidence `#mf-numbers-left-over`: 5121af182, t0997-mf-research. Rows: ~/.cobaltite/patches/batch294/t0945-numbers-rows.tsv (new-1 to new-6 need ids).
- Wrong without a word: NUM-103 is settled, the sign of a number cut to zero stays ("Signed Receiving Items", HRLHLHDPF60RS005), also for S9, COMP-3 and arithmetic; BINARY-LONG and the like to PIC X have to be refused (HRLHLHPDFA02).
- NUM-228, 272, 291: run is right by the pages, no point needed.
- Points: COMP-3 with a half byte not zero (run, compiled and java have to agree), X(8) COMP-X with 18 or 19 digits, a negative zero moved on.
- Not researched, code only: 262, 264, 265 (whole message), the remark of check, the item names in messages of Java.
