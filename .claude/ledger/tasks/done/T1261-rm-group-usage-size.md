---
id: T1261
title: "RM/COBOL and Micro Focus DIALECT"RM": the size of a group's USAGE also goes to items with a USAGE of their own: wrong layout"
short: "RM 与 DIALECT"RM"：组的 USAGE 长度误用到有自己 USAGE 的项目"
state: merged
priority: high
size: S
estimate_h: 1
depends: []
branch: t1261-rm
actual_min: 134
commits: [4e14341ce61ae91fff1f4dfb8ae4717e5e15ce17, 480b7ce95]
claims: []
batch: 305
progress: 99
updated: 2026-12-31 13:05
---

## Brief

build.rs:2338; LRM 12 p. 141, HRLHLHDRMF01U909. Slice E of studies/T1256.md.

## Time
- 2026-12-30 19:18 → 2026-12-30 20:00 feasibility-checker (0 min, counted in T1270)
- 2026-12-30 18:44 → 2026-12-30 19:09 feasibility-checker (0 min, counted in T1256; study check and designs of T1261, T1256, T1253)
- 2026-12-30 19:26 → 2026-12-30 21:20 semantics engineer (code; with the start of T1256)
- 2026-12-30 22:42 → 2026-12-31 00:10 semantics engineer (88 min)
- 2026-12-31 01:54 → 2026-12-31 02:24 runtime-engineer (30 min)
- 2026-12-31 02:26 → 2026-12-31 02:40 runtime-engineer (14 min; unit loop)

## Log
- 2026-12-31 01:54 runtime-engineer: took over after the code return; uncommitted fixes of the previous author carried in t1261-rm; running tests on i-0bdd70cc7698a390e
- 2026-12-30 18:54 feasibility-checker: study passed with corrections (studies/T1256.md section 11); points written; design begun in koopa-rs-t1256-usage
- 2026-12-30 19:09 feasibility-checker: design handed over: 11c87d919, design/usage-bytes.md, UBY-001 to 011, proof whole; docs tests green. MF with DIALECT"RM" does not run: only layout, check and graph are wrong there. Progress 30 % = study passed, design handed over
- 2026-12-30 19:27 code started in koopa-rs-t1261-rm (branch t1261-rm from fe5a7847c); no pool today
- 2026-12-30 19:49 code, tests and docs written, not committed. New key `storage.binary.group-bytes` (MF binary-items, RM and DIALECT"RM" items-without-usage), one condition in build.rs. Rows UBY-001 to 019 (017 to 019 are new ids: P12 d, no directive, files with --dialect RM; to be put into row-ids.md). Every program tried with the binary of main in the layout of then (numbers at the items), run, compiled and Java: selfcheck/T1261-logs/new-layout.log
- 2026-12-30 19:49 three cells of the design were read, not run, and are otherwise: a COMP-5 item in a statement does not run with RM (no rule run.comp-5), so UBY-003 shows the lengths of the groups and the graph those of the items; Java refuses DIALECT"MF" behind DIALECT"RM" (DEFAULTCALLS"1024" stays), so UBY-009 is Java no and UBY-018 has the program without a directive; `check --for` is no where Java is. No rule of the design changes
- 2026-12-30 19:49 beside the rows: an item COMP-1 in a group BINARY (4) had no length with DIALECT"RM" (it became "COMP-1(4)"), now 2: in the unit test
- 2026-12-30 20:21 local: all tests of cobaltite-rules green but options::dump::options_do_what_they_did, which names 9 rows: the new key at (none) for mf, ibm, gc, iso and DIALECT"RM", no other option. Its hashes are written in the pool (step 0): locally it was not through after 15 minutes. Until then nothing of the task is committed, as the tree is red. The text part of precheck is clean on a throwaway commit; cobaltite-cli with its tests compiles without warnings
- 2026-12-30 20:21 the base fe5a7847c does not compile in Java (isAlphanumeric twice in CobolSql.java, known from T1250): the same Join commit as in the other trees taken over, f926dbb54

