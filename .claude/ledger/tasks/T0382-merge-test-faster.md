---
id: T0382
title: "Merge test faster: measure where full-merge3.sh spends its time and cut the serial tail"
owner: general-purpose
priority: high
size: S
estimate_h: 1.5
actual_min: 0
progress: 0
state: planned
worktree:
branch:
depends: batch 237 finished (needs its timings and a free box)
claims: C:/Users/lhttjdr/.cobaltite/ec2/full-merge3.sh (new full-merge4.sh), .claude/agents/merge-tester.md, tools/oracle-test.sh, tools/mq-test.sh
---

## Brief

User 2026-12-24 10:52: the round is slow; a full merge test takes 40–60 min while the 128-core box sits at load ~4. Goal: cut wall time of one full merge test (target ≤ 25 min) without dropping any check.

Facts: full-merge3.sh already runs check, unit-test binaries (all at once, RUST_TEST_THREADS=8), golden, NIST Java and NIST compile in parallel (two target dirs). Not in it and run serially afterwards by merge-tester: cli `--features oracle --tests` / `--features mq --tests` checks, tools/oracle-test.sh, tools/mq-test.sh. Oracle runs share one database per charset (flock /tmp/cobaltite-oracle.lock); oracle and mq feature tests must not share a target dir.

Steps: 1) from the last batch's /tmp/fm2/*.check/3.test/4.golden/5.java/6.compile secs lines and per-binary logs on the box, find the critical path (longest binaries, Mutex-serialised suites, release build, NIST phases); 2) write full-merge4.sh: start the oracle and mq feature builds+tests in their own target dirs in parallel with the rest; split the slowest test binaries/NIST runs if they are the tail (e.g. NIST per dialect in parallel); keep every check and the same output lines the merge-tester reads; 3) prove on the box with current main that 4 gives the same counts as 3 + oracle + mq, and record both wall times; 4) update .claude/agents/merge-tester.md to use full-merge4.sh. Disk: check df -h / before adding target dirs; delete target/tmp after.

Box: needs the user's approval for a start; the PM says in the dispatch whether it is up. NEVER box.sh up/down/destroy.

## Time

## Log

- 2026-12-24 10:53 pm: created from the user's request (priority high); dispatch after batch 237 reports.

## Result

## Notes for others
