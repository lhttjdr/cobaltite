---
id: T1003
title: Micro Focus - MOVE of a floating item to a fixed-point one cuts 8.7 to 8.6
short: MF：浮点项 MOVE 到定点项
state: running
priority: high
size: S
estimate_h: 3
owner: runtime-engineer
worktree: /home/demo/Workspaces/koopa-rs-t0916-stack
branch: t1003-mf-move-floating
depends: [T0993]
claims: [moves of cobaltite-ir, runtime number.rs, Number.java]
progress: 85
batch: 295
---

## Brief

8.7 moved to COMP-1, or 8.70 to COMP-2, and on to PIC 9V9 shows 8.6 in run (build of 2026-12-29 00:53). Research first: pages on MOVE from COMP-1 and COMP-2, FP-ROUNDING, digits kept, examples with results, in every version. Then the rule, or a registered point like UAR001; run, compiled, Java, and other dialects separately.

## Log

- 2026-12-29 10:44 runtime-engineer: NOT COMMITTED, not green; batch 295. Newest state: /home/demo/Workspaces/koopa-rs-t0916-stack (detached, with T0917 in the same tree), copy ~/.cobaltite/patches/batch294/t1003-t0917-on-t0916.patch (on 14717a753, the older T0916).
  - New since 09:45: MFL-031 (a COMPUTE of one floating item alone runs, `float_alone` in ir/statements.rs, UAR001 keeps the rest); the table and design of t0997 merged and filled in; the guide with old and new results; the rule `run.moved-floats` (MF nearest, GC and IBM toward-zero) in place of questions for the dialect, with PROBE67.
  - Left: (1) arithmetic_cases.rs does not compile: a quote inside a string of `data_inaccuracies_prwrit`; (2) hashes of options_dump; the lists of files.rs `rules_for_executing` and rm_cobol.rs `run_rules_not_told`; the line of PROBE67 in tests/probe/cobc-3.2-*.txt, which needs a run of cobc: not on the pool machine (`cobc: command not found`), so "measured" in GC-run.toml is not proved yet; (3) crates/cobaltite-java/src/Unspecified.java again (it stands in ~/.cobaltite/t0916/logs/all2.txt between =====U and =====UEND); (4) put onto ca7e10a4b, all suites, precheck, one commit.
  - Two lines of design/mf-user-functions.md and its table (from t0997) failed design_cases and are corrected in this tree.
