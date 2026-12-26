---
id: T0770
title: Java - a CALL with fewer arguments than parameters is refused at translation, run executes it
state: running
priority: medium
owner: runtime-engineer
size: S
estimate_h: 0.8
progress: 0
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0663-routines-returning
branch: t0681-prototype-rest
depends: [T0682]
claims: [crates/cobaltite-java/src/calls.rs and what a missing parameter is in the Java runtime]
commits: []
---

## Brief

crates/cobaltite-java/src/calls.rs:471, :585 and `needed` at :700 (also on main): the CALL is refused if the program names the missing parameter at all. It blocks programs that test the number of arguments first. Java must do what run does: the program runs, and use of the missing parameter ends it with the same message (statements.rs:427 of cobaltite-runtime). OMITTED and ADDRESS OF as in run. Cross-check tests; docs in en/zh/ja, "Not supported yet" of Java corrected.

## Time

## Log

- 2026-12-26 21:05 pm: created from the second review of T0681/T0682.

## Result

## Notes for others
- 2026-12-26 21:21 pm: paused by the user (token limit); agent stopped, work uncommitted in the worktree, may be ahead of the saved patch. Resume here.
- 2026-12-27 00:32 pm: resumed.
