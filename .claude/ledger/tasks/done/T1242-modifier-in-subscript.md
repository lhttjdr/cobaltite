---
id: T1242
title: "A reference modification inside a subscript is taken for the operand's own: 15 other places in semantics"
short: "下标里的部分引用被当成字段本身的：另外 15 处"
batch: 307
state: merged
priority: high
size: S
estimate_h: 3
actual_min: 268
sprint: 306
from_sprint: 303
depends: [T1196]
claims: [crates/cobaltite-semantics/src/{syntax,types,prototypes,calls,given,uses,texts,resolve}.rs, design/own-part.md, design/cases/own-part.tsv]
branch: t1242-own-part
worktree: ../koopa-rs-t1242-own-part
progress: 100
updated: 2026-12-31 21:00
kind: code
phases: [study, design, code, unit]
---

## Brief

Found by grep in T1196 (list in its task file), none tried. Table: each place x form x reader (check, lint, graph, run, compiled, Java). One function for the question.

## Log

- 2026-12-31 21:00 pushed with delivery 307 (main 29a360b0dc).
- 2026-12-30 15:08 task-investigator: study written: studies/T1242.md, selfcheck/T1242-points.md, T1242-matrix.tsv (169 lines, 54 programs in 3 dialects). types.rs:536 makes run, compiled and Java refuse valid programs (ADD 1 TO T (FUNCTION NUMVAL (P (1:1)))) in MF, IBM and GC; 10 more places give false or lost findings, 5 have no effect. Estimate 3 h in two slices, after T1196.
- 2026-12-30 16:13 feasibility-checker and internal-designer: study checked and passed; design written: design/own-part.md, rows OWP-001 to 058 (52 rows), matrix 233 lines. Found beside the study: RETURNING of a prototype, a CALL by the header of a program (prototypes/called_as.rs), the function in texts.rs:459. Every refused program gives the expected value with cobc 3.2.

- 2026-12-30 16:13 internal-designer: design handed in, 61cc65370; docs tests green. No product code.

- 2026-12-30 16:56 internal-designer: review 1 answered, 3f72cf66e: 82 rows; every statement with an operand x kind of item x dialect tried (3,939 cells), a row for each which differs; the forms which newly stop or are newly told are listed with what to do.

- 2026-12-30 17:30 runtime-engineer: code written from 3f72cf66e, staged and not committed, as nothing ran; cargo check of cobaltite-semantics and cobaltite-cli without warning; docs, manual pages and design_cases green. Progress: code, tests, docs of all 82 rows; the unit test is left.

- 2026-12-30 18:06 runtime-engineer: review 1 answered: is_number by own_below (OWP-092), routines by size (OWP-093, 094), decimals and bytes (OWP-095), guide and page corrected. Patch against the state merged into b303try: ~/.cobaltite/scratch-moved/T1242/code/round1.patch. cargo check without warning, docs tests green, no test run.

- 2026-12-31 13:20 runtime-engineer: merged origin/main 118f80ca7 (main newer than next d1f24ca23); conflicts resolved (syntax/calls/tests/docs). Pool: semantics, interp prototypes, graph, check_for, library_routines, manual_pages green; own_part_cases and own_part_checks fail only owp-036-start: length_of_part split the part text at the first colon, inside FUNCTION NUMVAL (P (1:1)); now reads the two arithmeticExpression children (prototypes.rs).
- 2026-12-31 13:57 runtime-engineer: 77f9f00a6 fix; own_part_cases, lint own_part, micro_focus_prototypes, types green. Precheck 118f80ca7 ok (1429 s): check, clippy, rules 46, results 53984 programs / 1642 as told, tests 65+103. Code loop handed to review.
- 2026-12-31 14:26 runtime-engineer: code returned. 94365cb8f: guide en/zh/ja and design separate W(1:FUNCTION NUMVAL(Q)) (unknown before the run) from W(1:LENGTH OF P) (Cobaltite does not work it out yet, OWP-039). tests-for.py 118f80ca7 re-run on 94365cb8f: 811 passed, 0 failed (semantics 419, cli graph 284, interp 75, docs 11, lint docs 1, guide consumers 21), log selfcheck/T1242-logs/tests.log; selfcheck and task counts corrected (128/84).

