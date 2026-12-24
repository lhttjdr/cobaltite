---
id: T0423
title: "IF A = FLAG-88 / WHEN = FLAG-88 silently runs as IF FLAG-88"
owner: runtime-engineer
priority: high
size: S
estimate_h: 1.0
actual_min: 37
progress: 100
state: merged
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0423-relation-condition-name
branch: t0423-relation-condition-name
commits: 951027c92, 2e170df79, 93bfbe3d1
updated: 2026-12-25 03:58
depends: T0418
claims: crates/cobaltite-ir/src/conditions.rs, crates/cobaltite-interp/tests/programs.rs (one new test), docs/{,zh/,ja/}evidence/README.md (one new section, inserted before the T0406 one); review: crates/cobaltite-rules/unspecified/data.toml (UDT044), crates/cobaltite-java/src/Unspecified.java (generated), docs/{,zh/,ja/}unspecified-behaviour.md
---

## Brief

Found by reading in the T0418 review (tasks/T0418-evaluate-paren-structural.md, Log 03:10): Reader::simple returns a condition item read after a subject and an operator (flatten 'operand', conditions.rs:113-116). So `IF A = FLAG-88` runs as `IF FLAG-88`, and `EVALUATE X WHEN = FLAG-88` drops the comparison: a silent wrong result. Confirm by a program test; then refuse with the page (a condition-name is not a valid relation operand: MF LRM relation condition page, ISO 85), per dialect, or do what cobc measures for GC dialects. From the T0418 tip after its fixes.

## Time

- 2026-12-25 03:21 → 03:33 runtime-engineer (12 min)
- 2026-12-25 03:38 → 03:53 runtime-engineer (15 min)
- 2026-12-25 03:55 → 03:58 runtime-engineer (10 min)

## Log

- 2026-12-25 pm: created from T0418 review doubt.
- 2026-12-25 03:26 confirmed: new test condition_name_as_relation_object_is_refused_hrlhlhpdf60a_vi_54 against unfixed conditions.rs: lowering of `IF A = F-ON` (MF) succeeds (unwrap_err panics, programs.rs:518). cobc 3.2 measured (-std=default,mf,ibm,cobol85): `IF A = F-ON`, `WHEN = F-ON` → "invalid expression: unfinished expression"; `A = 3 OR = F-ON` and `OR NOT = F-ON` run as `OR F-ON` (operator dropped, no warning); `IF NOT A = F-ON` crashes cobc (signal).
- 2026-12-25 03:29 fix: Item::Named for a condition-name/switch read by flatten `operand`; Reader::simple refuses it when a subject or operator was read in the same simple condition (condition_name_as_object, pages per family MF/ISO1985/ISO/IBM/ACU/GC measured/others). cobc quirk `OR = C` dropping the operator not taken over (no manual; contradicts the operator). Claims widened to programs.rs and evidence README (unclaimed by running tasks; T0411/T0419 append at the end, mine inserted mid-file). programs suite 75/75 on EC2. progress 70 (code+test+docs done; full ir/interp + check + manual_pages running).
- 2026-12-25 03:33 EC2: cargo check --locked --workspace --tests 0 warnings; -p cobaltite-ir -p cobaltite-interp 29 binaries all ok (programs 75/75); -p cobaltite-rules --test manual_pages 3/3. Commit 951027c92. progress 100 (all steps done; basis: confirm, fix, test, docs, check).
- 2026-12-25 03:40 reviewer: verdict PASS with one fix to make. Diff 0634bfdf4..951027c92 merges cleanly with main (merge-tree, no conflicts). Pages checked in reference/ (MF ED 2.1 HRLHLHPDF60A operand list; ANSI 85 6.3.1.1 VI-54; IBM 4.2 LR p. 279 operand-2; ACU 8.1.3 6.3.1; HRLHLHPDF60Q). Refused at lowering, nothing runs; all 6 forms reach Reader::simple with the message. `A = 1 OR 2`, `NOT = 1 AND 2`, `A = B OR C`, `A = 1 OR [NOT] F-ON`, OSVS `X (= A OR > B)` unchanged (Object path or not stated). Finding: GC arm (conditions.rs:211) says cobc 3.2 reports "invalid expression: unfinished expression" for every form, but cobc accepts `A = 3 OR [NOT] = F-ON` / `OR > F-ON` and crashes on `IF NOT A = F-ON`; the message is false for 4 of the 6 GC forms the test pins. Doubts: switch-status branch (conditions.rs:122) untested; GC has no manual here, so arguably a T0356 unspecified point (PM chose refuse); pre-existing: after `A = 1 OR F-ON` the Reader keeps subject/operator for a later `AND = 3`, while HRLHLHPDF60Q ends the insertion at a complete simple condition.
- 2026-12-25 03:48 review fixes: merged main 518d98092. cobc 3.2 re-measured per form (88 and switch, switch off/on): takes the condition alone for 88 after an abbreviation (OR = C, OR NOT = C, AND = C, > 3 OR < C) and for a switch in every form except first-in-parentheses without subject and abbreviation in WHEN; 'unfinished expression' for 88 with subject, after a WHEN operator, first in parens without subject; signal for 88 with subject when the condition begins with NOT or '('; 'syntax error' for WHEN = 3 OR = C. New point UDT044 (data.toml, scope GC, unknown, measured cobc 3.2 condition-alone; no unguaranteed choice, so unguaranteed refuses). Other GC forms refused at every level with what cobc did (signal form: always refused, no unguaranteed choice, as nothing was measured). conditions.rs: Item::Named carries switch flag; Reader tracks evaluated/opened/abbreviated -> Form. Tests: operator_before_a_condition_name_of_gnucobol_udt044 (default, unguaranteed, measured and UDT044=measured with switch off/on, 8 always-refused forms at 3 levels), MF switch-status refusal added to the first test. Docs: unspecified-behaviour en/zh/ja (225, UDT 3, row, bullet), evidence section rewritten with anchor condition-name-relation-object-t0423. EC2 run started.
- 2026-12-25 03:53 EC2: check --workspace --tests 0 warnings; -p cobaltite-ir -p cobaltite-interp 49 result lines all ok, no FAILED; rules unspecified 19/19, manual_pages 3/3; java unspecified 2/2 (Unspecified.java regenerated, 3 rows). Commit 2e170df79. progress 100.
- 2026-12-25 03:58 reviewer (re-review 2e170df79, merge 6c0a7b397 not reviewed beyond stat): verdict MUST-FIX, one item. conditions.rs:241-243 (GC, `form.evaluated && form.abbreviated`, message "cobc 3.2 gives \"syntax error\" for an abbreviation in a WHEN") is reachable (`EVALUATE A WHEN = 3 OR = F-ON` -> abbreviatedDisjunction -> condition_about with subject; second simple has relation set) but no test reaches it: the refused list of operator_before_a_condition_name_of_gnucobol_udt044 has no WHEN abbreviation; add `WHEN = 3 OR = F-ON` and `WHEN = 3 OR = S-ON` at [], measured, unguaranteed. Otherwise OK: UDT044 toml/Java rows match (refuse/measured accept condition-alone cobc 3.2/unguaranteed refuse); unguaranteed refusing follows the registry rule (docs unspecified-behaviour l.22; precedent USQ051 measured-only); per-form messages and measured outputs (F1 T2 T3 T4 F5 T6 F7 F8 F9 FA / switch on) consistent with Form logic; MF switch branch tested, GC switch forms in accepted list; registry total on tip = 225 (UDT 3) by count of toml headers; tests/unspecified*.rs hold no total (only USQ 28/19, unchanged); docs en/zh/ja match, CJK spacing ok. Doubt: `EVALUATE A WHEN (= F-ON)` takes the first-in-parentheses message, not measured per log.

