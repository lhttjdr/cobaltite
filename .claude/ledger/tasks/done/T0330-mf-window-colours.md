---
id: T0330
title: "MF/ACU window colours in the interpreter (defaults for later statements, REVERSED)"
owner: runtime-engineer
priority: medium
size: M
estimate_h: 1.5
actual_min: 33
progress: 100
started: 2026-12-23 14:21
finished: 2026-12-23 14:55
state: merged
worktree: ../koopa-rs-t0330-mf-window-colours
branch: t0330-mf-window-colours
depends: [T0034]
claims: []
evidence: ACUCOBOL-GT 8.1.3 Reference Manual pp. 6-148, 6-149 (window colours become defaults for later statements in the window; REVERSED affects all), p. 6-25/6-26 (COLOR table, white bg 256); Appendices H-198 (WINDOW_INTENSITY); BKUIUIWNSYS003F003 of VC 11.0 and uiwnsy of SE 4.0 SP2 (REVERSED "affects every ACCEPT and DISPLAY statement", COLOR table with white bg "25", 0 = default system attribute, COLOR colours ignored with FOREGROUND/BACKGROUND)
commits: [35683bf2b, b47e44549]
updated: 2026-12-23 14:55
---

## Brief

Execute window colours as T0034 found them in the ACU 8.1.3 Reference Manual pp. 6-148/6-149 (see tasks/done or tasks/T0034-*.md Result and docs/todo.md). Tests naming the pages; docs en/zh/ja; compatibility table.

## Time
- 2026-12-23 14:21 → 14:42 runtime-engineer (21 min)
- 2026-12-23 14:49 → 14:55 runtime-engineer (6 min)
- 2026-12-23 14:42 → 14:48 rules-reviewer (6 min)

## Log

- 2026-12-23 pm: created from T0034 Open.
- 2026-12-23 14:21 runtime-engineer: started; read T0034 Result, todo item, ACU 6-145..6-152, 6-25/6-26, Appendices H-198, MF BKUIUIWNSYS003F003 (VC 11.0 ja) and uiwnsy (SE 4.0 SP2). MF and ACU agree on REVERSED ("affects every ACCEPT and DISPLAY statement"); MF silent on colours as defaults -> ACU; MF COLOR table has white bg "25" (ACU 256) -> refused.
- 2026-12-23 14:32 runtime-engineer: code in runtime (Window fields, window_colour), ir (phrases, literal checks, show), llvm (fields), description (WindowState has_colours/is_bright, open_window, paint). Native shares the executor; Java refuses the screen as before. Tests written; progress 70% (code+tests, docs left).
- 2026-12-23 14:36 runtime-engineer: EC2: cargo check --workspace --tests 0 warnings; interp screens 19/19 (new 3 pass); description+runtime lib 36+130 passed; cli compile compiled_programs_do_what_run_does 1/1 (incl. new screens-window-colours-mf).
- 2026-12-23 14:40 runtime-engineer: docs en/zh/ja (compatibility screen of MF, evidence acu-window-characters), todo item removed; rules manual_pages 3/3; commit 35683bf2b.
- 2026-12-23 14:48 rules-reviewer: reviewed 35683bf2b (read-only). Changes requested: (1) WITH COLOR 0 is not an assumption, uidatt of SE 4.0 SP2 (ch. 8 IBM PC Display Attributes) says "The default run-time system attribute is white foreground on black background"; cite it in code, docs en/zh/ja and a test name, drop "assumed"; (2) COLOR 26-31 (fg + white bg 25 per MF table) error "foreground is 1 to 8" instead of the white-background refusal (program.rs:555-559); (3) ACCEPT in a coloured window untested. ACU-for-MF justified by BKUIUIWNSY/uiwnsy chapter "ACUCOBOL Windowing Syntax"; say so in evidence Decided.
- 2026-12-23 14:54 runtime-engineer: review fixes in b47e44549: COLOR 0 cites uidatt (SE 4.0 SP2) in code, test comment and compatibility en/zh/ja, MF over ACU 6-26 rule 3, "assumed" dropped; COLOR 26-31 now the white-background refusal (tests 26, 30); new test accept_in_a_coloured_or_reversed_window_bkuiuiwnsys003f003; evidence Decided (en/zh/ja) says MF calls it ACUCOBOL windowing syntax (uiwnsy, BKUIUIWNSY) and MF wins. EC2: check 0 warnings; interp screens 20/20; runtime lib 130/130; rules manual_pages 3/3; cli compile 1/1.

