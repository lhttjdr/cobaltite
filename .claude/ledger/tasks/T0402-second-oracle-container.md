---
id: T0402
title: "EC2: a second set of Oracle containers, so task runs and merge tests do not share one lock"
owner: procobol-engineer
priority: high
size: S
estimate_h: 1.0
actual_min: 0
progress: 0
state: planned
worktree:
branch:
depends: none (box needed to test; next round)
claims: tools/oracle-db.sh, tools/oracle-test.sh, C:/Users/lhttjdr/.cobaltite/ec2/setup.sh (boot unit), C:/Users/lhttjdr/.cobaltite/ec2/full-merge4.sh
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

## Log

- 2026-12-25 pm: created from the user's decision (bottleneck of T0387: Oracle lock shared by task runs and merge tests).

## Result

## Notes for others
