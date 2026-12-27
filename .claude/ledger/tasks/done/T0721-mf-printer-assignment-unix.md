---
id: T0721
title: Micro Focus - ASSIGN TO PRINTER on UNIX: the default file and its mapping
state: dropped
priority: high
owner: runtime-engineer
size: S
estimate_h: 0.7
actual_min: 1
progress: 100
started: 2026-12-26 19:12
updated: 2026-12-26 19:13
depends: []
---

## Brief

BKCGCGRMCIS002F004 (Visual COBOL 8.0): on UNIX printer output goes to disk by default and dd_LPT1 maps it; HRCDRHCDIR1E limits LST: to Windows. Not executed today (`done/T0604-*.md`, lines 86 to 89). Execute it where the platform is UNIX.

## Time

- 2026-12-26 19:12 → 2026-12-26 19:13 runtime-engineer (1 min)

## Log

- 2026-12-26 18:40 pm: created.
- 2026-12-26 19:13 runtime-engineer: checked ad5b73d12 by reading: nothing is missing, already merged as T0638 (e98ea9031) and T0640 (6b4ba0156). No change made.

## Result

Duplicate of T0638 (and T0640 for PRINTER-1 and `dd_LPT1=">lp"`), both merged. The lines of T0604 cited in the brief are its review, from which T0638 was made. No code, commit, patch or EC2 commands; the worktree is clean. Proposed: state dropped, remove worktree and branch.

Read in ad5b73d12; no test was run in this task:
- Code: `assigned_to_printer`, crates/cobaltite-ir/src/files.rs. PRINTER is LPT1 and PRINTER-1 is LPT2 on UNIX; refused on Windows and where the platform is not known. One lowering for run, Java and compiled programs.
- Tests: crates/cobaltite-interp/tests/mf_assign_printer.rs (`on_unix_the_default_is_lpt1_mapped_by_dd_lpt1_bkcgcgrmcis002f004` and those after it); crates/cobaltite-java/tests/micro_focus.rs (`assign_printer_default_is_lpt1_on_unix_bkcgcgrmcis002f004`); apps/cobaltite-cli/tests/compile/assign-printer-lpt1-mf.cbl (compiled).
- Docs: docs/dialects/compatibility/option-effects.md under `NOASSIGN-PRINTER`, and zh, ja.

## Notes for others
- Still refused by the docs, outside this brief: `ASSIGN-PRINTER"filename"` and several names after PRINTER. T0604 named both as possible tasks; a text search of the ledger found no open task for them.
- Dropped: T0638 and T0640 did it.
