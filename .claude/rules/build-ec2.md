# Building on EC2

Every cargo build, check, test, clippy and run happens on EC2. Locally only edit files and run cobc. Local builds filled drive C twice.

## Scripts (`C:/Users/lhttjdr/.cobaltite/ec2/`, outside the repo)

- `box.sh up | status | down`: start, check, terminate the box. `box.sh sync` then `box.sh run '<cmd>'` for the main checkout.
- `ec2.sh <name> '<cmd>'` for the worktree `koopa-rs-<name>` (own target dir, cargo, KOOPA_JAVA, cobc, `ulimit -n 65536`).
- `r.sh '<cmd>'` runs one command; it does not set the ulimit.
- After `box.sh up`, wait for `/var/lib/tools` (setup done) and make the first contact with `box.sh run`, which records the host key; `r.sh` and `ec2.sh` fail until then.

## Cost

12-15 to 12-21 cost about $960, mostly idle boxes on demand. So:

- One Spot box for everything, sessions and merge tests alike. No second box.
- Starting a box costs money: ask the user first (through the PM). This also applies when the old one ended at its time limit.
- Start it only when a test is due; terminate it when the batch is done. Never leave it up while sessions are idle. It ends itself after 10 idle minutes and after at most 3 hours.
- Spot can be reclaimed: start another (with approval) and rerun.
- Bill: `aws ce get-cost-and-usage`, when asked.

## Hygiene

- `CARGO_INCREMENTAL=0`. After each run delete `/home/ubuntu/standard-85/w/<name>/target/tmp`, and `target/release` when no release run is coming (16 GB a worktree; the disk filled once).
- Never let two worktrees share a `CARGO_TARGET_DIR`: cargo then links another worktree's stale build.
- Do not sync while a merge is being resolved.
- A dependency change: copy `Cargo.lock` back from EC2 and commit it with the `Cargo.toml`.
- Front end: `. ~/standard-85/w/gui/env.sh`; sync deletes `node_modules`, so run `npm ci` in the same command, and use `./node_modules/.bin/tsc --noEmit`, never `npx tsc` (it fetches an unrelated package and looks like a pass).
- If the box does not answer, ask the user. Never fall back to a local build.
