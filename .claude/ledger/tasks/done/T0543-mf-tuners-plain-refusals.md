---
id: T0543
title: "MF 11.0 cobconfig: acu_library, ansi_input_mode, arguments_are_initial, screen_cols, screen_lines are plain refusals"
owner: runtime-engineer
priority: medium
size: S
estimate_h: 1.5
actual_min: 32
progress: 100
state: merged
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0543-mf-tuners
branch: t0543-mf-tuners
depends: T0527
commits: [8e5128eba, 72666a7ed]
claims: crates/cobaltite-runtime configuration.rs, run.toml, docs/execution.md, unspecified-behaviour.md
---

## Brief

From T0527/T0528 (tasks/T0528-register-udi053-058.md, Open): five 11.0 tuners are refused without a registered point. For each, find what the 11.0 pages say; implement it, refuse as "not yet" with a page, or register a point (URR051+) with a literal decide, tested at default and non-default level. Docs en/zh/ja. Start after T0527/T0528 are merged.

## Time
- 2026-12-25 18:40 → 19:07 runtime-engineer (27 min)
- 2026-12-25 19:10 → 19:15 runtime-engineer (5 min)
- 2026-12-25 19:08 → 19:20 reviewer (12 min, review)
- 2026-12-25 19:16 → 19:20 reviewer (4 min, re-review)

## Log

- 2026-12-25 pm: created from T0528 report.

- 2026-12-25 18:40 runtime-engineer: started; reading configuration.rs and T0528 points.

- 2026-12-25 18:56 runtime-engineer: code+docs done: URR051 arguments_are_initial, URR052/053 screen_cols/lines (configuration.rs), URR054 3.2 FALSE, URR055 NOKEYCHECK (keyed.rs, policy of the program via KeyedShape.unspecified; ir::shape takes the Program); acu_library/ansi_input_mode stay plain 'not done here' (pages tell what TRUE does). Extra paths beyond claims: keyed.rs, connection.rs, ir rules.rs, interp files.rs/lib.rs, llvm emit.rs, tests, options.md, evidence (no other running task claims them). Progress 70% (code+docs; tests pending). Starting EC2.

- 2026-12-25 19:07 runtime-engineer: EC2: check --workspace --tests 0 warnings; runtime lib configuration::/keyed:: 23/23; rules unspecified 21/21, manual_pages 3/3; interp micro_focus 188/188, mf_run_time_directives 9/9, micro_focus_3_2_files 6/6; java unspecified 2/2 (after regenerating Unspecified.java), java micro_focus 78/78; cli compile sort_using_a_file_with_unchecked_keys 1/1 (native built, not skipped). Committed 8e5128eba. Progress 100% (brief steps all done).

- 2026-12-25 19:20 reviewer: 8e5128eba MUST-FIX (2). (1) The non-default level is not shown to reach the place: every new unguaranteed/measured assertion checks only "no level accepts it", which refusal_text (cobaltite-rules unspecified.rs:463) appends at the default level too, so a KeyedShape.unspecified that never arrives (interp shape(f,p), postcard meta in native) would still pass. Assert "unguaranteed was asked, but no choice is recorded" (and "measured was asked, but no source may be measured for MF" at measured), as micro_focus.rs:4977/5263 do, in compile.rs:53, mf_run_time_directives.rs:167/182, micro_focus_3_2_files.rs:230-233, the tuners test of micro_focus.rs (URR051-053), configuration.rs:1322; URR054/055 have no place test at measured. (2) docs/unspecified-behaviour.md:887 and docs/ja/unspecified-behaviour.md:887 change "3 by T0510" to T0515; the inventory has 3 T0510 rows and no T0515, zh keeps T0510: revert in en/ja. Otherwise OK: shape() has 3 call sites (interp files.rs:44,460; llvm emit.rs:626), all pass the program, no policy lost; the Accept branch of keyed.rs unsettled still refuses; counts 329 / URR 20 / 565 rows match; compatibility README unchanged is right; Java untouched is consistent.

