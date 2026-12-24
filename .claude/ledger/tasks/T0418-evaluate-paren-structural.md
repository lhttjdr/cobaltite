---
id: T0418
title: "EVALUATE subject/WHEN object in parentheses; condition-reader structural refusals as internal errors"
owner: runtime-engineer
priority: high
size: S
estimate_h: 1.0
actual_min: 14
progress: 100
state: review
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0418-evaluate-paren
branch: t0418-evaluate-paren
depends: T0410 (same reader; start from its tip once ready)
claims: crates/cobaltite-ir/src/conditions.rs and its tests
commits: 04d883229
updated: 2026-12-25 03:04
---

## Brief

From the T0410 review (tasks/T0410-paren-operand-string-receiver.md Log): (1) in EVALUATE, a subject `(X)` and a WHEN object `(X)` with alphanumeric X do not go through `parenthesized_operand`, so the message has no pages and GC refuses what it accepts in IF; route them through the same check (MF point, GC rule, per-dialect pages), tests by program. (2) conditions.rs ~525-548: structural refusals that no grammar tree reaches are not refusals (.claude/rules/testing.md): make them internal errors (Err with a comment, not unreachable!, the island parser can give odd trees), one sweep over the reader. Commit green; summary-format report.

## Time

- 2026-12-25 02:50 → 03:04 runtime-engineer (14 min)

## Log

- 2026-12-25 pm: created from T0410 review; starts after T0410 is ready.
- 2026-12-25 02:50 runtime-engineer: start from ad796c346. Grammar: subject/object `(X)` parses as condition(parenthesizedCondition(conditionNameCondition X)), so it gave "X is not a condition" (also for numeric `(N)`); range operands `(X)` are arithmeticExpression and bypassed parenthesized_operand.
- 2026-12-25 02:55 runtime-engineer: cobc 3.2 measured (-std=default, mf, ibm, cobol85): EVALUATE (X) WHEN 'AB' -> S-LIT; X WHEN (Y) -> O-PAD; (A OF R) WHEN (B OF R)/NOT (B OF R) -> AB-NOT; (Z) WHEN 12 -> Z-12; (N) WHEN (Z) -> N-Z; A WHEN (A OF R) THRU (B OF R) -> RANGE. Pages: MF HRLHLHPDF903 syntax rule 6a / general rule 1c; ANSI 1985 6.13.3(6a)/6.13.4(1c) VI-85; FCD 2001 14.10.12 rule 7a; IBM 4.2 LR EVALUATE p. 356.
- 2026-12-25 03:02 runtime-engineer: commit 04d883229. EC2: check --workspace --tests 0 warnings; interp micro_focus 168 (4 ign), programs 72, micro_focus_dbcs 44; -p cobaltite-ir -p cobaltite-interp all green; cli copy_positions 3/3. Progress 100 (both brief items).

## Result

Commit 04d883229 on t0418-evaluate-paren (from T0410 tip ad796c346).

- (1) conditions.rs: `parenthesized_is_numeric` (the check of T0410, shared), `parenthesized_name` (EVALUATE subject/object `(X)`, `((X))`, `NOT (X)` read as a parenthesized condition around a non-condition name), `selection` range and plain operands through `parenthesized_operand`. Same pages per dialect, MF UDT042 (default refuse, UDT042/UDT/global unguaranteed, measured refused), GC as without parentheses. Numeric `(N)` is an arithmetic expression (was "N is not a condition"). Tests: `alphanumeric_items_in_parentheses_in_evaluate_hrlhlhpdf903` (interp micro_focus.rs: 7 places x ["", OSVS], 3 levels, measured, numeric), `alphanumeric_item_in_parentheses_in_evaluate_by_dialect_vi_85` (programs.rs: ISO85, ISO2002, IBM, FUJITSU pages; GC run = cobc output).
- (2) Internal errors (`internal()`, "internal error: ... which the grammar does not give", comment why): condition_about trailing items, Reader::simple unclosed parenthesis / object without subject or operator / subject after operator / relation without object, relation() relop without operator or unknown operator, selection range of another shape. Kept as refusals (reachable): flatten unknown word (GC XOR), flatten unknown node (omitted-argument, database, instance, contains conditions), selection `_` (ACU `WHEN = cond`).
- Docs: none changed (claims). Open, see Notes.

## Notes for others
- 2026-12-25 02:49 pm: dispatched from t0410 tip ad796c346 (codes now UDT042/UDT043).
- 2026-12-25 03:04 runtime-engineer → PM: (a) docs/evidence/README.md#mf-syntax-rule-violations-t0412 (claimed by T0413) and Note 22 of docs/dialects/compatibility-notes/README.md (en/zh/ja) should add the EVALUATE measurement (Log 02:55) and the two test names; not edited, outside claims. (b) Found, not fixed: GC `(N)` numeric in parentheses compared with an alphanumeric item (`IF (N) = Z`, `EVALUATE (N) WHEN (Z)`): cobc 3.2 says equal, Cobaltite refuses "an arithmetic expression cannot be compared with characters" (no page) — new task? (c) EC2 disk 87% (14 GB free).
- 2026-12-25 03:05 pm: verified 04d883229 (trailer, clean); review dispatched. Docs lines → T0421 (after T0413 frees docs/evidence); (N) vs alphanumeric gap → T0422. EC2 disk freed 86%→77%.