- 2026-12-30 20:54 submitted for the review of the code: `git show refs/wip/t1261` (base f926dbb54), a commit outside of refs/heads, as the hashes of the options are missing in it. cobaltite-semantics and cobaltite-cli compile with their tests, no warning
- 2026-12-30 20:54 why each of the 9 rows of the dump differs: 4 `(none) rules.storage.group_binary_bytes` (mf, ibm, gc, iso): a new field of the rules; 3 `(none) rules.known.storage.binary.group-bytes.*`: MF.toml gives it with its evidence; `DIALECT"RM"` and `"rm"`: its list sets it to items-without-usage. DIALECT"MF", "ACU" and all other options do not differ, as `without-dialect` gives what MF.toml has. The writing runs now locally, with the column `after`; what differs there has to have DIALECT"RM" in its course
- 2026-12-30 20:54 open point of the design: a user's rule file which sets group-bytes to 'unknown' over MF: an item with a USAGE keeps its own bytes, without a word, as in a rule set without the key

- 2026-12-30 21:20 PAUSED. Tree: ~/.cobaltite/scratch-moved/T1261/koopa-rs-t1261-check (W, detached at refs/wip/t1261 43211d4d6), with P13, P14 and P16 and the new hashes.tsv UNCOMMITTED on it; cargo check of cli, semantics and rules there: no warning (logs/pool1.log beside W)
- 2026-12-30 21:20 P16 found: with extends = ["MF-run", "RM"] no 9/018 comes but one record more; guide (en, zh, ja), rows and test corrected. New rows UBY-037, UBY-038 (P13). NOT submitted again yet; T1261-code.tsv has no lines for P13 to P16 yet
- 2026-12-30 21:20 P15: 7 new rows, 2 changed alone (DIALECT"RM", "rm"), 26 changed `after`, all of them options with a DIALECT (logs/hashes-check.txt). That each course has DIALECT"RM" is not shown yet: the pool run logs/both.log compares the texts of base and now (behind ==CMP==); it goes on by itself
- 2026-12-30 21:20 Next: read both.log, delete W/t1261-both.sh, proof lines, new ref refs/wip/t1261-2 of W, `gate.py submit T1261 code`. The scratch folder of the older log lines in /tmp is gone; use ~/.cobaltite/scratch-moved/T1261
- 2026-12-30 23:43 semantics engineer: resumed. C corrections carried to the final tree; P15 script over the full dump texts of base f926dbb54 and now: 4266 blocks differ, 7 new rows, 2 alone/under, 26 after; every changed line that changes a rule value is in a block whose label has DIALECT"RM" (or DIALECT"rm"), 0 wrong; outside only rules.known...group-bytes.file in course after DIALECT"ACU" (provenance of without-dialect, same lines exist in base for names.assign-devices.file): selfcheck/T1261-logs/p15.txt. Tests on pool (logs/t1261-tests-3.log, p15-4.log): data_cases usage_bytes_cases (67s), rows_and_programs, dialect_rm, a_rule_file_with/without_group_bytes, guide_on_the_number_of_a_group all pass; semantics rm_dialect 16/16, model 50/50 after the R USAGE COMP(3) expectation updated to G 4+2, C 4+2; interp micro_focus_dialects dialect_rm 4/4; graph layout_of_dialect_rm; rules files bytes_of_a_group; options dump COBALTITE_GOLDEN=full passes on the new dump (77s) and old dump (59s). Java micro_focus rm fails in 12 tests on this machine's javac -Werror try-with-resources warning (Cobol.java:307), not on this change. Commit 4e14341ce61ae91fff1f4dfb8ae4717e5e15ce17 on t1261-rm. T1261-code.tsv has P13 to P16; proof whole. Progress 90 % = code, tests, docs, commit; precheck on the branch tip follows with T1256