- 2026-12-29 10:48 runtime-engineer: corrected without a machine, NOT COMPILED: the quote; the lists of files.rs and rm_cobol.rs; Unspecified.java; the rule `run.moved-floats` also in unit.rs of cobaltite-java. This replaces points 1, 2 and 3 below, but for the hashes.
  - PROBE67 run on the devbox with cobc 3.2.0 (libcob: LD_LIBRARY_PATH of the store's gnucobol-3.2-lib): toward-zero for default, ibm, mf, mvs, rm and acu; gcos "other"; cobol85 does not compile. So the rule is "unknown" in GC+COBOL85 and GC+GCOS. A COMP-1 item gets the double rounded to a float (0.1 is 3DCCCCCD), as `Floating::put` has it.
  - IBM is "nearest" and assumed: `Floating::put` already stores hexadecimal numbers so; no change of behaviour.
  - Left, on a machine: `COBALTITE_WRITE_OPTIONS_DUMP=1` for hashes.tsv (16 new rows expected, no other); check; all suites; put onto the T0916 commits; precheck; one commit for each task.
- 2026-12-29 07:12 Research done: commit 9b7a7919d in t0997-mf-research, docs/evidence/micro-focus.md#mf-move-floating.
- 09:45 runtime-engineer: code, tests, guide and docs written, nothing compiled. Waits for a machine and for the corrected table.
- 09:31 manual-researcher: case table and design page, 9fc868cae in t0997-mf-research. No code.

## Decision of the PM, 2026-12-29 09:40 (replaces the earlier ones on the digits and on the registered point)

A MOVE of COMP-1 or COMP-2 to a fixed-point item cuts the **exact binary value**: 8.7 to PIC 9V9 gives 8.6. No stop, no registered point.

- Evidence: "Avoiding Data Inaccuracies" in "Writing Programs", prwrit.htm of Object COBOL 4.1, Server Express 2.0 and Server Express 4.0 SP2 (classic/prwrit.htm): "COBOL does not round numbers by default"; 2.3 through a COMP-2 item without ROUNDED is displayed as 2.29. So the run-time system does not first take 15 or 16 accurate digits.
- The example is a COMPUTE (and mixes up ws01 and ws02). For MOVE it is applied together with the rule that MOVE cuts low-order digits (HRLHLHCLANU036): say so in the evidence.
- FP-ROUNDING does not change MOVE (its page speaks of calculations).
- COMPUTE without ROUNDED must give 2.29 as well; COMPUTE ROUNDED 2.30. Advice in the guide: ROUNDED, not a plain COMPUTE.
- Proposed as its own small task: a lint note at a MOVE from floating point to an item with decimals.

## Time
- 2026-12-29 07:05 → 2026-12-29 07:12 manual-researcher (research, worktree koopa-rs-t0997-mf-research)
- 2026-12-29 09:15 → 09:31 manual-researcher (T1003, T1001 and T1000 together, search and tables)
- 2026-12-29 09:33 → 09:45 runtime-engineer

## Result

### Code (runtime-engineer, 09:45), not compiled, not tested, not committed

Patch: ~/.cobaltite/patches/batch294/t1003.patch, on 7847065f3 (6392beb6e with 9fc868cae of t0997-mf-research merged).

- A MOVE from COMP-1/COMP-2 already cut the exact binary value in run, compiled and Java; no code changed there. The point was taken out again.
- Changed (MFL-020): for Micro Focus a number stored in COMP-1/COMP-2 by MOVE, VALUE, INITIALIZE or a description is the nearest binary one. It was the next one towards zero, so 1.1 in COMP-2 gave 1.0 to PIC 9V9.
- Tests: `floating_moves`, `data_inaccuracies_prwrit` (2.29 and 2.30) and `the_guide_on_floating_moves_hrlhlhpdfa02` in arithmetic_cases.rs; programs in floating_moves.txt. Older expectations for 0.1 in COMP-2 changed in interp and java micro_focus.rs, sql/cases.rs and compile/floats-uar001-mf.
- Docs in three languages: using/floating-moves.md (new), semantic-rules.md, compatibility/README.md, index.

Left:
1. The table and the design page still describe the point, until the researcher's correction is in t0997-mf-research. Then merge it and set run, compiled, java, test and state. `floating_moves` fails before that: it compares the rows with the programs.
2. On a machine: cargo check --tests; runtime, ir, interp, java, llvm, native, description; cli arithmetic_cases, compile, unspecified; rules design_cases, manual_pages, docs_contents; precheck; commit.
3. T0916 also changes number.rs, moves.rs and arithmetic_cases.rs: small conflicts are possible.

### Research

Research only, no code.

- Settled: MOVE cuts, it does not round (HRLHLHCLANU036, HRLHLHPDFA02), numeric and edited receivers.
- Not settled: the decimal value which is cut: the exact binary value (8.7 gives 8.6, as run does) or the 7 / 16 accurate digits (8.7). No page or sample shows a result.
- Proposal: a registered point like UAR001, refused by default where the two readings give different digits (12.5 and 8.68 to PIC 9V9 agree and stay), `unguaranteed` cuts the exact value. Needs the PM's decision.
- Tests: exact values (NUM-161, HRLHLHCLANU036, HRLHLHPDFA02); 8.7 refused, and accepted with a warning; 8.68; an edited receiver; run, compiled, Java.
- Other dialects: IBM rounds (Enterprise COBOL 6.4 Programming Guide p. 51 to 52), so 8.7 is right there; GnuCOBOL 3.2 gives 8.6 (measured, -std=default, mf, ibm).

## Notes for others

### Decision (PM, 2026-12-29)

MOVE cuts, it does not round (settled, HRLHLHCLANU036, HRLHLHPDFA02). Which value is cut is a registered unspecified point like UAR001: Micro Focus is silent, so it is refused by default, and only where the two readings (exact binary value, or the 7 or 16 accurate digits) give different results; accepted with a warning at the level `unguaranteed`. IBM rounds; GnuCOBOL stays as measured. The guide names this under Affected, because such programs run today. Evidence: 9b7a7919d, docs/evidence/micro-focus.md#mf-move-floating.

### Case table (manual-researcher, 2026-12-29 09:31, 9fc868cae)

`design/cases/mf-move-floating.tsv` (MFL-001 to 030, 13 unsettled), `design/mf-move-floating.md`, evidence `#mf-move-floating` corrected. No new page in 12.0 or older editions shows a result.

- **Correction to the decision:** "7 or 16 digits" is not enough for COMP-2. 8.7 is 8.699999999999999289; with 16 digits it is 8.699999999999999, so both readings give 8.6 and the defect would pass without a word. 15 digits (prwrit: "15-16") must be tested too, except for integers. COMP-1 needs its 7 only. Checked by a script for all numbers of up to 5 digits with one or two decimals.
- **Who is hit:** of those numbers, 40 % (one decimal) and 48 % (two decimals) lie below their decimal value, so a receiver with the same decimals is refused by default.
- **Settled:** exact values, integers, values where all readings agree, group moves, COMP-1 to COMP-2, IBM and GC.
- **For the PM:** MFL-020, how a MOVE stores 1.10 in a COMP-1 (nearest or cut), is not told either. Proposed: keep the nearest and register nothing, as the pages promise IEEE support.

## Decisions of the PM (2026-12-29)

- COMP-2 counts 15 digits, COMP-1 7: where the value cut from 15 (7) digits and the value cut from the exact binary number differ, it is the registered point (refused by default, unguaranteed gives the digits of the page). COMP-2 with 16 digits is dropped.
- MFL-020: the nearest value is stored, no point.
- Code: a33100ee61c3acb74, before the rest of T0917.
