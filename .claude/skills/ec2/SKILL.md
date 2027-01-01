---
name: ec2
description: How to build and test Cobaltite in the build pool (Spot machines on EC2) - the one script to use, Oracle and MQ, disk hygiene, reading the output. Use before running cargo, npm or any test.
---

# Building and testing in the pool

Builds, checks and tests of the whole program run on pool machines, not on the development machine (user, 2026-12-29); what is small runs on the development machine, also when no machine is free (`.claude/rules/build-ec2.md`). Pool machines have 32 cores (61 GB of memory), 16 or 8 (32 GB), and a disk of 96 GB, with the tools, two Oracle databases and MQ. Details: `~/.cobaltite/ec2/POOL.md`.

```
~/.cobaltite/ec2/pool.sh list                                    # machines which are up
/home/demo/Workspaces/koopa-rs/tools/dev/pool-run.sh <machine> <worktree> '<command>'   # send the worktree, run the command there
/home/demo/Workspaces/koopa-rs/tools/dev/pool-run.sh --clean <machine> <name>           # remove the folders of a finished task
```

- `<machine>`: `any`, unless the PM names one. It takes the machine of your last run if it has a place, else the one with the fewest runs, and says which. Exit code 75: the machine went away and the run has no result; start it again with `any`.
- `pool-run.sh` sends tracked and new files without `reference/`, and the commits; ends with the exit code of the command. The folders of a task are `~/src-<name>` and `~/t-<name>`; its command sees them as `~/src` and `~/t`, the same paths for all, so that compiled code is shared (sccache). One run at a time for each worktree. Always call it by this path: the copy in a worktree may be old, and has folders and rules of its own. Another script on main that your branch lacks is called by its path in the main checkout.
- `~/t` starts empty on a machine where your task has not run yet; what others have compiled comes from sccache. Only where the PM has built a seed (`pool-run.sh --seed`, not usual) it starts as the finished build of main, and `~/t-<name>` holds, seen from outside, only what your task built.
- Another target dir only below `$HOME/t` (`$HOME/t/oracle`): one outside is refused, since tasks would take each other's code there. Backtraces have no line numbers: the debug settings are those of the full test, and others build everything again.
- At most 3 builds run at once on a machine of 32 cores, one on a smaller one; a further one waits and says so; tests do not count. Nothing is built with less than 8 GB free.
- The PM starts and ends machines and says which one a task uses. None up, or yours is gone: log it, tell the PM, and go on on the 4-core development machine with what is small (`.claude/rules/build-ec2.md`: targeted `cargo check` and tests with `-j 2`, one build at a time, no whole-workspace builds, no `three_ways` or golden). Full runs and `three_ways` wait for the pool.
- Several tasks share a machine. Run only the tests your change touches (`.claude/rules/testing.md`), always with `--locked --no-fail-fast`.
- A machine that does not answer ("timed out during banner exchange") has run out of memory: tell the PM. Before a wide run look at `uptime` and `free -g`; with less than 15 GB available use `-j 8`.
- Fetch what you need (logs, regenerated files, `Cargo.lock`) before the machine ends: after about 7 minutes without cargo or an SSH connection, at 3 hours, or when Spot takes it. Then the disk is gone.
- A green test may have run nothing: `three_ways`, golden and NIST take a sample unless `COBALTITE_GOLDEN=full` is set, and a test whose manual, program or database is missing prints `Skipped`/`skipped` and passes. For a result which decides a merge use `-- --nocapture`, grep for `kipped` and compare the number of programs and the seconds with those of the full test. `pool-run.sh` brings the manuals tests read and warns when one is missing.
- What a command prints goes into a file in your scratch folder; read the counts and failures from it.

## Oracle, MQ, ODBC

- First `until [ -e /run/oracle-ready ]; do sleep 2; done` (about 4 minutes after the start of a machine).
- `tools/oracle-test.sh <one test name>`: each run gets databases of its own, so several runs share the containers. Its first run on a machine restarts both databases once (PROCESSES 400): other Oracle tests of that minute fail and are run again. Run the tests without a database first, the Oracle suites once the code is settled.
- `COBALTITE_MQ_LICENSE=accept bash tools/mq-test.sh`. `tools/odbc-test.sh` uses the unixODBC and PostgreSQL that the pool image of 2026-12-31 carries (an older machine from the 2026-12-24 image lacks them: `pool.sh up` opens a machine from the current image).

## Windows

The whole suite runs on GitHub (`gh run list --workflow test.yml`) for each push of code to main; read it after each batch. There is no other Windows build at present.

## Hygiene

- Two worktrees never share a `CARGO_TARGET_DIR`: cargo would link the other's stale build.
- `rm -rf ~/t/release` in a run when no release run is coming; `pool-run.sh --clean` when the task is done, after fetching its logs. `df -h /` before a large build.
- Front end: run `npm ci` in the same command, and use `./node_modules/.bin/tsc --noEmit`, never `npx tsc` (it fetches an unrelated package and looks like a pass).
