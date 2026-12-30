# What holds for every task given out (PM, 2026-12-30)

- Ledger: this folder. Read your task file, its study (`studies/T####.md`) and points (`selfcheck/T####-points.md`); skill `task-work` and its `cases.md` (the lines of 2026-12-30 are what the last reviews returned).
- **Machines are scarce, thinking is not.** The pool has one machine and a queue. Do everything which needs no build first: the table (every form x dialect or level x reader: run, compiled, Java, check, lint, graph), the rows, the design words, the whole code, the tests, the docs in en, zh, ja. Then ONE compile and the changed rows. Never wait idle for a run: go on with the next slice or the docs.
- One program with run and in Java on this machine: `/home/demo/Workspaces/koopa-rs/tools/dev/try.sh <program.cbl> [--dialect MF …]` (the Java runtime is compiled once and shared; never compile it yourself for a trial; `TRY_COBALTITE` names another executable).
- In the pool: `tools/dev/pool-run.sh any <worktree> '<command>'`. On this machine, at once and without a queue: `/home/demo/Workspaces/koopa-rs/tools/dev/local-run.sh <worktree> docs | rules | check <crate>`, rustfmt (`mise exec -- rustfmt`), scripts, and programs with `/home/demo/Workspaces/koopa-rs/target/debug/cobaltite` (say how old it is where that matters).
- **Local runs: only with the script of the main checkout** (`/home/demo/Workspaces/koopa-rs/tools/dev/local-run.sh`): since 13:58 of 2026-12-30 each worktree has a build folder of its own there, two runs at a time, `docs` takes about 15 seconds. Copies in the worktrees are old: they queue, and passes before 13:45 may be false.
- Controls: one build for the whole task, each doubtful condition behind a run-time switch (env MUT). The whole precheck once, at the hand-over; after a return only against the commit handed over before.
- One rule = one commit. Self-check `selfcheck/T####-code.tsv` (one proof for design and code), logs of the commit in `selfcheck/T####-logs`; `python3 -I gate.py proof T#### code` says "whole".
- Row ids: take free ones after a search in all worktrees `/home/demo/Workspaces/koopa-rs-*/design/cases`, enter them in `row-ids.md`.
- Scratch files: `~/.cobaltite/scratch-moved/T####/`, not the shared scratchpad.
- **No `find /`, `ls -R /` or search outside this repository, its worktrees and `~/.cobaltite`**: it would enter a folder that is off limits; the check blocks it. A built program of a branch exists only in the pool; here is only `target/debug/cobaltite` of main.
- Never write which release or site anybody uses in production. Never compare with vendor compilers. Trailer: `Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>`.
- Report in the short form of `.claude/rules/handoffs.md`; write the same hand-over line into the task file, as a report can get lost.
- 2026-12-30, T0702: until 16:20 `local-run.sh docs` could run the test binary of another worktree. A local docs result older than that counts only if the pool repeated it.
- 2026-12-30 18:50: no requests to community.rocketsoftware.com but by the agent of T1222 (one page a minute).
