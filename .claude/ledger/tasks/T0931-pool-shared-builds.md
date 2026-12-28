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
progress: 0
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
- 2026-12-29 02:44 → (open) ec2-runner

## Log

## Result
