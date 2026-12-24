---
id: T0418
title: "EVALUATE subject/WHEN object in parentheses; condition-reader structural refusals as internal errors"
owner: runtime-engineer
priority: high
size: S
estimate_h: 1.0
actual_min: 26
progress: 100
state: merged
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0418-evaluate-paren
branch: t0418-evaluate-paren
depends: T0410 (same reader; start from its tip once ready)
claims: crates/cobaltite-ir/src/conditions.rs and its tests
commits: 04d883229, bd336cd8d (merge main be5c393f4), 0634bfdf4, 09b1743e1
updated: 2026-12-25 03:27
---

## Brief

From the T0410 review (tasks/T0410-paren-operand-string-receiver.md Log): (1) in EVALUATE, a subject `(X)` and a WHEN object `(X)` with alphanumeric X do not go through `parenthesized_operand`, so the message has no pages and GC refuses what it accepts in IF; route them through the same check (MF point, GC rule, per-dialect pages), tests by program. (2) conditions.rs ~525-548: structural refusals that no grammar tree reaches are not refusals (.claude/rules/testing.md): make them internal errors (Err with a comment, not unreachable!, the island parser can give odd trees), one sweep over the reader. Commit green; summary-format report.

## Time

- 2026-12-25 02:50 → 03:04 runtime-engineer (14 min)
- 2026-12-25 03:10 → 03:19 runtime-engineer (9 min, review fix)
- 2026-12-25 03:05 → 03:11 reviewer (6 min)
- 2026-12-25 03:21 → 03:24 reviewer (3 min, re-review)

## Log

- 2026-12-25 pm: created from T0410 review; starts after T0410 is ready.
- 2026-12-25 02:50 runtime-engineer: start from ad796c346. Grammar: subject/object `(X)` parses as condition(parenthesizedCondition(conditionNameCondition X)), so it gave "X is not a condition" (also for numeric `(N)`); range operands `(X)` are arithmeticExpression and bypassed parenthesized_operand.
- 2026-12-25 02:55 runtime-engineer: cobc 3.2 measured (-std=default, mf, ibm, cobol85): EVALUATE (X) WHEN 'AB' -> S-LIT; X WHEN (Y) -> O-PAD; (A OF R) WHEN (B OF R)/NOT (B OF R) -> AB-NOT; (Z) WHEN 12 -> Z-12; (N) WHEN (Z) -> N-Z; A WHEN (A OF R) THRU (B OF R) -> RANGE. Pages: MF HRLHLHPDF903 syntax rule 6a / general rule 1c; ANSI 1985 6.13.3(6a)/6.13.4(1c) VI-85; FCD 2001 14.10.12 rule 7a; IBM 4.2 LR EVALUATE p. 356.
- 2026-12-25 03:02 runtime-engineer: commit 04d883229. EC2: check --workspace --tests 0 warnings; interp micro_focus 168 (4 ign), programs 72, micro_focus_dbcs 44; -p cobaltite-ir -p cobaltite-interp all green; cli copy_positions 3/3. Progress 100 (both brief items).
- 2026-12-25 03:10 reviewer: verdict MUST-FIX (tests only). 04d883229 code is correct: EVALUATE subject/object/NOT/nested/range `(X)` reach UDT042 (default refuse; UDT042, UDT, global unguaranteed; measured refused) and per-dialect pages; GC as cobc; numeric `(N)` as an expression. Tried to reach each new internal() from grammar trees (Cobol.kg relationCondition 9185, relationObject 9218, abbreviatedNegation, object 5940, rangeExpression 5974, relop; files.rs:971 START relop): none reachable. Must-fix: the refusals kept as reachable have no test reaching them (testing.md): flatten unknown word conditions.rs:95 (GC `IF A = 1 XOR B = 2`), flatten unknown node :141 (omittedArgumentCondition `IF X IS OMITTED`, database/instance/contains conditions), selection `_` :522 (ACU `WHEN = A > B`, Cobol.kg 5958); no test in the repo has these. Their messages are bare `not supported: <text>` with no page or what was looked up. Nits: :125 signCondition without arithmeticExpression is unreachable (Cobol.kg 9149) but still unsupported(), missed by the sweep; internal() duplicates syntax::unsupported's truncation (could live in syntax.rs). Doubt, pre-existing, not this diff: Reader::simple returns an Item::Condition read after Subject+Relation, so `IF A = FLAG-88` (88-level after an explicit relop; flatten 'operand' :113-116) runs as `IF FLAG-88`, likewise `EVALUATE X WHEN = FLAG-88`: silent wrong result, suggest a task. Docs (Note 22, evidence, compat table) deferred to T0421, not counted.

