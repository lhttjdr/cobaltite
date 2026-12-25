---
id: T0402
title: "EC2: a second set of Oracle containers, so task runs and merge tests do not share one lock"
owner: procobol-engineer
priority: high
size: S
estimate_h: 1.0
actual_min: 19
progress: 100
state: merged
worktree: ../koopa-rs-t0402-oracle-slots
branch: t0402-oracle-slots
depends: none (box needed to test; next round)
claims: tools/oracle-db.sh, tools/oracle-test.sh, C:/Users/lhttjdr/.cobaltite/ec2/setup.sh (boot unit), C:/Users/lhttjdr/.cobaltite/ec2/full-merge4.sh
commits: cf37f598c
updated: 2026-12-25 01:01
---

## Brief

User decision 2026-12-25: add a second Oracle container set on the box.
Why: today there is one container set (cobaltite-oracle and cobaltite-oracle-<set>, e.g. JA16SJIS) behind one lock (/tmp/cobaltite-oracle.lock). A merge test's Oracle lane and a Pro*COBOL task's Oracle runs queue on it: the batch 239 lane waited 478 s behind T0387, and T0387 waited behind the lane too.

Do:
1. A slot setting, e.g. `COBALTITE_ORACLE_SLOT=merge|task` (default `task`). Each slot has its own containers (names with the slot, other host ports), its own lock file and its own data dir. tools/oracle-db.sh and tools/oracle-test.sh honour it. Existing containers become the `task` slot, so nothing is rebuilt for it.
2. full-merge4.sh (outside the repo, C:/Users/lhttjdr/.cobaltite/ec2/) uses the `merge` slot.
3. The boot unit in setup.sh starts the kept containers of both slots, and /run/oracle-ready has one line per container. The idle check already treats oracle-db.sh/oracle-test.sh as busy.
4. Measure memory: `free -g` with both slots up and a build running. If the box runs short, say so with the numbers (do not drop the slot silently).
5. Docs: the Oracle test section (en/zh/ja, docs/using or wherever tools/oracle-test.sh is documented) and .claude/rules/build-ec2.md (one line: which slot to use).
Done:
- both slots made and started on the box;
- an oracle-test.sh run on each slot at the same time, both green;
- committed (repo part) with the trailer;
- the outside-repo scripts changed in place, with a line in the ledger Result saying what changed.
Never run box.sh up/down.

## Time
- 2026-12-25 00:42 → 01:01 procobol-engineer (19 min)

## Log

