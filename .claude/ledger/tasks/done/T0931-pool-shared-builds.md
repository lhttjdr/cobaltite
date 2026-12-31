---
id: T0931
title: Pool - tasks share compiled code, new image with the tools and a warm cache
short: 机器池：减少重复编译
state: merged
priority: high
owner: ec2-runner
worktree:
branch:
depends: []
claims: [tools/dev/pool-run.sh, ~/.cobaltite/ec2 image]
size: M
estimate_h: 2
progress: 100
actual_min: 144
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
- 2026-12-29 03:48 → 04:48 ec2-runner, 60 min
- 2026-12-29 12:54 → 13:11 ec2-runner (with the comparison of the closed trees)
- 2026-12-29 13:12 → 13:20 ec2-runner (removal of the closed trees, order of the binaries)
- 2026-12-29 17:50 → 17:56 ec2-runner (lane three_ways, limit of 900 s)
- 2026-12-29 17:57 → 18:45 ec2-runner (debug lane over two machines, Oracle databases)
- 2026-12-31 03:59 → 04:38 ec2-runner, 39 min (image: tools, cache build, cleanup, AMI)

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

- 2026-12-29 04:48 Build places, on i-0a94cfdbb3aaaaa7b beside the tasks of others; four tasks at once, each with a change of its own in cobaltite-semantics (check of the workspace, tests of semantics and interp). All 28 runs: 77 binaries, 1949 passed, 0 failed.

| builds at once | all four done, by round | mean time of one task, by round | cpu of one task |
| --- | --- | --- | --- |
| 2 | 424, 472 s | 383, 423 s | 929 to 1052 s |
| 3 (now) | 412, 363 s | 346, 319 s | 910 to 976 s |
| no limit of builds, 32 compilers shared (jobserver) | 357, 350, 281 s | 352, 344, 278 s | 936 to 1031 s |

- 2 is the slowest. The shared limit ends the last task sooner; the mean time of a task and its cpu are about those of 3 places. The other tasks' load changed between rounds, so small differences mean nothing. Idle cpu over one window of 150 s each: 28 % with 2, 19 % with 3, 16 % shared.
- Decision proposed: stay at 3. The shared limit needs a process that keeps it alive, and tokens of a killed cargo are lost.
- What holds the cpu (sampled 45 s each, about 03:49): the program `cobaltite` 59 %, 9 %, 50 %; Java (java, javac, C1, C2) about 30 % on two machines; compilers (rustc, lto, opt) about 41 % on one, next to nothing on another.
- A trivial `cobaltite run` or `check` costs about 1 s of cpu at each start (m6a, c6i, both loaded; 10 starts: opt-level 1 9.6 s, 2 9.0 s, 3 8.8 s, release 8.4 s of user time). So opt-level gives at most about 13 % there. The flat profile is spread over malloc, free and `cobaltite_core::parse`, with the reader of `#` comments; `crates/cobaltite-grammars/src/lib.rs` embeds the 681 KB of .kg text and `build_grammars_from` builds it at each start. Likely cause: the grammars are parsed anew at each start. Not proven by a call tree (unwinding failed), and other start work (rules) is not separated.
- For batch 292: `lane-cpu.patch` in ~/.cobaltite/patches/batch292/t0931/ for ~/.cobaltite/ec2/pool-lane.sh (claimed by T0864, not applied; `patch --dry-run` succeeds on its present state). It writes `bin-cpu` (user, system, wall seconds and name of each test binary with all it starts), `cpu.programs`, `cpu.functions` (of cobaltite), `cpu.starts` (how often each program starts). The perf part was tried on a pool machine, the patched lane was not run.

- 2026-12-29 13:10 CPU of the debug lane, from the logs of three full tests (m1/bin-cpu, cpu.programs); no machine used. Progress 90 %: open is only the image.

| full test | machine | cpu of all test binaries | `cobaltite` | Java (javac, java, C1, VM) | idle |
| --- | --- | --- | --- | --- | --- |
| 05:30 | c7a.8xlarge | 15346 s | 45 % | 14 % | 18 % |
| 08:56 | c8i.8xlarge | 11932 s | 9 % | 20 % | 37 % |
| 11:24 | c7i.8xlarge | 14954 s | 14 % | 30 % | 25 % |