## Result

- Commits 35683bf2b and b47e44549 (review fixes) in t0330-mf-window-colours (on t0034-mf-window1-checks b87975b2e).
- Executed: colours and intensity of DISPLAY WINDOW (FOREGROUND-COLOR/BACKGROUND-COLOR 0-7, WITH COLOR, HIGHLIGHT/LOWLIGHT) are the window's: ERASE uses them, ACCEPT/DISPLAY in it take them where they give none, a window in it inherits them (ACU 6-148/6-149). REVERSED exchanges the colours of every statement in the window, given ones too (BKUIUIWNSYS003F003; ACU 6-148). WITH COLOR by the MF table; 0 = white on black, the default run-time system attribute (uidatt of SE 4.0 SP2), MF over ACU 6-26 rule 3; with FOREGROUND/BACKGROUND its colours ignored, intensity taken (MF page). A window without colours (and none around it) keeps the old behaviour (cell colours stay).
- Refused with page: REVERSE-VIDEO in a reversed window; HIGHLIGHT/LOWLIGHT/colour >= 8 in a reversed window (statement or window, incl. inherited); WITH COLOR reverse 1024, underline 8192, blink 16384, white bg (25, 26-31 and 256: 25 on MF page vs 256 ACU); invalid sums are errors; conflicting HIGHLIGHT vs COLOR intensity is an error.
- Code: crates/cobaltite-runtime/src/screen/program.rs (Window fields, window_colour), crates/cobaltite-ir/src/screens.rs + show.rs, crates/cobaltite-llvm/src/emit/screens.rs, crates/cobaltite-description/src/screens.rs.
- Tests: crates/cobaltite-interp/tests/screens.rs window_colours_are_the_defaults_in_the_window_acu_6_148_6_149, reversed_window_exchanges_the_colours_of_every_statement_bkuiuiwnsys003f003, window_with_color_bkuiuiwnsys003f003, accept_in_a_coloured_or_reversed_window_bkuiuiwnsys003f003 (old refusals of HIGHLIGHT / colours in reversed window removed); apps/cobaltite-cli/tests/compile/screens-window-colours-mf.* (native = run, ends in the reversed+HIGHLIGHT refusal).
- EC2: check 0 warnings; interp screens 20/20 (after review); description lib 36, runtime lib 130; cli compile 1/1; rules manual_pages 3/3.
- Docs: compatibility.md en/zh/ja (screen of MF: executed + refused bullets); evidence.md en/zh/ja (#acu-window-characters: p. 6-25/6-26, H-198, decision); todo.md item removed (only en exists). Version tables unchanged: window-syntax row stays ◐ (BOXED/SHADOW/LINE/BOX etc still refused).
- Java: refuses every screen statement already (DISPLAY on the screen / unsupported), no change.
- Not tested: golden/NIST not run (no grammar or core change).

## Notes for others
- 2026-12-23 14:20 pm: dispatched from t0034-mf-window1-checks b87975b2e (ready-to-merge, batch 228).
- 2026-12-23 14:42 pm: 35683bf2b verified; to rules-reviewer with two flags: WITH COLOR 0 assumed white on black (assumption vs refuse-unknown), ACU inheritance rule applied to MF window1 where MF pages are silent.
- 2026-12-23 14:48 rules-reviewer: changes requested, see Log 14:48 (3 findings, 2 doubts in the review report).
- 2026-12-23 14:49 pm: review (COLOR 0 documented in uidatt; 26-31 wrong error; ACCEPT untested; ACU link) sent back to author. Flag 2 resolved: MF calls it ACUCOBOL windowing syntax.
- 2026-12-23 14:55 pm: b47e44549 verified; review fixed (targeted); ready-to-merge (contains t0034).
- 2026-12-23 15:00 pm: base T0034 is red (diagrams test); merge the T0034 fix before batching.
- 2026-12-23 15:05 pm: T0034 fix is 91f31065e (contains main 1f379949a); merge it before batching.
- 2026-12-23 15:47 pm: merged in batch 230 (main 56b187d37, pushed).
