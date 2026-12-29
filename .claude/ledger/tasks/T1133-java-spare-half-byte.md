---
id: T1133
title: Java: a COMP-3 item with an even number of digits has a spare half byte, which run reads as one more digit and Java stops at
short: Java：COMP-3 偶数位的多余半字节
state: review
priority: high
size: M
estimate_h: 8
owner: java-engineer
worktree: ../koopa-rs-t1133-java-usings
branch: t1133-java-usings
depends: []
claims: []
progress: 60
batch: 297
---

## Brief

run reads the spare half byte of a COMP-3 item with an even number of digits as one more digit; Java stops with '12345 has more than 4 digits'. Program: apps/cobaltite-cli/tests/policy_of_file.rs numbers_uar020_uar022_hrlhlhclanu942_hrlhlhdpf60rs005 (three_ways #d2c66c63, line in differences.tsv to be removed). Places: find_filled (filled.rs), field_type (numbers.rs), Cobol.fromPacked in crates/cobaltite-java/src. Changes generated code of programs with COMP-3 in LINKAGE. Details: T1125 log.

## Log

- 2026-12-29 19:44 java-engineer: case table written, no code (progress 15: step 1 of code, tests, docs). NUM-594 to 616 in the worktree, not committed. Program #d2c66c63 runs by the rules of IBM in three_ways (no dialect is found in its text), not MF: for MF the three agree (UAR020). cobc 3.2 measured (default, -O2, -debug, -std=ibm, mf, rm): 2345, not 12345 as run has for GC. Programs: ~/.cobaltite/patches/batch297/t1133/gc/.
- 2026-12-29 19:45 java-engineer: PM decided: the way of the rows; a point like UAR020 for IBM, RM and ISO, refused by default, after the web search; GC as cobc 3.2 in all cases (NUM-600 to 602 too); NUM-612, 613 belong here. Search begun.

- 2026-12-29 20:11 java-engineer: table completed for points 1 to 9 of the review: NUM-594 to 641 (48 rows), GC rows measured with cobc 3.2 (programs h, i, j); search recorded in docs/evidence/README.md. No code. Patch: rows.patch in the same folder.
- 2026-12-29 21:10 java-engineer: code, tests and docs of the passed table written as a patch, the Rust part NOT compiled and no Rust test run: ~/.cobaltite/patches/batch297/t1133/t1133.patch (applies on 32a0876a4). Tomorrow: merge main after batch 296, apply it with --3way, then tomorrow.sh <machine> in the same folder.

## Time

- 2026-12-29 19:33 → 2026-12-29 19:44 java-engineer (11 min for both tasks) (case tables, both tasks of this worktree together)
- 2026-12-29 19:45 → 20:11 java-engineer
- 2026-12-29 20:39 → 21:10 java-engineer (up to 20:59 beside T1118)

## Cases

NUM-594 to 641 (48 rows).

Rows: `design/cases/move-arithmetic.tsv` NUM-594 to 616 of the worktree.

The brief takes 12345 of run as right. No page and no measurement has it: cobc 3.2 leaves the half byte out in every use but MOVE between COMP-3 items and ADD or SUBTRACT on the item itself; IBM calls bits not zero there "unexpected program behavior". So the rows correct run and compiled programs too, and Java does not get one digit more.

Generated Java, by the way chosen:

- Rows as proposed (GC by cobc, others a point): fields and expressions stay as they are, only `Cobol.fromPacked`, `Cobol.isPacked` and the reader of `CobolDescription.java` change, and IBM gets one line in `main` for the point, as MF has. MOVE between COMP-3 items and ADD and SUBTRACT of GC need a call of their own where the sender or the item has an even number of digits and can get other bytes. No cost otherwise.
- As the brief has it (Java reads 12345): every even COMP-3 item in LINKAGE, REDEFINES, a record which is read, EXTERNAL, a group which gets characters, or at an address gets one digit more in `field_type`. 18 digits become 19 and the field a BigDecimal instead of a long, which is slower; sums and products near 9 and 18 digits go from int to long and from long to BigDecimal, and stores get a `%` and the note on lost digits.

Valid programs which must not be refused or change:

- an even COMP-3 item whose unused half byte is zero, wherever it is, with the same generated Java
- an odd COMP-3 item, COMP-6 of RM
- X"12345F" only moved with its group, compared as a group, written, or passed on BY REFERENCE
- a store into such an item: it sets the half byte to zero
- a parameter 9(5) COMP-3 given to 9(4) whose first digit is zero
- MF: all as it is, with UAR020 at each level (NUM-375, NUM-380, PRT-022)

## Result

Written, not compiled (but for the Java runtime files, which javac took; gc/RuntimeCheck.java compares them with 45 or so values measured with cobc 3.2, 0 differences). Not committed.

- One patch, not two: `t1133.patch`. Split into A and B only if the review wants it.
- The GC cases (NUM-594 to 606, 614 to 635, 641, 642) have the results which cobc 3.2 gave for the same programs (gc/gc.txt, go.py, go.txt). The other cases (607 to 611, 613, 636 to 640, 643) have what the pages or UAR020/027 say, and have never been run.
- The rows in design/cases/move-arithmetic.tsv are not in the patch: `COBALTITE_WRITE_CASES=1` writes them from the cases. The reviewed ones are in rows-reviewed-tables.patch.
- Corrections of the second review: 606, 626 (own case 642 for BINARY-LONG UNSIGNED), 639, 641 (ISO 1985 as 643).

Open:

- NUM-612 (host variable of EXEC SQL, MF) has code (CobolDescription.java) but no test and no row yet.
- RENAMES of such an item is not in NUM-614.
- GC, a receiver with P (9(4)P COMP-3): with a phrase cobc lets a small addend keep the half byte, run takes it as a size error. Not in the table.
- GC, a half byte of A to F with a phrase, ROUNDED or a large addend: cobc gives numbers without a meaning; the run ends with "this is not a valid number".
- `Changed-results:` lines for the commit message: from results_of_run.

## Notes for others

- 2026-12-29 19:46 pm: step 1 read. Decided: the way of the rows (run and compiled corrected too, Java not widened); IBM, RM, ISO a registered point like UAR020, refused by default, once the web search is recorded; GC as cobc does in all cases, ADD/SUBTRACT and MOVE to the same description too; the second reader of CobolDescription.java (NUM-612, 613) belongs to this task. Estimate 8 h.
- For .claude/skills/task-work/cases.md: a byte pattern called invalid: can a valid statement of the dialect (ADD past the picture) produce it?
