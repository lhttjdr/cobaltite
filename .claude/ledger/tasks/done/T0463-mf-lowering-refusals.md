---
id: T0463
title: "MF syntax: refusals at lowering (BINARY(n), level 78 NEXT/START OF/LENGTH OF, COPY PREFIXING ADDRESS); ELSE/WHEN OTHER without statements; THEN for THAN"
owner: grammar-engineer
priority: high
size: L
estimate_h: 3
actual_min: 103
progress: 100
started: 2026-12-25 11:45
updated: 2026-12-25 13:32
state: merged
worktree: ../koopa-rs-t0463-mf-lowering-refusals
branch: t0463-mf-lowering-refusals
depends: 
claims: crates/cobaltite-ir (lowering refusals listed; not operands.rs until T0480 merges), grammar for ELSE/WHEN OTHER/THEN-THAN, tests, docs
commits: [c6984f931, 3376443e3, 04888a8f8, 46a4ef8e1, 10677b099, 40260a409, 741d7b10f, e5124b9f2, f5923bf63, bc5934a3e]
---

## Brief

From docs/todo.md (item group 15 in tasks/T0451-todo-cleanup.md Result). MF syntax: refusals at lowering (BINARY(n), level 78 NEXT/START OF/LENGTH OF, COPY PREFIXING ADDRESS); ELSE/WHEN OTHER without statements; THEN for THAN. Start with the todo entry and the merged task named there; research first where the manual is unclear (manual-researcher, browser search included).

## Time
- 2026-12-25 11:45 → 12:27 grammar-engineer (42 min)
- 2026-12-25 12:27 → 12:49 grammar-engineer (22 min)
- 2026-12-25 12:53 → 13:12 grammar-engineer (19 min)
- 2026-12-25 13:14 → 13:29 grammar-engineer (15 min)
- 2026-12-25 13:30 → 13:35 grammar-engineer (5 min)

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
- 2026-12-25 12:30 grammar-engineer: merged main f0f88393e (10677b099; conflicts SHA256SUMS union, Cobol.kg kept T0480 spaceBeforeRelation + THEN comment, evidence en/zh/ja both sections).
- 2026-12-25 12:44 grammar-engineer: UDT047 (78 NEXT/START OF outside LINKAGE/EXTERNAL) and UDT048 (LENGTH OF an OCCURS item) registered (data.toml, no values): semantics Constant.unknown set in after_layout, IR asks decide where the constant is used (operands.rs). Totals fixed 280 / UDT 7 (en/zh/ja). DATE-COMPILED gated %only(MF>=20 RM) (5.0 = level 20, not 19: 3.0/4.0 share 19); diagram spec GUID-B76959B4 got known lines for MF:16-19. run5: rules unspecified failed (decide with a variable code, fixed to literal codes), diagrams_of_micro_focus failed (before: accepted vs DATE-COMPILED, fixed by known lines); rest green (java micro_focus 73/73, programs 34/34). run6 (tip): all green, see Result.
- 2026-12-25 13:12 grammar-engineer: review return (3 must-fix + date) fixed in e5124b9f2: inventory UDT011 row merged into UDT046 (UDT011, UCB005 retired in data.toml/copybooks.toml), summary 529 rows / UDT 43 en/zh/ja; UDT047/048 refused with code in PICTURE/OCCURS/VALUE (semantics refuse_in_data); Java tests at default+unguaranteed; compile tests: UDT046 refusal (default+unguaranteed), program else-date-mf (empty ELSE/WHEN OTHER, DATE-COMPILED); SOURCE_DATE_EPOCH fixes the compile date, analysis records it, index cache key adds the date; todo item retagged T0505. Tests: see ec2.md 13:11 line, all green. A perl edit had corrupted constant_expressions.rs head once (caught by check, repaired before the green run).
- 2026-12-25 13:29 grammar-engineer: re-review (2 must-fix + 2 small) fixed in f5923bf63: refuse_in_data strips string literals (VALUE "W1", 88 VALUE 'L1', X".." no longer refused; test); analysis records DATE-COMPILED=<date used>, key_of gives no key when it is not today; non-numeric SOURCE_DATE_EPOCH reported (test); units.md en/zh/ja. Found: Unspecified.java lacked UDT046-048 since 04888a8f8 (cobaltite-java --test unspecified red on 04888a8f8..e5124b9f2), regenerated. Tests green, see ec2.md 13:28.
- 2026-12-25 13:32 grammar-engineer: re-review 2 (must-fix) in bc5934a3e: key_of hashes the recorded date explicitly; key_on takes the day; test checks two days without SOURCE_DATE_EPOCH (different keys, none for another day). cli check 0 warnings, index_cache 3/3.

