---
id: T0403
title: "MF: DBSPACE in a later $SET takes effect from that point (HHBUCHCOMP08), per statement"
owner: runtime-engineer
priority: medium
size: M
estimate_h: 1.5
started: 2026-12-25 07:22
finished: 2026-12-25 07:42
commits: [fafe3c6dc, 5dedb0a0b, 5257c311e, df6bc130e, 13e64b15d, 6d13db7ed]
updated: 2026-12-25 08:22
actual_min: 69
progress: 90
state: merged
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0403-dbspace-later-set
branch: t0403-dbspace-later-set
depends: T0398 merged
claims: crates/cobaltite-semantics, crates/cobaltite-interp (DBCS space in SPACE, padding, CONVSPACE), crates/cobaltite-rules/src/options.rs (remove the limit)
---

## Brief

T0398 keeps refusing a DBSPACE inside a program that changes the setting, as a Cobaltite limit: HHBUCHCOMP08 of ED 2.3 ja says a directive in a later $SET takes effect from that $SET on, so the behaviour is specified. Implement it per statement, as SPZERO does (`Program::spaces_zero`): the DBCS space in SPACE, padding and the CONVSPACE reading follow the setting at the statement's position. Test: a mid-program $SET DBSPACE changes the result of later statements only (levels up to 17 and MF:2.1-2.3). Remove the refusal and update docs en/zh/ja.

## Time
- 2026-12-25 07:22 → 07:42 runtime-engineer (20 min)
- 2026-12-25 07:43 → 07:44 runtime-engineer (5 min)
- 2026-12-25 07:50 → 07:53 runtime-engineer (12 min)
- 2026-12-25 07:44 → 07:48 reviewer (4 min)
- 2026-12-25 07:54 → 07:58 reviewer (4 min)
- 2026-12-25 07:59 → 08:10 runtime-engineer (11 min)
- 2026-12-25 08:14 → 08:16 runtime-engineer (14 min)
- 2026-12-25 08:19 → 08:22 reviewer (3 min)

## Log

