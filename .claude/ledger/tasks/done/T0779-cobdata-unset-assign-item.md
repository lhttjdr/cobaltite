---
id: T0779
title: Micro Focus - with COBDATA set, an ASSIGN item that was never set ends OPEN with 37 instead of the refusal "its name is only spaces"
state: merged
priority: medium
owner: runtime-engineer
size: S
estimate_h: 0.4
progress: 100
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0779-cobdata
branch: t0779-cobdata
depends: [T0759]
claims: [with_cobdata in crates/cobaltite-runtime/src/files.rs and its Java counterpart]
actual_min: 17
commits: [f1db4dcd2]
---

## Brief

`with_cobdata` (crates/cobaltite-runtime/src/files.rs) puts the folder before the name of spaces, so the check for an empty name no longer sees it. The same message with and without COBDATA; Java checked too; a test each.

## Time

- 2026-12-27 10:07 → 2026-12-27 10:24 runtime-engineer
- 2026-12-27 08:32 → 2026-12-27 08:34 runtime-engineer
- 2026-12-27 08:21 → 2026-12-27 08:28 runtime-engineer

## Log

- 2026-12-27 01:20 pm: created from the report of T0759.

- 2026-12-27 04:40 pm: dispatched, code first.

- 2026-12-27 08:28 runtime-engineer: code, tests and docs written, not compiled; patch C:/Users/lhttjdr/.cobaltite/patches/T0779.patch on b0bfca94a (also uncommitted in the worktree). blocked: needs EC2.

- 2026-12-27 08:34 runtime-engineer: the review is done: guide section "An item which has no name in it yet" (docs/using/input/README.md, en, zh, ja) with a test which runs it, and a compiled case. No code outside tests changed. Patch refreshed. blocked: needs EC2.

- 2026-12-27 10:24 runtime-engineer: tested on EC2 on 6f8f33bc9 and committed. Passed: runtime lib, rules lib, manual_pages, unspecified_sql, dialect_questions; interp mf_assign_printer, gnucobol; java micro_focus, keyed_and_sorted; cli graph, guide_assign, guide_copybooks, unspecified, compile (372 programs); check --workspace --tests without warnings. Changed after the first run, tests only: the run ends with exit code 3, not 1; the compiled case shows "after". Inventory lines of UFI011 and UFI012 moved. Tested together with T0780, not alone. Not run: golden full, NIST.

- 2026-12-27 13:02 pm: merged with batches 284 to 286, main 91fe02e7a.

## Result

- An empty name (only spaces, or `""`) is left empty in micro_focus_path_on before any mapping, so OPEN gives UFI010 with and without COBDATA, in every version and on every platform.
- Java looked at the name before COBDATA already; new there: the name `""` counts as none, as in run.
- A program which runs on main today: with COBDATA set and FILE STATUS it got 37 and went on; now the run ends at OPEN, as it does without COBDATA.
- Two graph rows: ASSIGN TO F in GnuCOBOL (cobc 3.2 opens the file F, measured), the name of another file for MF (unknown).
- Docs: one line in dialects/compatibility/execution.md (en, zh, ja).

To run on EC2: -p cobaltite-runtime --lib no_name_with_cobdata and cobdata; -p cobaltite-interp --test mf_assign_printer --test gnucobol; -p cobaltite-java --test micro_focus --test keyed_and_sorted; -p cobaltite-cli --test graph files_assigned; -p cobaltite-cli --test guide_assign --test unspecified; -p cobaltite-cli --test compile compiled_programs_do_what_run_does (new case tests/compile/no-name-cobdata-mf); -p cobaltite-rules --test manual_pages; check --workspace --tests.

## Notes for others
- 2026-12-27 08:01 pm: paused at 04:41 by the usage limit; begun work is in the worktree.
- Open: ASSIGN TO the name of another file of the program is an error in cobc 3.2 ("redefinition of 'G'", -std=default and mf, both orders of the SELECTs); by reading, run and graph of GnuCOBOL take the word as the file's name.

### Review

- 2026-12-27 08:31 reviewer, by reading only: **RETURNED**, for the guide. The code is right in run and Java.
- No page settles it otherwise: HRENRHENVV01 puts the name after each location of COBDATA, BKFHFHNAMES005 wants a value before OPEN; neither tells of an empty name.
- To fix: programs which got 37 and went on now stop, and only dialects/compatibility/execution.md has it. The guide (docs/using/input, en, zh, ja) has to say who is affected, the message and what to do (MOVE a name before OPEN), with an example that a test runs (skill task-work).
- UFI010 is no registered point (inventory: "refused"), so it has no levels and no non-default test is possible. That was so before; registering it is a task of its own.
- Tested with COBDATA in run (with FILE STATUS) and in Java, without it too. Doubt, no condition: no compiled program reaches it; it calls the same `without_name` (files.rs, keyed.rs). One case in compile.rs would close that.
