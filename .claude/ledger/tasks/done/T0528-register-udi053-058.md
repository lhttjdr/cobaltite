---
id: T0528
title: "Register the manual-silent 11.0 cobconfig Default refusals (inventory UDI053-058) as points"
owner: runtime-engineer
priority: medium
size: S
estimate_h: 1.5
actual_min: 21
progress: 100
state: merged
updated: 2026-12-25 17:08
commits: [bf22bc4ce, bd75d6182]
worktree: ../koopa-rs-t0527-mf32-key-check
branch: t0527-mf32-key-check
depends: T0503
claims: crates/cobaltite-runtime configuration.rs (11.0 parse_line refusals), crates/cobaltite-rules/unspecified/run.toml, docs/unspecified-behaviour.md
---

## Brief

T0503 made the unspecified policy reach configuration::parse_line. The 11.0 cobconfig "Default" refusals that rest on manual silence (inventory rows UDI053-058, docs/unspecified-inventory.tsv) are still plain refusals. Register each as a point with a literal decide at its place, tests at default and a non-default level, docs en/zh/ja. Source: tasks/T0503-mf32-cobconfig-tuners.md (Result, Open).

## Time
- 2026-12-25 16:42 → 16:54 (12 min) runtime-engineer
- 2026-12-25 16:59 → 17:08 (9 min) runtime-engineer (review fix)
- 2026-12-25 16:55 → 17:00 (5 min) reviewer
- 2026-12-25 17:05 → 17:10 (5 min) reviewer

## Log

- 2026-12-25 pm: created from T0503 report.
- 2026-12-25 16:45 runtime-engineer: URR045-URR050 in run.toml (URR area; UDI053-058 rows point to them), literal decides in configuration.rs parse_line (Taken::Default branch by tuner name; NUL quote). Searched records from the 11.0 pages (HRRTRHRTCF05/1E/1F/1P/1T/0S/11/12, GUID-0DC41FD2) and cyconf of SE 4.0 SP2; evidence section mf-cobconfig-defaults.
- 2026-12-25 16:52 runtime-engineer: EC2 check --workspace --tests 0 warnings; runtime configuration:: 11/11 (new points_of_the_tuners_of_11_0_...); interp micro_focus run_time_configuration + tuners_no_manual_settles_when_run_... 2/2; rules unspecified 21/21 (points_without_values now scans configuration.rs), manual_pages 3/3, docs_contents 3/3; java unspecified 2/2 after COBALTITE_WRITE_UNSPECIFIED=1 (+18 lines). Commit bf22bc4ce.