- 2026-12-25 pm: created from T0398's review.
- 2026-12-25 07:33 runtime-engineer: code done: rules options.rs drops the DBSPACE_IN_PROGRAM limit (DBSPACE anywhere counts as for statements after, like SPZERO); semantics of_unit collects DBSPACE changes, Program::dbcs_space_turned (statements + dataDescriptionEntry after the $SET); ir Lowerer::dbcs_space_turned set per statement and per VALUE, read by micro_focus_dbcs (national.rs). cobaltite-ir lower.rs/national.rs/statements.rs touched (the interpreter's lowering; unclaimed by running tasks, not conditions.rs/functions.rs). CONVSPACE reading was already by position (grammars characters_after).
- 2026-12-25 07:33 runtime-engineer: tests: 3 new in interp micro_focus_dbcs.rs (dbspace_later_set_*_hhbuchcomp08, 9 levels/products, refusal at 2.3U1/18/4.0/MF), compile test dbspace-later-set-mf.{cbl,args,bytes} (new files in apps/cobaltite-cli/tests/compile, unclaimed); options.rs unit test updated. Docs en/zh/ja: options.md, evidence/micro-focus.md, compatibility README. Progress 70% (code+docs done, EC2 run pending).

- 2026-12-25 07:42 runtime-engineer: EC2: check --workspace --tests 0 warnings; interp micro_focus_dbcs 48/48 (first run: one assertion expected a "line 13" prefix the lowering error does not have; fixed to the item names), interp micro_focus spzero 9/9 + double_byte 1/1, rules lib 79/79, manual_pages 3/3, semantics all binaries ok, cli compile compiled_programs_do_what_run_does 1/1 (no Skipped). Committed fafe3c6dc. Progress 100% (brief steps: code, tests, docs, EC2 green).

- 2026-12-25 07:48 reviewer: verdict MUST-FIX. (1) Confirmed by reading: a GLOBAL DBCS item of a containing program used in a nested program after a later $SET takes the outer Lowerer's dbcs_space_turned, not the statement's: nested.rs place_in calls l.place_of on the outer Lowerer, whose kind() -> micro_focus_dbcs reads its own Cell (false once it is lowered); likewise owner(place).kind_of in strings.rs (INITIALIZE) and markup.rs. Scenario: MF:2.3 DBCS"3", OUTER has 01 G PIC N(2) GLOBAL, INNER has $SET NODBSPACE then MOVE N"日" TO G / MOVE SPACE TO G: pads x"8140" while a local item pads x"2020". Fix (carry the statement's flag into the outer Lowerer around place_of/kind_of, or pass it in the call) and add a nested-GLOBAL test. (2) Doubt: a level-88 VALUE SPACE of an N item is lowered at the condition's statement, so it follows the statement's setting, not the 88 entry's; no test either way. (3) Minor: the test lists in options.md en/zh/ja omit dbspace_later_set_nchar_edited_b_refused_hhbuchcomp08. Checked OK: statement() wraps every statement (INSPECT, STRING, INITIALIZE, comparisons build their kinds inside it); VALUE incl. OCCURS via initial_value; WS without VALUE is DEFAULTBYTE 32 for MF (cleared_value unused; INIT-BY-TYPE refuses DBCS); Initial refusal at 2.3U1/18/4.0/MF and NCHAR-EDITED B refusal tested at their place with no output; MIXED refused before 2.3U1 so unaffected; compile test .cbl/.args/.bytes present, bytes match; Java unchanged; docs en/zh/ja consistent, CJK spacing ok; no vendor comparison; no #[test] taken.
- 2026-12-25 07:53 runtime-engineer: review fix (Log 07:48): Lowerer::dbcs_space_turned is now an Rc<Cell> shared with the lowerers around (nested programs), so GLOBAL items of an outer program follow the statement of the nested one (covers place_in, owner().kind_of in strings.rs/markup.rs). (a) level 88 of a DBCS item used where DBSPACE differs from its entry: refused in operands.rs conditional_variable (IF and SET TO TRUE), HHBUCHCOMP08 does not settle it. (b) options.md test lists en/zh/ja updated. Tests: dbspace_later_set_nested_global_hhbuchcomp08, dbspace_later_set_level_88_hhbuchcomp08, compiled dbspace-later-set-nested-mf.cbl. EC2: check 0 warnings, micro_focus_dbcs 51/51, programs nested 1/1, manual_pages 3/3, cli compile 1/1. Commit 5257c311e.

- 2026-12-25 07:58 reviewer: re-review of 5257c311e, verdict MUST-FIX. (1) The level-88 refusal (operands.rs:128-148) is a manual-silent point and must go through the unspecified policy like UDI007/UDI008/UDT042 (design.md; docs/unspecified-behaviour.md:125-127 "every back end asks decide"): register a code (UDI0xx/UDT0xx, class unknown), ask registry().decide with self.program.settings.rules.unspecified at that place, message with the code; record an unguaranteed choice (the entry's setting would match how item VALUEs follow their entry, lower.rs:1491) or none (every level refuses, "no level accepts it"); test refuse and --unspecified unguaranteed at the place (dbspace_later_set_level_88_hhbuchcomp08 covers only the default); regenerate Unspecified.java (cobaltite-java tests/unspecified.rs, COBALTITE_WRITE_UNSPECIFIED=1); list the point in docs/unspecified-behaviour.md en/zh/ja and the inventory. (2) No search record: the message says "no page tells", but docs/evidence has no entry of what was searched for the 88/DBSPACE question (evidence.md steps 1-4); add it. (3) Doubt, minor: debugging.rs:551 USE FOR DEBUGGING on such a condition-name now reaches the refusal though it only shows the item, not the 88 values; exempt or justify. Checked OK: nested GLOBAL fix (Rc<Cell> shared through outer, lower.rs:380; statement() and initial_value replace/restore, so place_in and kind_of in strings.rs/markup.rs see the statement's flag); interp test and compiled dbspace-later-set-nested-mf.cbl, bytes 93FA8140|93FA2020|93FA2020 consistent; 88 refusal reached in IF and SET TO TRUE with DISPLAY "BEFORE" not run; same-setting cases run; old message text referenced nowhere else; options.md test lists en/zh/ja complete, CJK spacing ok; no #[test] taken; no vendor comparison.

- 2026-12-25 08:10 runtime-engineer: re-review fix (Log 07:58): level 88 across a later $SET DBSPACE is the registered point UNC019 (national.toml; UNC prefix = DBCS and national; avoids the inventory proposals UDI009+ which mean other places), asked via Lowerer::decide in operands.rs conditional_variable; default and measured refuse, unguaranteed takes the statement's DBCS space with the warning (test checks output and notice). USE FOR DEBUGGING exempt (conditional_variable_shown in debugging.rs); tested via USE FOR DEBUGGING ON C mentioned by IF EMPTY: one refusal at default, runs with one warning at unguaranteed. Unspecified.java regenerated on this branch only (+3 lines). Docs en/zh/ja: unspecified-behaviour.md (status 230 / UNC 1, table row, notes, inventory counts 527, UNC 19), inventory row UNC019, evidence/micro-focus.md#dbspace-level-88 (HHBUCHCOMP08, HRCDRHCDIR2J of 2.1-2.3 and VC 5.0, cyadir, HRLHLHPDF60I, HRLHLHPDF40R, HRLHLHDBCS0X, HRLHLHEDBC01, DuckDuckGo en/ja; Google/Bing via Playwright not searched), options.md. EC2: check 0 warnings, java unspecified 2/2, rules unspecified 19/19, micro_focus_dbcs 51/51. Commits df6bc130e, 13e64b15d. Merge note: T0426 adds UCA001/002, so the 230 count and Unspecified.java need a recount at merge.

- 2026-12-25 08:16 runtime-engineer: merged origin/main 03434449c (batch 250) in 6d13db7ed: conflicts only in the status line of unspecified-behaviour.md en/zh/ja, resolved to 232 points (UCA 2 + UNC 1); inventory unchanged by main (527 rows, UNC 19); Unspecified.java regenerated on EC2; test fn union checked (no fn lost). Search step 2: Bing via Playwright (cached Chromium), 8 queries en/ja, no COBOL hit; Google captcha, not used; evidence sections en/zh/ja and UNC019 searched text updated. EC2: check 0 warnings, java unspecified 2/2, rules unspecified 19/19, micro_focus_dbcs 51/51.

- 2026-12-25 08:22 reviewer: re-review of 6d13db7ed (df6bc130e, 13e64b15d, merge), verdict PASS. Nested GLOBAL (shared Rc<Cell>, lower.rs:382) ok; UNC019 registered (national.toml), asked at operands.rs:141 via Lowerer::decide in IF and SET TO TRUE; tested at default, measured and UNC019/UNC/global unguaranteed with its notice; nothing runs before the refusal; the 88 entry node is the dataDescriptionEntry of the turned set (same-setting case runs); debugging exempt (conditional_variable_shown, debugging.rs:551) and tested; evidence en/zh/ja with DuckDuckGo and Bing steps, Google captcha recorded; registry 232 codes = status line en/zh/ja; inventory 527 rows, UNC 19; Unspecified.java 696 rows = 232x3; merge: fn union kept in every .rs differing between parents (instance_of_and_contains_are_refused_hrlhlhpdf60m gone only because main deleted it). Minor, not blocking: place text operands.rs:133-137 lists fewer searched places than the registry; no Chinese web search (evidence.md step 2).

## Result
Commit fafe3c6dc on t0403-dbspace-later-set.
- rules options.rs: the DBSPACE_IN_PROGRAM limit is gone; where dbspace_is_anywhere (levels <= 17, products before 2.3U1) DBSPACE/NODBSPACE in a program count as for the statements after (like SPZERO).
- semantics: of_unit also returns the DBSPACE changes; Program::dbcs_space_turned = statements and dataDescriptionEntry nodes after the \$SET with the other setting (statements_where, shared with SPZERO).
- ir (lower.rs, national.rs, statements.rs): Lowerer::dbcs_space_turned per statement and per VALUE (initial_value), read by micro_focus_dbcs, so SPACE, padding and the MOVE-to-longer-alphanumeric rule follow the position. CONVSPACE reading was already by line (grammars), now tested.
- Tests: interp micro_focus_dbcs.rs dbspace_later_set_hhbuchcomp08, _move_to_alphanumeric_hhbuchcomp08, _convspace_hhbuchcomp08 (MF:2.1, 2.2, 2.2U1, 2.2U2, 2.3, 16, 17, 12, OC4.1; Initial refusal at 2.3U1, 18, 4.0, MF reached by a program); compile test dbspace-later-set-mf.cbl (.args, .bytes); options.rs unit test updated.
- Java: has no DBCS items and refuses them in any case; programs without DBCS items are the same in both. No new refusal.
- Docs en/zh/ja: dialects/compatibility/options.md, evidence/micro-focus.md, compatibility README (version-table note of 2.1-2.3U2). No todo.md entry existed.
- Outside the literal claims: cobaltite-ir src/{lower,national,statements}.rs (the lowering behind the interpreter; not claimed by running tasks, conditions.rs and functions.rs untouched) and new files in apps/cobaltite-cli/tests/compile.
- 2026-12-25 07:44 PM request: NCHAR-EDITED-with-B refusal under a later NODBSPACE now tested at its statement (dbspace_later_set_nchar_edited_b_refused_hhbuchcomp08, 9 levels; runs without the \$SET, refused with it, nothing runs). EC2: check 0 warnings, micro_focus_dbcs 49/49. Commit 5dedb0a0b.

## Notes for others
- 2026-12-25 07:21 pm: dispatched code-first from origin/main 36c1ae5ff.
- 2026-12-25 07:43 pm: fafe3c6dc reported; claims extended (cobaltite-ir lower/national/statements.rs, cli tests/compile files); asked for a test of the NCHAR-EDITED B refusal now reached per statement before review.
- 2026-12-25 07:44 pm: 5dedb0a0b (refusal test) verified; review dispatched.
- 2026-12-25 07:48 pm: review must-fix (nested GLOBAL DBCS item uses outer lowerer setting) + 88 VALUE SPACE reading + options.md test list; sent back.
- 2026-12-25 07:54 pm: 5257c311e (nested GLOBAL, level-88 refusal, docs) reported; re-review dispatched.
- 2026-12-25 07:55 pm: re-review: level-88 refusal must be a registered unspecified point (default + unguaranteed tests, Unspecified.java, docs) + evidence record; debugging exemption. Sent back.
- 2026-12-25 08:11 pm: df6bc130e 13e64b15d (UNC019 registered, debugging exempt, evidence) reported; asked to merge main (232 points) and finish Bing search before re-review.
- 2026-12-25 08:18 pm: verified 6d13db7ed (merge, clean); re-review dispatched.
- 2026-12-25 08:22 pm: re-review passed (minor: message lists fewer search steps; no zh web search). ready-to-merge.
- 2026-12-25 08:41 pm: merged in batch 251 (main 95fe27ee2).