## Result

Branch t0463-mf-lowering-refusals (from main 62c1b2e6a), 4 commits, all tested on EC2 (run4: check 0 warnings; interp, semantics, parser, rules all binaries ok; java micro_focus 72/72 + programs 34/34; COBALTITE_GOLDEN=full golden 3/3, nist 5/5).

- c6984f931: ELSE / WHEN OTHER without statements = CONTINUE (COBCH1113, HRERRHSERRN6 of ED 2.3 and 11.0); grammar also takes MF `ELSE` before the period. THEN for THAN cited (HRLHLHPDF60A, COBCH0676 HRERRHSERRHC). Pages saved to reference (README row, SHA256SUMS). Tests interp + Java. Docs: compatibility README section, evidence (en/zh/ja), todo.
- 3376443e3: DATE-COMPILED in a 78 constant = date the analysis ran, YYYYMMDD (HRLHLHPDF40R of 5.0-11.0); MF only (RM, ACU unchanged). chrono added to cobaltite-semantics (Cargo.lock). Tests interp + Java; execution.md rows en/zh/ja.
- 04888a8f8: BINARY (n) with fewer bytes -> registered point UDT046 (no value, refused at every level; interp test at default/unguaranteed/measured, Java test). COPY PREFIXING with ADDRESS: not a point, a defect: address names are Hitachi's (ADDRESSED clause, 3021-3-605-60 15.2.1 p.308), MF has none, so the copybook is now copied (parser test copy_prefixing). Docs: unspecified-behaviour rows + bullets (en/zh/ja, totals untouched per PM), inventory row, sources.md, evidence.
- 46a4ef8e1: a 78 constant with LENGTH OF / SIZE OF an item is worked out where a PICTURE needs it (`PIC X(L)`), unless the item is a group still open. Tests interp + Java; execution.md rows.
- 10677b099: merge of main f0f88393e (conflicts SHA256SUMS union; Cobol.kg kept T0480 spaceBeforeRelation + THEN comment; evidence en/zh/ja both sections).
- 40260a409: 78 NEXT/START OF outside LINKAGE/EXTERNAL -> point UDT047, LENGTH OF an item with OCCURS -> point UDT048 (data.toml, no values; refused where the constant is used, also through constants naming it; interp at default/unguaranteed/measured, Java; registry docs en/zh/ja, totals 280 / UDT 7, inventory, evidence; todo entry removed).
- 741d7b10f: DATE-COMPILED in a 78 constant %only(MF>=20 RM): strict mode flags it before 5.0 (level 20; 3.0 and 4.0 are level 19); parser test micro_focus_date_compiled_in_a_constant_from_5_0_hrlhlhpdf40r; spec GUID-B76959B4 known lines for MF:16-19; overview regenerated (mf.md en/zh/ja, known 4 -> 6); execution.md rows.
- Tested: tip 741d7b10f (run6: check 0 warnings; parser, rules, ir, interp, semantics all binaries ok; java micro_focus 73/73, programs 34/34; COBALTITE_GOLDEN=full golden 3/3, nist 5/5). Never run alone: the trees of c6984f931, 04888a8f8, 46a4ef8e1, 10677b099, 40260a409 (each a subset of a tested tree; 3376443e3 ran alone in run2).
- e5124b9f2 (review fixes): UDT047/UDT048 also refused with their code where a PICTURE, OCCURS or VALUE clause uses the constant; Java tests at default and unguaranteed; compiled tests (UDT046 refusal at default and unguaranteed; else-date-mf runs empty ELSE / WHEN OTHER and DATE-COMPILED compiled = run); inventory UDT011 merged into UDT046, UDT011 and UCB005 retired; counts 529 / UDT 43.
- DATE-COMPILED and analysis JSON: the date is not in the CFG/DFD graph, but a constant's value is in the definitions detail (and lengths can depend on it), so the incremental cache key includes it: the analysis records SOURCE_DATE_EPOCH as an input only where a constant uses DATE-COMPILED, and index_cache key_of then adds the compile date (SOURCE_DATE_EPOCH if set, else today). Tests fix the date with SOURCE_DATE_EPOCH=1735084800 (2024-12-25 UTC).
- f5923bf63 (re-review): literals are not taken for constant names in PICTURE/OCCURS/VALUE; the date used (DATE-COMPILED=<date>) is in read.variables and key_of gives no key for another day; a non-numeric SOURCE_DATE_EPOCH is reported; Unspecified.java regenerated (was missing UDT046-048, so cobaltite-java --test unspecified was red from 04888a8f8 to e5124b9f2). Tested tip: f5923bf63; then bc5934a3e (key hashes the date; cli index_cache 3/3).

