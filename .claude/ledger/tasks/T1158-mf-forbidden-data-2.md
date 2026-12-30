---
id: T1158
title: MF data descriptions the pages forbid: tables and RENAMES, VALUE and level 88, clauses, version rows (slices 2 to 5)
short: MF 手册禁止的数据写法：其余步骤
state: review
priority: high
size: S
estimate_h: 21
owner: runtime-engineer
worktree: ../koopa-rs-t1158-forbidden-2
branch: t1158-forbidden-2
depends: [T1063]
claims: []
actual_min: 85
commits: [4d176f269, fc99346ed, 020893367, 7f4309453, 2a53b8134]
progress: 26  # slices 1 to 4 of 17 by the hours of the study, 5.5 of 21; these four are ready for review
batch: 302
---

## Brief

Slices 2 to 5 of studies/T1063.md. Decided: 5 = refuse a table DEPENDING ON in a fixed table without ODOSLIDE (TABLE-400, DAT-327 change); 6 = accept TYPEDEF at 77 (DAT-337 ok); 2 = refuse rows whose result only a message tells.

## Log
- 2026-12-30 12:44 task-investigator: study written, studies/T1158.md: 44 rows + 10 of VC 2.1 open; cut into slices of one rule, about 21 h; slice 1 = VALUE in or under REDEFINES; points in selfcheck/T1158-points.md.
- 2026-12-30 PM: DAT-074, 109, 414 (BLANK WHEN ZERO with USAGE, X, group) are done by T1157 and leave this task.
- 2026-12-30 runtime-engineer: slices 1 to 4 written, rows DAT-814 to 859 (table: design/cases/data-descriptions.tsv; no 833, 842, 850). Commits 4d176f269, fc99346ed, 020893367, 7f4309453. First runs: semantics all green, data_cases green but for DAT-836 = DAT-137 (corrected), results_of_run over 48419 programs: only the 8 rows meant changed.
- Searched the examples of all editions (HTML, copybooks): none has one of the forms (docs/evidence/micro-focus.md). EXTERNAL at level 77 runs right today and is refused: HRLHLHPDF402 says 01 only.
- DAT-139, 140, 333 now run by HRLHLHPDF40R, as decided.

## Time
- 2026-12-30 12:26 → 12:44 task-investigator (study of T1158 and T0048 together, 18 min)
- 2026-12-30 12:49 → 13:30 runtime-engineer (slices 1 to 4, code, 41 min)
- 2026-12-30 13:48 → 14:14 runtime-engineer (review 1: C1 to C5, U1, 26 min)

## Result
Hand-over 2, 2026-12-30 14:14: 2a53b8134 answers review 1.
- C1, C2: `in_place_of_value` decides by bytes and kind (design: "What to do with the VALUE of a redefinition"); rows DAT-860 to 867. C3: `unfit_external` tells REDEFINES first and all that the entry lacks; all groups with VALUE are named; DAT-868, 869, 872, 873. C4: DAT-870, 871, sentence and "not yet" for instance data. C5: the probes hold rows up to DAT-813. U1: guide (3 languages), design table, DAT-874, guide test with INITIALIZE; also that a MOVE counts at each CALL (DAT-875).
- Precheck of ddd45c3cf against 7f4309453: all ok but text, one space in docs/zh. That space is the only difference of 2a53b8134; there text is ok, and docs, guide and rows_and_programs ran again.
Hand-over 2026-12-30 13:30: slices 1 to 4 in t1158-forbidden-2, one commit each: 4d176f269 (VALUE in a redefinition), fc99346ed (VALUE in a group with VALUE), 020893367 (VALUE in an EXTERNAL record or file), 7f4309453 (EXTERNAL out of its place).
- precheck of 7f4309453 against f7b22ebce: ok; data_cases 32/32, semantics lib and forbidden 61/61, interp gnucobol 80/80 and micro_focus 241/241 (5 ignored); each earlier slice: semantics forbidden green (14, 15, 16). The CLI tests of slices 1 to 3 ran only on the tree with all four.
- results_of_run: of 48423 programs only the 8 meant changed. Not in it: programs with EXEC SQL, CICS and DL/I.
- Proof: selfcheck/T1158-code.tsv, logs in selfcheck/T1158-logs. Controls named by reading, no MUT build.
- Slices 5 to 17 of studies/T1158.md stay open in this task.

## Notes for others
- Open, for the PM: (1) VALUE of a record in the FILE SECTION has its effect at the start (`01 R PIC X(3) VALUE "ABC"`, OPEN OUTPUT, DISPLAY R: ABC), where HRLHLHPDF40R gives it one only with INITIALIZE. (2) A record without a name of a file with EXTERNAL or GLOBAL (HRLHLHPDF402, same sentence as EXTERNAL with a name) runs. (3) IBM: VALUE in a redefinition or in a group with VALUE, as studies/T1158.md says.

## Decisions of the PM, 2026-12-30 13:05
Batch 302: slices 1 to 4 of studies/T1158.md (each its own commit); the others stay in this task, 21 h in all. VALUE of a group with COMP items (DAT-139, 140, 333) is not refused: HRLHLHPDF40R tells the result. IBM (LR p. 225, 226): a line in found.md.
- 2026-12-30 13:36 pm: slices 1 to 4 in review; the rest of the slices becomes T1212 when they are merged; findings (a), (b) belong to it.
