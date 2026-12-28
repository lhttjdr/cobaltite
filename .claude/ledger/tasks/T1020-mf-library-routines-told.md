---
id: T1020
title: Micro Focus library routines we do not have: refused before the run, told by check and lint
short: MF 库例程缺失时未提示
state: planned
priority: high
size: S
estimate_h: 4
owner: runtime-engineer
worktree:
branch:
depends: []
claims: [crates/cobaltite-interp, crates/cobaltite-semantics (calls), crates/cobaltite-lint]
progress: 0
batch: 294
---

## Brief

None of the 229 CBL_/PC_ routines is executed (list in tasks/T1009-*.md). CALL "CBL_..." with ON EXCEPTION takes that branch in silence and the run ends with 0; without it the run stops after earlier output with there is no program; check, check --for and lint say nothing; X"E5", X"91" and X"F4" stop with a misleading UTF-8 message. Wanted: a CALL of a literal which the vendor pages list as a routine of its library, and which no program or stub of the user provides, is refused before anything runs, naming the routine and its page, in run, compiled and Java; check and lint report it; the graph names it as a library routine. A name in an item: refused at the CALL. IBM, GnuCOBOL and ACU libraries: the same if their pages list them, else a note. Case table first.

## Log

## Time

## Result

## Notes for others
