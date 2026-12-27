---
name: ec2
description: How to build and test Cobaltite on the EC2 build machine - scripts, Oracle and MQ slots, target dirs, disk hygiene, reading the output. Use before running cargo, npm or any test.
---

# Building and testing on the EC2 box

Scripts: `C:/Users/lhttjdr/.cobaltite/ec2/`, run from Bash.

| Command | What it does |
| --- | --- |
| `box.sh status` | running, stopped, … or none |
| `ec2.sh <name> '<command>'` | uploads the worktree `koopa-rs-<name>`, tracked and new files, and runs the command there (own target dir, cargo, `KOOPA_JAVA`, cobc, `ulimit -n 65536`) |
| `box.sh sync`, then `box.sh run '<command>'` | the same for the main checkout |
| `r.sh '<command>'` | one command, without the ulimit |
| `box.sh up`, `down`, `destroy` | the PM only, see the skill `ec2-round`. If the box is down, stop and report it |
| `box.sh admit` | lets this workstation in again when its address changed (an ssh timeout while the box runs) |
| `box.sh run "bash ~/logs/fm4-latest/follow.sh <tree>"` | the result of a full merge test after a lost connection; exits 2 if the run was of another tree (`<tree>+overview` if pages were regenerated) |

## Using it

1. Add your line under "In use" in the ledger's `ec2.md`; remove it when you finish. Leave the box running: other tasks may be between two steps.
2. Run only the tests your change touches (`.claude/rules/testing.md`), always with `--locked --no-fail-fast`.
3. Before committing: `cargo check --locked --workspace --tests` without new warnings.

## Oracle, MQ, ODBC

- Wait for `/run/oracle-ready` (one line per container: `ready`, `timeout`, `stopped`). The log of an old container already says READY, so `tools/oracle-db.sh` does not wait.
- Tasks use the slot `task`, the default of `COBALTITE_ORACLE_SLOT`: containers `cobaltite-oracle{,-ja16sjis}`, ports 1521/1522. `tools/oracle-test.sh` takes the lock itself, so no `flock` around it. The merge test uses the slot `merge` (1531/1532); the two never wait for each other.
- An Oracle run takes 3 to 10 minutes: first the tests without a database, the Oracle suites once the code is settled.
- `tools/odbc-test.sh` is not part of the full merge test: run it when OpenESQL changed.

## Windows

- The whole suite runs on GitHub (`gh run list --workflow test.yml`) for each push of code to main. Read it after each batch.
- To look into one failure: build that test for Windows on the box, copy the program back and run it here. Never compile here. One or two programs at a time, deleted afterwards: drive C has little room (`df -h /c` first).

| Command (`C:/Users/lhttjdr/.cobaltite/ec2/win.sh`) | What it does |
| --- | --- |
| `win.sh <name> build '-p cobaltite-cli --test lint'` | uploads the worktree and cross-builds the test programs (x86_64-pc-windows-gnu, mingw-w64), stripped, in `~/win-<name>` on the box |
| `win.sh <name> get cobaltite cli.lint` | copies programs to `%TEMP%/cobaltite-win/debug`: `<crate>.<test>`, `<crate>.lib` for unit tests, and `cobaltite`, which the tests of cobaltite-cli start |
| `win.sh <name> run apps/cobaltite-cli cli.lint [test]` | runs one in the folder of its crate |
| `win.sh clean` | deletes `%TEMP%/cobaltite-win` |

- The paths which `env!` fixes at compile time (`CARGO_MANIFEST_DIR`, `CARGO_BIN_EXE_*`, `CARGO_TARGET_TMPDIR`) are those of this workstation: `~/bin/win-rustc.sh` on the box, from `win-rustc.sh` in the same folder, sets them. Do not change `WIN_TARGET` between build and run.
- The folder for temporary files of GitHub has a short name (`C:\Users\RUNNER~1\...`), its current drive is `D:`, and the JVM writes in windows-1252. To see such a failure here, set `TEMP` and `TMP` to a short name (`cygpath -d`).
- This workstation has little memory left, and drive C has no room for a larger page file: tests which start Java fail with "insufficient memory" or without a word. Run one program at a time with `RUST_TEST_THREADS=1 COBALTITE_TEST_JOBS=1 JDK_JAVA_OPTIONS="-Xms8m -Xmx400m"`. Java notes that variable on its standard error, so a test which compares that exactly has to run without it.

## Hygiene

- Two worktrees never share a `CARGO_TARGET_DIR`: cargo would link the other's stale build.
- `CARGO_INCREMENTAL=0`. After each run delete `/home/ubuntu/standard-85/w/<name>/target/tmp`, and `target/release` when no release run is coming (16 GB a worktree). Check `df -h /` before a large build.
- Do not sync while a merge is being resolved.
- A dependency change: copy `Cargo.lock` back from EC2 and commit it with the `Cargo.toml`.
- Front end: `. ~/standard-85/w/gui/env.sh`. Sync deletes `node_modules`, so run `npm ci` in the same command, and use `./node_modules/.bin/tsc --noEmit`, never `npx tsc` (it fetches an unrelated package and looks like a pass).
- If the box does not answer, tell the PM. Never fall back to a local build.
