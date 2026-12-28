---
id: T0932
title: The help of the command says what runs now
short: 命令帮助过时
state: review
actual_min: 10
commits: [78f13ca02]
started: 2026-12-29 03:14
worktree: /home/demo/Workspaces/koopa-rs-t0938-windows
branch: t0938-windows
updated: 2026-12-29 03:50
priority: medium
size: S
estimate_h: 0.4
owner: runtime-engineer
depends: []
progress: 100
---

## Brief

`cobaltite help` contradicts README and docs in three places: "MF:LEVEL-1 to MF:LEVEL-22" (levels go to 24, and products such as MF:VC-12.0 have names), Java "no EXTERNAL data", `run` names only IBM, GC and ISO:1985 (Micro Focus runs too). Correct them, look through the rest of the help the same way, and add a test that takes the level range and the list of dialects from the data they come from, so that the text cannot go out of date again.

## Time

- 2026-12-29 03:14 → 2026-12-29 03:50 runtime-engineer (10 min of the 36, shared with the other of T0938 and T0932)

## Log

- 2026-12-29 03:24 runtime-engineer: help corrected, tests/help.rs written (dialects, versions, options, pages), tests running (progress by steps of the brief)
- 2026-12-29 03:50 runtime-engineer: committed 78f13ca02, precheck ok

## Result

Commit 78f13ca02 in t0938-windows (on top of T0938).
- Help: run names IBM, MF, GC, ISO:1985 and RM (in part); levels to 24, products of Micro Focus; Java points to the compatibility page in place of "no EXTERNAL data"; --project also for format and test; --fixed-format; the pointer to the command dialects, which needs sources, is gone. README (en, zh, ja): RM/COBOL in the sentence on run.
- apps/cobaltite-cli/tests/help.rs, 5 tests: dialects by running a program with each, versions from releases/*.toml and pro_cobol::VERSIONS, options from the parser, commands from the messages, pages exist.
- Tests: help 5/5; precheck of 78f13ca02 ok.

## Notes for others
