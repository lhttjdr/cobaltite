---
id: T0239
title: "MF 3.2 NCHAR extension in the grammar: JAPANESE class condition from level 10; INITIALIZE REPLACING NCHAR/JAPANESE"
owner: grammar-engineer
priority: high (MF 3.2J downstream, user 2026-12-23)
size: S
estimate_h: 0.4
actual_min: 24
progress: 100
started: 2026-12-23 02:13
finished: 2026-12-23 02:35
state: merged
worktree: ../koopa-rs-t0239-mf32-nchar-grammar
branch: t0239-mf32-nchar-grammar
depends: []
claims: [crates/cobaltite-grammars/kg/Cobol.kg (class condition ~9085, categoryName ~6400) and their tests, crates/cobaltite-ir/src/strings.rs (INITIALIZE lowering), crates/cobaltite-interp/tests/micro_focus_dbcs.rs, crates/cobaltite-parser/tests/micro_focus.rs, crates/cobaltite-parser/tests/diagrams/mf/GUID-30277FCB-*.ebnf, docs/{,zh/,ja/}compatibility.md NCHAR section, docs/{,zh/,ja/}evidence.md, docs/todo.md]
evidence: [tasks/T0238-mf-3-2j-research.md Result (gap 1, 2); docs/dialect-versions.md#cobol-32-and-32j and docs/evidence.md#mf-cobol-32j on branch t0238-mf-3-2j-research]
commits: [ea06577e5, e571f9b81]
updated: 2026-12-23 02:45
---

## Brief

The JAPANESE class condition is allowed only from MF level 19 (Cobol.kg:9085) but belongs to the NCHAR extension since 3.2 (HP reprint Additional Topics ch. 6, additional-topics-49.htm; Net Express 5.0 lhedbc0u). INITIALIZE ... REPLACING NCHAR/JAPANESE is missing from categoryName (~6400; HRLHLHEDBC0W). Fix both with tests naming the pages, golden full, semantics/interp if they execute; docs en/zh/ja, compatibility.

## Time

- 2026-12-23 02:13 → 02:22 grammar-engineer (9 min)
- 2026-12-23 02:22 → 02:26 reviewer (4 min, pre-review)
- 2026-12-23 02:24 → 02:26 grammar-engineer (2 min, PM review changes)
- 2026-12-23 02:29 → 02:35 grammar-engineer (6 min, EC2 tests and commit)
- 2026-12-23 02:38 → 02:45 grammar-engineer (7 min, batch 208 red fix)

## Log

- 2026-12-23 pm: created from T0238 gaps; dispatched (box down: write uncommitted, pre-review, test in the next round).
- 2026-12-23 02:16 grammar-engineer: evidence: additional-topics-49.htm (HP MPE/iX 5.0 = MF COBOL 3.2) has class test JAPANESE and INITIALIZE NCHAR/JAPANESE with the syntax rule "not together, nor with DBCS or NATIONAL"; same text in NE 5.0 lhedbc0u/lhedbc0w and ED 2.1 en HRLHLHEDBC0U/0W. JAPANESE (reserved from level 1) and NCHAR (from 5) are in words/mf/OC4.1 and MPE5.0, so `IS JAPANESE` at MF:10..18 did not parse before. Cumulative Changes 12.0 p. 76 says "new and updated" class tests in 2.3U1, no contradiction.
- 2026-12-23 02:18 grammar-engineer: with only the grammar change, REPLACING NCHAR would parse but cobaltite-ir would silently ignore it (replacement() looked only for DBCS/NATIONAL): fixed in strings.rs (under NCHAR select NCHAR/JAPANESE; syntax-rule error; alphanumeric literal after BY goes by MOVE so it is converted per HRLHLHEDBC0Y). Claims extended to strings.rs and the tests (no running task claims them).
- 2026-12-23 02:20 grammar-engineer: diagram spec GUID-30277FCB says before: flagged for 2.1-2.3 (MF:16-18); JAPANESE is now taken there, so two `known: ... | MF:16,MF:17,MF:18 flagged (sourced)` lines (HRLHLHEDBC0U of en 2.1). Partial levels are not counted in the MF_STRICT table (compatibility footnote 4), so its numbers should not change; to confirm on EC2.
- 2026-12-23 02:22 grammar-engineer: all written, uncommitted (box down). progress 80% (code, tests, docs done; EC2 run + commit left).

- 2026-12-23 02:25 reviewer (pre-review, read-only, not built): PASS with two suggested changes. Checked: additional-topics-49.htm ("An additional classtest, JAPANESE"; "NCHAR and JAPANESE may not be specified together or in conjunction with DBCS or NATIONAL"; "causes data items of category NCHAR to be initialized") matches the Cobol.kg gates and strings.rs:132-137, 196-203, 734-738. PIC G cannot coexist with NCHAR (national.rs:81), so under NCHAR every Kind::Dbcs(Some) is of category NCHAR and replacement() is right. Back ends: no new IR op (Fill/Move as for the existing NCHAR MOVE); Java refuses NCHAR items (cobaltite-java/src/lib.rs:248). known: lines justified (before: covers MF:16-18; "flagged (sourced)" = another page of the level has it). todo item removed, conclusion in compatibility.md en/zh/ja; CJK spacing OK. No compile errors seen (error() takes impl Into<String>; the closure does not borrow self).
  - Suggest 1 (silent no-op): without the NCHAR directive, REPLACING NCHAR/JAPANESE parses (MF>=10) and lowers to nothing, as category() never yields NCHAR; USAGE NCHAR without the directive is refused (national.rs:255, HRLHLHEDBC01/HRCDRHCDIR4J). Refuse REPLACING NCHAR/JAPANESE when !settings.nchar with the same pages, plus a refused() test line.
  - Suggest 2 (over-refusal, doubt): REPLACING NATIONAL-EDITED BY .. NCHAR BY .. passes the syntax rule, but replacement() (strings.rs:728) refuses the NCHAR item on NATIONAL-EDITED before it reaches the NCHAR entry. Check the NCHAR entry first, or say so in the refusal list.
  - Minor: no test of REPLACING NCHAR BY ZERO/QUOTE/HIGH-VALUE or a numeric literal (goes by MOVE via `converts`, expected refused as in the MOVE test); add one refused() line. Docs "converted by the table below" is right (table at compatibility.md:1335).
- 2026-12-23 02:26 grammar-engineer: PM review changes, uncommitted: (1) REPLACING NCHAR/JAPANESE without the directive NCHAR refused in initialize() (HRLHLHEDBC01, HRLHLHEDBC0W); (2) replacement() checks the NCHAR/JAPANESE entry before the DBCS/NATIONAL/NATIONAL-EDITED refusal, so NATIONAL-EDITED + NCHAR runs; (3) tests: REPLACING NCHAR BY ZERO/QUOTE/HIGH-VALUE and JAPANESE BY 12 refused via MOVE, NATIONAL-EDITED + NCHAR executes, both categories refused without NCHAR (all in nchar2_initialize_replacing_nchar_hrlhlhedbc0w). compatibility.md en/zh/ja bullet extended. progress 85% (EC2 run + commit left).
- 2026-12-23 02:33 grammar-engineer: EC2: check --tests 0 warnings; first run failed 3 tests that pinned JAPANESE at level 19: dialects.rs micro_focus_2x_later_syntax_by_level and micro_focus_managed_by_the_lists_of_changes (moved JAPANESE from the level-19 group to the at-every-level list, citing additional-topics-49/HRLHLHEDBC0U), diagrams_of_micro_focus (known line for ID1 IS NOT JAPANESE made by no sentence: removed). Rerun: parser micro_focus/diagrams 10/10/dialects 125/125, semantics+interp+ir all ok, manual_pages 2/2, golden full (release) 3/3. Overview regenerated: mf.md en/zh/ja one row (known: 1). Committed ea06577e5; target/tmp and target/release removed; box left up (PM). progress 100%.


- 2026-12-23 02:43 integrator: batch 208 (merge-208 = main ff715a555 + f3d668eea + ea06577e5 + 907e7ee1c) red, main untouched; evidence.md en/zh/ja conflict resolved (both sections kept). From this task: cobaltite-interp micro_focus_dbcs nchar2_initialize_replacing_nchar_hrlhlhedbc0w fails (also on ea06577e5 alone): line 852 `INITIALIZE R REPLACING NATIONAL-EDITED BY SPACE NCHAR BY N"本"` passes column 72, the closing quote is cut ("not supported: the literal N\"本"). Fix: split the procedure line.
- 2026-12-23 02:45 grammar-engineer: batch 208 red on ea06577e5: micro_focus_dbcs nchar2_initialize_replacing_nchar_hrlhlhedbc0w, the NATIONAL-EDITED line ran past column 72. Why my run missed it: the command was `cargo test -p cobaltite-parser --test micro_focus --test diagrams --test dialects -p cobaltite-semantics -p cobaltite-interp -p cobaltite-ir`; the --test filters apply to every package, so for interp only tests/micro_focus.rs ran, never micro_focus_dbcs.rs (and I read the counts without checking the binaries were the expected ones). Fixed by splitting the line: commit e571f9b81. EC2: -p cobaltite-interp --test micro_focus_dbcs 40/40; full -p cobaltite-interp -p cobaltite-ir -p cobaltite-semantics 47/47 binaries ok, 0 failures. target/tmp and release removed; box left up.

- 2026-12-23 02:49 integrator: batch 208 rerun (with e571f9b81, 35196ea36) green: check 0 warnings, 213 binaries 2697 passed 0 failed, golden full 3/3, NIST Java 380/383/382 0 different, compiled 392/403/403; overview unchanged; main fast-forwarded to d007f8ec3 and pushed.

## Result

**Final (02:35): commit ea06577e5 on t0239-mf32-nchar-grammar, green on EC2** (check 0 warnings; parser micro_focus+diagrams+dialects, semantics, interp, ir, manual_pages, golden full all pass; NIST left to the batch). Golden expectations unchanged. Test expectations changed: JAPANESE no longer in the level-19 groups of dialects.rs (justified by the 3.2 page). The text below is the pre-test Result; its 'uncommitted' note is superseded.

Uncommitted in worktree C:/Users/lhttjdr/Workspace/koopa-rs-t0239-mf32-nchar-grammar (branch t0239-mf32-nchar-grammar), NOT built or tested (box down).

- Grammar `crates/cobaltite-grammars/kg/Cobol.kg`: classType `'JAPANESE'` gate MF>=19 → MF>=10 (comment with additional-topics-49, lhedbc0u, HRLHLHEDBC0U); categoryName gains `%only(MF>=10 ICONMF) NCHAR | 'JAPANESE'`.
- IR `crates/cobaltite-ir/src/strings.rs`: syntax rule (NCHAR+JAPANESE, or with DBCS/NATIONAL → error, HRLHLHEDBC0W); `replacement()` under NCHAR picks the NCHAR/JAPANESE entry for items of category NCHAR; REPLACING NCHAR BY an alphanumeric literal goes by `initialize_by_moves` (conversion of HRLHLHEDBC0Y). REPLACING DBCS/NATIONAL/NATIONAL-EDITED on NCHAR items stays refused as before.
- Tests: `cobaltite-parser/tests/micro_focus.rs::nchar_extension_of_cobol_3_2_additional_topics_49` (MF:10,11,12,18,19,MF take both; MF:9 "which came with 10"; KANJI at MF:10 "which came with 19"); `cobaltite-interp/tests/micro_focus_dbcs.rs::nchar2_initialize_replacing_nchar_hrlhlhedbc0w` (N literal, alphanumeric literal in Shift JIS, ALPHANUMERIC+NCHAR, three refusals); diagram spec GUID-30277FCB two known lines.
- Docs: compatibility.md en/zh/ja NCHAR section (two new bullets, "REPLACING NCHAR not yet" removed); evidence.md en/zh/ja one sub-bullet under the Cumulative Changes dating; todo.md NCHAR"2" paragraph removed (its only item). Version-table cells unchanged: MF levels stay ◐ strict / ✔ syntax; the change is inside existing levels (stated in the NCHAR section). Diagram overview may need regeneration (spec file changed).
- EC2 commands (worktree name t0239-mf32-nchar-grammar):
  - `ec2.sh t0239-mf32-nchar-grammar 'cargo check --locked --workspace --tests 2>&1 | grep -E "^(warning|error)" | sort | uniq -c'`
  - `ec2.sh t0239-mf32-nchar-grammar 'cargo test --locked --no-fail-fast -p cobaltite-parser --test micro_focus --test diagrams --test dialects 2>&1 | grep -E "test result|FAILED|panicked|error:|overflow|signal"'`
  - `ec2.sh t0239-mf32-nchar-grammar 'cargo test --locked --no-fail-fast -p cobaltite-semantics -p cobaltite-interp -p cobaltite-ir 2>&1 | grep -E "test result|FAILED|panicked|error:|overflow|signal"'`
  - `ec2.sh t0239-mf32-nchar-grammar 'COBALTITE_GOLDEN=full cargo test --locked --release --no-fail-fast -p cobaltite-cli --test golden 2>&1 | grep -E "test result|FAILED|panicked|error:|overflow|signal"'`
  - `ec2.sh t0239-mf32-nchar-grammar 'cargo test --locked -p cobaltite-rules --test manual_pages 2>&1 | grep -E "test result|FAILED|panicked"'`
  - `ec2.sh t0239-mf32-nchar-grammar 'COBALTITE_WRITE_OVERVIEW=1 cargo test --locked -p cobaltite-parser --test diagrams syntax_diagram_overview'`, then copy docs/{,zh/,ja/}syntax-diagrams{.md,/} back and check `git diff --stat` (LF/CRLF-only diffs are noise).
  - NIST in the batch (grammar change): `COBALTITE_GOLDEN=full cargo test --locked --release --no-fail-fast -p cobaltite-cli --test nist -- --nocapture`.
- Risks to check in the run: PIC N(2) USAGE NCHAR accepted by strict MF:10 in the parser test; the diagram test accepting the new known lines (sentence text `ID1 IS JAPANESE`); expected golden diff: none (gates only widen MF 10-18).

## Notes for others
- 2026-12-23 pm: ea06577e5 verified; post-review changes: three test expectations moved (JAPANESE no longer level 19) and one known: line dropped. Note: T0240 also edits crates/cobaltite-parser/tests/dialects.rs. ready-to-merge, batch 208.
