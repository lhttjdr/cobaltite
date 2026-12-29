---
id: T1120
title: Endless recursion of a program or function with LOCAL-STORAGE aborts with a core dump instead of a message
short: 无限递归时崩溃而不是报错
state: review
priority: high
size: S
estimate_h: 1.5
owner: runtime-engineer
worktree: /home/demo/Workspaces/koopa-rs-t1120-recursion-limit
branch: t1120-recursion-limit
depends: []
claims: []
progress: 95
batch: 296
commits: [8fc13aec2]
---

## Brief

Seen in the built binary of t0870-audit-hostvars (2026-12-29), to be checked on main. run, compiled and Java: a limit with a message which names the program. The page on the stack limit first (runtime switch, 114/153?). Also MUF-157: a LOCAL-STORAGE item without VALUE shows blanks without a word.

## Log

- 2026-12-29 12:22 stopped by the coordinator before anything was read.
- 2026-12-29 12:39 written in its worktree (uncompiled). prlimi of Server Express 2.0, 4.1.2: CALL nesting "limited by the stack space allocated by the operating system", so no number: `run` stops at 1 GiB for the calls, compiled programs at the end of the stack, Java names the program from the trace of the full stack. Rows CALLS-664 to 667; guide control-flow.md. MUF-157 not looked at yet.
- 2026-12-29 13:30 on i-0b8a0116242c19232: check without errors; call_cases 1/1 (420 cases, 664 to 667 in the three ways), design_cases, docs_contents, manual_pages green. CALLS-664 is a method which invokes itself (Java names the class of a method by its outer ones, C$Factory$Again); a RECURSIVE program without LOCAL-STORAGE is refused for MF before the run. Time in run: 2 s, 2 s, 7 s (IBM), 0.2 s. User functions do not run yet, so they need no case. Goes on top of the commit of the joined tree.
- 2026-12-29 14:24 committed on 65bfe80e8. Green: check, call_cases, calls, compile, runtime performs, interp micro_focus, programs and probes, five Java test files, three_ways recurs and rc-, design_cases, docs_contents, manual_pages; the last edits of the guide and its test ran again. Precheck has not run on it.

## Time

- 2026-12-29 12:19 → 2026-12-29 12:22 runtime-engineer (reading only)
- 2026-12-29 12:36 → 2026-12-29 12:40 runtime-engineer
- 2026-12-29 13:30 → 2026-12-29 14:24 runtime-engineer (with T1105)

## Result

A program or method which is called again until no stack is left ends with a message in run (1 GiB), compiled (`ulimit -s`) and Java (512 MB). Guide control-flow.md; CALLS-664 to 667. 8fc13aec2.

## Notes for others
- 2026-12-29 12:44 MUF-157 is a row of T1047 (branch t0997-mf-research, b0567461e): a point to register there (the page says undefined), so it is not part of this task.
