---
id: T1331
title: Micro Focus: >>IF __unix DEFINED leaves both branches in when no platform is given
short: MF：>>IF __unix DEFINED 两个分支都执行，且不提示
state: doing
priority: high
size: S
estimate_h: 2
owner: -
worktree: /home/demo/Workspaces/koopa-rs-t1323
branch: t1323
depends: [T1178]
claims: []
progress: 0
batch: -
---

## Brief

Found by T1178, on main: with MF and no platform given, run executes both branches and check says nothing. platform_condition in crates/cobaltite-semantics/src/build.rs looks only at $ directives. Look at every form (>>IF, >>EVALUATE, ELSE) and every name of the platform; run, compiled, Java, check, graph.

## Log

- 2026-12-31 22:15 task-investigator: study in studies/T1331.md. Both branches run with every form of >>IF and >>EVALUATE that has __unix or __windows; nobody tells it (run, compiled, Java, check, graph). Root: the mark notKnown is read by one function that looks at $ directives only, while every other unclear condition goes through problems(). No page says that >>IF knows these constants; the search with a real browser is still owed (Playwright did not start). Size S, 2 h.

## Time

- 2026-12-31 21:17 → 2026-12-31 22:15 task-investigator (58 min for both tasks together, about 40 of them waiting for the build and a loaded machine)

## Result

## Notes for others
- 2026-12-31 22:15 pm: D1: without a platform >>IF stops with the remedy of $IF; with a platform set as today (search for >>IF by the browser when it works). The untrue lines strict-mode.md:180 and dialects.rs:786 are corrected here. Code on top of T1178.
