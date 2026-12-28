---
id: T0932
title: The help of the command says what runs now
short: 命令帮助过时
state: running
started: 2026-12-29 03:14
worktree: /home/demo/Workspaces/koopa-rs-t0938-windows
branch: t0938-windows
updated: 2026-12-29 03:24
priority: medium
size: S
estimate_h: 0.4
owner: runtime-engineer
depends: []
progress: 70
---

## Brief

`cobaltite help` contradicts README and docs in three places: "MF:LEVEL-1 to MF:LEVEL-22" (levels go to 24, and products such as MF:VC-12.0 have names), Java "no EXTERNAL data", `run` names only IBM, GC and ISO:1985 (Micro Focus runs too). Correct them, look through the rest of the help the same way, and add a test that takes the level range and the list of dialects from the data they come from, so that the text cannot go out of date again.

## Time

- 2026-12-29 03:14 → (open) runtime-engineer

## Log

- 2026-12-29 03:24 runtime-engineer: help corrected, tests/help.rs written (dialects, versions, options, pages), tests running (progress by steps of the brief)

## Result

## Notes for others
