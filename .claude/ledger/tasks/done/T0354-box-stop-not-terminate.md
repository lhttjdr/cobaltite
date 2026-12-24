---
id: T0354
title: "box.sh: stop the Spot box instead of terminating it, so tools, Oracle containers and target dirs survive"
owner: general-purpose
priority: high
size: S
estimate_h: 1.0
actual_min: 30
progress: 100
state: merged
worktree: none (C:/Users/lhttjdr/.cobaltite/ec2, outside the repo; plus .claude/rules/build-ec2.md in main)
branch: none
depends: none
claims: C:/Users/lhttjdr/.cobaltite/ec2/box.sh, C:/Users/lhttjdr/.cobaltite/ec2/setup.sh, .claude/rules/build-ec2.md
---

## Brief

User 2026-12-24 04:36: "spot也可以关机不删实例吧". A fresh box needs ~26 min before tests can run (tools ~8 min, AL32UTF8 Oracle ~5 min, JA16SJIS image ~13 min) and every worktree builds cold. Make the box stoppable and restartable instead.

- `up`: if `id` names a stopped instance, `start-instances`, wait, write the new public IP to `host`, re-authorize SSH for the current address. Otherwise launch as now but with `SpotOptions {"SpotInstanceType":"persistent","InstanceInterruptionBehavior":"stop"}` and `--instance-initiated-shutdown-behavior stop`, `DeleteOnTermination` true.
- If start fails for lack of capacity: print it and exit non-zero (the PM decides; do not launch a second box).
- `down`: stop (not terminate), wait for `stopped`; keep id, key, security group. Works also for the currently running one-time instance i-039ce285bac492085, which cannot be stopped: for a one-time Spot instance `down` keeps terminating as today.
- New `destroy`: terminate, cancel the persistent Spot request (else AWS relaunches it), delete SG and key pair, remove local files.
- `status`: the state (running/stopped/none).
- setup.sh: things that must happen at every boot (the 180-minute shutdown, starting both Oracle containers cobaltite-oracle and cobaltite-oracle-ja16sjis, see tools/oracle-db.sh for names) go to an @reboot cron or a systemd unit; first-boot-only parts stay. The idle check must shut down with `shutdown -h` (now = stop). Make sure /var/lib/tools and the 30-minute setup guard still behave on a restart.
- Update `.claude/rules/build-ec2.md` (up/down/destroy, stopped box costs ~$9.6/month for 100 GB gp3) and commit only that file in the main checkout with the trailer `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`.

NEVER run `box.sh up`, `down`, `destroy`, start/stop/terminate/run-instances: the box is in use by a batch. Read-only `aws ... describe-*` is fine. Check with `bash -n`. The PM tests it at the next approved start.

## Time

- 2026-12-24 04:40–05:10, 30 min.

## Log

- 2026-12-24 04:38 pm: created from the user's suggestion; dispatched.
- 04:40 read box.sh, setup.sh, tools/oracle-db.sh (oracle-db.sh rm -f + re-runs a container that is not running, so boot must start them). Backups in ec2/old/*.before-T0354.
- 04:55 setup.sh split into idle/load cron, /usr/local/bin/boot (unit cobaltite-boot, every boot), /usr/local/bin/provision (unit cobaltite-setup, ConditionPathExists=!/var/lib/tools). box.sh: persistent Spot, up restarts, down stops, destroy. bash -n OK.
- 05:05 describe-spot-instance-requests sir-imig2wbg: one-time → down terminates i-039ce285bac492085. build-ec2.md committed 20fcdeea7.

## Result

- box.sh (ec2 dir): `up` restarts a stopped/stopping box (authorize current IP, start, new host; capacity error → exit 1, no second box); otherwise launches persistent Spot (InterruptionBehavior stop, ValidUntil +365 d, shutdown behaviour stop, request tagged). Terminated/gone id → moved to id.terminated-<id>, new launch. `down`: persistent → stop-instances + wait; one-time → terminate as before. `destroy`: cancel Spot request, terminate, delete SG + key, local files. `status` unchanged (state or none). Unknown command → usage, exit 2.
- setup.sh: user-data writes /usr/local/bin/{idle,load,boot,provision} + two systemd units, enables and starts them --no-block. boot: `shutdown -h +180`, docker start kept containers `cobaltite-oracle`, `cobaltite-oracle-<set>`, writes /run/oracle-ready (per container ready/timeout/stopped). provision reruns from scratch on next boot if a stop cut it short (removes partial koopa/cobc/node). Idle 30-min guard uses uptime of this boot.
- Verified: `bash -n` both; JSON of SpotOptions parses. Not run against AWS (forbidden while box in use).

## Notes for others

- PM: test at the next approved start: up (new persistent), down → stopped, up → restart, check /var/lib/tools at once, /run/oracle-ready, `systemctl status cobaltite-boot`, `atq`/`shutdown --show` for the +180. Untested risks: AWS might reject ValidUntil or the spot-instances-request tag in run-instances (error shown, exit 1).
- tools/oracle-db.sh (repo) still treats an old READY log line as ready after a restart; a later fix could use `docker logs --since` the container start. Until then wait for /run/oracle-ready.
- Target dirs now persist: disk (100 GB) fills faster; build-ec2.md says to delete merged worktrees.
- 2026-12-24 04:41 pm: verified 20fcdeea7 (rules only, trailer), bash -n ok, down still terminates one-time instances; live test at the next approved start. Follow-up idea: oracle-db.sh readiness via docker logs --since.
- 2026-12-24 14:02 pm: live check done: Spot reclaim 11:05 stopped (not terminated) i-02654fcefdec8f109, and box.sh down at 13:55 stopped i-07551972fe8713faa (state stopped). Scripts live outside the repo. Closed.
