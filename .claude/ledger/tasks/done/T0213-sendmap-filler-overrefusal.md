---
id: T0213
title: SEND MAP FROM without mapsets checks only the named fields, not FILLER
owner: runtime-engineer
priority: 2
size: S
estimate_h: 0.25
actual_min: 12
progress: 100
state: merged
worktree: ../koopa-rs-t0213-sendmap-filler
branch: t0213-sendmap-filler
depends: [T0188]
claims: [crates/cobaltite-description/src/cics/exec/terminal.rs, crates/cobaltite-description/src/cics/exec.rs, crates/cobaltite-interp/src/cics/terminal.rs, crates/cobaltite-native/src/cics.rs (map_fields), crates/cobaltite-interp/tests/cics.rs, apps/cobaltite-cli/tests/compile.rs, apps/cobaltite-cli/tests/compile/undefined-sendmap-ibm.*, docs/{,zh/,ja/}compatibility.md]
evidence: [T0188 reviewer 2026-12-22 15:12]
commits: [a38a6280d]
updated: 2026-12-22
---

## Brief
After T0188 merges: SEND MAP FROM(map) without cics.mapsets checks the whole symbolic map (terminal.rs:39-45), FILLER included, but map_fields skips FILLER (interp cics/terminal.rs:22, native meta.fields). A FILLER prefix with undefined bytes from a short READ is refused though never sent; compatibility.md promises "exactly the bytes which the command sends". Check only the named field ranges; interp test with an undefined FILLER prefix that is sent, keep the refusal test for undefined named fields. Optionally give the compile test undefined-sendmap-ibm an expected output so it can fail alone.

## Time
- 2026-12-22 15:33 → 15:38 (5 min) runtime-engineer
- 2026-12-22 16:50 → 16:57 (7 min) runtime-engineer

## Log
- 2026-12-22 15:34 claims widened (no running task claims them; T0212's "native ... for NCHAR" does not cover cics.rs map_fields): the checks must sit where map_fields reads the fields, in interp `fields` and native `map_fields`.
- 2026-12-22 15:36 code: description terminal.rs no longer checks the whole FROM record; interp cics/terminal.rs `fields` and native cics.rs `map_fields` check each named field they read (after the overlap skip, before the LOW-VALUES test) with the FROM name in the message, as before. Trait doc of map_fields (exec.rs) says so.
- 2026-12-22 15:37 tests: interp cics.rs `undefined_bytes_sent_by_cics_commands` gets record MAPF (FILLER X(3), FO X(3)): WRITEQ TS FROM(MAPF) with an undefined prefix refused (shows the prefix is undefined), SEND MAP FROM(MAPF) sends `FO = 'xyz'` and goes on, undefined FO refused; MAPO refusal kept. Compile test undefined-sendmap-ibm gets the FILLER case and a new `.shows` file (lines run must show, `!` = must not); compile.rs reads `<name>.shows` for every program.
- 2026-12-22 15:38 docs: compatibility.md en/zh/ja, EXEC CICS paragraph of undefined bytes: SEND MAP FROM without mapsets checks only named fields, not FILLER (dfhp4_sendmap, already tested). No version-table change (a fix of the promised behaviour). Not built, not tested, not committed (box down, not approved). progress 80% (code+tests+docs written; EC2 run and commit left).

- 2026-12-22 16:05 reviewer: pre-build review OK to build (named fields checked in interp+native after overlap skip, before LOW-VALUES test; FILLER unchecked; .shows harmless to other programs and can fail; docs en/zh/ja ok). Doubt: .shows check still skipped without clang.

- 2026-12-22 16:56 EC2 (box approved for batch 200): workspace check 0 warnings; interp --test cics 61/61; rules manual_pages 2/2; cli compile compiled_programs_do_what_run_does 1/1, no Skipped (undefined-sendmap-ibm .shows matched). target/tmp removed. Committed a38a6280d in t0213-sendmap-filler. progress 100%.

## Result
Done in a38a6280d (branch t0213-sendmap-filler): SEND MAP FROM without mapsets checks only the named fields it reads (interp `fields`, native `map_fields`), not FILLER; interp cics test with an undefined FILLER prefix sent and undefined named field refused; compile test undefined-sendmap-ibm with a new `.shows` (compile.rs reads `<name>.shows`); compatibility.md en/zh/ja. Tested on EC2: check 0 warnings, interp cics 61/61, manual_pages 2/2, cli compile 1/1 no Skipped.

## Notes for others

- 2026-12-22 15:40 pm: dispatched (code only, box down; tests in the next approved round).

- 2026-12-22 15:39 pm: wider claims accepted (no overlap with running tasks). blocked: waiting for an approved EC2 round (4 runs listed in Result), then commit; pre-build review with the others.

- 2026-12-22 15:55 pm: pre-build review dispatched.

- 2026-12-22 16:50 pm: box up (approved); EC2 tests + commit, target 17:40.

- 2026-12-22 16:57 pm: a38a6280d verified, tests green per report; pre-build review covered the diff -> ready-to-merge.

- 2026-12-22 17:50 pm: merged in batch 200 (main 6b0d4db83, pushed).
