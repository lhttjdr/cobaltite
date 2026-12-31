---
id: T1256
title: "Micro Focus: USAGE with a size, COMP (4), BINARY (4), COMP-5 (4): valid programs refused or treated otherwise"
short: "Micro Focus：COMP (4)、BINARY (4) 等带长度写法漏处理"
state: merged
priority: high
size: M
estimate_h: 6
depends: [T1205]
branch: t1261-rm
commits: [ed662c579, 480b7ce95, 210f25755, 5e62adbfb]
claims: []
batch: 305
actual_min: 268
progress: 100
updated: 2026-12-31 13:05
---

## Brief

Root: lower.rs keeps them as Usage::Other, so every match on Usage misses them. Better one place: usage and size apart. List with lines in tasks/T1205; example: a text item in a group with COMP (4) is refused, COMP allows it.

## Time
- 2026-12-30 20:11 → 2026-12-30 20:44 feasibility-checker (0 min, counted in T1270)
- 2026-12-30 19:18 → 2026-12-30 20:00 feasibility-checker (0 min, counted in T1270)
- 2026-12-30 18:44 → 2026-12-30 19:09 feasibility-checker (25 min; study check and designs of T1261, T1256, T1253)
- 2026-12-30 18:12 → 2026-12-30 18:43 task-investigator (31 min)
- 2026-12-30 22:42 → 2026-12-31 00:10 semantics engineer (88 min)
- 2026-12-31 01:54 → 2026-12-31 02:24 runtime-engineer (30 min)
- 2026-12-31 02:26 → 2026-12-31 02:40 runtime-engineer (14 min; unit loop)
- 2026-12-31 02:44 → 2026-12-31 03:45 runtime-engineer (61 min; unit return)
- 2026-12-31 03:47 → 2026-12-31 03:56 runtime-engineer (9 min; unit return 2)
- 2026-12-31 03:58 → 2026-12-31 04:08 runtime-engineer (10 min; unit loop)

