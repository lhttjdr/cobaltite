---
id: T0527
title: "MF 3.2: OPEN checks keys (status 39) although 3.2 does so only with isam_open_key_check=TRUE"
owner: runtime-engineer
priority: high
size: S
estimate_h: 1.5
actual_min: 20
progress: 100
state: merged
updated: 2026-12-25 16:42
commits: [93e3329a7]
worktree: ../koopa-rs-t0527-mf32-key-check
branch: t0527-mf32-key-check
depends: T0503
claims: crates/cobaltite-runtime keyed.rs OPEN key check, tests, docs/execution.md
---

## Brief

Wrong result found by T0503 (tasks/T0503-mf32-cobconfig-tuners.md, Result): Vol 2 B2433-90046 ch 26 p. 19 says COBOL 3.2 does not check keys at OPEN unless isam_open_key_check=TRUE, but keyed.rs gives status 39 on a key mismatch at every MF level. For MF:3.2 take the NOKEYCHECK path by default; isam_open_key_check=TRUE is today point URR044 (T0503) — decide whether that point can now be implemented (the page settles it) and retire it if so. Test at MF:3.2 with a key mismatch: no status 39; at 4.1+/11.0 unchanged. Java: JVM COBOL reads no cobconfig; check what Java does at MF:3.2 and keep it equal or refuse before running.

Done: code checklist of the ledger README.

## Time
- 2026-12-25 16:22 → 16:42 (20 min) runtime-engineer
- 2026-12-25 16:55 → 17:00 (5 min) reviewer
- 2026-12-25 17:05 → 17:10 (5 min) reviewer

## Log

- 2026-12-25 pm: created from T0503 report.
- 2026-12-25 16:25 runtime-engineer: p. 19 (system-reference-2-19.htm) FALSE = keys not verified at OPEN, default; I/O afterwards untold -> refuse the mismatching OPEN as NOKEYCHECK does (plain refusal, like unchecked_keys_text). URR044 already lost isam_open_key_check=TRUE in T0503 6fc2299d2, nothing to retire.
- 2026-12-25 16:35 runtime-engineer: keyed::Unchecked {Directive, Cobol32, Level10}; KeyedShape.edition (from IR Keyed.edition) + Configuration.isam_open_key_check; level 10 merges 3.2 value; level 10 + unknown platform names the platform. Java: every 3.2/level-10 file already refused before running (mapping), test extended with an indexed file.
- 2026-12-25 16:40 runtime-engineer: EC2 check --workspace --tests 0 warnings; runtime --lib 147/147; interp micro_focus_3_2_files 6/6 (+1 ignored runner), mf_run_time_directives 9/9; java micro_focus filename_mapping+run_time_directives 2/2; rules manual_pages 3/3; cli compile compiled_programs_do_what_run_does 1/1 (not skipped; new keycheck-mf32, keycheck-on-mf32). Commit 93e3329a7.

- 2026-12-25 17:00 reviewer: review of 93e3329a7 PASS for T0527 itself. Checked: KeyedShape::unchecked (Directive first, relative files have no keys, Later/Underscored unchanged); Edition::of from syntax (non-MF and plain MF -> Later); level-10 merge assigns c.isam_open_key_check before the equality test (so TRUE reads alike); platform-unknown arm; 11.0 parse_line ignores isam_open_key_check as an unknown tuner (arm unreachable there); run test TRUE/FALSE/none at 3.2 and 10, later levels 39; compile keycheck-mf32 (! lines exclude 39/00) and keycheck-on-mf32; Java refuses 3.2/level-10 indexed files; docs en/zh/ja, CJK spacing ok; compatibility README row links execution.md, no claim change.
- 2026-12-25 17:00 reviewer: doubt (not blocking): a mixed run whose first program is of a later level reads cobconfig by 11.0 rules, which drop `set isam_open_key_check=TRUE`; a 3.2 OPEN with mismatching keys is then refused with "isam_open_key_check is FALSE, its default ... with isam_open_key_check=TRUE such an OPEN gives 39" although the file sets TRUE: misleading wording, safe result. Suggest naming the reading level in that case. Compiled MF:10 TRUE/FALSE has no compile test (shared runtime path; run test covers it).
- 2026-12-25 17:00 reviewer: question answered: the 3.2 FALSE refusal rests on silence after the search (p. 19, Vol 2 index, LR pp. 58/80/85, changes.1.html), so by design.md it qualifies as a registered point (no value possible for MF, refused at every level); its sibling NOKEYCHECK (unchecked_keys_text) is a plain refusal too and neither is in docs/unspecified-inventory.tsv. Recommend a medium follow-up registering both (or at least inventory rows); MF:10 FALSE stays plain (the product decides, not silence).