- 2026-12-25 pm: created from the user's decision (bottleneck of T0387: Oracle lock shared by task runs and merge tests).
- 2026-12-25 00:42 procobol-engineer: started. Box: 493 GB RAM (8 used), 128 CPUs, disk 57 GB free; task containers cobaltite-oracle (1521), cobaltite-oracle-ja16sjis (1522) up.
- 2026-12-25 00:48 procobol-engineer: tools/oracle-db.sh: COBALTITE_ORACLE_SLOT=task|merge (task: names/ports unchanged; merge: cobaltite-oracle-merge{,-ja16sjis}, 1531/1532), images shared. tools/oracle-test.sh: takes /tmp/cobaltite-oracle-<slot>.lock itself for the whole run (re-exec under flock; skips when an ancestor already holds it, found via /proc/locks; tested on the box: plain → locks, wrapped/deeper-wrapped → no second lock, other holder → waits). Old /tmp/cobaltite-oracle.lock no longer used by the scripts (harmless if agents still wrap with it). full-merge4.sh: lane O exports COBALTITE_ORACLE_SLOT=merge, flock /tmp/cobaltite-oracle-merge.lock (falls back to the task lock when the merged source predates slots). setup.sh boot unit: regex ^cobaltite-oracle(-merge)?(-[a-z][a-z0-9]*)?$; installed on the live box as /usr/local/bin/boot. Merge containers being made (background). Docs databases.md en/zh/ja + build-ec2.md line.
- 2026-12-25 00:53 procobol-engineer: merge slot made with the new oracle-db.sh: cobaltite-oracle-merge (1531) and cobaltite-oracle-merge-ja16sjis (1532, NLS_CHARACTERSET JA16SJIS checked by the script), both exit 0, ~8 min. Oracle test binaries built (warm). Concurrent run of both slots + release build queued behind T0387's oracle run on the old lock (my task-slot run takes the old lock too, as T0387's old script uses the task containers). progress 75 (code, docs, containers done; concurrent test, commit left).
- 2026-12-25 00:59 procobol-engineer: concurrent run (inside the old lock, after T0387's run): oracle-test.sh COBALTITE_ORACLE_JA16SJIS=start KEEP=1 on slot task (172 s) and slot merge (177 s, no lock wait) at once, plus a release build of cobaltite-cli in a separate target dir (84 s): both green, each description 47 + mq 13 + cli oracle 10 + oracle_sjis 6, 0 failed, 0 ignored. Listener logs of cobaltite-oracle-merge (464 connections) and -merge-ja16sjis (290) show the merge run went to 1531/1532. Memory (free -g every 15 s, 12 samples): peak used 24 GB, available ≥ 468 GB of 493; containers 2.1-2.6 GB each (docker stats). Disk 47 GB free after removing target-mem and target/tmp. Commit cf37f598c. progress 100.

## Result

Commit cf37f598c in t0402-oracle-slots (tools/oracle-db.sh, tools/oracle-test.sh, docs/using/input/databases.md en/zh/ja, .claude/rules/build-ec2.md).

- Slots: `COBALTITE_ORACLE_SLOT=task` (default: cobaltite-oracle 1521, cobaltite-oracle-ja16sjis 1522, unchanged, nothing rebuilt) or `merge` (cobaltite-oracle-merge 1531, cobaltite-oracle-merge-ja16sjis 1532). Images shared. Each container is its own database.
- Locks: tools/oracle-test.sh takes `/tmp/cobaltite-oracle-<slot>.lock` itself for the whole run; when a caller already holds that lock (`flock /tmp/cobaltite-oracle-task.lock bash tools/oracle-test.sh`) it does not take it again (no deadlock). oracle-db.sh takes no lock.
- On the box: both merge containers made and kept; both slots ran oracle-test.sh at once, green; memory peak 24 GB used / 493 GB, so no shortage.
- Outside the repo, changed in place (backups of the old versions were only in the session scratchpad):
  - `C:/Users/lhttjdr/.cobaltite/ec2/full-merge4.sh`: lane O exports `COBALTITE_ORACLE_SLOT=merge` and runs under `flock /tmp/cobaltite-oracle-merge.lock` (header and port comments updated); if the merged source has no slot support yet (no `COBALTITE_ORACLE_SLOT` in tools/oracle-db.sh), it uses the task containers under `/tmp/cobaltite-oracle-task.lock`. Prints `oracle_lock=<path>`.
  - `C:/Users/lhttjdr/.cobaltite/ec2/setup.sh`: the boot unit starts `^cobaltite-oracle(-merge)?(-[a-z][a-z0-9]*)?$` (both slots; not the `-<pid>` temporaries), so /run/oracle-ready gets one line per container of both slots. Also installed on the live box as /usr/local/bin/boot (setup.sh itself only runs on a new box).
- Not run: cargo check (no Rust changed). full-merge4.sh not run end to end; its lane O commands are the ones run here.

## Notes for others

- PM: `.claude/agents/procobol-engineer.md:14` and `.claude/agents/merge-tester.md:16` still say `flock /tmp/cobaltite-oracle.lock` (not my claims). After this merges: tasks just run `tools/oracle-test.sh` (slot task, lock taken by the script); merge tests use full-merge4.sh (slot merge). Until then, worktrees with the old oracle-test.sh use the task containers under the old lock; a new-script task run takes only the task lock, so during the transition a new-script run and an old-script run could share the task containers. Wrapping new-script runs in the old lock too (`flock /tmp/cobaltite-oracle.lock bash tools/oracle-test.sh`) keeps them apart and is harmless.
- 2026-12-25 01:00 pm: cf37f598c verified (both slots green at once, 24 GB peak); agent defs updated (merge-tester, procobol-engineer); ready-to-merge.
- 2026-12-25 01:12 pm: merged in batch 241 (main 4d3bfd827, pushed).