Open: todo item "prototype or method with data but without the header of its section" retagged to T0505. Compiled: UDT046, empty ELSE / WHEN OTHER and DATE-COMPILED tested (cli compile); UDT047/048 compiled only through the shared IR and semantics, not by a compile test.

## Notes for others
- 2026-12-25 11:43 pm: priority -> high (user rule 2026-12-25: bugs and valid MF/Pro*COBOL code refused are high).
- 2026-12-25 11:44 pm: dispatched as high (user rule 11:43).
- 2026-12-25 12:07 grammar-engineer -> PM: T0463 needs (a) docs/unspecified-behaviour.md (+zh/ja) and docs/unspecified-inventory.tsv, claimed by T0361, for three new UDT points (BINARY(n) with fewer bytes, 78 NEXT/START OF outside LINKAGE/EXTERNAL, LENGTH OF an OCCURS item in a 78); (b) crates/cobaltite-parser/src/preprocessing/copy_include.rs, claimed by T0480, for COPY PREFIXING with ADDRESS. Either release after those merge, or allow adding only the UDT rows.
- 2026-12-25 12:02 pm: (a) allowed: append 3 UDT rows only, totals reconciled at merge (T0361 edits same files); (b) copy_include.rs allowed (T0480 does not edit it).
- 2026-12-25 12:27 grammar-engineer -> PM: only one UDT row was needed (UDT046); PREFIXING ADDRESS became a fix instead of a point (no UCB row). Remaining two 78 points need crates/cobaltite-ir/src/operands.rs after T0480 merges.
- 2026-12-25 12:27 pm: 6/8 done (4 commits verified by report); told operands.rs free (T0480 merged); last 2 points + DATE-COMPILED<5.0 added.
- 2026-12-25 12:49 pm: 741d7b10f verified; review dispatched. Prototype/method-without-section-header todo item -> T0505.
- 2026-12-25 12:54 pm: review must-fix (inventory UDT011/UCB005 stale; UDT047/048 not decided in data division; Java non-default + compiled tests). Plus DATE-COMPILED determinism / indexer cache key. Sent back.
- 2026-12-25 13:12 pm: e5124b9f2 verified; re-review sent.
- 2026-12-25 13:13 pm: re-review must-fix (refuse_in_data matches string literals -> valid code refused; units.md key contract not updated). Sent back with 2 small date items.
- 2026-12-25 13:29 pm: f5923bf63 verified (clean tree; earlier tips red on java unspecified, merge tip only); re-review sent to a1854281a27e87511.
- 2026-12-25 13:30 pm: re-review: 1 must-fix (index_cache.rs:127-131 DATE-COMPILED date not hashed into key) sent back to ac1bdd95d6a961ddd; else pass.
- 2026-12-25 13:32 pm: bc5934a3e verified (index_cache.rs only, date hashed, key_on with day param); reviewer said pass after this item. ready-to-merge (merge tip only). Optional doubts left: continued literal in without_literals; SOURCE_DATE_EPOCH left set in tests.
- 2026-12-25 13:43 merge agent: merged tip bc5934a3e in batch 259, full-merge4 green (259 binaries 3492/0, golden 3/3, NIST Java 384/387/386, compiled 392/403/403, oracle 98, mq 21); copy_include.rs conflict with T0484 (has_word dropped, basis_not_taken kept), UDT 7, inventory 542 rows; main cd52e41c3 pushed.
- 2026-12-25 13:44 pm: merged in batch 259 (main cd52e41c3), closed.