## Time
- 2026-12-31 13:02 → 13:57 runtime-engineer (55 min)
- 2026-12-31 13:57 → 14:26 runtime-engineer (29 min)
- 2026-12-31 14:26 → 14:45 runtime-engineer (19 min)
- 2026-12-30 14:35 → 2026-12-30 15:08 task-investigator (T1203 and T1242 together)
- 2026-12-30 15:09 → 2026-12-30 16:13 feasibility-checker, internal-designer (T1242 and T1203 together; paused about 40 minutes)
- 2026-12-30 16:27 → 2026-12-30 16:56 internal-designer (T1242 and T1203 together)
- 2026-12-30 16:58 → 2026-12-30 17:30 runtime-engineer (T1242 and T1203 together)
- 2026-12-30 17:59 → 2026-12-30 18:06 runtime-engineer (T1242 and T1203 together)

- 2026-12-31 13:02 runtime-engineer: resume code loop; commit staged tree, merge origin/main 118f80ca7 (contains 7422a14af), run tests in pool.

- 2026-12-31 14:30 runtime-engineer: code passed. Binding notes fixed: table_elements.rs:45 in selfcheck/T1242-code.tsv; case table has 86 rows (the design had 82 before code added 4; earlier gate text said 82).
- 2026-12-31 14:45 runtime-engineer: unit loop on 94365cb8f in pool: own_part_cases ok (128 cases), own_part_checks ok (84 cases), two guide tests ok; unit-suites.log: full semantics 419, cli graph 284, interp 75, docs 11, lint docs 1, guide consumers 21 all green (0 failed); precheck main (merge-base 118f80ca7) ok 801 s: commit/text/check/clippy/rules 46/results 53984 programs 1642 as told/tests 65+103. Logs unit-tests.log, unit-suites.log, precheck-main.log.

## Where it stands
- committed on t1242-own-part: 988dba0fb code; e085c37f8 merge origin/main 118f80ca7; 77f9f00a6 length_of_part fix; 94365cb8f guide/design wording; clean.
- precheck of 77f9f00a6 against 118f80ca7: ok; 94365cb8f passed code; unit loop run and submitted.

## Result

Code loop done, in review. Merged base: origin/main 118f80ca7 (contains 7422a14af; origin/next d1f24ca23 is older, an ancestor of main).

- Code: `own_below`, `own_part`, `has_part`, `is_within_operand` in `syntax.rs`; places in types, prototypes, calls, given, uses, texts, resolve; `length_of_part` reads the two `arithmeticExpression` children.
- Tests: `own_part_cases.txt` (128 cases, three ways), `own_part_checks.txt` (84, check and lint, analyze for OWP-047/048), `own_part_pairs.tsv` (3,939 pairs), `own_part_in_the_text_of_dynamic_sql`, two unit tests in `syntax.rs`, three guide tests.
- Docs: `design/own-part.md`, `design/cases/own-part.tsv` (86 rows), `docs/{,zh/,ja/}using/other-results.md` and `lint.md` sections and rows. Compatibility tables unchanged (these forms are not rows there).
- Unit on 94365cb8f: own_part_cases (128 cases), own_part_checks (84 cases), guide tests, full semantics 419, cli graph 284, interp 75, docs 11, lint docs 1, guide consumers 21: all passed, 0 failed; full precheck against main (merge-base 118f80ca7) ok 801 s (rules 46, results 53,984 programs / 1,642 as told, tests 65+103). Logs: `unit-tests.log`, `unit-suites.log`, `precheck-main.log`.
- Precheck 77f9f00a6 against 118f80ca7: ok; check/clippy clean, rules 46, results 53,984 programs and all 1,642 changed as told, tests 65+103 passed. Returned; 94365cb8f corrects the guide/design wording (OWP-038 vs OWP-039). tests-for.py 118f80ca7 re-run on 94365cb8f: 811 passed, 0 failed. Logs: `selfcheck/T1242-logs/precheck.log`, `tests.log`, `code-red-owp-036.log`. Proof: `selfcheck/T1242-code.tsv` (whole).

## Affected

Programs with a reference modification inside a subscript or in an argument/part of a prototype CALL now behave as the plain form. Refused before, now run: OWP-001..007, 018, 020..024, 028, 030, 032, 033, 035, 036, 060..068, 092, 094. Ran by accident, now refused before the run: OWP-070..074. `check` ends with 1 where it ended with 0: OWP-013, 016, 043, 050, 052, 053, 080..088, 093, 095. Guide: `docs/using/other-results.md` and `docs/using/lint.md`, section "A reference modification within a subscript" (zh/ja too), with remedies.
- 2026-12-31 14:50 pm: T1242 unit PASSED (94365cb8f); ready to merge into next when provider work resumes.
