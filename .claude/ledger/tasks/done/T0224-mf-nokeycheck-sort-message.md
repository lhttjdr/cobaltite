---
id: T0224
title: MF NOKEYCHECK - SORT USING refuses with a correct message; COMP directive tests for NOT ON SIZE ERROR alone and COMP-X
owner: runtime-engineer
priority: 2
size: S
estimate_h: 0.3
actual_min: 42
progress: 100
state: merged
worktree: ../koopa-rs-t0224-mf-nokeycheck-sort
branch: t0224-mf-nokeycheck-sort
depends: [T0216]
claims: [crates/cobaltite-interp/src/sorting.rs (sort_open), crates/cobaltite-native/src/lib.rs (sort_open), crates/cobaltite-interp/tests/mf_run_time_directives.rs, apps/cobaltite-cli/tests/compile.rs (one case) + new fixture, docs/{,zh/,ja/}compatibility.md (the NOKEYCHECK OPEN sentence only)]
evidence: [tasks/T0216-mf-directives-runtime-b2.md Log (delta review)]
commits: [09da3705c]
updated: 2026-12-22 21:40
---

## Brief

From the T0216 delta review: SORT USING of a NOKEYCHECK file whose keys differ ends the run with "failed opening … 39" (sorting.rs:126→107), which is misleading because under NOKEYCHECK the open would not give 39. Call refused_open in sort_open (sorting.rs:121) so the refusal names NOKEYCHECK, with a test. Also add the missing cases in tests/mf_run_time_directives.rs (45-87): NOT ON SIZE ERROR alone and a COMP-X target under the COMP directive, each pinned to T0211's rules.

## Time
- 2026-12-22 20:58 → 21:04 runtime-engineer (6 min)
- 2026-12-22 21:04 → 21:09 runtime-engineer (5 min)
- 2026-12-22 21:09 → 21:15 runtime-engineer (6 min)
- 2026-12-22 21:15 → 21:20 runtime-engineer (5 min)
- 2026-12-22 21:20 → 21:40 runtime-engineer (20 min, EC2 run)

## Log

- 2026-12-22 pm: created from the T0216 delta review.
- 2026-12-22 20:58 runtime-engineer: started; read the T0216 delta review, the files.rs OPEN hook (refused_open on 39), keyed.rs unchecked_keys_text (it names NOKEYCHECK and HRCDRHCDIR3Z), T0211 tests (size_errors.rs micro_focus_comp_5_comp_x_not_alone_gor1gbcfj), evidence.md#not-on-size-error-alone.
- 2026-12-22 21:00 runtime-engineer: sorting.rs sort_open: on status 39 calls self.file(id).refused_open(name) before pass_output and sorts_without_files, so SORT/MERGE USING of a NOKEYCHECK file whose keys differ is refused with the OPEN text (home() is private to files.rs; file() is the pub(crate) accessor of the same Opened). MF sort.missing-files = "error", so the KEYCHECK case still ends with "opening F2 for SORT failed with the status 39".
- 2026-12-22 21:02 runtime-engineer: tests appended at the end of tests/mf_run_time_directives.rs: comp_without_value_not_on_size_error_alone_hrcdrhcdir1z, comp_without_value_comp_x_target_gor1gbcfj, key_check_sort_using_hrcdrhcdir3z (helper sorting_two_keys). Not built: box down. Progress 80% = code and tests written; EC2 run and commit left (about 0.2 h with the box).
- 2026-12-22 21:08 runtime-engineer: PM: claims widened to the compatibility sentence and native check. Native sort_open (cobaltite-native lib.rs ~2084) was not silent but ended with the same misleading "failed … 39"; added the refused_open check as in cbl_open (+6 lines). docs/compatibility.md 3527, zh/ja 2586: only that sentence now also names the open of SORT/MERGE USING. No native test added (a CLI compile fixture would be outside the claims; T0216 has nokeycheck-mf for OPEN).
- 2026-12-22 21:14 runtime-engineer: PM asked for the native test. Added fixture apps/cobaltite-cli/tests/compile/nokeycheck-sort-mf.{cbl,args,shows} (SORT USING F1 with matching keys sorts, then SORT USING F2 refused; .shows pins the refusal text in run, and compiled_programs_do_what_run_does compares the compiled program with run) and, appended at the end of compile.rs, sort_using_a_file_with_unchecked_keys_is_not_supported (compiled program: BBY AAX F1 SORTED, then unchecked_keys_text("F2"), no "status 39", exit not 0).
- 2026-12-22 21:30 reviewer: CHANGES. The SORT tests can never get a 39: records AAX/BBY give F2 (key = 3rd byte) the distinct keys X, Y, so KeyedFile::open of F2 returns 00 (keyed.rs:400-421 detects only duplicates). key_check_sort_using_hrcdrhcdir3z (mf_run_time_directives.rs, sorting_two_keys 'BBY') and fixture nokeycheck-sort-mf.cbl ('BBY') both fail; use 'BBX' as two_keys does, expected BBX/AAX. sorting.rs and native lib.rs code, COMP tests, docs, native exit 3 (lib.rs:379) OK. MERGE goes through the same sort_open but has no test.