- 2026-12-25 03:58 re-review fix: cobc 3.2 measured WHEN (= F-ON), (= S-ON), (= 2): all 'unknown (signal)'. selection_in/condition_about_in pass the WHEN parentheses to the Reader; GC message for them; WHEN = 3 OR = C and WHEN (= C) with F-ON and S-ON added to the refused list (3 levels). EC2: check ir/interp 0 warnings, programs 76/76. Commit 93bfbe3d1.
## Result

Review fixes (2e170df79): GC follows cobc 3.2 per form. Where cobc takes the condition alone (88 after an abbreviation with operator; switch status in every form but first-in-parentheses-without-subject and abbreviation in WHEN), that is point UDT044 (GC, unknown, measured cobc 3.2 condition-alone): refuse default, measured runs it with a warning, unguaranteed refuses (no choice). Forms cobc refuses or stops on are refused at every level with what cobc did; `NOT A = C` (cobc signal) is always refused. Tests: operator_before_a_condition_name_of_gnucobol_udt044; MF switch-status branch in the first test. Docs: unspecified-behaviour (225, UDT 3), evidence section with anchor condition-name-relation-object-t0423, en/zh/ja. Not done (PM: separate task): `A = 1 OR F-ON AND = 3` carry-over.

Confirmed defect (test failed on the unfixed code): a condition-name read after a subject or operator was returned alone, so `IF A = F-ON`, `A = 3 OR = F-ON`, `EVALUATE A WHEN = F-ON` ran as `F-ON`. Fixed in 951027c92 (branch t0423-relation-condition-name): Item::Named in conditions.rs; Reader::simple refuses it after a subject or operator with the page per family (MF HRLHLHPDF60A, ANSI 85 6.3.1.1 VI-54, FCD 2001 8.8.4.1.1.1, IBM 4.2 LR p. 279, ACU 8.1.3 6.3.1, GC cobc 3.2 measured message, others: manuals looked up). `A = 1 OR F-ON` stays a condition of its own (HRLHLHPDF60Q), as cobc runs it. Not taken over: cobc runs `A = 3 OR [NOT] = F-ON` as `OR F-ON` (operator dropped, no warning); if the PM wants GC to follow that, it needs a measured unspecified point. Test: programs.rs condition_name_as_relation_object_is_refused_hrlhlhpdf60a_vi_54 (7 dialect settings x 6 forms + run of the valid abbreviations on GC and MF). Docs: evidence README section (en/zh/ja). No compatibility table change (refusal of invalid source).

## Notes for others
- 2026-12-25 03:20 pm: dispatched from T0418 tip 0634bfdf4.
- 2026-12-25 03:34 pm: verified report (951027c92). GC decision: keep refused (cobc drops the operator without warning and crashes on IF NOT A = F-ON; no manual; not adopted). Review dispatched.
- 2026-12-25 03:38 pm: review pass-with-fixes. Revised GC decision per policy: unspecified point, default refuse, measured follows cobc for the 3 accepted forms; IF NOT A = F-ON (cobc crash) no measured value. Message fix, switch-status test. Sent back.
- 2026-12-25 03:53 pm: fixes 2e170df79 received; quick re-review dispatched (for batch 245 if it passes in time).
- 2026-12-25 03:55 pm: quick re-review: add WHEN-abbreviation tests (+ measure WHEN (= F-ON)); sent back; PM checks the diff after.
- 2026-12-25 03:58 pm: checked 93bfbe3d1 (WHEN parentheses reach the reader; GC message for WHEN (= C) per cobc crash; tests); ready-to-merge (batch 246).
- 2026-12-25 04:06 pm: merged in batch 246, main 9f3b6692f (3292 passed, golden 3/3, NIST same, oracle 84, mq 21).
