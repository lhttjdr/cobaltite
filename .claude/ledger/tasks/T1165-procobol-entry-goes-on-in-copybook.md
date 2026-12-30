---
id: T1165
title: Pro*COBOL: a host variable whose entry begins in the program and goes on in a copybook is accepted
short: Pro*COBOL：描述写到 COPY 里的宿主变量未报错
state: ready-to-merge
priority: high
size: S
estimate_h: 2
owner: procobol-engineer
worktree: ../koopa-rs-t1165-entry-in-copybook
branch: t1165-entry-in-copybook
depends: [T0964]
claims: []
commits: [1f4f41bad, 6c346ea68, df907466a, 3ab0ff6e4, 9332ee1fd, 75ab847b8, 171ca86a0, cc60082c7, e72122c44, 53b357ad9]
actual_min: 245
progress: 100
started: 2026-12-30 04:15
updated: 2026-12-30 08:35
batch: 299
---

## Brief

Without OLDCOPY: `01 X COPY PICM.` with `:X`, and `COPY M REPLACING ==01 OLD== BY ==01 NEW==.` with `:NEW`: accepted without a word by check and run, though Pro*COBOL does not read COPY (GUID-0499C071); a declaration wholly in the copybook is refused already. Design part and rows are prepared in T0964 (design/mf-oldcopy.md, koopa-rs-t0964-oldcopy). Programs which run today stop: guide with the way out (EXEC SQL INCLUDE), en, zh, ja.

## Log
- 2026-12-30 04:16 procobol-engineer: read design/mf-oldcopy.md, pro_cobol.rs (copied_at), source_cases; rows first. Row ids: a table of its own with the new prefix PHC, no range of others used.
- 2026-12-30 04:38 procobol-engineer: table design/cases/procobol-copybooks.tsv (PHC-001 to 042) and OLC-072, 073; page design/procobol-copybooks.md; found in the README of Pro*COBOL 8.1.6 to 11.1: `01 myvar COPY somefile.cpy` is taken by the precompiler without an error (bug 616243), so a second entry of the name stays ambiguous. source_cases 7/7 green (run3.log in scratchpad/T1165), all remedies tried (tries.log).
- 2026-12-30 04:38 procobol-engineer: my `cargo fmt` changed 288 files of the worktree which I had not edited; restored with `git restore`, my own six brought back by a three-way merge; the diff has only this task.
- 2026-12-30 04:38 procobol-engineer: P7: native_binaries is as before; row PHC-040 pins the open defect. Progress by steps: rows, design, code, docs written; related suites, golden, precheck, commit left.
- 2026-12-30 05:03 procobol-engineer: commit 1f4f41bad. Precheck against 260b00775: all ok but `results`: 4 programs (gnucobol.rs corresponding#cac2f001; options.rs blank_when_zero_of_no_number_hrlhlhpdf404, 3). The untouched base gives the same 4 and the same 688 changes: not of this task.

- 2026-12-30 05:06 procobol-engineer: design returned with 5 points (P15, P16 new): DO CALL, a point for what no page settles, words of the message, twin with OLDCOPY, native_binaries. New point USQ140.
- 2026-12-30 06:16 procobol-engineer: the 5 points done; main (d7647f1db) merged; 3ab0ff6e4. Related suites 111 results, 2857 passed, 0 failed, golden full 0 differ; precheck of df907466a against d7647f1db ok in every step; behind it only the row PHC-004b. Integration cases 57 (example is CUSTNAME.cpy) and 48 (nothing to change).
- 2026-12-30 07:01 procobol-engineer: 3 points of the design (round 2) and 4 of the code review; 9332ee1fd. Suites: 2967 passed, 1 failed (text_of_copybooks: the view of the desktop knew a replaced word by its identity; convert.rs corrected, cobaltite-backend then green); golden full 0 differ; precheck of the tip against d7647f1db ok.
- 2026-12-30 07:40 procobol-engineer: CORRECTION: 9332ee1fd was committed and reported with cobaltite-backend red (text_of_copybooks): the output was cut at 30 lines, and the commit did not depend on the check. Corrected in 75ab847b8; the whole backend is green on the tip (backend.log).
- 2026-12-30 07:40 procobol-engineer: USQ141 by the PM's rule, constants of a PICTURE only between parentheses, their chain; 19 conditions dropped really (conditions.log). Precheck of the tip ok.

- 2026-12-30 07:41 pm: cause of the rounds: each round followed one more way by which an item can be described, and brought its own fault. The walk is cut to a simple rule; what is not followed is a known limit. It does not go with batch 298.
- 2026-12-30 08:07 procobol-engineer: 171ca86a0: the walk of constants is one loop (75ab847b8 ran into an endless recursion with LENGTH OF); VARYING asks its PICTURE (USQ141). 9 conditions dropped really; precheck of the tip ok; cobaltite-semantics and cobaltite-backend whole on the tip.
- 2026-12-30 08:25 procobol-engineer: cc60082c7, e72122c44: the warning of a point is compared in compile and java too (source_cases, evaluate_when); none was lost. Joined with batch298 (b2407d84e) two rows met the new rules of T1063 for level 78; corrected, green on both trees.
- 2026-12-30 08:35 procobol-engineer: branch at batch299 (9ad6eb810); 53b357ad9: PHC-062c has the exact words. source_cases 7/7, design_cases 5/5.

## Time
- 2026-12-30 04:15 → 2026-12-30 05:03 procobol-engineer (48 min)
- 2026-12-30 05:06 → 2026-12-30 06:16 procobol-engineer (70 min)
- 2026-12-30 06:19 → 2026-12-30 07:01 procobol-engineer (42 min)
- 2026-12-30 07:04 → 2026-12-30 07:40 procobol-engineer (36 min)
- 2026-12-30 07:41 → 2026-12-30 08:07 procobol-engineer (26 min)
- 2026-12-30 08:10 → 2026-12-30 08:25 procobol-engineer (15 min)
- 2026-12-30 08:27 → 2026-12-30 08:35 procobol-engineer (8 min)

## Result

- Commit 1f4f41bad in t1165-entry-in-copybook. Code: `CopyStatements` in crates/cobaltite-semantics/src/pro_cobol.rs, asked by resolve.rs; the mark of OLDCOPY is gone from trees.rs and old_copy.rs.
- Rows: PHC-001 to 062 (design/cases/procobol-copybooks.tsv, page design/procobol-copybooks.md), OLC-072, 073.
- Tests: related suites 83 binaries, 2311 passed, 1 failed (scan, the wording of the message; its list corrected, then green); source_cases 7/7; golden full 0 differ. Not run: whole workspace, NIST, Oracle suites.
- Self-check: selfcheck/T1165-design.tsv, T1165-code.tsv, logs in selfcheck/T1165-logs/.

## Notes for others

- row-ids.md: PHC 001 to 062 for T1165.
- The codes USQ140 and USQ141 are taken for the new points.
- Open: a block of EXEC SQL in the text of REPLACING runs; in a copybook it is refused.
- Open: an entry with words which REPLACE writes is accepted as a host variable; only text in EXEC SQL is USR013.
- Open: the graph does not tell this refusal, nor that of an entry wholly in a copybook.