- 2026-12-31 03:33 runtime-engineer: unit return taken (reviewer: non-MF/parenthesized USAGE texts and pair messages; 77 changed messages/Changed-results). Fixed build.rs usage_and_bytes keeps text for dialects without bytes, storage.rs restores contains('(') arm and non-MF old messages with written USAGE, MF/RM pages only, size_of_item_named with layout usage_text for numeric picture messages, picture-less bytes item Unknown; tests UBY-098/099/100; results selected restores 76 of 77, remaining RM binary_items_by_their_digits is UDT046 searched text 4.0 (Changed-results in commit). Final tests running
## Log
- 2026-12-31 01:54 runtime-engineer: took over after the code return; uncommitted fixes of the previous author carried in t1261-rm; running tests on i-0bdd70cc7698a390e
- 2026-12-30 18:12 task-investigator: study begun (T1256 and T1253 in one page, studies/T1256.md)
- 2026-12-30 18:43 task-investigator: study handed in: studies/T1256.md (T1253: section 9), selfcheck/T1256-matrix.tsv (371 cells), T1256-points.md. Slices A to F, 8.5 h for both. Progress 10 % = loop 0 of 4. Open: web search for decisions 2 and 4 (no browser in this session)
- 2026-12-30 18:54 feasibility-checker: study passed with corrections (studies/T1256.md section 11); points written; design begun in koopa-rs-t1256-usage
- 2026-12-30 19:09 feasibility-checker: design handed over: 11c87d919, design/usage-bytes.md, UBY-020 to 097, matrix 346 cells, proof whole. Open: web search for UDT079 (COMP (n) with COMP"DISPLAY", "PACKED", "UNPACKED", MS); level 66, BINARY-LONG and COMP-6 as a task of their own. Progress 30 % = study passed, design handed over
- 2026-12-30 20:00 feasibility-checker: design round 2 handed over: P22 to P25; points USQ144, USQ145; UBY-056 to 060, 081 to 085
- 2026-12-30 20:42 PM: UDT079 falls away: COBCH1804 settles it (selfcheck/T1256-logs/udt079-evidence.md).
- 2026-12-30 20:44 feasibility-checker: design passed at 20:27 (b64ffafe7); P28 answered in the self-check (areas.log run again). UDT079 waits for the web search
- 2026-12-30 21:20 PAUSED, code begun. Tree: /home/demo/Workspaces/koopa-rs-t1261-rm, all UNCOMMITTED, and it holds T1261 (with P13) too: T1261 is committed first from its own tree, then b64ffafe7 is merged, then the rest is T1256
- 2026-12-30 21:20 done: field usage_bytes and binary_repr in semantics, ir, java, graph; USQ144, USQ145 with docs in three languages and inventory; COBCH1804 in place of UDT079 in the code; evidence; pages in reference/ (README, SHA256SUMS, editions.tsv; the files lie in the main checkout: S3 sync needed, 9 new pages and 2 sources.tsv)
- 2026-12-30 21:20 tests written, never compiled: apps/cobaltite-cli/tests/usage_bytes.rs, 36 programs in tests/usage-bytes/. Each program ran with the word alone with the binary of main (COMP all; COMP-5 only in part)
- 2026-12-30 21:20 first compile (~/.cobaltite/scratch-moved/T1256-code/check1.log): one error, crates/cobaltite-graph/src/mq.rs:588, size_of needs one more None; other crates not reached
- 2026-12-30 21:20 open: programs of usage_bytes_cases.txt for UBY-021 to 026, 033, 036, 055, 090 to 096; marks and tests in usage-bytes.tsv; UBY-031 (a result of COMP is not done yet) and the UDT079 lines of design/usage-bytes.md; guide, option-effects, execution, graph-export and compatibility in three languages; T1256-code.tsv. Helper: ~/.cobaltite/scratch-moved/T1256-code/go.sh <tree> <log> <command>
- 2026-12-30 23:43 semantics engineer: resumed on t1261-rm after the T1261 commit. mq.rs:588 one more None; check of the workspace clean with no warnings (check2.log). Cases UBY-021 to 026, 033, 036, 055, 090 to 096 written; table marks and tests; UDT079 replaced by COBCH1804 in design/decision and rows 074/076; options.md en/zh/ja, execution.md, graph-export en/zh/ja, guide other-results en/zh/ja (rows and sections with the three examples and messages); T1256-code.tsv whole; docs and design_cases green locally (docs-local.log). Tests on pool (tests1): 15 of 19 usage_bytes pass; fixed from the log: XX/XX MOVE takes 1234; COBSQL template gets own SQLCA and lines within 72; release test 2.2/3.0 parse and --strict refuses with came-with warning (row 097 and design corrected); prototypes message now names both usages as written (called_as.rs); UBY-091 java refuses with the same words (mark yes, no not yet line); rows 055/091 test column exact path. Rerunning: tests3.log. Progress 75 % = code compiles, UDT079 and docs done, tests and marks on the pool

