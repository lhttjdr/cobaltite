---
id: T0463
title: "MF syntax: refusals at lowering (BINARY(n), level 78 NEXT/START OF/LENGTH OF, COPY PREFIXING ADDRESS); ELSE/WHEN OTHER without statements; THEN for THAN"
owner: grammar-engineer
priority: high
size: L
estimate_h: 3
actual_min: 0
progress: 35
started: 2026-12-25 11:45
updated: 2026-12-25 12:06
state: running
worktree: ../koopa-rs-t0463-mf-lowering-refusals
branch: t0463-mf-lowering-refusals
depends: 
claims: crates/cobaltite-ir (lowering refusals listed; not operands.rs until T0480 merges), grammar for ELSE/WHEN OTHER/THEN-THAN, tests, docs
---

## Brief

From docs/todo.md (item group 15 in tasks/T0451-todo-cleanup.md Result). MF syntax: refusals at lowering (BINARY(n), level 78 NEXT/START OF/LENGTH OF, COPY PREFIXING ADDRESS); ELSE/WHEN OTHER without statements; THEN for THAN. Start with the todo entry and the merged task named there; research first where the manual is unclear (manual-researcher, browser search included).

## Time
- 2026-12-25 11:45 → (open) grammar-engineer

## Log

- 2026-12-25 08:22 pm: created from T0451's list of open todo items without a task (user: every todo item needs a task).
- 2026-12-25 11:45 grammar-engineer: started in worktree (main 62c1b2e6a); reading todo entry (docs/todo.md "Syntax of Micro Focus") and the lowering refusals.

- 2026-12-25 12:00 grammar-engineer: evidence found: COBCH1113 "Imperative statement missing - CONTINUE assumed" (HRERRHSERRN6, ED 2.3 and 11.0) settles ELSE/WHEN OTHER without statements; THEN for THAN is HRLHLHPDF60A (2.3 U2, 11.0) + COBCH0676 (HRERRHSERRHC). Pages saved to reference (README row, SHA256SUMS). Grammar: ELSE without statements also before the period (MF). Tests interp+Java; docs compatibility README + evidence en/zh/ja; todo trimmed.
- 2026-12-25 12:05 grammar-engineer: DATE-COMPILED in a level 78 constant implemented (HRLHLHPDF40R of 5.0-11.0: date compilation started, YYYYMMDD) in cobaltite-semantics constant_expressions (chrono dep added; Cargo.lock to come back from EC2); tests interp+Java; execution.md rows en/zh/ja. Claims extended to crates/cobaltite-semantics/src/{constant_expressions,build}.rs + Cargo.toml (no running task claims them).
- 2026-12-25 12:06 grammar-engineer: points (BINARY(n) fewer bytes, 78 NEXT/START OF outside LINKAGE/EXTERNAL, LENGTH OF an OCCURS item) need rows in docs/unspecified-behaviour.md (+zh/ja, inventory tsv): claimed by T0361 (review) -> wait for its merge (Notes for others). COPY PREFIXING ADDRESS is in crates/cobaltite-parser/src/preprocessing/copy_include.rs (T0480 claim) -> after T0480 merges. LENGTH OF in a PICTURE needs layout during the build (semantics) -> next session. Progress 35% (2 of the 7 constructs done + evidence for a 3rd; basis: constructs of the title).

## Result

## Notes for others
- 2026-12-25 11:43 pm: priority -> high (user rule 2026-12-25: bugs and valid MF/Pro*COBOL code refused are high).
- 2026-12-25 11:44 pm: dispatched as high (user rule 11:43).
- 2026-12-25 12:07 grammar-engineer -> PM: T0463 needs (a) docs/unspecified-behaviour.md (+zh/ja) and docs/unspecified-inventory.tsv, claimed by T0361, for three new UDT points (BINARY(n) with fewer bytes, 78 NEXT/START OF outside LINKAGE/EXTERNAL, LENGTH OF an OCCURS item in a 78); (b) crates/cobaltite-parser/src/preprocessing/copy_include.rs, claimed by T0480, for COPY PREFIXING with ADDRESS. Either release after those merge, or allow adding only the UDT rows.
