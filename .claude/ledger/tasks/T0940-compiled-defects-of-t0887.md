---
id: T0940
title: Compiled programs differ from run: panic of CALL ON EXCEPTION, recursion, NULL argument, EXTERNAL file, EXEC without description
short: 编译版与运行不一致 6 项
state: running
priority: high
size: M
estimate_h: 6
owner: runtime-engineer
depends: [T0887]
claims: [crates/cobaltite-native, crates/cobaltite-llvm, crates/cobaltite-interp]
worktree: /home/demo/Workspaces/koopa-rs-t0940-compiled-as-run
branch: t0940-compiled-as-run
progress: 0
---

## Brief

Defects 28 to 33 of the list "## Defects" in `tasks/T0887-*.md` (programs, dialect, both outputs; the number after # finds the program). 28 first: `CALL` of a missing program with ON EXCEPTION aborts (native/src/described.rs:450) and is easy to reach.

Done: each has a row in the case table of its area (form: design/README.md) with a program run in every way that supports it; the line of T0887's list of known differences is removed with each correction; docs in en, zh and ja where they say otherwise.

## Time

- 2026-12-29 07:59 → 2026-12-29 08:03 grammar-engineer (paused for the return of T1025)
- 2026-12-29 08:12 → (open) grammar-engineer

## Log

- 2026-12-29 07:59: worktree from batch293 (ec3a4f9c3); rows first.
- 2026-12-29 08:03: causes found by reading and with main's binary; no code yet.
  - 28: done by T0953 (c95a9c49c), in batch293. Left: rows.
  - 29: `forget_local` (native/src/pointers.rs:77) always marks the locals of the first call as gone; it has to take those of the call which came back (`activations[id].last()` while `active[id] > 1`). Also without a contained program: `BACK K` is X'00' too, once the run has frames.
  - 30: `Gen::argument` (llvm/src/emit.rs) leaves out Based and OuterBased for GnuCOBOL; the interpreter's `parameters_for` has them (address 0 in the record). cobc 3.2 measured: L and its first item are passed as null, a later item is not.
  - 31: `cbl_write_begin` (native/src/lib.rs) takes the organization of the shared shape; it needs that of the file of the program which writes, and its `writes_without_line`.
  - 32: `sql_needs` in the metadata exists for SQL only; CICS and then DL/I come first in `run`. A program with DFHCOMMAREA and no EXEC CICS: `eib()` at the start (`cbl_parameters`).
  - 33: `cbl_calls` checks "called again" before the arguments; the interpreter after them (`enter_program_at`). Split the note and the check.
  - Added point (GC, RETURNING T(I) from the description): T0884's patch finds the item after the call; needs only a look there.

## Result

## Notes for others

## Added (pm, 2026-12-29 07:09)
From T0884, by reading: GnuCOBOL dialects, a program known only from the input description, CALL ... RETURNING T(I) where the call changes I: compiled programs find the element before the CALL, run after it. Measure cobc, then one of the two.
