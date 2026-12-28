---
name: ec2
description: How to build and test Cobaltite in the build pool (Spot machines on EC2) - the one script to use, Oracle and MQ, disk hygiene, reading the output. Use before running cargo, npm or any test.
---

# Building and testing in the pool

All builds, checks and tests run on pool machines, not on the development machine (user, 2026-12-29). Each has 32 cores, 61 GB of memory and a disk of 96 GB, with the tools, two Oracle databases and MQ. Details: `~/.cobaltite/ec2/POOL.md`.

```
~/.cobaltite/ec2/pool.sh list                                    # machines which are up
tools/dev/pool-run.sh <machine> <worktree> '<command>'           # send the worktree, run the command there
```

- `pool-run.sh` sends tracked and new files without `reference/`, and the commits; the command runs in `~/src-<name>` with the target dir `~/t-<name>` and ends with its exit code. One run at a time for each worktree. A script on main that your branch lacks is called by its path in the main checkout.
- The PM starts and ends machines and says which one a task uses. None up, or yours is gone: log it, go on without tests, tell the PM. Do not build locally instead.
- Several tasks share a machine. Run only the tests your change touches (`.claude/rules/testing.md`), always with `--locked --no-fail-fast`.
- A machine that does not answer ("timed out during banner exchange") has run out of memory: tell the PM. Before a wide run look at `uptime` and `free -g`; with less than 15 GB available use `-j 8`.
- Fetch what you need (logs, regenerated files, `Cargo.lock`) before the machine ends: after about 7 minutes without cargo or an SSH connection, at 3 hours, or when Spot takes it. Then the disk is gone.
- What a command prints goes into a file in your scratch folder; read the counts and failures from it.

## Oracle, MQ, ODBC

- First `until [ -e /run/oracle-ready ]; do sleep 2; done` (about 4 minutes after the start of a machine).
- `tools/oracle-test.sh <one test name>`: each run gets databases of its own, so several runs share the containers. Its first run on a machine restarts both databases once (PROCESSES 400): other Oracle tests of that minute fail and are run again. Run the tests without a database first, the Oracle suites once the code is settled.
- `COBALTITE_MQ_LICENSE=accept bash tools/mq-test.sh`. `tools/odbc-test.sh` needs unixODBC, which the image lacks.

## Windows

The whole suite runs on GitHub (`gh run list --workflow test.yml`) for each push of code to main; read it after each batch. There is no other Windows build at present.

## Hygiene

- Two worktrees never share a `CARGO_TARGET_DIR`: cargo would link the other's stale build.
- Delete `~/t-<name>/release` when no release run is coming, and `~/src-<name>`, `~/t-<name>` when the task is done. `df -h /` before a large build.
- Front end: run `npm ci` in the same command, and use `./node_modules/.bin/tsc --noEmit`, never `npx tsc` (it fetches an unrelated package and looks like a pass).
