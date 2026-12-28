# Building: development machine and EC2

- On the development machine (Gentoo, btrfs, 4 cores) cargo builds, checks and tests run locally (user, 2026-12-28: "本地可编译"). Tool versions come from `mise.toml` (rust 1.100.1, node 20, java temurin-17, nix:gnucobol 3.2, sccache, cargo-sweep): run commands through `mise exec -- cargo …` or with the mise shell active.
- Speed and disk (user, 2026-12-28: CoW, sccache, sweep):
  - One warm build lives in the **main checkout**: `~/Workspaces/koopa-rs/target`. It is the source of every copy; worktree targets are copies and may be deleted when the worktree goes.
  - A new worktree's `target` is a CoW copy of it, not a fresh build: `tools/dev/seed-target.sh <worktree>` does `cp -a --reflink=always ~/Workspaces/koopa-rs/target <worktree>/target` (btrfs shared extents: seconds, no extra disk). Cargo then rebuilds only the crates whose inputs changed.
  - For a merged tree (batch work), seed the same way from `~/Workspaces/koopa-rs/target`, or copy an existing merged tree's target when its main checkout stays.
  - Never seed from another worktree's target (that worktree and its target can be removed on merge); the source is always `koopa-rs/target`. If `koopa-rs/target` is missing or stale, build it there first: `cd ~/Workspaces/koopa-rs && mise exec -- cargo check --locked --workspace --tests`.
  - Several agents build at once: give each its own target dir (`CARGO_TARGET_DIR=~/Workspaces/.t-<name>`), seeded with a CoW copy; never one shared dir (cargo's build lock serialises them and they overwrite each other's fingerprints).
  - sccache is always on (`RUSTC_WRAPPER=sccache`, `CARGO_INCREMENTAL=0`, cache in `~/Workspaces/.sccache`): a crate compiled in one target dir or worktree is a cache hit in every other one, and the cache survives deletion of a target. With incremental builds on, sccache caches nothing (hits were 0).
  - `cargo sweep --time 7 target` removes artifacts older than 7 days; run it when `/home` is over 60 % full or after a big branch switch. CoW copies share blocks, so a copy is not counted twice until it is modified.
- The EC2 box (Spot, 128 cores, ~$1.4–1.5/h) is used for what the dev machine cannot do well: the full merge test (golden full, NIST Java and compiled, Oracle, MQ, Windows via win.sh), Oracle and MQ tests, Windows runs. How to run something there: skill `ec2`. How a round is planned, started and closed: skill `ec2-round`.
- One Spot box for everything, sessions and merge tests alike. Only the PM starts, stops or destroys it.
- Starting it costs money: ask the user first, each time, with the expected hours and cost. This also applies when it stopped at its time limit or Spot reclaimed it.
- Start it only when a round of tests is due; stop it as soon as the batch is done. It stops itself after about 7 idle minutes and at most 3 hours after each start.
- Bill: `aws ce get-cost-and-usage`, when asked.

## The warm target of the main checkout

`~/Workspaces/koopa-rs/target` is only as fresh as the last build run in `koopa-rs` itself. It is refreshed:

- **after every batch is merged to main** (the merge-tester updates it: `cd ~/Workspaces/koopa-rs && git pull && mise exec -- cargo check --locked --workspace --tests`, and rebuilds the changed crates);
- **at the start of every round** before seeding worktrees (`cargo check --locked --workspace --tests` there: seconds when nothing changed, minutes after a merge);
- **on demand** when a worktree's seed shows a large rebuild (the main target is behind the branch).

A stale main target is not wrong, only slower: cargo rebuilds what differs. But a target seeded from an older main is never used to judge anything — correctness comes from the build and test in the worktree itself.