- 2026-12-22 21:20 runtime-engineer: pre-review fix: records were AAX/BBY, so F2 keys (X, Y) were distinct and no 39 arose (keyed.rs open only notices duplicates). Now BBX in sorting_two_keys and nokeycheck-sort-mf.cbl; expected BBX/AAX in the interp test, .shows and compile.rs:503. sorting_two_keys now takes the statement; added a MERGE W ... USING F1 F2 case (refused with unchecked_keys_text("F2"), no status 39, no DONE).

- 2026-12-22 21:40 runtime-engineer: EC2: first run interp 7/8, key_check_sort_using failed: (1) the RETURN line passed column 72 ("END-R is not defined"), split; MERGE/SORT statements split too; (2) with KEYCHECK, MF sort.file-status = set makes the 39 end the run through done() ("opening F2 (path) failed with the status 39"), not sorting::failed_text: expectation changed. Rerun: interp mf_run_time_directives 8/8; cli --test compile 11/11 with --nocapture, no Skipped (fixture nokeycheck-sort-mf in compiled_programs_do_what_run_does); cargo check --locked --workspace --tests: 0 warnings. target/tmp deleted. Committed 09da3705c.

## Result

Committed 09da3705c on t0224-mf-nokeycheck-sort. Tests: interp --test mf_run_time_directives 8/8; cli --test compile 11/11, no Skipped; workspace check 0 warnings.
- crates/cobaltite-interp/src/sorting.rs, sort_open (+8 lines): the NOKEYCHECK refusal on the 39 of SORT's open, with the OPEN text (keyed::unchecked_keys_text, HRCDRHCDIR3Z).
- crates/cobaltite-interp/tests/mf_run_time_directives.rs (appended at the end), 3 tests:
  - NOT ON SIZE ERROR alone on PIC 99 COMP under COMP: 13+150 refused (HRCDRHCDIR1Z), phrase not taken; 13+1 gives NOT, 14.
  - COMP-X target, with and without COMP alike (gor1gbCfj_mv7KpGDb7mTQ): no phrase 163; ON SIZE ERROR SE, 013; NOT alone 013, phrase skipped; fitting NOT alone NOT, 014.
  - SORT USING F2 (records AAX, BBX: F2 key X twice): KEYCHECK ends with "opening F2 (…) failed with the status 39"; NOKEYCHECK refused with unchecked_keys_text("F2"), no "status 39"; NOKEYCHECK USING F1 sorts BBX, AAX, DONE; MERGE USING F1 F2 under NOKEYCHECK refused.

EC2 commands (worktree t0224-mf-nokeycheck-sort):
- `ec2.sh t0224-mf-nokeycheck-sort 'cargo test --locked --no-fail-fast -p cobaltite-interp --test mf_run_time_directives 2>&1 | grep -E "test result|FAILED|panicked|error:|overflow|signal"'` (expect 7 passed)
- `ec2.sh t0224-mf-nokeycheck-sort 'cargo check --locked --workspace --tests 2>&1 | grep -E "^(warning|error)" | sort | uniq -c'`
- Then commit both files with the trailer `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`.

- crates/cobaltite-native/src/lib.rs, Ctx::sort_open (+6 lines): the same refusal for compiled programs.
- apps/cobaltite-cli/tests/compile/nokeycheck-sort-mf.cbl, .args, .shows (new fixture) and compile.rs sort_using_a_file_with_unchecked_keys_is_not_supported (appended at the end).
- `ec2.sh t0224-mf-nokeycheck-sort 'cargo test --locked --no-fail-fast -p cobaltite-cli --test compile -- --nocapture 2>&1 | grep -E "Skipped|test result|FAILED|panicked|error:|overflow|signal"'` : must print no "Skipped" (native options need clang / COBALTITE_CLANG on the box); the fixture runs inside compiled_programs_do_what_run_does.
- `ec2.sh t0224-mf-nokeycheck-sort 'cargo check --locked -p cobaltite-native'` is covered by the workspace check above.
Docs: docs/compatibility.md 3527, docs/zh and docs/ja 2586 (that sentence only).

## Notes for others
- 2026-12-22 20:58 pm: dispatched (box down).
- 2026-12-22 21:04 runtime-engineer: docs/compatibility.md line 3527 (en/zh/ja) says NOKEYCHECK refuses "that `OPEN`"; with this change the open that SORT/MERGE USING does is refused too (run only; the native cbl_open path for SORT USING was not checked; LLVM and Java refuse NOKEYCHECK anyway). PM: add "and the open of SORT or MERGE USING" in the commit, or open a docs task.
- 2026-12-22 21:02 pm: written; asked to update the compatibility.md NOKEYCHECK sentence (claims widened) and to check native cbl_open.
- 2026-12-22 21:03 pm: native sort_open fixed too; asked for a CLI compile fixture test (claims widened).
- 2026-12-22 21:04 pm: written (native fixture added); pre-review dispatched.
- 2026-12-22 21:07 pm: pre-review CHANGES (test data cannot give 39: BBY→BBX); sent back.
- 2026-12-22 21:08 pm: test data fixed (BBX), MERGE case added; pre-review fix verified by grep; blocked on the next box round.
- 2026-12-22 21:46 pm: 09da3705c verified; ready-to-merge (batch 202). Test-round edits were test text only (column 72, KEYCHECK status 39 text).
- 2026-12-22 21:55 pm: merged in batch 202, main 9b151333f pushed.
