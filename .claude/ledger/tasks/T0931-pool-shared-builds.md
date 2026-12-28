---
id: T0931
title: Pool - tasks share compiled code, new image with the tools and a warm cache
short: 机器池：减少重复编译
state: running
priority: high
owner: ec2-runner
worktree:
branch:
depends: []
claims: [tools/dev/pool-run.sh, ~/.cobaltite/ec2 image]
size: M
estimate_h: 2
progress: 70
actual_min: 45
---

## Brief
Every task compiles the whole workspace alone in its own `~/t-<name>`: load 60 to 110 on 32 cores, 5 to 20 GB for each task, disks full at 02:03, 02:12 and 02:41. sccache is on some machines only and pool-run.sh does not use it.

1. pool-run.sh: sccache for all (installed if missing, one cache for the machine, size limit). Paths: sources of tasks lie in different folders (`~/src-<name>`), so crates of the workspace do not hit. Idea: each run in its own mount namespace (`sudo unshare -m`), where `~/src-<name>` is mounted at one fixed path and `~/t-<name>` at another; then every task has the same paths. Check what tests need (docker, Oracle, paths printed by programs) and that ownership stays ubuntu.
2. Less disk: `CARGO_PROFILE_DEV_DEBUG=0` or line tables only, if no test needs more; targets of finished tasks removed (`pool-run.sh --clean <machine> <name>`); stop with a message below 8 GB free, before the build.
3. A queue: at most 3 builds at once on a machine (flock slots); a waiting run says so. Oracle runs have their own limit (T0864).
4. New image (POOL.md, "更新镜像"): sccache, clippy, mingw, unixODBC, and a cache filled by one build of main after batch 291 is pushed. The old image stays until the new one has run once.
Measure and record in POOL.md: time and disk of `cargo test --no-run --workspace` cold, with the cache of main, and for a branch that changes cobaltite-semantics; three tasks at once.
Rules: one machine; limits of `.claude/rules/build-ec2.md`; no credentials in the image; shared scripts are replaced in one step (mv), as agents run them.

## Time
- 2026-12-29 02:44 → 02:51 ec2-runner, 7 min
- 2026-12-29 03:09 → 03:33 ec2-runner, 24 min
- 2026-12-29 03:33 → 03:47 ec2-runner, 14 min
- 2026-12-29 03:48 → (open) ec2-runner

## Log
- 2026-12-29 02:51 Script written, not installed: `/tmp/claude-1000/s/124976812947/scratchpad/T0931/pool-run.sh`, on top of the version with sccache/S3. Tried only on the development machine with a toy workspace of two crates (`trial.sh` there; user namespace for sudo, a stand-in for ssh, sccache in a folder, not S3). Nothing ran in the pool. Progress 40 %: script done; measuring, installing, texts and image open.
- Facts: sccache does not cache linked binaries, and there are 238 integration test files, so sccache alone leaves their compilation. Its server starts rustc itself, so a server shared by namespaces would compile the files of another task: one server for each run. sccache keys on CARGO_ variables: both debug settings of pool-lane.sh are taken.

- 2026-12-29 03:33 First part measured on i-0a94cfdbb3aaaaa7b (c6i.8xlarge), base 0f9732ca3, each worktree with a change of its own in cobaltite-semantics, each case once. Task run: `cargo check --workspace --tests`, then `cargo test -p cobaltite-semantics -p cobaltite-interp`, new on the machine. Logs and scripts: ~/.cobaltite/patches/batch292/t0931/. Progress 60 %: open are installing, texts, seed over S3, running time, image.

| | today's script | new, from the seed |
| --- | --- | --- |
| one task: check / all | 55 s / 222 s | 14 s / 165 s |
| of it building the tests | 68 s | 54 s |
| disk of the task | 9.4 GB | 2.3 GB |
| three at once: commands | 258, 297, 298 s | 190, 190, 190 s |
| three at once: disk / highest load | 28.7 GB / 392 | 6.9 GB / 37 |
| tests of a run | 77 binaries, 1949 passed, 0 failed | the same, no line different |

