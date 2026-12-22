---
id: T0213
title: SEND MAP FROM without mapsets checks only the named fields, not FILLER
owner: runtime-engineer
priority: 2
size: S
estimate_h: 0.25
actual_min: 0
progress: 0
state: running
worktree: ../koopa-rs-t0213-sendmap-filler
branch: t0213-sendmap-filler
depends: [T0188]
claims: [crates/cobaltite-description/src/cics/exec/terminal.rs, crates/cobaltite-interp/tests/cics.rs]
evidence: [T0188 reviewer 2026-12-22 15:12]
commits: []
updated: 2026-12-22
---

## Brief
After T0188 merges: SEND MAP FROM(map) without cics.mapsets checks the whole symbolic map (terminal.rs:39-45), FILLER included, but map_fields skips FILLER (interp cics/terminal.rs:22, native meta.fields). A FILLER prefix with undefined bytes from a short READ is refused though never sent; compatibility.md promises "exactly the bytes which the command sends". Check only the named field ranges; interp test with an undefined FILLER prefix that is sent, keep the refusal test for undefined named fields. Optionally give the compile test undefined-sendmap-ibm an expected output so it can fail alone.

## Time

## Log

## Result

## Notes for others

- 2026-12-22 15:40 pm: dispatched (code only, box down; tests in the next approved round).
