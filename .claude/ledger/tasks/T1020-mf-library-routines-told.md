---
id: T1020
title: Micro Focus library routines we do not have: refused before the run, told by check and lint
short: MF 库例程缺失时未提示
state: running
priority: high
size: S
estimate_h: 4
owner: runtime-engineer
worktree: /home/demo/Workspaces/koopa-rs-t1020-library-told
branch: t1020-library-told
depends: []
claims: [crates/cobaltite-interp, crates/cobaltite-semantics (calls), crates/cobaltite-lint]
progress: 0
started: 2026-12-29 07:36
updated: 2026-12-29 07:36
batch: 294
---

## Brief

None of the 229 CBL_/PC_ routines is executed (list in tasks/T1009-*.md). CALL "CBL_..." with ON EXCEPTION takes that branch in silence and the run ends with 0; without it the run stops after earlier output with there is no program; check, check --for and lint say nothing; X"E5", X"91" and X"F4" stop with a misleading UTF-8 message. Wanted: a CALL of a literal which the vendor pages list as a routine of its library, and which no program or stub of the user provides, is refused before anything runs, naming the routine and its page, in run, compiled and Java; check and lint report it; the graph names it as a library routine. A name in an item: refused at the CALL. IBM, GnuCOBOL and ACU libraries: the same if their pages list them, else a note. Case table first.

## Log

- 2026-12-29 07:36 runtime-engineer: started; worktree from batch293 (6297cc619); case table first, no code.

## Time

- 2026-12-29 07:36 → (open) runtime-engineer

## Result

## Notes for others
