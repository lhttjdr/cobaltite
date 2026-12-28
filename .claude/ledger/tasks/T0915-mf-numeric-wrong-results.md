---
id: T0915
title: Micro Focus - size error with NOTRUNC, COMP-X to PIC X, comparison of binary and packed items with text, 38 digits
short: MF 数值错误结果和比较
state: running
priority: high
owner: runtime-engineer
worktree: ../koopa-rs-t0915-mf-numeric
branch: t0915-mf-numeric
depends: [T0891]
claims: [crates/cobaltite-runtime/src/number.rs, crates/cobaltite-runtime/src/statements.rs, crates/cobaltite-ir/src/conditions.rs, crates/cobaltite-java/src/texts.rs, crates/cobaltite-java/src/Cobol.java, design/cases/move-arithmetic.tsv]
size: M
estimate_h: 5
progress: 85
started: 2026-12-29 02:21
updated: 2026-12-29 02:47
---

## Brief
Defects of the audit T0891, by number in its task file ("Defects", with pages and places in the code); rows in design/cases/move-arithmetic.tsv. Defects 1, 2, 3, 8 and 10. 3 also in EVALUATE, SEARCH, PERFORM UNTIL and level 88. 8 also in a release build: is the result silently wrong there?
Every corrected row changes from `defect` to `ok`, in run, compiled programs and Java, with neighbour rows. Other dialects share the code: Micro Focus only, unless their manuals say the same.

## Cases
Rows of design/cases/move-arithmetic.tsv, all in run, compiled and Java (NOTRUNC: Java refuses):
- defect 1: num-199 to 201, 243 to 246, 273 to 275, 277
- defect 2: num-024, 205, 247 to 250, 266 to 268, 272, 276
- defect 3: num-174, 175, 206 to 210, 251 to 261, 269 to 271, 276
- defect 8: num-263, 264
- defect 10: num-194, 195, 262, 265

## Time
- 2026-12-29 02:21 → 02:47 runtime-engineer
- 2026-12-29 03:14 → (open) runtime-engineer

## Log
- 2026-12-29 02:21 runtime-engineer: started; reading the code places of defects 1, 2, 3, 8, 10.

- 2026-12-29 02:38 runtime-engineer: point 1 of the review is no registered point: the vendor's forum gives the result (thread 20793, X(5) COMP-X 1099511627775 to PIC X is 099511627775), docs/evidence/micro-focus.md#mf-binary-beyond-picture. All 47 rows right but num-276 (Java, parentheses), corrected. Machine ends 02:48.
- 2026-12-29 02:47 runtime-engineer: points 1 to 16 of the review of T0891 are in the worktree, NOT COMMITTED: 21 files. Machine is down. For the first commit (points 1 to 5) the table and the cases are in /home/demo/.cobaltite/t0915/; the worktree has the second set too (num-278 to 291).
- Point 6: a case cannot hold a message where the program goes on; the test of T0916 has to check it.

## Result
For the reviewer: is the forum thread enough for point 1 of the review of T0891? The digits beyond those of the type are lost without a word, and no point is registered. The thread (docs/evidence/micro-focus.md#mf-binary-beyond-picture, the page in reference/micro-focus/community/comp-x-behavior-20793.html) shows it for X(n) COMP-X moved to PIC X only, and names no version and no author but "Rocketeer". Concluded from it: 9(n) COMP-5 and COMP-X, NOTRUNC COMP, and comparisons (num-266 to 271).
Tested on i-062e733718aeab4a7 (all rows changed or added, in run, compiled and Java, over three runs, between which only Java P items, a unit test and rows changed; runtime, ir; interp: micro_focus, programs, gnucobol; java: micro_focus): all pass in the last run of each.
Not run yet: the unit tests of interp, all 291 rows in one run with the final code, the other test files of interp and java, IBM and GC rows of compiled programs, manual_pages, unspecified, cargo check of the workspace for warnings, precheck (its text part finds nothing), release build.
Defect 8 in a release build, by reading, not run: silently wrong before. Without overflow checks 39 nines in COMP-3 of 38 digits wrap to -20847100762815390390123822295304634369, also for an item without a sign. Corrected with checked arithmetic, which no build profile changes.
Found, not corrected:
- run takes a COMP-3 item whose unused half byte is not zero (9(4) with x"12345F" gives 12345), Java stops.
- Java names no item in the messages for zoned and packed numbers that are not valid.
- check remarks "not all compilers can compare" for a binary or packed item and a text in Micro Focus, as MF.toml has no [compare].