- 2026-12-31 02:05 runtime-engineer: return corrections in t1261-rm: T1256 usage_and_bytes signed integer (0/17/-1 from level 78 and $SET CONSTANT 17), Comp::Decimal message names the rule, COMP"BINARY" resets decimal in mf.rs, GC COMP-X program test, GEN-SQLCA (2) SQLCODEs, UBY-020 second part; T1261 guide sentences en/zh/ja, semantic-rules, reader list, p15 criterion, UBY-014 full record/status; docs 11/11 local; pool run on new machine
- 2026-12-31 02:20 runtime-engineer: committed 480b7ce95 on t1261-rm (on ed662c579). Pool targeted tests on i-070cb90864e39463f (run4.log): comp_decimal_by_the_rule 1 passed, numbers_of_bytes_which_cannot 1 passed, guide_on_the_number_of_a_group 1 passed; docs 11/11 local. Precheck base ed662c579 running
- 2026-12-31 02:24 runtime-engineer: precheck of 480b7ce95 against ed662c579 on i-070cb90864e39463f: commit, text, check, clippy, rules ok; results FAILED only by the same 408 untold base reds as the previous precheck (selfcheck/T1256-logs/precheck-base-reds.log; 49 listed entries identical); tests data_cases+usage_bytes 67 passed 0 failed, rules lib 178, semantics lib 48; docs 11/11 local. Returning to review
- 2026-12-31 02:40 runtime-engineer: unit suites on i-0bdd70cc7698a390e (selfcheck/T1256-logs/unit.log): usage_bytes 22/22, data_cases usage_bytes_cases rows_and_programs guide_on_the_number_of_a_group a_rule_file_without/with_group_bytes 5 passed, design_cases 5, unspecified_sql 47, model 50, interp ibmcomp_sync 1; no skips. Submitted for unit review
- 2026-12-31 03:45 runtime-engineer: unit return fix committed 210f25755 on t1261-rm. Tests on i-0bdd (selfcheck/T1256-logs/unit-fix3.log): usage_bytes 23/23, data_cases 5, semantics model 50, options 23, lib 48, interp 1+4, parser 1+1; results selected: only RM binary_items_by_their_digits remains (UDT046 searched text 4.0), told in commit; precheck --no-tests 480b7ce95 (precheck-unit-return.log): commit/text/check/clippy/rules ok, results 331 untold base reds (was 408; 77 restored or told), our 1 told; docs 11/11 local. Resubmitted for code review
- 2026-12-31 03:56 runtime-engineer: second code return fixed and committed 5e62adbfb on t1261-rm: build/storage gate number-of-bytes paths on given-bytes Exact|NextWord; rule files extending MF/RM with given-bytes=false (or syntax MF with no rule) keep old path: BINARY (4)/COMP (4) unknown as written, 17/S/name not supported, no COBCH1804. Row UBY-101, test a_rule_file_without_the_number_of_bytes_keeps_the_text_of_before. Tests on i-0bdd: usage_bytes 23 passed + fixed test 1 passed (unit-fix4.log, unit-fix5.log), data_cases 5, model 50, options 23, semantics lib 48, results selected ok; docs 11/11. Resubmitted for code review
- 2026-12-31 04:08 runtime-engineer: unit loop on final commit 5e62adbfb (i-0bdd): usage_bytes 24/24, data_cases 5, design_cases 5, unspecified_sql 47, semantics model 50, options 23, lib 48, interp ibmcomp_sync 1; no skips; docs 11/11 local. Log selfcheck/T1256-logs/unit.log. Submitted for unit review
## Result

- Commit ed662c579 on t1261-rm (on T1261 4e14341ce, base f926dbb54): usage_bytes beside Usage and binary_repr; level 78 and CONSTANT numbers, COBCH1804/COBCH1803, UDT046; USQ144/145; texts in a group DISPLAY; prototype conformance by word and bytes with messages naming both usages; --strict refuses the form at 2.2/3.0 with the came-with warning; graph and Java; cases UBY-021 to 026, 033, 036, 055, 090 to 096; table marks and tests; UDT079 replaced by COBCH1804; guide, options, execution, graph-export, compatibility, evidence, reference README/SHA256SUMS/editions.
- Changed message: a refused GnuCOBOL COMP-X item says "has USAGE COMP-X" not the Rust word CompX; 631 generated programs, told by Changed-results: GC in the commit; guide row in en, zh, ja.
- Tests on pool: usage_bytes 19/19, data_cases usage_bytes_cases, rows_and_programs, guide_on_the_number_of_a_group, a_rule_file_without_group_bytes; design_cases 5; unspecified_sql 47; model 50; interp ibmcomp_sync; docs 11/11 local. Logs: selfcheck/T1256-logs/tests.log.
- Precheck of ed662c579 against f926dbb54 (selfcheck/T1256-logs/precheck-base-reds.log): commit, text, check, clippy, rules ok; results FAILED only by the 408 untold base reds of the trial tree; tests FAILED only by base reds (compile undefined-call-dli-ibm T0048/T1141; cobaltite-ir when::tests::the_first_receiver_with_a_turn; cobaltite-java names::tests::the_runtime_uses_these_of_java_lang).