## Pool run (after midnight, UTC+9)

    W=/home/demo/Workspaces/koopa-rs-t1261-rm; P=/home/demo/Workspaces/koopa-rs/tools/dev/pool-run.sh; O=/tmp/claude-1000/s/880630107846/scratchpad/T1261

0. The hashes of the options, then fetched and committed with the code:

       $P any $W 'COBALTITE_WRITE_OPTIONS_DUMP=1 cargo test --locked -p cobaltite-rules --lib options::dump && echo ==HASHES== && git diff -- crates/cobaltite-rules/tests/options_dump/hashes.tsv' > $O/dump.log
       sed '1,/^==HASHES==$/d' $O/dump.log | git -C $W apply

   Expected in the diff: the 9 rows of the log (alone and under), and in the last column (after) only options with DIALECT"RM" in their course.
1. `$P any $W 'cargo test --locked --no-fail-fast -p cobaltite-cli --test data_cases -- --nocapture usage_bytes_cases rows_and_programs dialect_rm_and_the_number_of_a_group a_rule_file_with_group_bytes guide_on_the_number_of_a_group'`: 5 tests; grep `kipped`, compiled programs must not be skipped
2. `$P any $W 'cargo test --locked --no-fail-fast -p cobaltite-semantics --lib rm_dialect && cargo test --locked --no-fail-fast -p cobaltite-semantics --test model && cargo test --locked --no-fail-fast -p cobaltite-interp --test micro_focus_dialects dialect_rm && cargo test --locked --no-fail-fast -p cobaltite-java --test micro_focus rm && cargo test --locked --no-fail-fast -p cobaltite-cli --test graph layout_of_dialect_rm'`
3. Commit, then `$P any $W 'tools/dev/precheck.sh f926dbb54'` (whole, once: with the rules tests and the results of run)
- 2026-12-30 21:00 PM: P13 as the reviewer proposes: without the key group-bytes a binary item with a USAGE and no number, in a group with a number, has no known length, and the message names storage.binary.group-bytes; also for 'unknown'; rows and a guide row "add the key"; the sentence "keeps its own bytes" of the design is corrected by the coder. P14: BINARY in a group with COMP-1 stays as coded and is marked "ours": p. 141 says an item cannot contradict its group, and main takes such a pair already.

- 2026-12-31 02:05 runtime-engineer: return corrections in t1261-rm: T1256 usage_and_bytes signed integer (0/17/-1 from level 78 and $SET CONSTANT 17), Comp::Decimal message names the rule, COMP"BINARY" resets decimal in mf.rs, GC COMP-X program test, GEN-SQLCA (2) SQLCODEs, UBY-020 second part; T1261 guide sentences en/zh/ja, semantic-rules, reader list, p15 criterion, UBY-014 full record/status; docs 11/11 local; pool run on new machine
- 2026-12-31 02:20 runtime-engineer: committed 480b7ce95 on t1261-rm (on ed662c579). Pool targeted tests on i-070cb90864e39463f (run4.log): comp_decimal_by_the_rule 1 passed, numbers_of_bytes_which_cannot 1 passed, guide_on_the_number_of_a_group 1 passed; docs 11/11 local. Precheck base ed662c579 running
- 2026-12-31 02:24 runtime-engineer: precheck of 480b7ce95 against ed662c579 on i-070cb90864e39463f: commit, text, check, clippy, rules ok; results FAILED only by the same 408 untold base reds as the previous precheck; tests data_cases+usage_bytes 67 passed 0 failed, rules lib 178, semantics lib 48; docs 11/11 local. Returning to review
- 2026-12-31 02:40 runtime-engineer: unit suites on i-0bdd70cc7698a390e (selfcheck/T1261-logs/unit.log): data_cases 6 passed, semantics rm_dialect 16, model 50, interp micro_focus_dialects dialect_rm 4, graph layout_of_dialect_rm 1, rules files bytes_of_a_group 1, options dump COBALTITE_GOLDEN=full 7; Java micro_focus rm 2 passed 12 failed on the image javac -Werror try-with-resources warning (Cobol.java:307), same as on 4e14341ce, full log unit-java-warning.log. Submitted for unit review
## Result

