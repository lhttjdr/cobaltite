---
id: T1332
title: The Windows run on GitHub gets through: tests shared out over several jobs
short: GitHub 的 Windows 测试拆成多份并行，能跑完
state: blocked
wait_reason: "等您给 GitHub 授权（gh auth refresh -h github.com -s workflow）"
priority: high
size: S
estimate_h: 3
owner: -
worktree: /home/demo/Workspaces/koopa-rs-t1332
branch: t1332
depends: []
claims: []
progress: 0
batch: -
---

## Brief

The run of 2026-12-31 (52936399913) was cancelled at its limit of 2 h: 34 of about 370 test binaries were done (build 14 min; data_cases 17 min, call_cases 16, arithmetic_cases 9, directive_cases 7, compile 7). One red: copy_before_program::other_shapes_keep_their_result_mlf_123 (the full Windows path in a message, the test expects the bare name). Wanted: one build, the binaries shared out over about 10 jobs by their times (public repository, minutes are free, 20 jobs at once), one summary, each under 60 min; what cannot run on Windows is told. Then the reds one by one. FBR-164 of T0702 waits for it.

## Log

- 2026-12-31 20:32 pm: waits for the user: the gh token lacks the scope `workflow` (gh auth refresh -h github.com -s workflow). Then push t1332, read the run, list the reds.
- 2026-12-31 20:17 build-runner: started. The full-path message is the same on Linux and Windows: check gives the canonical name (`line_splitter.rs` canonical_name, without `\\?\`); the test takes the folder off with `/` and with `\\?\`, which on Windows matches nothing. Test corrected, no defect of the program.
- 2026-12-31 20:22 build-runner: times of all binaries as of 2026-12-28 from the green run 52283889669 (70 min of tests); since then the *_cases suites came.
- 2026-12-31 20:23 build-runner: `git push origin t1332` refused by GitHub: the token of `gh` (scopes gist, read:org, repo) may not change a workflow file without the scope `workflow` (same finding as found.md of 2026-12-30). Tried once, not by another way. No Windows run happened.
- 2026-12-31 20:23 build-runner: tools/ci/windows_tests_test.py 5 of 5; plan, doc, run and sum tried on a small cargo workspace on Linux: a failing test, a crash, a hang and a part not begun are all red; actionlint without a finding; `local-run.sh check cobaltite-cli` without a warning. Not tested: anything on Windows, and the corrected test itself (only compiled).

## Time
- 2026-12-31 20:17 → 20:23 build-runner

## Result

Commits in t1332 (local, not pushed): 226561a674 the change; 3a3ec85c81 TEMPORARY trigger (branch t1332, and copy_before_program in the Linux job), to be dropped before the merge.

- test.yml: `build` (one build, plan, artifact, doc tests), `run` (12 jobs, tests stopped after 45 min, limit 58), `test` (summary; red unless every listed test of every binary ran). `check`, `terminal`, `note` stay. No new permission; new action: actions/download-artifact@v8.
- tools/ci/windows_tests.py shares out longest first by tools/ci/windows-times.tsv (321 times, 320 of them measured on GitHub 2026-12-28 to 31, three_ways is a guess of 30 min); a binary without a time counts 60 s; long ones are shared out by test. Expected: about 20 min of tests for each job.
- copy_before_program: `check` shows the canonical full name on every system; the test's own removal of the folder failed on Windows (`/`, `\\?\`). No defect of the program.

Next, once the scope is there: push t1332, read the run, renew windows-times.tsv from its artifact, list the reds here, drop the temporary commit.

### Reds of Windows: not known for the present tree

Red in the last two runs which got to the end (52443809547 and 52468572663, 2026-12-29, older code; some may be corrected since):

- cobaltite-cli arithmetic_cases: the_guide_on_floating_moves_hrlhlhpdfa02 (52468572663)
- cobaltite-cli compile: compiled_programs_do_what_run_does (52443809547, 52468572663)
- cobaltite-cli compile: static_items_are_refused_when_compiling_as_run_does_guid_cf8f85bd (52443809547, 52468572663)
- cobaltite-cli library_files: the_example_splits_and_joins_hrclrhcall0b (52468572663)
- cobaltite-cli library_files: the_name_of_the_current_folder_hrclrhcall2c_fhdire (52468572663)
- cobaltite-cli library_routines: library_cases (52468572663)
- cobaltite-cli library_routines_java: library_cases_in_java (52468572663)
- cobaltite-cli two_runs: changes_whose_file_was_removed_and_made_anew_are_told_hrlhlhcpro01u019_hrlhlhpdfa07 (52443809547, 52468572663)
- cobaltite-cli two_runs: lost_changes_are_not_written_over_those_of_another_run_hrlhlhcpro01u019_hrlhlhpdfa07 (52443809547, 52468572663)
- cobaltite-interp micro_focus: item_o_before_a_literal_is_told_in_the_guide_nskd_n6eaypo1irdmhigag (52443809547, 52468572663)
- cobaltite-interp micro_focus: name_of_a_function_is_told_in_the_guide_hrlhlhpdf206 (52468572663)
- cobaltite-java markup: micro_focus::tutorial_on_json_parse_omh1742952288002 (52443809547, 52468572663)
- cobaltite-java markup: unspecified::characters_of_json_parse_uxj029_ro5pkrtyxxpyrfrc_2cbqw (52443809547, 52468572663)
- cobaltite-java micro_focus: an_unended_line_before_an_error_hrcdrhcdir4z_udi079 (52443809547, 52468572663)
- cobaltite-java micro_focus: other_files_and_names_with_outdd_hrcdrhcdir4z_hrlhlhpdf409_bkfhfhshafs012_bkfhfhnameu002 (52443809547, 52468572663)
- cobaltite-java micro_focus: records_and_other_files_with_indd_hrcdrhcdir3o_hrlhlhpdf409_bkfhfhshafs012_bkfhfhnameu002 (52443809547, 52468572663)
- cobaltite-java micro_focus: two_runs_at_once_with_indd_and_outdd_bkfhfhshafs012_hrcdrhcdir82 (52443809547, 52468572663)

## Notes for others