- 2026-12-25 17:10 reviewer: re-review of bd75d6182 PASS. URR045 what now "TRUE on Windows or FALSE on UNIX, not its defaults (FALSE on Windows, TRUE on UNIX)", matches BooleanOn(false, true) and tests; Unspecified.java 3 rows regenerated. Mixed run: Configuration.read_by set in load (file and no-file paths), KeyedShape::unchecked gives NotRead for 3.2/level-10 files when read by Later/Underscored, before the TRUE test; run test MF first + TRUE asserts the not-read text and no "its default"; unit test covers NotRead(false/true). execution.md en/zh/ja rewritten correctly, CJK ok. Nits (not blocking): docs say the message names "which level" read the file, it says "a later level, those of its first program"; read_by None (first program reads no configuration) still gives the "FALSE, its default" text; no run test for NotRead(true).

## Result

Commit 93e3329a7 in t0527-mf32-key-check.

- MF:3.2 OPEN of an indexed file checks keys only with isam_open_key_check=TRUE (39); FALSE (default, or no file) refuses an OPEN whose keys do not match (keyed::unchecked_keys_of_cobol_32_text), matching keys open as before. MF:10: TRUE 39, FALSE refused asking for the product. Later levels unchanged (39).
- Level 10 + unknown platform + COBCONFIG: the line refusal now names the platform (3.2 refusal + "3.2 reads the file only on UNIX"), not the product.
- Native = run (compile tests); Java refuses every 3.2/level-10 file before running.
- Tests: runtime unchecked_keys_of_cobol_3_2_bb243390046_15153_19, tunables_of_cobol_3_2_bb243390046_15153_19 (extended); interp isam_open_key_check_of_cobol_3_2_language_reference_58_80_85 (TRUE/FALSE/none, MF:10, OC4.1/SX4.0SP2/MF), cobconfig_of_level_10_without_platform_bb243390046_15153_19; compile keycheck-mf32, keycheck-on-mf32; java filename_mapping_of_cobol_3_2_is_not_translated_bb243390044_15145_51.
- Docs: dialects/compatibility/execution.md, evidence/README.md (en/zh/ja). Compatibility README row unchanged (it links to execution.md, no claim changed).
- Open: a run whose first program is of a later level reads cobconfig by 11.0 rules, so a 3.2 program in it gets FALSE (refused on mismatch, never a wrong 39).

## Notes for others
- 2026-12-25 15:56 pm: from T0503 re-review (tasks/T0503-*.md): (a) its run test cannot tell isam_open_key_check TRUE from FALSE until this task makes FALSE skip the check: extend it to show both. (b) Under MF:10 on an unknown platform with COBCONFIG set, a set line is refused with the "name the product" message though the missing fact is the platform (configuration.rs): fix the message while here, with a run test.
- 2026-12-25 16:21 pm: dispatched after batch 264 (main c15f90841).
- 2026-12-25 16:54 pm: 93e3329a7/bf22bc4ce verified; review dispatched. Five 11.0 tuners still plain refusals -> T0543.
- 2026-12-25 16:58 pm: review PASS (93e3329a7); merges with T0528 (same branch).
- 2026-12-25 17:09 pm: re-review PASS; ready-to-merge.
- 2026-12-25 17:17 pm: in batch 267.
- 2026-12-25 17:18 pm: batch 267 stopped before the test (registry conflicts with e14d504f4, about 45 min needed, box stops 17:47). Next box round, first thing.
- 2026-12-25 18:38 pm: merged in batch 267 (main 1b7641b8d).
