# Building: the pool

- Builds, checks and tests run in the build pool: up to 7 Spot machines on EC2 with 32 cores each, sparingly, none when nothing is to be done (user, 2026-12-30). The development machine (4 cores) edits, tests what is small (next line but one), reads and coordinates. `box.sh`, `ec2.sh`, `r.sh`, `win.sh` and the 128-core machine are gone: do not use them.
- What the development machine does itself, without the queue (user, 2026-12-30): `tools/dev/local-run.sh <worktree> docs | rules | check <crate>` (docs, design and table tests in seconds, the tests of cobaltite-rules, `cargo check` of one crate), rustfmt and scripts. A build of the whole program takes 9 minutes there, so everything with cobaltite-cli, Java, compiled programs and databases goes to the pool.
- How to run something there: skill `ec2` (one command: `tools/dev/pool-run.sh`). How machines and batches are handled: skill `ec2-round`. Reference: `~/.cobaltite/ec2/POOL.md`.
- Only the PM starts and ends machines, only with `pool.sh`. Within 7 machines, 3 hours each and the daily limit of the user (30 USD) no approval is needed; as few as the work needs: one for daily work, a second only when runs wait, up to four more for a full test; anything beyond asks the user first. The limits are set in AWS.
- Tool versions of the development machine come from `mise.toml`; `mise exec -- <command>` runs what still belongs there (formatting, scripts, the built `target/debug/cobaltite` for reading and trying programs).
- Worktrees need no `target`. `cargo sweep --time 7 target` in the main checkout when `/home` is over 60 % full.
- Bill: `pool.sh spend` (estimate of the day); `aws ce get-cost-and-usage`, when asked.