- 2026-12-25 19:15 runtime-engineer: review fixes: level-specific texts (measured/unguaranteed) checked at every refusing place, default checks their absence; measured added for URR054/URR055; T0510 restored in en/ja inventory line. EC2: check 0 warnings; runtime 23/23; interp micro_focus 188/188, mf_run_time_directives 9/9, micro_focus_3_2_files 6/6; cli compile 1/1 (native built, measured+unguaranteed); rules manual_pages 3/3, unspecified 21/21. Committed 72666a7ed.

- 2026-12-25 19:20 reviewer: 72666a7ed PASS. Every place listed (compile.rs, mf_run_time_directives.rs OPEN and SORT USING, micro_focus_3_2_files.rs, micro_focus.rs tuners, configuration.rs unit) checks "measured was asked, but no source may be measured for MF" / "unguaranteed was asked, but no choice is recorded" at the non-default levels and the absence of " was asked, but " at the default; URR054 (both configs) and URR055 (interp OPEN, SORT USING, compiled) now run at measured too; T0515 gone from en/zh/ja, T0510 restored. No code changes, tests only plus the doc line.

## Result

Commit 8e5128eba in t0543-mf-tuners (from main 1b7641b8d).

- Points: URR051 arguments_are_initial=TRUE, URR052 screen_cols, URR053 screen_lines (configuration.rs, refused at run start); URR054 OPEN by MF:3.2 with isam_open_key_check FALSE of mismatched keys, URR055 NOKEYCHECK OPEN (and SORT/MERGE USING open) of mismatched keys (keyed.rs, refused at the OPEN). No value recorded: refused at every level. Policy of the program reaches the OPEN through KeyedShape.unspecified (serde default); cobaltite_ir::shape now takes the Program (interp files.rs/lib.rs, llvm emit.rs updated), so run and native agree.
- acu_library and ansi_input_mode stay plain refusals: their pages tell what TRUE does (aculibs; ANSI keystrokes of Windows), not done here; reasons reworded, tested at unguaranteed without a code. MF:10 FALSE and later-level-read configuration stay plain.
- Tests: see the log line above; each point at default and unguaranteed through a program (interp run, cli compile for URR055).
- Docs en/zh/ja: unspecified-behaviour.md (329 points, URR 20; inventory 565 rows, URR 49), compatibility/execution.md rows, compatibility/options.md (NOKEYCHECK = URR055), evidence/README.md#mf-cobconfig-defaults; inventory rows URR051-055; Unspecified.java regenerated. Compatibility README version tables unchanged: no support change (still refused).
- Java: unchanged; refuses NOKEYCHECK and 3.2 indexed files before running; reads no cobconfig.
- Paths beyond claims (no running task claims them): runtime keyed.rs, connection.rs; ir rules.rs; interp files.rs, lib.rs; llvm emit.rs; tests; options.md; evidence.

## Notes for others
- 2026-12-25 16:58 pm: from T0527 review: also register the MF 3.2 isam_open_key_check=FALSE key-mismatch refusal and the NOKEYCHECK refusal (unchecked_keys_text) as points (no value possible: refused at every level), with inventory rows. MF:10 FALSE stays plain (missing fact is the product).
- 2026-12-25 18:39 pm: dispatched after batch 267 (main 1b7641b8d), branch t0543-mf-tuners. URR051 onward free.
- 2026-12-25 19:08 pm: 8e5128eba verified (27 files, clean tree); extra paths outside claims overlap no running task; review dispatched. URR051-055 used; next free URR056.
- 2026-12-25 19:10 pm: review must-fix (level-specific texts at refusing places; T0510 doc revert) sent to author.
- 2026-12-25 19:16 pm: 72666a7ed verified; re-review sent.
- 2026-12-25 19:16 pm: re-review PASS; ready-to-merge at 72666a7ed.
- 2026-12-25 19:17 pm: in batch 269.
- 2026-12-25 19:41 pm: merged in batch 269 (main 88b4df16d).
