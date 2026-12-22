---
id: T0228
title: MF DBSPACE"MIXED" (HRCDRHCDIR2J): SPACE comparisons in interp, LLVM and Java
owner: runtime-engineer
priority: 1
size: S
estimate_h: 1.0
actual_min: 90
progress: 100
started: 2026-12-22 23:07
state: merged
worktree: ../koopa-rs-t0228-mf-dbspace-mixed
branch: t0228-mf-dbspace-mixed
depends: [T0217]
claims: [interp/llvm/java comparison of SPACE figurative]
evidence: [tasks/T0217-mf-directives-b3-late-initial.md Result (what is left and why); tasks/done/T0198-*.md, T0199-*.md audit rows]
commits: [0c29b4005]
updated: 2026-12-23 00:12
---

## Brief

Left over from T0217. New SPACE comparisons in all three back ends (Java by its own implementation, cross-checked); EBCDIC stays refused.

## Time
- 2026-12-22 23:07 → 23:41 runtime-engineer (34 min)
- 2026-12-22 23:42 → 23:50 runtime-engineer (8 min)
- 2026-12-22 23:58 → 2026-12-23 00:01 runtime-engineer (3 min)
- 2026-12-22 23:48 → 23:57 reviewer (9 min)
- 2026-12-23 00:01 → 00:04 reviewer (3 min, delta re-review)
- 2026-12-23 00:04 → 00:11 runtime-engineer (7 min)

## Log

