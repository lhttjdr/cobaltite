---
name: task-work
description: How a specialist agent of Cobaltite works on a ledger task (T####) - task file, time, claims, local build and test, self-check, final summary. Preloaded into the specialists.
user-invocable: false
---

# Working on a ledger task

The ledger is `/home/demo/Workspaces/koopa-rs/.claude/ledger/`, always at this absolute path. The copy inside a worktree is ignored.

## Start

1. Read `README.md` there (formats and rules for everyone), then your `tasks/T####-*.md` and `board.md`. Work on that task only, in its worktree.
2. Set `state: running` and add `- <now> → (open) <you>` under "## Time" (`date "+%Y-%m-%d %H:%M"`; never guess a time).
3. No task id in the brief: do the work only if it is read-only, and ask the PM for an id in your final message.

## While working

- Log each step as one timestamped line: evidence, commit, test numbers, problem. Keep `progress` (0–100, with its basis) and `updated` current. If the size is wrong, log your new estimate of the hours left at once.
- Change only paths in your `claims`. A path another running task claims: do not edit it; write the need under "Notes for others" and set `state: blocked`.
- Never edit another task file or `board.md`, and never commit `.claude/` in a task branch.
- An open point you find goes into your report; the PM makes it a task.
- Scratch files and scripts go into a subfolder of the scratchpad named after the task; on a pool machine likewise `~/src-<task>` and `~/t-<task>`. The scratchpad is shared by all agents.

## Case table before the code

For a task that changes behaviour, write a table into the task file ("## Cases") before any product code: one line per case with input, expected result and page ID (or "measured", with the file). Go through `cases.md` beside this file (cases that were missed before, by area) and through these, and write "does not apply" where that is so:

- Every form of the statement or type: all operands, neighbours of the same rule (IN beside BETWEEN, CASE and LIKE; WRITE beside WRITE FROM), literals, qualified, subscripted and reference-modified names.
- Every place that carries it out: run, compiled programs, Java; check, lint and graph where they read it.
- Every order and end: open and close orders, two descriptions of one file, abnormal ends, a second program or run.
- Valid programs that look like the refused ones and must still run; programs that run on main today and would stop.
- What no page and no measurement settles: refused, at which place, before anything runs.

The PM sends the table to `rules-reviewer` for a short look while you write the code. Each line becomes a test. With the code, the table goes into `design/cases/<area>.tsv` and the change of the design into `design/<area>.md` of the repository (format: `design/README.md`): the task file is no archive. Measure what a real Oracle or cobc can answer before the code, not after the review.

## Code, then test

Builds and tests run locally on the development machine (`mise exec -- cargo test --locked -p <crate> …`, or with the mise shell active). A worktree seeded with `tools/dev/seed-target.sh` and the shared sccache cache makes the first build short.

- The dev machine has 4 cores: take `flock /tmp/cobaltite-build.lock` around cargo there, and when a pool machine is up (`~/.cobaltite/ec2/pool.sh list`) run checks and tests on it instead, in `~/src-<task>` and `~/t-<task>`.
- The code of a task and its tests are committed together; nothing untested is committed and nothing red is pushed. "Needs EC2" is only for what the dev machine cannot run (Oracle, MQ, Windows via win.sh, the full merge test with golden full/NIST): log it for the PM and run the rest locally.

## Before you report

- No review of code that was not compiled and run: name the commit, the commands and the counts, and one test per line of the case table. Without a machine the task waits as `blocked`; it does not go to review.
- Run `flock /tmp/cobaltite-build.lock tools/dev/precheck.sh` in the worktree with everything committed (another base than main as its argument, for a branch cut from a batch). It finds what reviews returned again and again: refusals without a test, `_` in the matches of the IR, warnings, docs in one language, totals of the inventory. A finding is corrected, not explained. Its last block (commit, steps, counts) goes into the report; without it there is no review.
- Check the diff as the reviewer will ("Before reporting" in `.claude/rules/testing.md`). A review return costs more than the check.
- A new "no page says" refusal or point needs the full search first: skill `evidence-search`.
- A refusal that stops programs which run right on main today: say so explicitly.
- A setting that users must know, or a change that stops or alters existing programs: the user guide (`docs/using/`, en, zh, ja) says in the same patch who is affected, the message they see, and what to set, with an example to copy. A test runs the examples (COBOL, TOML and commands) and checks the quoted messages. The compatibility notes and evidence files are not enough.
- Report as soon as the code is committed and its related tests pass. The review starts while other tests run.
- The Playwright browser is one for all agents, and the user watches it: open your own tab, close only that one. Never call `browser_close`.

## End

Fill in "Result" and `commits`, close your time line and add its minutes to `actual_min`, set `state: review` or `blocked`. The final message is the short summary of `.claude/rules/handoffs.md`; details stay in the task file.