- 2026-12-25 17:00 reviewer: review of bf22bc4ce: 1 must-fix. crates/cobaltite-rules/unspecified/run.toml [URR045] what = "... other than the default of the platform (TRUE on Windows, FALSE on UNIX) ..." is inverted: configuration.rs BooleanOn(false, true) (Windows, UNIX), the tests (FALSE refused on UNIX, TRUE refused on Windows), its own searched text and docs/evidence all say FALSE on Windows, TRUE on UNIX. The what text is in every URR045 refusal message (Unspecified.java rows) -> misleading message; fix and regenerate Unspecified.java (COBALTITE_WRITE_UNSPECIFIED=1).
- 2026-12-25 17:00 reviewer: otherwise ok: literal decides at the place (Taken::Default branch after is_default, NUL quote); platform-unknown command_line_linkage stays a plain refusal before any decide; unit test Later+Underscored at refuse/measured/unguaranteed; run test default and unguaranteed, CFGFILE not written; points_without_values pattern decide("URR matches registry.decide("URR04x"; inventory rows; docs en/zh/ja, CJK spacing ok. Minor: execution.md row "refused where the platform is not known (point URR045)" reads as if the platform refusal were the point. No compile test of any cobconfig point (URR043-050); native calls the same configuration::start with first.unspecified: not blocking.
- 2026-12-25 17:07 runtime-engineer: review fixes bd75d6182: URR045 what (refused values TRUE on Windows / FALSE on UNIX; defaults the other way), Unspecified.java regenerated; mixed run (cobconfig read by later-level rules) 3.2/level-10 key mismatch now says a later level read the file (Configuration::read_by, keyed::Unchecked::NotRead, unchecked_keys_not_read_text), run test in isam_open_key_check_of_cobol_3_2_language_reference_58_80_85 + keyed unit test; execution.md command_line_linkage row reworded (en/zh/ja). EC2: check 0 warnings, runtime --lib 148/148, interp 6/6 + 9/9 + 2/2, rules 21+3+3, java unspecified 2/2, cli compile 1/1.

- 2026-12-25 17:10 reviewer: re-review of bd75d6182 PASS. URR045 what now "TRUE on Windows or FALSE on UNIX, not its defaults (FALSE on Windows, TRUE on UNIX)", matches BooleanOn(false, true) and tests; Unspecified.java 3 rows regenerated. Mixed run: Configuration.read_by set in load (file and no-file paths), KeyedShape::unchecked gives NotRead for 3.2/level-10 files when read by Later/Underscored, before the TRUE test; run test MF first + TRUE asserts the not-read text and no "its default"; unit test covers NotRead(false/true). execution.md en/zh/ja rewritten correctly, CJK ok. Nits (not blocking): docs say the message names "which level" read the file, it says "a later level, those of its first program"; read_by None (first program reads no configuration) still gives the "FALSE, its default" text; no run test for NotRead(true).

## Result

Review fixes: bd75d6182 (see the 17:07 log line).

Commit bf22bc4ce in t0527-mf32-key-check (after T0527 93e3329a7).

- Points URR045 command_line_linkage (non-default of the platform), URR046 entry_point_mapper=TRUE, URR047 error_on_duplicate_entry_point=TRUE, URR048 intra_process_record_locking=FALSE, URR049 strict_file_locking=FALSE, URR050 filename_quote_char NUL; no value recorded, refused at every level with the code; run refused at start before anything runs.
- Tests: runtime points_of_the_tuners_of_11_0_hrrtrhrtcf05_hrrtrhrtcf1e_hrrtrhrtcf1t_hrrtrhrtcf0s_hrrtrhrtcf11 (Later and Underscored, refuse/measured/unguaranteed); interp tuners_no_manual_settles_when_run_hrrtrhrtcf05_hrrtrhrtcf1e_hrrtrhrtcf1t_hrrtrhrtcf0s_hrrtrhrtcf11 (default and unguaranteed, nothing written); rules points_without_values_are_refused_at_every_level now includes configuration.rs.
- Inventory: URR043/URR044 rows added (553 rows, URR 44, 503 unknown); UDI053-058 marked registered as URR045-050. Registry count 317, URR 15 (en/zh/ja).
- Docs: unspecified-behaviour.md, dialects/compatibility/execution.md, evidence/README.md (en/zh/ja), unspecified-inventory.tsv; Unspecified.java regenerated.
- Java: JVM COBOL reads no cobconfig (unchanged). Native: same runtime code.
- Open: the other 11.0 Default-only tuners (acu_library, ansi_input_mode, arguments_are_initial, screen_cols, screen_lines) stay plain refusals; they were not in the inventory rows of this task.

## Notes for others
- 2026-12-25 16:21 pm: dispatched with T0527, same agent and branch, after it. Also add the missing URR043/URR044 rows to docs/unspecified-inventory.tsv and the URR count (batch 264 note).
- 2026-12-25 16:54 pm: 93e3329a7/bf22bc4ce verified; review dispatched. Five 11.0 tuners still plain refusals -> T0543.
- 2026-12-25 16:58 pm: review 1 must-fix (URR045 defaults reversed) + mixed-run message + execution.md wording. Sent back.
- 2026-12-25 17:07 pm: bd75d6182 verified; re-review sent.
- 2026-12-25 17:09 pm: re-review PASS; ready-to-merge.
- 2026-12-25 17:17 pm: in batch 267.
- 2026-12-25 17:18 pm: batch 267 stopped before the test (registry conflicts with e14d504f4, about 45 min needed, box stops 17:47). Next box round, first thing.
- 2026-12-25 18:38 pm: merged in batch 267 (main 1b7641b8d).
