---
id: T0463
title: "MF syntax: refusals at lowering (BINARY(n), level 78 NEXT/START OF/LENGTH OF, COPY PREFIXING ADDRESS); ELSE/WHEN OTHER without statements; THEN for THAN"
owner: grammar-engineer
priority: high
size: L
estimate_h: 3
actual_min: 42
progress: 75
started: 2026-12-25 11:45
updated: 2026-12-25 12:27
state: review
worktree: ../koopa-rs-t0463-mf-lowering-refusals
branch: t0463-mf-lowering-refusals
depends: 
claims: crates/cobaltite-ir (lowering refusals listed; not operands.rs until T0480 merges), grammar for ELSE/WHEN OTHER/THEN-THAN, tests, docs
commits: [c6984f931, 3376443e3, 04888a8f8, 46a4ef8e1]
---

## Brief

From docs/todo.md (item group 15 in tasks/T0451-todo-cleanup.md Result). MF syntax: refusals at lowering (BINARY(n), level 78 NEXT/START OF/LENGTH OF, COPY PREFIXING ADDRESS); ELSE/WHEN OTHER without statements; THEN for THAN. Start with the todo entry and the merged task named there; research first where the manual is unclear (manual-researcher, browser search included).

## Time
- 2026-12-25 11:45 → 12:27 grammar-engineer (42 min)

## Log

- 2026-12-25 08:22 pm: created from T0451's list of open todo items without a task (user: every todo item needs a task).
- 2026-12-25 11:45 grammar-engineer: started in worktree (main 62c1b2e6a); reading todo entry (docs/todo.md "Syntax of Micro Focus") and the lowering refusals.

- 2026-12-25 12:00 grammar-engineer: evidence found: COBCH1113 "Imperative statement missing - CONTINUE assumed" (HRERRHSERRN6, ED 2.3 and 11.0) settles ELSE/WHEN OTHER without statements; THEN for THAN is HRLHLHPDF60A (2.3 U2, 11.0) + COBCH0676 (HRERRHSERRHC). Pages saved to reference (README row, SHA256SUMS). Grammar: ELSE without statements also before the period (MF). Tests interp+Java; docs compatibility README + evidence en/zh/ja; todo trimmed.
- 2026-12-25 12:05 grammar-engineer: DATE-COMPILED in a level 78 constant implemented (HRLHLHPDF40R of 5.0-11.0: date compilation started, YYYYMMDD) in cobaltite-semantics constant_expressions (chrono dep added; Cargo.lock to come back from EC2); tests interp+Java; execution.md rows en/zh/ja. Claims extended to crates/cobaltite-semantics/src/{constant_expressions,build}.rs + Cargo.toml (no running task claims them).
- 2026-12-25 12:06 grammar-engineer: points (BINARY(n) fewer bytes, 78 NEXT/START OF outside LINKAGE/EXTERNAL, LENGTH OF an OCCURS item) need rows in docs/unspecified-behaviour.md (+zh/ja, inventory tsv): claimed by T0361 (review) -> wait for its merge (Notes for others). COPY PREFIXING ADDRESS is in crates/cobaltite-parser/src/preprocessing/copy_include.rs (T0480 claim) -> after T0480 merges. LENGTH OF in a PICTURE needs layout during the build (semantics) -> next session. Progress 35% (2 of the 7 constructs done + evidence for a 3rd; basis: constructs of the title).

- 2026-12-25 12:08 grammar-engineer: run1 (EC2, worktree at commit-1 state): check --workspace --tests 0 warnings; interp+semantics+parser all binaries ok; java micro_focus ok; rules manual_pages/docs_contents/unspecified ok; COBALTITE_GOLDEN=full golden + nist (release) ok. Committed c6984f931 (ELSE/WHEN OTHER/THEN).
- 2026-12-25 12:10 grammar-engineer: run2: check 0 warnings (Cargo.lock +chrono for semantics copied back); interp+semantics all ok; java micro_focus+programs ok; parser dialects ok. Committed 3376443e3 (DATE-COMPILED).
- 2026-12-25 12:12 grammar-engineer: PM allowed UDT rows + copy_include.rs. BINARY(n) fewer bytes -> point UDT046 (no value, refused at every level) at lower.rs, Java refuses via IR; tests interp (default, unguaranteed, measured) + Java. PREFIXING ADDRESS: not a point but a defect: address names are Hitachi's, defined only by ADDRESSED (3021-3-605-60 15.2.1 p.308), which MF lacks -> refusal removed, copybook copied (parser test copy_prefixing); docs sources.md + evidence en/zh/ja. 78 NEXT/START OF and LENGTH OF OCCURS points wait for operands.rs (T0480 running). Progress 60% (5 of 8 constructs: ELSE, WHEN OTHER, THEN, DATE-COMPILED, PREFIXING; BINARY(n) registered).

