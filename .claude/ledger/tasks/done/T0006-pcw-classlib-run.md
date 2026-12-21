---
id: T0006
title: "Execute the 76 Personal COBOL 1.1 class library sources"
owner: runtime-engineer
state: merged
priority: high
size: L
estimate_h: 7
actual_min: 95
progress: 60
started: 2026-12-21
finished:
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0006-pcw-run
branch: t0006-pcw-run
depends: []
claims:
  - crates/cobaltite-interp/src/objects.rs
  - crates/cobaltite-interp/src/objects/**
  - crates/cobaltite-interp/src/lib.rs (log what you touch)
  - crates/cobaltite-interp/tests/pcw*
  - crates/cobaltite-interp/tests/objects.rs
  - crates/cobaltite-semantics/src/{build,inherited,resolve}.rs
  - crates/cobaltite-ir/** (OO lowering only; log what you touch)
  - docs/todo.md section "Executing whole programs of the references"
  - docs/{,zh/,ja/}compatibility.md: MF OO cells only if support changes
evidence: []
commits: [7fa39e136, 883668306, c4e1bf3eb, 257dbff16, d6bd4e162, ce7a08788]
updated: 2026-12-22 01:00
---

## Brief

todo.md "Executing whole programs of the references" 1: compile and execute the 76 sources in reference/micro-focus/personal-cobol-1.1 as Micro Focus OO programs with `run`, with expected results in tests. Today they are only cited as evidence. Micro Focus: top priority.

### PM additions (2026-12-21 22:50)

State now: all 76 sources parse; `run` gives 194 messages (see Log). Steps left: (2) run them without refusals, by cause, in the order of todo.md "Executing whole programs of the references"; (3) expected results in tests citing the PCW 1.1 source file names. The 17 `oops...` routines stay refused. An older session left 120 uncommitted lines on 2026-12-20 in C:/Users/lhttjdr/Workspace/koopa-rs-pcw-run (713 commits behind main; semantics build/inherited/resolve.rs, interp tests/objects.rs): read `git -C ../koopa-rs-pcw-run diff`, port what main still lacks, do not commit there. Commit each green step separately. If after about 4 active hours step 2 is not near done, stop at a green commit, set progress and report the remaining causes with an estimate. EC2: starting the Spot box for this round is approved by the user (2026-12-21). Register in ../ec2.md; `box.sh status` first, the box may already be up for another task; do not take it down while another "In use" line exists. Done = tests naming the manual page ID; docs en/zh/ja; compatibility.md rows if support changes; `cargo check --locked --tests` shows no new warnings for the crates touched; committed with trailer `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`; never commit red. Report in the format of .claude/rules/handoffs.md.

## Time

- not recorded: done outside the ledger by earlier sessions (before the ledger was in use); excluded from calibration
- 2026-12-21 22:47 → 23:53 runtime-engineer (66 min)
- 2026-12-22 00:03 → 00:18 runtime-engineer (15 min)
- 2026-12-21 23:54 → 2026-12-22 00:04 reviewer (10 min)
- 2026-12-22 00:47 → 00:48 reviewer (4 min)

## Log

- 2026-12-21 pm: entered from docs/todo.md
- 2026-12-21 22:30 pm: backfilled from batch 186 (main 2bd51970e), done by sessions outside the ledger: $SET lines of the class library at MF:OC4.1 (7fa39e136, pcw-directives); level-78 constants of the class object, also WITH DATA (883668306, pcw-classlib); methods without DATA DIVISION headers (c4e1bf3eb, pcw-guibase). All 76 sources parse; `run` gives 194 messages, 1212 before.
- 2026-12-21 22:30 pm: progress 33% = 1 of 3 steps of the brief (parse all: done; run without refusals; expected results in tests). What is left, by cause, is in docs/todo.md "Executing whole programs of the references"; the 17 `oops…` routines stay refused (no manual names them).
- 2026-12-21 22:50 pm: estimated and dispatched (see PM additions)
- 2026-12-21 22:47 runtime-engineer: started in koopa-rs-t0006-pcw-run (main 2bd51970e)
- 2026-12-21 23:11 runtime-engineer: old diff of koopa-rs-pcw-run checked: its constants-of-class-object part is in main (883668306); its `base_constants` (Base data without base.cbl in the run) is not needed, as base.cbl runs first; nothing ported. Baseline at MF:OC4.1 --rules MF (the code's level): 441 messages (597 at default MF). Commit 257dbff16: NEXT - START OF in one record (constant_expressions.rs, unclaimed by anyone, touched for this), method typedefs before the class's (build.rs), SAME AS qualifier index fix; tests pcw.rs 2/2, interp objects+micro_focus 124+81 ok, semantics all ok, manual_pages ok, check --workspace --tests no warnings. Tally 441 -> 98. compatibility.md (en/zh/ja) level-78 row updated. progress 50% (98 of 441 messages left; step 3 not started).
- 2026-12-21 23:49 runtime-engineer: commit d6bd4e162: WITH DATA from the native Base (ported the idea of the old pcw-run diff: base_constants, transitive via a marker node) ; source of Dependent/Base in the run wins (interp + native, mirrored); asArray/asOrderedCollection of sets with <=1 element (runtime + Java Cobol.java for parity); S9(9) COMP-5 RETURNING into unsigned 4-byte binary (runtime). Touched outside claims (none claimed by running tasks): constant_expressions.rs (earlier), cobaltite-runtime/src/objects.rs, cobaltite-native/src/objects.rs, cobaltite-java/src/Cobol.java (1 line), apps/cobaltite-cli/tests/compile/oo-dependent-source-mf*. Tests: pcw.rs 4/4 (with COBALTITE_PCW on EC2: 5 PCW classes run with drivers: delegate, recurset, text, event, dependnt; 98 refusals pinned), interp+runtime+semantics+native all ok (44+ binaries), java objects 74/74, cli compile 7/7, manual_pages ok, check --workspace --tests clean. progress 60% (step 2: 98/441 left; step 3: 5 classes executed + whole-library refusal list pinned).
- 2026-12-21 23:53 runtime-engineer: stopped at green d6bd4e162 for review; remaining causes need work outside the claims (backends) or are refusals without a manual; estimate of what is left: 8-10 h (below). progress 60% kept.

- 2026-12-22 00:04 reviewer: verdict: changes requested (small): logic and cited evidence sound; missing Java not-yet listing, no Java test for the Cobol.java change, no test for the SAME AS fix, PCW tests skip in merge runs; see Notes for others.
- 2026-12-22 00:18 runtime-engineer: review fixes, commit ce7a08788. (2) Java implemented: dependent() only for the library Dependent (objects.rs), giveInteger accepts GIVES_WHOLE when >= 0 (Cobol.java); test dependent_of_the_run_pcw. (3) fixture oo-unordered-one-mf (Bag/ValueSet/IdentitySet asArray/asOrderedCollection with 0/1 element, size into X(4) COMP-5, compareTo -1 refused): interp micro_focus_unordered_with_one_element_or_none_pcw pins output, cli compile runs it native, java unordered_with_one_element_or_none_pcw. (4) SAME AS: qualifiers only exist for SAME AS, which item_called resolves in the current program only, so the item/file mix-up cannot happen with qualifiers; the old panic came from indexing self.p.items[source] for a USAGE type of an outer program even without qualifiers. Files now taken from the same program as items for consistency; test types_of_the_program_around_lrclan (semantics typedef.rs). (5) todo.md Done text removed; executed classes moved to compatibility.md (en/zh/ja). Doubts: negative into unsigned now has its own refusal message (Rust+Java); twice-typedef asserts TYPES_SEVERAL; pcw.rs comments fixed. Tests (EC2): semantics typedef 17/17, interp pcw 4/4 (COBALTITE_PCW set) + objects 85/85, runtime+semantics+interp 44 binaries ok, java objects 76/76, cli compile 7/7, manual_pages ok, check --workspace --tests 0 warnings.

- 2026-12-22 00:48 reviewer: re-review of ce7a08788: findings 2-5 resolved, verdict approve (ready-to-merge from the review side). Checked: Java parent Kind via class_named and dependent() only for the library Dependent; giveInteger GIVES_WHOLE (unsigned, scale 0) matches Rust SHAPE_BINARY (no decimals) and both refuse a negative with the same text; oo-unordered-one-mf runs in interp (pinned), native (compile test) and Java; owner's SAME AS reasoning holds (qualifiers only via item_called, always the current program; the old panic was self.p.items[source] evaluated before the qualifier filter for a USAGE type of an outer program, which types_of_the_program_around_lrclan now pins); TYPES_SEVERAL asserted; todo.md Done text gone; docs en/zh/ja agree, CJK spacing ok. Still open for the PM: finding 1 (PCW tests skip in merge runs, COBALTITE_PCW not set on EC2). Base-source path in Java is tested only indirectly, as the docs say.

- 2026-12-22 00:49 pm: re-review of ce7a08788 approved; ready-to-merge (batch 188). Finding 1 (PCW skipped at merge) → T0105

- 2026-12-22 01:00 pm: merged in batch 188, main 947c9d18e pushed

## Result

Step 1 done earlier; step 2: `run` messages at MF:OC4.1 --rules MF 441 -> 98 (commits 257dbff16, d6bd4e162); step 3: 5 classes executed with drivers and expected output (delegate, recurset, text, event, dependnt), all 98 remaining messages pinned in crates/cobaltite-interp/tests/pcw/library-refusals.txt (test class_library_refusals_pcw; COBALTITE_PCW_UPDATE=1 rewrites it). Tests skip with "Skipped" when the PCW sources are absent (COBALTITE_PCW, else reference/ of the checkout or main checkout).

Left, by cause (98), with estimates:
- class initialization code (format-2 class PROCEDURE DIVISION) cannot see class-object data or SELF: 25; opclap, opfwin (SE 4.0 SP2) say it should; needs interp + native + Java: ~4 h
- REMAINDER refusals: 12; needs a runtime check in IR/backends: ~1.5 h
- object references as data via CALL "oops..." RETURNING: 11; stay refused (17 oops routines, no manual)
- RETURNING items whose address is set (e.g. callback.cbl SET ADDRESS OF blockeval TO ADDRESS OF ooreturnptr): 15; no manual found yet: ~2 h incl. search
- guibase WINAPI calls and EXIT PROGRAM in methods: 13; likely stay refused
- small causes (class names as operands, HASHVALUE, ref-mod out of range, classes not in CLASS-CONTROL, WITH DATA of scrollbr/picx32, OBJECTDELETED): ~12; ~2 h

## Notes for others

- Java (cobaltite-java): still uses the library Dependent when dependnt.cbl is in the run, and still refuses S9(9) COMP-5 RETURNING into an unsigned 4-byte item; interp and native accept both (d6bd4e162, docs/compatibility.md says so).
- Class initialization code with class-object data and SELF needs a design across interp, native and Java (opclap, opfwin).
- REMAINDER refusals in the class library need a runtime check in cobaltite-ir and the backends.
- Touched outside claims (unclaimed at the time): cobaltite-semantics/src/constant_expressions.rs, cobaltite-runtime/src/objects.rs, cobaltite-native/src/objects.rs, cobaltite-java/src/Cobol.java (1 line), apps/cobaltite-cli/tests/compile/oo-dependent-source-mf*.
- Review 2026-12-22 (reviewer), branch t0006-pcw-run 257dbff16 d6bd4e162. Confirmed, most severe first:
  1. PCW tests never run in merge batches: box.sh sync drops reference/ (box.sh:75) and full-merge3.sh sets no COBALTITE_PCW, so class_library_classes_run_pcw and class_library_refusals_pcw print Skipped and pass; the 5 pinned outputs and the 98-line pin are unchecked at merge. PM: put a copy on EC2 and set COBALTITE_PCW in the merge script (and grep Skipped).
  2. Java parity not listed: Java still takes the built-in Dependent/Base when their source is in the run and refuses S9(9) COMP-5 RETURNING into an unsigned 4-byte item. Only compatibility.md and this file say so; no not-yet entry in crates/cobaltite-java/tests (oo-dependent-source-mf is not run in Java) and no docs/todo.md item (design.md rule).
  3. Cobol.java:7321 (asArray/asOrderedCollection with <=1 element) has no Java test; micro_focus_unordered_with_one_element_pcw is interpreter-only. asArray, Bag and ValueSet with <=1 element are untested in every back end.
  4. build.rs:1081-1101 SAME AS qualifier fix (items of the type's program, not the current one) has no test of its own; the old code walked self.p.items with an id of another program (wrong qualifier resolved, or index panic). Only the skipped PCW pin covers it. The same mismatch remains for `file` (self.p.files labelled with `program`): doubt.
  5. docs/todo.md keeps resolved "Done:" text (level-78, NEXT - START OF, typedefs, classes executed) inside the open item; minor.
  Doubts: inherited.rs base_constants also applies when base.cbl is in the run but after the class (was refused per 15.2.1; data equal, so low risk); synthetic dataOfBase child added to the parse tree; give_integer message for a negative into unsigned says "is not described so"; pcw.rs:153-162 comments say "of the run" where "of the class library" is meant; types test "twice" checks a downstream message, not TYPES_SEVERAL; library-refusals.txt pins current output (incl. diagnostics such as EXIT PROGRAM in methods): a tally, not expected behaviour.
  Checked fine: HRLHLHOOXT07 text ("contents ... placed in the identifier"); base.cbl lines 30-39 and 160 (only the two 78s); text.cbl and dependnt.cbl give the pinned outputs; constant offsets only +/- within one record, the rest refused and tested; no stolen #[test]; en/zh/ja consistent, CJK spacing ok; trailers ok; no Cargo change; no vendor comparison.
