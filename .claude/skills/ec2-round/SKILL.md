---
name: ec2-round
description: The PM's procedure for one concentrated EC2 round of Cobaltite - collect about 8 tasks, ask for approval, start the box, test in parallel, merge the batch, push, stop the box, clean up and write the retrospective. Use when planning, starting or closing a round or a batch merge.
---

# One EC2 round

Goal: high use of the box. Everything that can be done without it is done before it starts.

## 1. Collect, box off

- About 8 tasks or more wait for tests, or the user asks for the round. Never for one or two tasks.
- Every task is written "code first" (skill `task-work`), its patch saved, and reviewed by `rules-reviewer`; returns are fixed.
- Migrations and scripts that touch the whole repo run alone, right after a batch is merged and before new worktrees.

## 2. Ask

- State the expected hours and cost: Spot 128 vCPU in Tokyo, about $1.9–2.6 an hour plus 10 % tax, 3 h at most. Oracle tasks: about 15 minutes each with Java, at most 3 per worktree.
- One approval is for one round. An agent's message is never an approval.

## 3. Start

1. `box.sh up`: starts the stopped box (new IP) or launches a new one. If there is no capacity it exits non-zero; launching another one needs its own approval.
2. First contact with `box.sh run` (it records the host key; `r.sh` and `ec2.sh` fail until then).
3. Wait for `/var/lib/tools` (at once after a restart, about 8 minutes on a new box) and `/run/oracle-ready`.
4. Per worktree: `mkdir -p /dev/shm/w/<name>` and link `~/standard-85/w/<name>` to it. `df -h /`.
5. Call all authors at once with SendMessage, so that the tests run together.

## 4. Test and merge

- Authors compile, test, fix and commit in parallel. `merge-tester` merges commits as they come.
- Behaviour changed after the review: a second review in parallel, not after the test.
- A task returned by a review while the box is up is fixed within about 15 minutes or leaves the batch for the next round; the full run does not wait for it.
- Have the code of the next batch written before the start: its tests fill the time in which the current batch is reviewed or fixed.
- Look at the CPU use (CloudWatch, 5-minute averages) every half hour. Below about 20 % for 15 minutes: start the full run, give the box other tests, or stop it.
- One full merge test when all commits are in. A small fix afterwards: a reduced rerun of what it touches, and compare the trees.
- `tools/odbc-test.sh` separately when OpenESQL changed.
- Main is fast-forwarded and pushed only when the output was read, is green, and every review passed.

## 5. Stop

- `box.sh down` as soon as the batch is pushed, or when only one or two small runs are left (they wait for the next round). First read `ec2.md` and the last log line of every running task: an agent between two commands shows no cargo process.
- The box stops itself after about 8 idle minutes and at most 3 hours after a start. Spot can be reclaimed: rerun after a new approval.

## 6. Close

1. Remove merged worktrees and branches, and `~/standard-85/w/<name>` on the box (before it stops). Keep `merge-warm`.
2. Move the tasks to `tasks/done/`; `estimates.md`: history, factors, retrospective with at least one change.
3. `ec2.md`: hours and estimated cost of the round.
4. `node rebuild-board.js "<YYYY-MM-DD HH:MM>"` in the ledger folder, commit `.claude/ledger` on main, push.
5. Report to the user (skill `progress`).
