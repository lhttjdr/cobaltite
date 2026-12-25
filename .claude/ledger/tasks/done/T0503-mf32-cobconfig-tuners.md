---
id: T0503
title: "MF 3.2 cobconfig: its own tuner list (Vol 2 ch 26) instead of 11.0's"
owner: runtime-engineer
priority: high
size: S
estimate_h: 1.5
actual_min: 38
progress: 100
state: merged
worktree: ../koopa-rs-t0503-mf32-tuner-list
branch: t0503-mf32-tuner-list
depends: T0243, T0499
claims: crates/cobaltite-runtime configuration.rs tuner tables, tests, docs/execution.md
started: 2026-12-25 15:10
finished: 2026-12-25 15:35
commits: [3d004d31b, 6fc2299d2]
updated: 2026-12-25 15:54
evidence: [BB243390046.15153/19, BB243390046.15153/54]
---

## Brief

MF:3.2 still checks cobconfig against the 11.0 tuner list. Use the 3.2 list of System Reference Vol 2 (B2433-90044) ch 26: tuners unknown to 3.2 refused, 3.2-only tuners handled or refused as not yet, each with a test citing the page.
Standard checklist: refusals tested at their place; manual-silent behaviour as registered points (literal decide code); docs en/zh/ja; compile before committing.

## Time
- 2026-12-25 15:10 → 15:35 runtime-engineer (25 min)
- 2026-12-25 15:41 → 15:54 runtime-engineer (review fixes, 13 min)

## Log

- 2026-12-25 pm: created from T0243 Result (Open).
- 2026-12-25 15:26 runtime-engineer: 3.2 list read (BB243390046.15153/19: 14 tunables; p.54 isam_block_size). configuration.rs: COBOL_32 table, tuner_of by edition, URR043 (no tunable of 3.2, >80 lines, long comment, leading-0 number), URR044 (4 unsettled non-defaults), Level10 reads both and refuses differences; policy plumbed to start() (interp/native lib.rs one arg each). EC2: runtime configuration:: 10/10, interp micro_focus_3_2_files 4/4 (+1 ignored runner). progress 60 (code+tests; docs, registry docs, check left).

- 2026-12-25 15:33 runtime-engineer: more run tests (long line, long comment, setenv on Windows); docs en/zh/ja execution.md (section tunables-of-cobol-3-2), unspecified-behaviour (table + bullet), compatibility README MF:3.2 row. Out-of-claim edits, one argument each: interp/src/lib.rs and native/src/lib.rs pass &first.unspecified to configuration::start; registry rows in cobaltite-rules/unspecified/run.toml. cargo check --workspace --tests: 0 warnings. Commit 3d004d31b. progress 100 (brief steps done, tests green).

- 2026-12-25 15:53 runtime-engineer: review fixes. isam_open_key_check=TRUE settled (LR 58 rule 6, LR 80 status 39, LR 85 fixed file attributes, changes.1 ISAM Key Check): taken, interp run gives 39 (isam_open_key_check_of_cobol_3_2_language_reference_58_80_85). same_proc_excl_detection=TRUE settled (changes.1 ~1316, dgux man2-changes, UG 35/36 9/065, SR1 30): not-yet refusal citing them. URR044 = command_line_linkage FALSE (UG p.18 cited) + long_filenames FALSE (SR1 p.59 cited); index text fixed. 3.2 off UNIX: every line refused (set and setenv). Docs en/zh/ja: execution.md, unspecified-behaviour, evidence README #mf-3-2-tunables (isam_block_size p.19 vs p.54 noted). EC2: runtime --lib 146/146, interp micro_focus_3_2_files 5/5 (+1 ignored), micro_focus configuration 1/1, rules unspecified 20/20, manual_pages 3/3, docs_contents 3/3, check --workspace --tests clean. Commit 6fc2299d2.

## Result