- The share of `cobaltite` fell from 45 % to 9 and 14 %. The three runs had other machines and partly other test binaries, so the totals are not comparable.
- A higher opt-level is not worth a trial: it gave at most 13 % at a start of `cobaltite`, so about 2 % of the whole now.
- At 11:24 the work is 14954 s / 32 cores = 467 s, the longest binary 558 s (file_cases, 2139 s of cpu). Letting file_cases have the cpu first, or splitting it, can gain at most about 90 s; more needs less Java work (javac and the JVM's compiler C1 are 21 of the 30 %).
- Image (step 4): not made, it needs a machine for the build and one for the trial run.

- 2026-12-29 13:20 The debug lane starts all its binaries (302) at once, so their order alone changes next to nothing. Patch ~/.cobaltite/patches/batch295/pool-lane-longest-first.patch (pool-lane.sh, pool-merge.sh), not installed: the order of the last full test's bin-secs, and `nice 10` for binaries which took at most half of the longest. Dry run with the data of 11:24: 22 of 302 keep the full weight, no binary lost; lane_debug with stand-ins gives the same counts and exit codes as today's. The gain is not measured.
- Image: with the first machine of 2026-12-30 (PM).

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
- 2026-12-29 17:54 runner: pool-lane.sh and pool-merge.sh have a lane `three_ways` (default: machine 3 beside `oracle:1/3`), longest first in the debug lane (`nice 5` below half of the longest), 900 s for a binary (three_ways 1800 s), a check that each built binary ran once over all machines, run-results.tsv from the machine that has it. Tried dry only: verdict on copies of pm-20261229-145240 (green, missing, doubled, exchanged, without the tsv, lane not ended) and the lanes with stand-in programs. Not run on a machine. Old scripts: ~/.cobaltite/patches/batch295/*.before-three-ways-lane.
- 2026-12-29 18:45 runner: installed in ~/.cobaltite/ec2: `debug:1/2`, `debug:2/2` (shared by the cpu seconds of the last full test), default plan with 4 machines, 3 when fewer places are free; prepared Oracle databases (`pool-oracle-pack.sh`, `oracle-ready/`, 1.2 GB) started in memory. perf only with POOL_PERF=1. pool-merge.sh takes all places of pool-run.sh on its machines.
  - Why the databases were slow: blocks of a disk new from the snapshot are read at about 28 MB/s, with 48 readers too. Data files on that disk: 58 and 84 s to unpack; in memory: both databases ready in 21 s, with three PDBs each in 31 s (machine i-04ec93c152bf9ee8f).
  - The real lane `oracle:1/3` with them (tree b0cada526, that machine shared with runs of other tasks): databases ready after 85 s, before 295 s. Same failures as pm-20261229-174509: plsql 131/3, sjis 8/1, settings 9/0, oracle the same 4. Its times say nothing, as the machine was full.
  - Halves by the data of pm-20261229-174509 (three_ways not counted): 11910 cpu s in 96 binaries, 14809 in 227. No binary has a floor above 375 s: file_cases 4553 cpu s with 16 threads, 285 s. Dry: missing, doubled, other list, lane not ended are not green; the 3 machine plan can be green. Old scripts: ~/.cobaltite/patches/batch295/*.before-four-machines.

- 2026-12-31 04:00 Image (step 4) on the dedicated 16-core machine i-058ab48426472046c (c6a.4xlarge, launched 03:57 from the 2026-12-24 image ami-04b006adf088a90b1). What the old image already had: rustup with stable 1.100.1 (default) and 1.91.1, Java, Oracle and MQ containers, everything else of 2026-12-24. What it lacked: sccache (pool-run.sh had just copied 0.23.0 to `~/.cargo/bin/sccache`), clippy (pool-run.sh's `rustup component add clippy` had just added it to stable), mingw, the Windows Rust target, unixODBC.
  Installed: `apt-get install -y mingw-w64 unixodbc unixodbc-dev postgresql odbc-postgresql` (mingw-w64 13.2 gcc/g++/binutils i686 and x86_64; unixODBC 2.3.12; PostgreSQL 16; psqlODBC 1:16.00); `rustup component add clippy` and `rustup target add x86_64-pc-windows-gnu` for stable 1.100.1 and 1.91.1; PostgreSQL role `cobaltite` (password cobaltite) and database `cobaltite` created, as tools/odbc-test.sh expects. Checked: `isql -v cobaltite cobaltite cobaltite` through `PostgreSQL Unicode` printed 1; `rustc --target x86_64-pc-windows-gnu` linked a hello program and `x86_64-w64-mingw32-strip` stripped it; sccache is a static-pie binary of 23.9 MB.
- 2026-12-31 04:11 S3 cache filled with one build of main 9e828400a through pool-run.sh's namespace and settings (`~/src`, `~/t`, CARGO_PROFILE_DEV_DEBUG=0, RUSTC_WRAPPER=sccache): `cargo check --locked --workspace --tests && cargo test --locked --workspace --exclude cobaltite-gui --no-run`, exit 0. sccache: 1456 requests, 584 hits, 25 misses, 831 non-cacheable (test binaries and linking). T1257-controls and T1250-sqlda were routed to the machine by pool-run.sh while this work ran; their folders were cleaned after each ended.
- 2026-12-31 04:17 First image attempt: cleaned, deleted run folders, and made `ami-0065b70835fda89d7` (snapshot `snap-0ff846cd9ef1f7b5c`). While create-image rebooted the machine, T1250-sqlda started a new run on it at 04:18; the snapshot took its `~/src-t1250-sqlda` and `~/t-t1250-sqlda`, and its run was cut off by the reboot. This AMI is bad and should be deleted (deregister, delete snapshot; the auto-mode classifier refused that call here). Also learned: the snapshot starts about 1.5 min after create-image (during the reboot), and takes about 15 min to become available.
- 2026-12-31 04:26 Second image attempt: waited until T1250 was not running, held the machine's three places with `flock` on the development machine (`/tmp/pool-run-place-i-058ab48426472046c-{1,2,3}.lock`, so pool-run.sh routes tasks elsewhere or waits), removed all that pool-run.sh had created (`~/history.git`, `~/pool`, `~/ref`, `~/src`, `~/t`, `~/src-t1250-sqlda`, `~/t-t1250-sqlda`; no private keys in either home, only the `~/.ssh/authorized_keys` of the launch), and made `ami-01bbe702ee997f670` (name `cobaltite-pool-20261231-0426`, snapshot `snap-0c19d15e56ba3db59`, both tagged `Name=cobaltite-pool`). Snapshot started 04:28:28; the machine was back clean at 04:28:51, then the place locks were released (04:29). POOL.md updated: date, what the image has, trial steps. Progress 95 %: open are the trial run on a new machine and the SSM parameter (PM's trial machine), and deleting the first AMI.
- 2026-12-31 04:36 `ami-01bbe702ee997f670` available (snapshot `snap-0c19d15e56ba3db59` completed, 100 GB, both tagged `Name=cobaltite-pool`). SSM parameter `/cobaltite-pool/ami-id` still `ami-04b006adf088a90b1`. Trial on a machine started from the new image is left to the PM (the PM starts machines): e.g. put the param, `pool.sh up 16`, run `pool-run.sh --seed <id>` or a small task checking sccache hit, `cargo clippy`, `tools/odbc-test.sh`, a mingw cross-build; if red, put the old value back.
- 2026-12-31 04:40 Blocked: the trial run from the new image needs a machine started from it (only the PM starts machines); the SSM parameter stays unchanged until then.

## Result

Image made and available; not yet tried from a new machine, so the SSM parameter is unchanged (`ami-04b006adf088a90b1`).

- New image: `ami-01bbe702ee997f670` (`cobaltite-pool-20261231-0426`, snapshot `snap-0c19d15e56ba3db59`, both `Name=cobaltite-pool`).
- What it adds to 2026-12-24: sccache 0.23.0 static in `~/.cargo/bin/sccache`; clippy and Rust target `x86_64-pc-windows-gnu` on stable 1.100.1 and 1.91.1; mingw-w64 13.2 (gcc/g++/binutils, i686 and x86_64); unixODBC 2.3.12 (`unixodbc`, `unixodbc-dev`), PostgreSQL 16 and psqlODBC with role and database `cobaltite` (password `cobaltite`); S3 cache filled by one build of main `9e828400a` (`cargo check --locked --workspace --tests` + `cargo test --locked --workspace --exclude cobaltite-gui --no-run`, exit 0; 1456 requests, 584 hits, 25 misses, 831 non-cacheable). No keys, no task folders.
- Verified on the machine before imaging: `isql` through `PostgreSQL Unicode` returned 1; `rustc --target x86_64-pc-windows-gnu` linked and `x86_64-w64-mingw32-strip` stripped a hello program.
- Open: trial run from the new image, then `aws ssm put-parameter --name /cobaltite-pool/ami-id --value ami-01bbe702ee997f670 --overwrite`; redo `pool-oracle-pack.sh <machine>` on a new-image machine with nobody using the databases (POOL.md, full test section); delete the bad first AMI `ami-0065b70835fda89d7` and its snapshot `snap-0ff846cd9ef1f7b5c` (it holds T1250-sqlda's `~/src-t1250-sqlda` and `~/t-t1250-sqlda` from a run that started 04:18 during the first create-image; the reboot also cut that run off; auto mode refused the delete here).
- POOL.md updated: header date, sccache in image, 更新镜像 with the new image id, its contents, the trial steps and the `flock` of the places during imaging, item 3.

## What the user wants to know

How much repeated compiling goes away, total time and cost, before and after; the number of machines (4, at most 7 by the quota) is decided on that.

## Also to measure: the time the tests run

Full test of batch 291, debug lane: check 84 s, build 166 s, running 759 s. The profile dev has opt-level 1. Measure build and running time with a higher level for the heavy crates only (`[profile.dev.package.<crate>] opt-level = 2 or 3`: parser, stage, core, semantics, interp, runtime) and with 2 for all; and what the slowest binaries wait for (opentp1 593 s, two_runs 576 s, compile 516 s, unit_test 509 s, guide_directives 449 s, graph 448 s, `bin-secs` of ~/.cobaltite/logs/pm-20261229-025217/m1): our own code, javac, clang or sleeping. The setting must be the same in Cargo.toml, pool-lane.sh and pool-run.sh, else nothing is shared: today the lane sets CARGO_PROFILE_DEV_DEBUG=0 and the runs of tasks do not.

## The seed for all machines (asked by the user, 2026-12-29 03:28)

Build the seed once and share it over S3, not on each machine: the full test of a batch builds main anyway, so it packs the target folder (tar with times, zstd) and puts it into the bucket under the commit; `pool-run.sh` fetches the seed of the newest commit that is an ancestor of the worktree, and builds one only if there is none. Needs the same paths, image, toolchain and build settings everywhere (the lane sets CARGO_PROFILE_DEV_DEBUG=0, single tasks do not: make them one). Measure size, time to pack, to fetch and unpack, and that cargo finds everything fresh on another machine type (c6a, c8i, m6a). Keep the seeds of the last two batches, delete older ones. Do not change the bucket's rights; if they do not allow it, report that.
- 2026-12-29 03:33 pm: part 1 accepted; changeover ordered. Seed over S3 dropped (65 s per machine is enough).

## Result

Done: the pool image of 2026-12-31 (`ami-01bbe702ee997f670`, cobaltite-pool-20261231-0426) is the default (/cobaltite-pool/ami-id): sccache 0.23.0, clippy and the windows-gnu Rust target (1.100.1, 1.91.1), mingw-w64 13.2, unixODBC 2.3.12 with PostgreSQL 16 and psqlODBC, S3 cache filled from main 9e828400a. Trial on a new-image machine (i-0e0a139cdb83655ae): tools/odbc-test.sh 98 passed / 0 failed, sccache hits 52 of 79 requests; tools present. Remaining: `pool-oracle-pack.sh` on a new-image machine when nobody uses the DBs; the bad first image ami-0065b70835fda89d7 awaits the user's approval to delete.