## Result, code return corrections (480b7ce95)

- Return corrections: negative/out-of-range constants (78 S VALUE 0, 17, -1; $SET CONSTANT S(17)) give the sure COBCH1803 as literals via usage_and_bytes signed resolution and is_integer_text in size_of (build.rs, storage.rs); Comp::Decimal message names the rule, and COMP"BINARY" resets decimal in mf.rs (the remedy); program test for the GC COMP-X message, GEN-SQLCA refuses 2-byte SQLCODEs (COMP-5/4, BINARY, COMP (2)), UBY-020 second part a_number_which_differs_from_the_table_is_used_everywhere checks S9(9) COMP (8) and S9(4) COMP-5 (4); UBY-014 full record/status for RM and MF-run (data_cases.rs). Design, guide, selfcheck TSV updated. Tests: precheck 480b7ce95 vs ed662c579 (selfcheck/T1256-logs/precheck.log); docs 11/11 local.

## Unit loop (480b7ce95)

- Unit suites run in full from the pool: usage_bytes 22 passed; data_cases (usage_bytes_cases, rows_and_programs, guide_on_the_number_of_a_group, a_rule_file_without_group_bytes, a_rule_file_with_group_bytes) 5 passed; cobaltite-rules design_cases 5; unspecified_sql 47; cobaltite-semantics model 50; cobaltite-interp ibmcomp_sync 1; docs 11/11 local. Logs: selfcheck/T1256-logs/unit.log, docs-local.log.

## Unit return (210f25755)

- Fixed the unit-return review: USAGE as written and non-MF texts in storage::size_of; build::usage_and_bytes keeps Other(text) for dialects without the number of bytes; the contains('(') arm restored for other parenthesized usages (LONG-VARBINARY(5)); MF/RM pages only (IBM/GC old Unknown text, no RM p. 140); numeric-picture messages use layout usage_text via size_of_item_named; picture-less bytes item stays Unknown (Unsure). Rows UBY-098 to UBY-100, test other_dialects_and_parenthesized_usages_keep_the_text_of_before.
- Results since results.tsv: 77 changed programs restored except 1 told in the commit (Changed-results: RM ...::binary_items_by_their_digits, UDT046 searched text names HRLHLHPDF40Q of 4.0 to 11.0); precheck shows our result as told and 331 remaining base reds (previously 408). Logs: selfcheck/T1256-logs/unit-fix3.log, precheck-unit-return.log.

## Code return 2 (5e62adbfb)

- fixed: rule files extending MF/RM with `[storage.binary] given-bytes = false` (or syntax MF without the rule): build::usage_and_bytes and storage::size_of take the old path (`the rules of own do not tell the size of USAGE BINARY (4)` / `COMP (4)`, check exit 0; 17/S/name `not supported: USAGE ..., with its number of bytes`), not COBCH1804. Row UBY-101 and test a_rule_file_without_the_number_of_bytes_keeps_the_text_of_before_hrlhlhpdf40q.
- Logs: selfcheck/T1256-logs/unit-fix4.log, unit-fix5.log; precheck-unit-return.log (previous commit); docs 11/11 local.

## Unit loop, final commit (5e62adbfb)

- Unit suites run in the pool on 5e62adbfb (i-0bdd70cc7698a390e): usage_bytes 24, data_cases (usage_bytes_cases, rows_and_programs, guide_on_the_number_of_a_group, a_rule_file_without/with_group_bytes) 5, cobaltite-rules design_cases 5, unspecified_sql 47, cobaltite-semantics model 50, options 23, lib 48, cobaltite-interp ibmcomp_sync 1; no skips; docs 11/11 local. Log: selfcheck/T1256-logs/unit.log.
- 2026-12-31 13:05 pm: merged in main b5e9126f3; batch 305 pushed (full test pm-20261231-105428 green; ODBC 37+99; release cost test ok; precheck rc=0 on afc8804a5).
