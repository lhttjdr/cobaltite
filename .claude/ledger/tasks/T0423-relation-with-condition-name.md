---
id: T0423
title: "IF A = FLAG-88 / WHEN = FLAG-88 silently runs as IF FLAG-88"
owner: runtime-engineer
priority: high
size: S
estimate_h: 1.0
actual_min: 12
progress: 100
state: review
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0423-relation-condition-name
branch: t0423-relation-condition-name
commits: 951027c92
updated: 2026-12-25 03:34
depends: T0418
claims: crates/cobaltite-ir/src/conditions.rs, crates/cobaltite-interp/tests/programs.rs (one new test), docs/{,zh/,ja/}evidence/README.md (one new section, inserted before the T0406 one)
---

## Brief

Found by reading in the T0418 review (tasks/T0418-evaluate-paren-structural.md, Log 03:10): Reader::simple returns a condition item read after a subject and an operator (flatten 'operand', conditions.rs:113-116). So `IF A = FLAG-88` runs as `IF FLAG-88`, and `EVALUATE X WHEN = FLAG-88` drops the comparison: a silent wrong result. Confirm by a program test; then refuse with the page (a condition-name is not a valid relation operand: MF LRM relation condition page, ISO 85), per dialect, or do what cobc measures for GC dialects. From the T0418 tip after its fixes.

## Time

- 2026-12-25 03:21 → 03:33 runtime-engineer (12 min)

## Log

- 2026-12-25 pm: created from T0418 review doubt.
- 2026-12-25 03:26 confirmed: new test condition_name_as_relation_object_is_refused_hrlhlhpdf60a_vi_54 against unfixed conditions.rs: lowering of `IF A = F-ON` (MF) succeeds (unwrap_err panics, programs.rs:518). cobc 3.2 measured (-std=default,mf,ibm,cobol85): `IF A = F-ON`, `WHEN = F-ON` → "invalid expression: unfinished expression"; `A = 3 OR = F-ON` and `OR NOT = F-ON` run as `OR F-ON` (operator dropped, no warning); `IF NOT A = F-ON` crashes cobc (signal).
- 2026-12-25 03:29 fix: Item::Named for a condition-name/switch read by flatten `operand`; Reader::simple refuses it when a subject or operator was read in the same simple condition (condition_name_as_object, pages per family MF/ISO1985/ISO/IBM/ACU/GC measured/others). cobc quirk `OR = C` dropping the operator not taken over (no manual; contradicts the operator). Claims widened to programs.rs and evidence README (unclaimed by running tasks; T0411/T0419 append at the end, mine inserted mid-file). programs suite 75/75 on EC2. progress 70 (code+test+docs done; full ir/interp + check + manual_pages running).
- 2026-12-25 03:33 EC2: cargo check --locked --workspace --tests 0 warnings; -p cobaltite-ir -p cobaltite-interp 29 binaries all ok (programs 75/75); -p cobaltite-rules --test manual_pages 3/3. Commit 951027c92. progress 100 (all steps done; basis: confirm, fix, test, docs, check).

## Result

Confirmed defect (test failed on the unfixed code): a condition-name read after a subject or operator was returned alone, so `IF A = F-ON`, `A = 3 OR = F-ON`, `EVALUATE A WHEN = F-ON` ran as `F-ON`. Fixed in 951027c92 (branch t0423-relation-condition-name): Item::Named in conditions.rs; Reader::simple refuses it after a subject or operator with the page per family (MF HRLHLHPDF60A, ANSI 85 6.3.1.1 VI-54, FCD 2001 8.8.4.1.1.1, IBM 4.2 LR p. 279, ACU 8.1.3 6.3.1, GC cobc 3.2 measured message, others: manuals looked up). `A = 1 OR F-ON` stays a condition of its own (HRLHLHPDF60Q), as cobc runs it. Not taken over: cobc runs `A = 3 OR [NOT] = F-ON` as `OR F-ON` (operator dropped, no warning); if the PM wants GC to follow that, it needs a measured unspecified point. Test: programs.rs condition_name_as_relation_object_is_refused_hrlhlhpdf60a_vi_54 (7 dialect settings x 6 forms + run of the valid abbreviations on GC and MF). Docs: evidence README section (en/zh/ja). No compatibility table change (refusal of invalid source).

## Notes for others
- 2026-12-25 03:20 pm: dispatched from T0418 tip 0634bfdf4.
- 2026-12-25 03:34 pm: verified report (951027c92). GC decision: keep refused (cobc drops the operator without warning and crashes on IF NOT A = F-ON; no manual; not adopted). Review dispatched.