- 2026-12-25 12:24 grammar-engineer: run4 (all changes): check --workspace --tests 0 warnings; interp+semantics all ok (incl. udt046 at default/unguaranteed/measured, length_of_an_item_in_a_picture, date_compiled); java micro_focus 72/72, programs 34/34; parser all ok; rules all ok (rerun manual_pages/docs_contents/unspecified after doc edits: ok); COBALTITE_GOLDEN=full golden 3/3, nist 5/5. LENGTH OF an item in a PICTURE implemented (semantics build.rs with_lengths_of_items: tentative layout of the items so far, undone after). Commits 04888a8f8 (UDT046 + PREFIXING ADDRESS), 46a4ef8e1 (LENGTH OF in PICTURE). Progress 75% (6 of 8 constructs; 2 left: 78 NEXT/START OF outside LINKAGE/EXTERNAL and LENGTH OF an OCCURS item as points, need operands.rs after T0480).

## Result

Branch t0463-mf-lowering-refusals (from main 62c1b2e6a), 4 commits, all tested on EC2 (run4: check 0 warnings; interp, semantics, parser, rules all binaries ok; java micro_focus 72/72 + programs 34/34; COBALTITE_GOLDEN=full golden 3/3, nist 5/5).

- c6984f931: ELSE / WHEN OTHER without statements = CONTINUE (COBCH1113, HRERRHSERRN6 of ED 2.3 and 11.0); grammar also takes MF `ELSE` before the period. THEN for THAN cited (HRLHLHPDF60A, COBCH0676 HRERRHSERRHC). Pages saved to reference (README row, SHA256SUMS). Tests interp + Java. Docs: compatibility README section, evidence (en/zh/ja), todo.
- 3376443e3: DATE-COMPILED in a 78 constant = date the analysis ran, YYYYMMDD (HRLHLHPDF40R of 5.0-11.0); MF only (RM, ACU unchanged). chrono added to cobaltite-semantics (Cargo.lock). Tests interp + Java; execution.md rows en/zh/ja.
- 04888a8f8: BINARY (n) with fewer bytes -> registered point UDT046 (no value, refused at every level; interp test at default/unguaranteed/measured, Java test). COPY PREFIXING with ADDRESS: not a point, a defect: address names are Hitachi's (ADDRESSED clause, 3021-3-605-60 15.2.1 p.308), MF has none, so the copybook is now copied (parser test copy_prefixing). Docs: unspecified-behaviour rows + bullets (en/zh/ja, totals untouched per PM), inventory row, sources.md, evidence.
- 46a4ef8e1: a 78 constant with LENGTH OF / SIZE OF an item is worked out where a PICTURE needs it (`PIC X(L)`), unless the item is a group still open. Tests interp + Java; execution.md rows.

Open (split): (1) 78 NEXT/START OF outside LINKAGE/EXTERNAL and (2) LENGTH OF an item with OCCURS -> points of the registry, asked where the constant is used in crates/cobaltite-ir/src/operands.rs (wait for T0480 to merge). (3) todo item "prototype or method with data but without the header of its section" (not in this task's title, still under T0463 in todo). (4) For T0464: DATE-COMPILED in a constant is drawn from 5.0 only (not in 2.3 U2, 3.0, 4.0 HRLHLHPDF40R), the grammar takes it at every MF level. Compiled back end not tested for these (no MF compiled harness); behaviour comes from the shared IR.

## Notes for others
- 2026-12-25 11:43 pm: priority -> high (user rule 2026-12-25: bugs and valid MF/Pro*COBOL code refused are high).
- 2026-12-25 11:44 pm: dispatched as high (user rule 11:43).
- 2026-12-25 12:07 grammar-engineer -> PM: T0463 needs (a) docs/unspecified-behaviour.md (+zh/ja) and docs/unspecified-inventory.tsv, claimed by T0361, for three new UDT points (BINARY(n) with fewer bytes, 78 NEXT/START OF outside LINKAGE/EXTERNAL, LENGTH OF an OCCURS item in a 78); (b) crates/cobaltite-parser/src/preprocessing/copy_include.rs, claimed by T0480, for COPY PREFIXING with ADDRESS. Either release after those merge, or allow adding only the UDT rows.
- 2026-12-25 12:02 pm: (a) allowed: append 3 UDT rows only, totals reconciled at merge (T0361 edits same files); (b) copy_include.rs allowed (T0480 does not edit it).
- 2026-12-25 12:27 grammar-engineer -> PM: only one UDT row was needed (UDT046); PREFIXING ADDRESS became a fix instead of a point (no UCB row). Remaining two 78 points need crates/cobaltite-ir/src/operands.rs after T0480 merges.
- 2026-12-25 12:27 pm: 6/8 done (4 commits verified by report); told operands.rs free (T0480 merged); last 2 points + DATE-COMPILED<5.0 added.
