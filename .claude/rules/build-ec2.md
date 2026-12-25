# Building on EC2

Every cargo build, check, test, clippy and run happens on EC2. Locally only edit files and run cobc. Local builds filled drive C twice.

## Scripts (`C:/Users/lhttjdr/.cobaltite/ec2/`, outside the repo)

- `box.sh up | status | down | destroy`: the box is a persistent Spot instance that is stopped, not terminated, so disk, tools, Oracle containers and target dirs survive.
  - `up`: starts the stopped box again (new public IP, SSH re-allowed for the current address), or launches a new one if there is none. If the stopped box cannot start for lack of capacity, it says so and exits non-zero; launching another is a decision for the PM (with approval).
  - `down`: stops it. A one-time Spot instance from before 2026-12-24 cannot be stopped; `down` terminates that one.
  - `status`: running, stopped, … or none.
  - `destroy`: terminates it, cancels its Spot request (else AWS relaunches it), deletes the security group and key pair. Only when the box is broken or no longer wanted.
- `box.sh sync` then `box.sh run '<cmd>'` for the main checkout.
- `ec2.sh <name> '<cmd>'` for the worktree `koopa-rs-<name>` (own target dir, cargo, KOOPA_JAVA, cobc, `ulimit -n 65536`).
- `r.sh '<cmd>'` runs one command; it does not set the ulimit.
- After `box.sh up`, wait for `/var/lib/tools` (setup done; at once after a restart, about 8 minutes on a new box) and make the first contact with `box.sh run`, which records the host key; `r.sh` and `ec2.sh` fail until then.
- After a restart the boot unit starts the kept Oracle containers; `/run/oracle-ready` appears when they are up, one line per container (`ready`, `timeout`, `stopped`). Wait for it before Oracle tests: the old container log already says READY, so `tools/oracle-db.sh` does not wait.
- Oracle slots (T0402): tasks use the default `COBALTITE_ORACLE_SLOT=task` (containers `cobaltite-oracle{,-ja16sjis}`, lock `/tmp/cobaltite-oracle-task.lock`, which `tools/oracle-test.sh` takes itself, so no flock around it is needed); the merge test (full-merge4.sh) uses `merge` (`cobaltite-oracle-merge{,-ja16sjis}`, ports 1531/1532). The two never wait for each other.

## Cost

12-15 to 12-21 cost about $960, mostly idle boxes on demand. So:

- One Spot box for everything, sessions and merge tests alike. No second box.
- Starting a box costs money: ask the user first (through the PM). This also applies when the old one stopped at its time limit.
- Start it only when a test is due; stop it (`down`) when the batch is done. Never leave it up while sessions are idle. It stops itself after about 8 idle minutes and at most 3 hours after each start.
- A stopped box costs only its 100 GB gp3 disk, about $9.6 a month.
- Spot can be reclaimed: the box is then stopped, and AWS may start it again when capacity returns (the idle check stops it again). Rerun after `up` (with approval).
- Bill: `aws ce get-cost-and-usage`, when asked.

## Hygiene

- `CARGO_INCREMENTAL=0`. After each run delete `/home/ubuntu/standard-85/w/<name>/target/tmp`, and `target/release` when no release run is coming (16 GB a worktree; the disk filled once).
- Target dirs now survive a stop: delete `~/standard-85/w/<name>` once its branch is merged, and check `df -h /` before a large build.
- Never let two worktrees share a `CARGO_TARGET_DIR`: cargo then links another worktree's stale build.
- Do not sync while a merge is being resolved.
- A dependency change: copy `Cargo.lock` back from EC2 and commit it with the `Cargo.toml`.
- Front end: `. ~/standard-85/w/gui/env.sh`; sync deletes `node_modules`, so run `npm ci` in the same command, and use `./node_modules/.bin/tsc --noEmit`, never `npx tsc` (it fetches an unrelated package and looks like a pass).
- If the box does not answer, ask the user. Never fall back to a local build.