- 2026-12-25 03:19 runtime-engineer: review fix 0634bfdf4 (after merging main be5c393f4, bd336cd8d). XOR: error citing GnuCOBOL Manual 3.2-dev App. B p. 65 ("XOR ... No") + cobc 3.2 message (measured: 'XOR' is a reserved word, but isn't supported, -std default/mf/ibm). omittedArgument (HRLHLHPDF60L; FCD 8.8.4.1.7), instanceCondition (HRLHLHPDF60M), containsCondition (GUID-CF8F85BD), databaseCondition (3021-3-605-60 19.1.2 (12)) refused with pages; other words/kinds internal. ACU `WHEN = cond` implemented per ACUCOBOL-GT 8.1.3 pp. 6-221..6-223 (rules 9b, 2b) instead of refused; selection `_` internal. signCondition nit internal; internal() in syntax.rs. Tests: programs.rs conditions_refused_where_read_appendix_b_p65_hrlhlhpdf60l (GC XOR, GC+MF OMITTED, Hitachi database), equals_before_a_condition_of_acu_p_6_221; micro_focus.rs instance_of_and_contains_are_refused_hrlhlhpdf60m. EC2: check 0 warnings; -p cobaltite-ir -p cobaltite-interp all green (programs 74, micro_focus 171); cli copy_positions 3/3.

- 2026-12-25 03:24 reviewer: re-review of bd336cd8d..0634bfdf4, verdict MUST-FIX (one citation). The XOR page is wrong: GnuCOBOL Manual 3.2-dev (reference/gnucobol/gnucobol-manual.pdf) has "XOR No" on printed p. 64 (PDF p. 69, header "Appendix B: Reserved Words 64"); p. 65 has ZEROS and B.2. Error text conditions.rs:98-99, comment :95-97, the programs.rs test comment and the test name conditions_refused_where_read_appendix_b_p65_* say p. 65: change to p. 64. Verified correct: cobc 3.2 measured here prints "'XOR' is a reserved word, but isn't supported"; XOR comes only from Cobol.kg:8990 %only(GC) and is refused before running. OMITTED / INSTANCE OF / CONTAINS / database: messages with pages, each page exists in reference/ (HRLHLHPDF60L/60M, GUID-CF8F85BD in ED 11.0; Hitachi 3021-3-605-60 19.1.2 (12) on pp. 372-373, checked), each reached by a program test. simpleCondition (Cobol.kg:8996) has no other kinds, so the internal arm holds. ACU: ACUCOBOL-GT 8.1.3 pp. 6-221..6-223 read: obj-phrase "[=] cond-obj", SR 2 (conditional expression), SR 9b (only against TRUE, FALSE or a conditional subject), GR 1c/2b (truth values the same); `is(self.condition(n)?)` does exactly that (TRUE: c, FALSE: not c, condition: equivalence, value subject: error); expected GT / NOT FALSE / SAME are right; Cobol.kg:5958 needs arithmeticExpression relop after =, so WHEN = X stays a partial expression. Selection `_` and signCondition arms internal; internal() in syntax.rs sharing shortened(). Hitachi test borrowing GC run rules: OK. No other findings.

- 2026-12-25 03:27 runtime-engineer: re-review fix: XOR page p. 65 -> p. 64 (conditions.rs comment + message, programs.rs comment, test renamed conditions_refused_where_read_appendix_b_p64_hrlhlhpdf60l). EC2: check 0 warnings, test 1/1. Time 3 min.

## Result

Commit 04d883229 on t0418-evaluate-paren (from T0410 tip ad796c346).

- (1) conditions.rs: `parenthesized_is_numeric` (the check of T0410, shared), `parenthesized_name` (EVALUATE subject/object `(X)`, `((X))`, `NOT (X)` read as a parenthesized condition around a non-condition name), `selection` range and plain operands through `parenthesized_operand`. Same pages per dialect, MF UDT042 (default refuse, UDT042/UDT/global unguaranteed, measured refused), GC as without parentheses. Numeric `(N)` is an arithmetic expression (was "N is not a condition"). Tests: `alphanumeric_items_in_parentheses_in_evaluate_hrlhlhpdf903` (interp micro_focus.rs: 7 places x ["", OSVS], 3 levels, measured, numeric), `alphanumeric_item_in_parentheses_in_evaluate_by_dialect_vi_85` (programs.rs: ISO85, ISO2002, IBM, FUJITSU pages; GC run = cobc output).
- (2) Internal errors (`internal()`, "internal error: ... which the grammar does not give", comment why): condition_about trailing items, Reader::simple unclosed parenthesis / object without subject or operator / subject after operator / relation without object, relation() relop without operator or unknown operator, selection range of another shape. Kept as refusals (reachable): flatten unknown word (GC XOR), flatten unknown node (omitted-argument, database, instance, contains conditions), selection `_` (ACU `WHEN = cond`).
- Review fix 0634bfdf4: the refusals that stayed reachable now cite their pages and have program tests (GC XOR as an error per the GnuCOBOL manual and cobc; OMITTED, INSTANCE OF, managed CONTAINS, Hitachi database). ACU `WHEN = cond` is executed (ACUCOBOL-GT 8.1.3 pp. 6-221..6-223). The rest are internal errors.
- Docs: none changed (claims; docs are deferred to T0421). Open, see Notes.

## Notes for others
- 2026-12-25 02:49 pm: dispatched from t0410 tip ad796c346 (codes now UDT042/UDT043).
- 2026-12-25 03:04 runtime-engineer → PM: (a) docs/evidence/README.md#mf-syntax-rule-violations-t0412 (claimed by T0413) and Note 22 of docs/dialects/compatibility-notes/README.md (en/zh/ja) should add the EVALUATE measurement (Log 02:55) and the two test names; not edited, outside claims. (b) Found, not fixed: GC `(N)` numeric in parentheses compared with an alphanumeric item (`IF (N) = Z`, `EVALUATE (N) WHEN (Z)`): cobc 3.2 says equal, Cobaltite refuses "an arithmetic expression cannot be compared with characters" (no page) — new task? (c) EC2 disk 87% (14 GB free).
- 2026-12-25 03:05 pm: verified 04d883229 (trailer, clean); review dispatched. Docs lines → T0421 (after T0413 frees docs/evidence); (N) vs alphanumeric gap → T0422. EC2 disk freed 86%→77%.
- 2026-12-25 03:09 pm: review must-fix (tests for 3 kept refusals + nits) sent back to the author. FLAG-88 doubt → T0423.
- 2026-12-25 03:20 pm: verified 0634bfdf4; re-review dispatched. Follow-ups: MF OMITTED / INSTANCE OF implementable → T0426.
- 2026-12-25 03:24 pm: re-review must-fix (p.65→p.64) sent back; PM checks the diff after.
- 2026-12-25 03:26 pm: checked 09b1743e1 (page fix only); ready-to-merge, sent to batch 244.
- 2026-12-25 03:33 pm: merged in batch 244, main 518d98092 (3276 passed, golden 3/3, NIST same, oracle 84, mq 21).