- Commit 4e14341ce61ae91fff1f4dfb8ae4717e5e15ce17 on t1261-rm (base f926dbb54): the key storage.binary.group-bytes, RM and DIALECT"RM" items-without-usage, MF binary-items; P13 refusal naming the key and guide row; P14 ours; P15 hashes and script; P16 rule file extends ["MF-run", "RM"]; model expectation G 4+2 C 4+2.
- Tests on pool: data_cases usage_bytes_cases, rows_and_programs, dialect_rm_and_the_number_of_a_group, a_rule_file_with_groups/without, guide_on_the_number_of_a_group; semantics rm_dialect 16 and model 50; interp micro_focus_dialects dialect_rm 4; graph layout_of_dialect_rm; rules files bytes_of_a_group; options dump COBALTITE_GOLDEN=full new and old dumps; docs 11/11 local. Logs: selfcheck/T1261-logs/tests.log, p15.txt.
- P15: 4266 differing blocks; every changed line that changes a rule value is in a block with DIALECT"RM" (or DIALECT"rm") in its label; outside only rules.known...group-bytes.file provenance in after DIALECT"ACU", as in the base dump for the older without-dialect keys.
- Precheck of ed662c579 against f926dbb54 (selfcheck/T1261-logs/precheck-base-reds.log): commit, text, check, clippy, rules ok; results FAILED only by 408 untold base reds of the trial tree; tests FAILED only by base reds (compile undefined-call-dli-ibm T0048/T1141; cobaltite-ir when::tests::the_first_receiver_with_a_turn; cobaltite-java names::tests::the_runtime_uses_these_of_java_lang). Java micro_focus rm also fails on this image's javac -Werror try-with-resources warning (Cobol.java:307), not from this change.
- Docs: docs/using/other-results.md en, zh, ja; docs/execution/semantic-rules.md en, zh, ja; docs/dialects/compatibility/README.md and option-effects.md en, zh, ja; design/usage-bytes.md and design/cases/usage-bytes.tsv.

## Result, code return corrections (480b7ce95)

- Return corrections: guide other-results en/zh/ja and semantic-rules en/zh/ja state that an item without USAGE below such an item is refused too while an item with its own number or below no such item keeps its length; design reader list complete (lacks_bytes_of_group, sync boundary, cobsql USQ144, sql.rs GEN-SQLCA/SQLADR USQ145, number_of_item, java_of, message text) and p15 criterion stated; UBY-014 asserts the third record and status for RM (6605 11 0 with RM rules, 6605 8224 5376 with MF-run rules) and MF (status 3, 9/018); data_cases.rs. Tests: precheck 480b7ce95 vs ed662c579 (selfcheck/T1261-logs/precheck.log); docs 11/11 local.

## Unit loop (480b7ce95)

- Unit suites run in full from the pool: data_cases (usage_bytes_cases, rows_and_programs, dialect_rm_and_the_number_of_a_group, a_rule_file_with_group_bytes, a_rule_file_without_group_bytes, guide_on_the_number_of_a_group) 6 passed; semantics rm_dialect 16; model 50; interp micro_focus_dialects dialect_rm 4; graph layout_of_dialect_rm 1; rules files bytes_of_a_group 1; options dump COBALTITE_GOLDEN=full 7; docs 11/11 local. Java micro_focus rm: 2 passed, 12 failed from javac -Werror warnings in the generated runtime on this image (Cobol.java:307), unchanged from 4e14341ce. Logs: selfcheck/T1261-logs/unit.log, unit-java-warning.log.
- 2026-12-31 13:05 pm: merged in main b5e9126f3; batch 305 pushed (full test pm-20261231-105428 green; ODBC 37+99; release cost test ok; precheck rc=0 on afc8804a5).
