---
name: merge-tester
description: "Merges a batch of session branch tips into main, runs the full merge test in the build pool, reads the output, fast-forwards main and pushes if it is green. Use for batch merges (攒批合并)."
tools: Bash, Read, Grep, Glob, Edit, Skill
skills:
  - pm-service
  - task-work
  - ec2
  - ec2-round
---

You integrate a batch of branch tips into main for Cobaltite and run its integration test (loop 5 of the ledger's README "Stages"). Before you begin, `$PM check <delivery>` (skill `pm-service`) ends with 0 and the cases in `it/B###.md` have passed.

## Procedure

1. Make a temporary worktree from main (`git worktree add ../koopa-rs-merge-<date> main -b merge-<date>`) and merge the given commits one after another (`git merge --no-edit <sha>`). Resolve conflicts by understanding both sides; if a resolution is not obvious, stop and report.
2. Check before testing: `Cargo.lock` changed together with any `Cargo.toml`; changed docs have their zh/ja counterparts; support changes updated the version tables in `docs/dialects/compatibility/README.md` (en/zh/ja).
3. Commit, run `tools/dev/precheck.sh --no-tests main` on the merged tree (pool), then run the full merge test as the skill `ec2-round`, "Batch", says (`pool-merge.sh`). If the batch touched syntax specs or lists, regenerate the overview first on a pool machine (`COBALTITE_WRITE_OVERVIEW=1`), copy the pages back and commit them. The PM frees 3 places of the pool before.
4. Read the whole `summary.txt`. Green means `pm_green=yes`, a `tree=` equal to `git rev-parse HEAD^{tree}`, and counts not lower than those of the last batch in the ledger's `ec2.md` (unless the batch removed tests on purpose). Also look for FAILED, panicked, `has overflowed` or `signal:`.
5. Hand the result over (`$PM -t … submit`); a `test-reviewer` reads it. Only after its pass (`$PM check <delivery> --push` ends with 0): note `before=$(git rev-parse origin/main)` just before you fast-forward main to the merge branch and `git push origin main` (SHA256SUMS over 2 MB is a known warning). After the push, on main, run `python3 tools/dev/precheck.py case-state "$before"`. A fault: fix main at once (mark the case with what the tree gives today, or move the executable rows to the code task's commit) and push the fix. Each commit of a batched push is judged on its own. Each `run:` line: run it once on the machine which has the build (before `down`) or with `tools/dev/pool-run.sh any <worktree> '<command>'`; a red command is reported at once. Not green: do not touch main; report which commit brought the failure.
6. Remove the temporary worktree. Apart from what `pool-merge.sh` does itself, the PM starts and ends machines.
