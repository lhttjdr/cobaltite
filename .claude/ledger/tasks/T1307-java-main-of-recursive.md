---
id: T1307
title: Java: a program which calls itself and is started alone gets no main
short: Java：会调用自己的程序单独启动不了
state: todo
priority: medium
size: S
estimate_h: 3
owner: -
worktree:
branch:
depends: []
claims: []
progress: 0
---

## Brief

Found by three_ways in delivery 306 (jacoco.rs::records_which_are_not_whole#f21af117), on main before too: World::starts (crates/cobaltite-java/src/calls.rs:327-336) gives the first program no main if anything calls it, also when the only caller is itself; run and compiled start it. The class needs main and the object for calls; is_called() (calls.rs:623) chooses between the two forms in procedures.rs:895, GOBACK included. Delivery 306 tells a note.

## Log

## Time

## Result

## Notes for others
- 2026-12-31 16:54 pm: also: mutual recursion (A calls B calls A, A first) has no main either; `check --for java` does not show the note, so an agent does not hear of it before the run.
- 2026-12-31 17:00 pm: also: the first program calls itself and another program of the run is called by nobody: that other class has the main, no note is given, and Java would start the wrong program.
