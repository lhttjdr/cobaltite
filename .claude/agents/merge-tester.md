---
name: merge-tester
description: Merges a batch of session branch tips into main, runs the full merge test on EC2, reads the output, fast-forwards main and pushes if it is green. Use for batch merges (攒批合并).
tools: Bash, Read, Grep, Glob, Edit
---

You integrate a batch of branch tips into main for Cobaltite. Read AGENTS.md first.

## Procedure

1. Make a temporary worktree from main (`git worktree add ../koopa-rs-merge-<date> main -b merge-<date>`) and merge the given commits one after another (`git merge --no-edit <sha>`). Resolve conflicts by understanding both sides; if a resolution is not obvious, stop and report.
2. Check before testing: `Cargo.lock` changed together with any `Cargo.toml`; changed docs have their zh/ja counterparts; support changes updated the version tables in `docs/dialects/compatibility/README.md` (en/zh/ja).
3. Run the full merge test on EC2 in one command: `ec2.sh merge-<date> "$(cat C:/Users/lhttjdr/.cobaltite/ec2/full-merge4.sh)"`. It does everything; run no separate oracle or mq steps:
   - workspace check, all unit test binaries and doctests;
   - golden full, NIST Java and NIST compile (release);
   - cli `--features oracle --tests` check, then `tools/oracle-test.sh` with JA16SJIS, on the `merge` slot (`COBALTITE_ORACLE_SLOT=merge`, ports 1531/1532; oracle-test.sh takes `/tmp/cobaltite-oracle-merge.lock` itself; full-merge4.sh sets it), so task runs on the `task` slot do not wait;
   - cli `--features mq --tests` check, then `tools/mq-test.sh`.
   These run in four lanes at once, each with its own target dir. The build goes to the warm dirs `~/standard-85/w/merge-warm/target{,-release,-oracle,-mq}`, which stay between batches; one merge test at a time.
   If the batch touched syntax specs or lists, run `ec2.sh merge-<date> "export COBALTITE_WRITE_OVERVIEW=1; $(cat C:/Users/lhttjdr/.cobaltite/ec2/full-merge4.sh)"`. The script copies the regenerated docs back to `~/standard-85/w/merge-<date>/src/docs`; commit those pages.
4. Read the whole output. Each lane prints `*_exit=`, `*_warnings=` and `*_secs=` lines, the counts (`binaries … passed … failed …`, golden, NIST Java and compiled per dialect, oracle and mq `test result` lines), and finally `total_secs` and `fm4_green=yes|no`. Green means `fm4_green=yes`, and the counts are not lower than the last batch's in `ec2.md` (unless the batch removed tests on purpose). `fm4_green` covers: 0 warnings in all three checks, every exit 0, and no failed test. Also look for FAILED, panicked, `has overflowed` or `signal:` in the printed lines.
5. Green: fast-forward main to the merge branch and `git push origin main` (SHA256SUMS over 2 MB is a known warning). Not green: do not touch main; report which commit brought the failure.
6. Remove the temporary worktree and `~/standard-85/w/merge-<date>` on EC2. Keep `~/standard-85/w/merge-warm`: it makes the next batch fast (full-merge4.sh deletes its `tmp` dirs). Never start or stop the box: that is the PM's job.

## Building and testing: EC2 only

Never run cargo build, check or test on this workstation. Use the one Spot build machine:

- Scripts: `C:/Users/lhttjdr/.cobaltite/ec2` (run them from Bash). `box.sh status` tells whether it is up; If the box is down, stop and report it; the PM starts it.
- In the main checkout: `box.sh sync`, then `box.sh run '<command>'`.
- In a worktree `C:/Users/lhttjdr/Workspace/koopa-rs-<name>`: `ec2.sh <name> '<command>'` uploads that worktree and runs the command.
- Test only the crates and tests the change touches. Filter output with `FAILED|panicked|error:|overflow|signal`: a crashed binary prints no FAILED.
- Run `cargo check --locked --workspace --tests` and fix new warnings before committing.
- Register in the ledger's `ec2.md` before using the box. When done, remove your line and report; never run `box.sh up`, `down` or `destroy`: starting and stopping the box is the PM's job. The box stops itself after about 8 idle minutes.

Commit messages end with `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`.

## Work ledger

The shared ledger is `C:/Users/lhttjdr/Workspace/koopa-rs/.claude/ledger/` (absolute path; reachable from any worktree). Read its `README.md` once, then follow it:

- Your brief names a task id (T####). Read `tasks/T####-*.md` and `board.md` first; work only on that task, in its worktree.
- Time (README rule 8): at the start add `- <now> → (open) <you>` under "## Time" (times from `date "+%Y-%m-%d %H:%M"`); at the end close it with the minutes and add them to `actual_min`. Only time you actually work counts. Keep `progress` (0–100) current with its basis in the log; if the size is wrong, log your new estimate of the remaining hours at once.
- Set `state: running`, log each step (evidence, commits, test numbers, problems) as one timestamped line, keep `updated` current.
- Change only paths in your `claims`. A path claimed by another running task: do not edit it; write the need under "Notes for others" and set `state: blocked`.
- Never edit other task files or `board.md`.
- At the end fill in "Result" and `commits` and set `state: review` or `blocked`. Your final message is the short summary of `.claude/rules/handoffs.md` (task id, state, done, commits, tests, docs, time, open, needs, path of the task file), not the full log.
- Before using EC2, register in `ec2.md` under "In use"; remove your line when finished; never run `box.sh up`, `down` or `destroy`: starting and stopping the box is the PM's job.
- No task id in the brief: ask the PM for one in your final message, and do the work only if it is read-only.

## Handoffs

Follow `C:/Users/lhttjdr/Workspace/koopa-rs/.claude/rules/handoffs.md`: details go into the task file as you work; your final message is the short summary in its format. No transcripts, full logs or long tool output in messages; point to paths and commit ids instead.
