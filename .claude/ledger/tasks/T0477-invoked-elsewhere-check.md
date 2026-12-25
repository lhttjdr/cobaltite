---
id: T0477
title: "MF check: INVOKED in an ordinary program, an IS PROTOTYPE prototype, or a method of a non-external class"
owner: grammar-engineer
priority: medium
size: S
estimate_h: 1.5
actual_min: 10
progress: 60
started: 2026-12-25 10:47
finished:
state: waiting-for-box
worktree: ../koopa-rs-t0477-invoked-elsewhere
branch: t0477-invoked-elsewhere
depends: T0476
claims: crates/cobaltite-semantics (INVOKED checks, ids.rs), its tests, cobaltite-interp/cobaltite-java tests (INVOKED), apps/cobaltite-cli/tests/unspecified.rs, docs using/json.md + oo-micro-focus.md en/zh/ja
evidence:
  - Enterprise Developer 2.1 HRLHLHOOXT08 (Method Interface Definition), syntax rule 1
  - Enterprise Developer 2.1 HRLHLHDPF602 (PROCEDURE DIVISION header, format 2 only in call prototypes)
commits: []
updated: 2026-12-25 10:57
---

## Brief

From T0476 (tasks/T0476-invoked-as-point.md, Open): check still accepts INVOKED outside an external class's method interface (ordinary program, IS PROTOTYPE prototype, method of a non-external class). HRLHLHOOXT08 allows it only in a method interface nested in an external class. Decide per manual (error vs registered point), test at the place, Java/run alike, docs en/zh/ja.

## Time
- 2026-12-25 10:47 → 10:57 grammar-engineer (10 min)

## Log

- 2026-12-25 09:51 pm: created from T0476's notes.
- 2026-12-25 10:47 grammar-engineer: started in worktree (branch at 22795f23a); box down, code first.
- 2026-12-25 10:50 grammar-engineer: read HRLHLHOOXT08 (ED 2.1 en) whole: syntax rule 1 "A method interface definition must be nested within an external class"; no reader comments on the page. HRLHLHDPF602: format 2 only in call prototypes, no INVOKED. Decision: an error of the program (a stated rule broken), not a registered point; UCA017 stays only for call prototypes (IS EXTERNAL), where DSLANG.CPY gives real use.
- 2026-12-25 10:53 grammar-engineer: code: invoked.rs `elsewhere` gives a Sure issue with the new ID check.objects.invoked-place (ids.rs, json.md en/zh/ja) at the phrase for every unit that is neither a call prototype nor a method of an external class (program, function, IS PROTOTYPE program/function prototype, method of a non-external class or of none). A Sure issue makes lowering fail (cobaltite-ir lower.rs check()), so run and Java refuse before anything runs.
- 2026-12-25 10:55 grammar-engineer: tests written (not yet run): semantics tests/invoked.rs invoked_outside_a_method_of_an_external_class_is_an_error_hrlhlhooxt08 (program, IS PROTOTYPE, non-external class method with and without <SELF>, levels default/unguaranteed/measured; external class negative; no INVOKED negative); interp micro_focus.rs invoked_outside_a_method_of_an_external_class_is_refused_before_running_hrlhlhooxt08; java micro_focus.rs invoked_outside_a_method_of_an_external_class_is_refused_as_by_run_hrlhlhooxt08; cli unspecified.rs invoked_in_an_ordinary_program_is_an_error_for_check_run_and_java_hrlhlhooxt08 (check text+JSON 4:12, run/java exit 1, no "RAN" output, default and unguaranteed). Docs: oo-micro-focus.md en/zh/ja paragraph. No .kg/lexer change. Compatibility version tables: no row affected (a refusal of an invalid program, no support change).
- 2026-12-25 10:57 grammar-engineer: box stopped; nothing compiled or committed (no red commits). Changes uncommitted in the worktree. Progress 60% = code+tests+docs written, EC2 check/tests and commit left. Remaining ~0.5 h with the box.

## Result

Not committed yet: waiting for the box. Uncommitted in the worktree: crates/cobaltite-semantics/src/{invoked.rs,ids.rs}, crates/cobaltite-semantics/tests/invoked.rs, crates/cobaltite-interp/tests/micro_focus.rs, crates/cobaltite-java/tests/micro_focus.rs, apps/cobaltite-cli/tests/unspecified.rs, docs/{,zh/,ja/}using/json.md, docs/{,zh/,ja/}dialects/compatibility/oo-micro-focus.md.

To run on EC2: `cargo check --locked --workspace --tests`; `cargo test --locked --no-fail-fast -p cobaltite-semantics --test invoked`; `-p cobaltite-interp --test micro_focus invoked_`; `-p cobaltite-java --test micro_focus invoked_`; `-p cobaltite-cli --test unspecified --test json`; `-p cobaltite-rules --test manual_pages --test docs_contents`. No grammar change, so no golden full needed.

## Notes for others
- 2026-12-25 09:57 pm: from T0476 review: run executes an ordinary MF program with INVOKED in its header (missing refusal) - priority within this task. Source: tasks/T0476-invoked-as-point.md
- 2026-12-25 10:47 pm: dispatched code-first (box down; user 09:36 "派").
- 2026-12-25 10:57 grammar-engineer: blocked on the box (stopped). Claims extension used: tests in crates/cobaltite-interp/tests/micro_focus.rs, crates/cobaltite-java/tests/micro_focus.rs, apps/cobaltite-cli/tests/unspecified.rs (run/Java refusal tests, as the brief asks) and docs/*/using/json.md (ID table). Side note: crates/cobaltite-parser/tests/micro_focus/xml.cbl has INVOKED in a method of a non-external class (parse-only test, unaffected; not changed, outside claims).
- 2026-12-25 10:56 pm: code written uncommitted (12 files), waiting for box; claims extension confirmed (no overlap with T0471/T0479/T0480).
