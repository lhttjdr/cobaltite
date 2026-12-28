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

## Code, then test

Builds and tests run locally on the development machine (`mise exec -- cargo test --locked -p <crate> …`, or with the mise shell active). A worktree seeded with `tools/dev/seed-target.sh` and the shared sccache cache makes the first build short.

- The code of a task and its tests are committed together; nothing untested is committed and nothing red is pushed. "Needs EC2" is only for what the dev machine cannot run (Oracle, MQ, Windows via win.sh, the full merge test with golden full/NIST): log it for the PM and run the rest locally.

## Before you report

- Check the diff as the reviewer will ("Before reporting" in `.claude/rules/testing.md`). A review return costs more than the check.
- A new "no page says" refusal or point needs the full search first: skill `evidence-search`.
- A refusal that stops programs which run right on main today: say so explicitly.
- A setting that users must know, or a change that stops or alters existing programs: the user guide (`docs/using/`, en, zh, ja) says in the same patch who is affected, the message they see, and what to set, with an example to copy. A test runs the examples (COBOL, TOML and commands) and checks the quoted messages. The compatibility notes and evidence files are not enough.
- Report as soon as the code is committed and its related tests pass. The review starts while other tests run.
- The Playwright browser is one for all agents, and the user watches it: open your own tab, close only that one. Never call `browser_close`.

## End

Fill in "Result" and `commits`, close your time line and add its minutes to `actual_min`, set `state: review` or `blocked`. The final message is the short summary of `.claude/rules/handoffs.md`; details stay in the task file.