Review fixes: commit 6fc2299d2 (see the 15:53 log line). URR044 now holds only command_line_linkage=FALSE and long_filenames=FALSE; isam_open_key_check=TRUE runs (39), same_proc_excl_detection=TRUE refused as not yet; Set Lock_Mode case left to T0528.

Commit 3d004d31b in t0503-mf32-tuner-list.

- MF:3.2 reads cobconfig by its own 14 tunables (BB243390046.15153/19), table COBOL_32 in configuration.rs; Later/Underscored keep the 11.0 list.
  - Done: cobconfig_error_report, command_line_accept. Any value: dynamic_dictionary_limit, dynamic_memory_limit, isam_block_size (p. 54 too), lock_mode 0-2, program_search_order, shared_memory_segment_size. Default only, not-yet refusal: noretry_on_decl, skip_on_lock.
  - URR043 (new, refuse at every level): a name that is no 3.2 tunable (11.0 tuners included), a non-comment line > 80 chars, a comment > 80 with its line end, a number with leading 0. URR044: command_line_linkage=FALSE, isam_open_key_check=TRUE, long_filenames=FALSE, same_proc_excl_detection=TRUE.
  - Wrong values for 3.2 end the run without COBRT079 (3.2 gives no number). setenv on Windows refused citing the page. MF:10 parses each line as 3.2 and as 4.1 and refuses differences (name the product).
  - Policy plumbing: configuration::start/load/parse take the policy (first program); interp and native pass &first.unspecified.
  - The 3.2 refusal of the external file mapper in files.rs is now reachable only when a later-level first program turned it on; pinned by a two-program run in interp.
- Tests (EC2): runtime --lib 146/146 (configuration:: 10, new tunables_of_cobol_3_2_bb243390046_15153_19); interp micro_focus_3_2_files 4/4 (+1 ignored runner; new tunables_of_cobol_3_2_when_run_bb243390046_15153_19), micro_focus run_time_configuration 1/1; java micro_focus configuration_of_jvm_cobol 1/1; rules unspecified 20/20, manual_pages 3/3, docs_contents 3/3; cargo check --workspace --tests clean.
- Docs: docs/{,zh/,ja/}dialects/compatibility/execution.md, unspecified-behaviour.md, dialects/compatibility/README.md.
- Open (for the PM, not done here):
  - 3.2 keyed files: p. 19 says keys are not checked at OPEN unless isam_open_key_check=TRUE, but keyed.rs gives 39 on a key mismatch for every MF level; for 3.2 the default should be the NOKEYCHECK path (refuse when keys differ). Pre-existing, independent of cobconfig.
  - 3.2 setenv: the page says a value is one word or several in quotation marks; quotes are kept as they are today (as for 11.0).
  - The 11.0 Taken::Default refusals that rest on manual silence (inventory UDI053-UDI058) are still plain refusals, not registered points; the policy is now available in parse_line, so a follow-up can register them.
  - Java: unaffected (JVM COBOL does not read cobconfig; COBCONFIGJVM is refused).

## Notes for others
- 2026-12-25 15:10 pm: dispatched (main e293fbb5e).
- 2026-12-25 15:35 pm: 3d004d31b verified; review dispatched. Follow-ups T0527 (3.2 key check at OPEN), T0528 (register UDI053-058).
- 2026-12-25 15:46 pm: review returned (1 must-fix): URR044 registered before search finished; isam_open_key_check=TRUE settled by LR-58/80/85 + changes.1.html; same_proc_excl by changes.1.html ~1316, UG p.35, SR1 p.30; long_filenames cite SR1 p.59; evidence README. Doubts: setenv vs set on Windows, isam_block_size p.54 vs p.19. Sent back to author.
- 2026-12-25 15:55 pm: fix 6fc2299d2 verified; re-review sent.
- 2026-12-25 15:56 pm: re-review PASS (6fc2299d2); ready-to-merge (batch 264).
- 2026-12-25 16:20 pm: merged in batch 264 (main c15f90841).