- The 258 s run (mold) had some of its crates in S3 from an earlier run at the same path.
- Seed: 65 s with sending, 5.6 GB; 602 cache hits, 0 misses, so workspace crates hit what the full test built. Without that cache not measured.
- `-p` builds compile some libraries again (serde, syn, regex) because of other features; cargo's `resolver.feature-unification` is unstable in 1.100.1.
- Inside the mounts: precheck ok (`--no-tests`), MQ 14 + 8 passed, `oracle-test.sh the_column_of_an_error` 1 passed on both databases up (the rest filtered out). A task with folders of today's script changes over, and its edit with an old time was built.
- Not run: the whole workspace's tests from the seed, whole Oracle suites, a second edit to its end (cut off by my own time limit at 1122 passed, 0 failed), 2 places against 3.
- Correction to "the time the tests run": the seconds in the logs count from the start. Running took 759 - 166 = 593 s, with a load up to 532 and hardly any idle CPU: the binaries wait for the CPU.

- 2026-12-29 03:47 Changeover: installed on main (f749b7932), skills and POOL.md changed. Seeds: i-0cd464944c086fd77 94 s, i-0df59ad9d056aa3b5 154 s, both under load; none on i-066288a22ad88002b, where the script works without. 39 worktrees hold the old copy of the script, so the skills now name the path in the main checkout. With 3 places the load is still 86 to 119, as each cargo starts up to 32 compilers. Progress 70 %: open are 2 places against 3, running time, image.

### Design
- Command sees `~/src` and `~/t` (paths of the debug lane of pool-lane.sh) by mounts of its own; the folders stay `~/src-<name>`, `~/t-<name>`. `../koopa` still resolves.
- `--seed <machine> [<commit>]`: one finished build of main, read-only; `~/t` of a new task is an overlay on it, so its disk holds only what it built itself. A task keeps its seed until `--clean`.
- Files are sent without their times (a changed file gets the time of now). The present script keeps the times of the development machine: an edit made before a build started but sent after it can look built.
- cargo in PATH is a wrapper: 3 places for builds; `cargo test` builds in a place and tests without one; stops below 8 GB free; refuses a target dir outside `~/t` (two tasks in `~/t-oracle` would now take each other's code).
- `--clean <machine> <name>`, refused while a run is under way.

### To measure (one machine, main after batch 291)
1. Whether mounts, sudo, setpriv, docker, Oracle and MQ scripts work inside, files stay ubuntu's: `tools/dev/precheck.sh`, one Oracle suite, mq-test.sh.
2. `cargo test --no-run --workspace --exclude cobaltite-gui`, time and disk: cold (no cache, no seed); S3 cache only, with the hits per kind; from the seed; from the seed with a change in cobaltite-semantics.
3. Three tasks at once: time, load, memory, disk; with 2 and 3 places.
4. `-p <crate>` and `--features oracle` from the seed: how much is built again because of other features; whether the seed needs these builds too.
5. The whole workspace's tests from the seed against pool-lane.sh: the same counts, no new "Skipped".

## Result

## What the user wants to know

How much repeated compiling goes away, total time and cost, before and after; the number of machines (4, at most 7 by the quota) is decided on that.

## Also to measure: the time the tests run

Full test of batch 291, debug lane: check 84 s, build 166 s, running 759 s. The profile dev has opt-level 1. Measure build and running time with a higher level for the heavy crates only (`[profile.dev.package.<crate>] opt-level = 2 or 3`: parser, stage, core, semantics, interp, runtime) and with 2 for all; and what the slowest binaries wait for (opentp1 593 s, two_runs 576 s, compile 516 s, unit_test 509 s, guide_directives 449 s, graph 448 s, `bin-secs` of ~/.cobaltite/logs/pm-20261229-025217/m1): our own code, javac, clang or sleeping. The setting must be the same in Cargo.toml, pool-lane.sh and pool-run.sh, else nothing is shared: today the lane sets CARGO_PROFILE_DEV_DEBUG=0 and the runs of tasks do not.

## The seed for all machines (asked by the user, 2026-12-29 03:28)

Build the seed once and share it over S3, not on each machine: the full test of a batch builds main anyway, so it packs the target folder (tar with times, zstd) and puts it into the bucket under the commit; `pool-run.sh` fetches the seed of the newest commit that is an ancestor of the worktree, and builds one only if there is none. Needs the same paths, image, toolchain and build settings everywhere (the lane sets CARGO_PROFILE_DEV_DEBUG=0, single tasks do not: make them one). Measure size, time to pack, to fetch and unpack, and that cargo finds everything fresh on another machine type (c6a, c8i, m6a). Keep the seeds of the last two batches, delete older ones. Do not change the bucket's rights; if they do not allow it, report that.
- 2026-12-29 03:33 pm: part 1 accepted; changeover ordered. Seed over S3 dropped (65 s per machine is enough).