- 2026-12-22 pm: created from T0217 Open.
- 2026-12-22 23:07 runtime-engineer: started; read HRCDRHCDIR2J (VC 11.0 ja), T0217 Result, T0199 audit row.
- 2026-12-22 23:23 runtime-engineer: design: runtime `compare_mixed` (Mixed{space, defined}); IR `Condition::MixedTexts` from `Lowerer::texts`, defined only for =/NOT = in IF/EVALUATE/PERFORM UNTIL of data items (alnum, PIC G/N) with SPACE or each other; elsewhere (literals, SEARCH, level 88, ordering) a result that differs from the general rule is a run-time fault (Fault::MixedSpaces); CHARSET"EBCDIC" and DBSPACE-setting directives after MIXED refused in options.rs. Runtime, IR, interp, LLVM (`cbl_compare_mixed`), Java (`Cobol.compareMixed`) written. Progress 45 (code of 5 parts done; tests, docs left). Size: S looks like M; remaining ~1.5 h.
- 2026-12-22 23:40 runtime-engineer: tests written: runtime `mixed_spaces_hrcdrhcdir2j`; options.rs `micro_focus_dbspace_mixed_hrcdrhcdir2j`; mf_directives row DBSPACE → Accepted, counts [65, 32, 180]; interp micro_focus_dbcs.rs `dbspace_mixed_comparisons_hrcdrhcdir2j`, `dbspace_mixed_refusals_hrcdrhcdir2j`, `nodbspace` updated (MIXED pads as DBSPACE); Java micro_focus.rs `dbspace_mixed_hrcdrhcdir2j`, reports.rs `hard_pages_of_micro_focus_hrcdrhcdir5t`; compile tests `dbspace-mixed-mf.cbl` (+args, shows), `rwhardpage-hardpg1-mf.cbl`, `rwhardpage-hardpg2-mf.cbl`.
- 2026-12-22 23:42 runtime-engineer: session restarted; worktree intact (20 files), continued.
- 2026-12-22 23:48 runtime-engineer: docs en/zh/ja: compatibility.md (DBCS section, counts 180/32/65, partly-refused table row removed, audit notes, RWHARDPAGE tests line), evidence.md (new section #dbspace-mixed with search record; local reference, docs.rocketsoftware.com page is script-only). Nothing compiled (box down). Progress 90 (code, tests, docs done; EC2 run and commit left). Actual size M (74 min vs 60 estimated).
- 2026-12-22 23:50 runtime-engineer: state blocked: waits for the EC2 round (commands in Result), then commit.

- 2026-12-22 23:57 reviewer: pre-review of the uncommitted diff (read only, nothing compiled). Matches HRCDRHCDIR2J (3 rules, IF/EVALUATE/PERFORM UNTIL, EBCDIC undefined). Every Condition/Fault match updated (interp, LLVM, Java texts/data/nest/searching, IR show/undefined/searching); Lowerer and Settings literals complete; LLVM declare and cbl_compare_mixed have the same 12 params; Java Cobol.compareMixed mirrors compare_mixed for single-byte texts; cross-check via check_groups_by + java_failures; counts 65/32/180 match the table; en/zh/ja in step, anchors exist, CJK spacing ok; no #[test] stolen. No compile error found by reading.
- 2026-12-22 23:57 reviewer: finding 1 (changes needed, behaviour vs docs): compare_mixed refuses whenever mixed-equal differs from the general order, also where the relation gives the same answer: X >= SPACE or X <= SPACE (and THRU) with X = x"208140208140" is true by both rules but stops with MIXED_SPACES. docs/compatibility.md:1257 (and zh/ja 823) say it stops only where the result differs; dbspace_mixed_refusals_hrcdrhcdir2j pins the THRU case as a refusal. Either pass the relation (refuse only if relation.holds(order) != relation.holds(Equal); runtime, interp, native, LLVM, Java together) or reword the docs to "where the order differs".
- 2026-12-22 23:57 reviewer: finding 2 (test gap): new MixedTexts rewrite in crates/cobaltite-ir/src/searching.rs:229-238 (SEARCH ALL) and serial SEARCH WHEN (undefined) have no test, though the docs list SEARCH among the refusals. LLVM path of PIC G/N (pairs) is not in a compile test (only interp).
- 2026-12-22 23:57 reviewer: doubts: (a) moves.rs mixed_equal/mixed_spaces: plain group of odd length vs PIC G/N item (allowed by national.rs:492) with an equal prefix leaves an odd rest of the DBCS side -> Fault::DbcsHalfSpace (padding message) where compare already said not equal; (b) is_alphanumeric (conditions.rs ~681) takes category Alphanumeric only, not PIC A or alphanumeric-edited, for "英数字" - safe (undefined only refuses where it differs), but say so in docs.
- 2026-12-23 00:01 runtime-engineer: review changes done. (1) option a: `compare_mixed(.., holds)` stops only where relation.holds(order) != relation.holds(Equal); new `relation_holds(code, order)` (codes 0..5); interp passes the relation; `cbl_compare_mixed` gets a 13th i32 relation code (emit.rs `relation_code`, declare updated); Java `compareMixed(..., int relation)` + `holds`. Note: by that rule `X <= SPACE` with x"208140208140" still stops (general false, equal true); `X >= SPACE`, `SPACE <= X`, THRU run; tests pin that. (2) interp `dbspace_mixed_refusals_hrcdrhcdir2j`: SEARCH ALL (found, not found, refused) and serial SEARCH (found, refused); Java cross-check gets >=, <=, THRU, SEARCH ALL, SEARCH and 3 more refusals; compile test `dbspace-mixed-mf.cbl` gets DBCS"3", a PIC N(2) item = SPACE by pairs, and X >= SPACE. (3) doubt a: the general `compare_dbcs` already refuses an odd group against PIC G/N (padding half a DBCS space) with or without MIXED, before the rules of MIXED are asked; `mixed_spaces` now gives false for an odd rest instead of its own fault; runtime test pins both. (4) docs en/zh/ja: relation rule with examples, SEARCH, and "only category alphanumeric counts as 英数字; PIC A and alphanumeric-edited keep the general rule". Still uncompiled.
- 2026-12-23 00:03 reviewer: delta re-review (read only, nothing compiled): pass. Finding 1 fixed: relation code 0..5 (Less, LessOrEqual, Equal, NotEqual, GreaterOrEqual, Greater) is the same in runtime relation_holds (moves.rs), interp (relation.holds), LLVM declare (13 params) and emit relation_code, native cbl_compare_mixed (13th u32), Java texts.rs position list and Cobol.holds; Java negation inverts the relation, which leaves holds(order)!=holds(Equal) unchanged. X <= SPACE with x"208140208140" stopping matches the rule (PM confirmed). Finding 2 tests added (interp SEARCH ALL/serial, Java cross-check, compile test). Doubt a resolved (mixed_spaces false on odd rest; compare refuses first). Nothing new found.
- 2026-12-23 00:11 runtime-engineer: EC2 (t0228-mf-dbspace-mixed): cargo check --workspace --tests 0 warnings; runtime mixed_spaces 1/1; rules lib micro_focus_db 2/2, mf_directives+manual_pages 2/2; ir lib ok; interp micro_focus_dbcs 39/39, micro_focus 159/159 (4 ignored), reports 11/11; java micro_focus dbspace_mixed 1/1, reports hard_pages 1/1; cli compile compiled_programs_do_what_run_does ok (no Skipped). Committed 0c29b4005. target/tmp removed. Progress 100 (all steps of the brief, tests green).

## Result
Commit 0c29b4005 on t0228-mf-dbspace-mixed (green on EC2, see log 00:11; 35 files).
Done: DBSPACE"MIXED" accepted (HRCDRHCDIR2J). Runtime `compare_mixed`/`mixed_equal`/`Mixed`, `Fault::MixedSpaces` + `MIXED_SPACES`; IR `Condition::MixedTexts` via `Lowerer::texts` (+ `with_mixed`, `mixed_defined`), SEARCH ALL keeps it; interp; LLVM `cbl_compare_mixed` (emit.rs + native); Java `Cobol.compareMixed` (own implementation). Defined: =/NOT = in IF/EVALUATE/PERFORM UNTIL, data item (alnum/group/refmod, PIC G/N not edited) with SPACE or another data item. Other comparisons (order, THRU, literal, level 88, SEARCH, functions) run by the general rule and stop with MIXED_SPACES only where the page's rules make them equal and the relation then gives another answer (after review: relation passed to compare_mixed, codes 0..5). Refused: with CHARSET"EBCDIC" (either order), a DBSPACE-setting directive (NCHAR"2", SAA, JAPANESE, …) after MIXED, unknown code page. DBSPACE/NODBSPACE after it turn it off. Padding = DBSPACE (system space).
Also: Java and LLVM tests of RWHARDPAGE output (T0217 review gap).
Watch at merge: T0229 also edits options.rs and may change the mf_directives counts; DBSPACE edits are separate (take_dbcs, dbspace_by, is_mixed, the DBSPACE effect line, one new unit test, the Settings field).

EC2 commands (ec2.sh t0228-mf-dbspace-mixed '...'), all --locked --no-fail-fast; grep FAILED|panicked|error:|overflow|signal:
- cargo check --locked --workspace --tests   (fix new warnings; first build, nothing compiled yet)
- cargo test --locked --no-fail-fast -p cobaltite-runtime --lib mixed_spaces
- cargo test --locked --no-fail-fast -p cobaltite-rules --lib micro_focus_db
- cargo test --locked --no-fail-fast -p cobaltite-rules --test mf_directives --test manual_pages
- cargo test --locked --no-fail-fast -p cobaltite-ir --lib
- cargo test --locked --no-fail-fast -p cobaltite-interp --test micro_focus_dbcs --test micro_focus --test reports
- cargo test --locked --no-fail-fast -p cobaltite-java --test micro_focus -- dbspace_mixed
- cargo test --locked --no-fail-fast -p cobaltite-java --test reports -- hard_pages
- cargo test --locked --no-fail-fast -p cobaltite-cli --test compile compiled_programs_do_what_run_does
Then commit in the worktree (trailer Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>), including the new apps/cobaltite-cli/tests/compile/{dbspace-mixed-mf,rwhardpage-hardpg1-mf,rwhardpage-hardpg2-mf}.* files.

## Notes for others
- 2026-12-22 pm: also add a Java and LLVM test of the MF RWHARDPAGE output (T0217 delta review: only interp hard_pages_of_micro_focus covers it).
- 2026-12-22 23:07 pm: dispatched (box down). Shares options.rs with the other task only by separate entries.

- 2026-12-22 pm: note for merge: T0229 also edits crates/cobaltite-rules/src/options.rs (CICS/OpenESQL parts, not DBSPACE); it does not change mf_directives.rs counts. Merge T0228 first. (src: tasks/T0229-openesql-cics-options.md)
- 2026-12-23 pm: commit 0c29b4005 verified; X <= SPACE stopping confirmed correct by the relation rule. ready-to-merge (first in batch 204).
- 2026-12-23 00:15 merge-204: merged in batch 204 (no conflicts), full merge test green (check 0 warnings; 212 binaries 2663 passed 0 failed; golden full ok; NIST Java 380/383/382, compiled 392/403/403); main ba9b42ad1 pushed.
- 2026-12-23 pm: merged in batch 204 (main ba9b42ad1, pushed); 2663 passed, golden full, NIST unchanged.
