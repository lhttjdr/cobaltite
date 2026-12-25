---
id: T0382
title: "Merge test faster: measure where full-merge3.sh spends its time and cut the serial tail"
owner: general-purpose
priority: high
size: S
estimate_h: 1.5
actual_min: 66
progress: 100
state: merged
worktree: (none; scripts outside the repo + .claude/agents/merge-tester.md in the main checkout)
branch: main
commits: 6aa45317c
depends: batch 237 finished (needs its timings and a free box)
claims: C:/Users/lhttjdr/.cobaltite/ec2/full-merge3.sh (new full-merge4.sh), .claude/agents/merge-tester.md, tools/oracle-test.sh, tools/mq-test.sh
---

## Brief

User 2026-12-24 10:52: the round is slow; a full merge test takes 40–60 min while the 128-core box sits at load ~4. Goal: cut wall time of one full merge test (target ≤ 25 min) without dropping any check.

Facts: full-merge3.sh already runs check, unit-test binaries (all at once, RUST_TEST_THREADS=8), golden, NIST Java and NIST compile in parallel (two target dirs). Not in it and run serially afterwards by merge-tester: cli `--features oracle --tests` / `--features mq --tests` checks, tools/oracle-test.sh, tools/mq-test.sh. Oracle runs share one database per charset (flock /tmp/cobaltite-oracle.lock); oracle and mq feature tests must not share a target dir.

Steps: 1) from the last batch's /tmp/fm2/*.check/3.test/4.golden/5.java/6.compile secs lines and per-binary logs on the box, find the critical path (longest binaries, Mutex-serialised suites, release build, NIST phases); 2) write full-merge4.sh: start the oracle and mq feature builds+tests in their own target dirs in parallel with the rest; split the slowest test binaries/NIST runs if they are the tail (e.g. NIST per dialect in parallel); keep every check and the same output lines the merge-tester reads; 3) prove on the box with current main that 4 gives the same counts as 3 + oracle + mq, and record both wall times; 4) update .claude/agents/merge-tester.md to use full-merge4.sh. Disk: check df -h / before adding target dirs; delete target/tmp after.

Box: needs the user's approval for a start; the PM says in the dispatch whether it is up. NEVER box.sh up/down/destroy.

## Time
- 2026-12-24 12:35 → 13:29 general-purpose (54 min)
- 2026-12-24 10:58 → 11:10 general-purpose (12 min)

## Log
- 2026-12-24 11:05 general-purpose: baseline = full-merge3.sh + serial oracle/mq checks + flock oracle-test.sh (JA16SJIS=start, KEEP) + mq-test.sh, cold target in worktree t0382-merge-speed (main fb30b8096); wrote ~/.cobaltite/ec2/full-merge4.sh (4 lanes: debug, release, oracle, mq; own target dirs; warm dir w/merge-warm with lock). progress 30% (script written, baseline running)
- 2026-12-24 11:10 general-purpose: baseline cold (new target dirs) on fb30b8096: full-merge3 169 s (check 36, 218 bins built 79, unit tests 147 = 249 result lines 3208/0, release build 47, golden 49 = 3/3, NIST Java 73 = GC 385 IBM 382 ISO 384 same, compile 122 = 392/403/403); cli --features oracle check 12 s, mq check 6 s, 0 warnings. So a cold build is NOT the bottleneck (<3 min); the tail is oracle-test.sh (builds cobaltite-native into target/native-oracle at test time, ~1+ min in) and mq-test.sh, serial after fm3. Box stopped at ~11:06 during oracle-test.sh (my ec2.md registration had failed: python missing locally, so "In use" looked empty). oracle/mq durations and the full-merge4 proof not measured. Blocked on a box start (PM/user).
- 2026-12-24 13:29 general-purpose: box m6a.32xlarge (i-07551972fe8713faa). Old flow cold (fm3 + serial oracle/mq checks, flock oracle-test.sh JA16SJIS, mq-test.sh): fm3 237 s, oracle check 19, mq check 7, oracle 581 (oracle_sjis 6 tests 406 s: two_codes_of_one_character_in_ja16sjis alone, a serial loop over programs: run+native compile+Java), mq 114; old_total 951 s. full-merge4 cold: 748 s, fm4_green=yes, same counts (3208/0 in 249, golden 3/3, NIST Java 385/382/384, compiled 403/392/403, oracle 47+13+10+6, mq 13+8, 0 warnings in all 3 checks); critical path = Oracle lane (build 107 s, then oracle_sjis 447 s run parallel to description+oracle). Warm run with cobaltite-core touched (rebuilds almost all workspace crates): 1050 s, but ~440 s of it waiting for the Oracle flock held by T0358; without the wait ~610 s. Warm dirs w/merge-warm: 8.7 GB. Added oracle_lock_wait_secs/oracle_run_secs to the output. merge-tester.md updated, commit 6aa45317c pushed. w/t0382-merge-speed and local worktree removed. progress 100%

- 2026-12-24 10:53 pm: created from the user's request (priority high); dispatch after batch 237 reports.

## Result
- full-merge4.sh (C:/Users/lhttjdr/.cobaltite/ec2/full-merge4.sh) proven on main fb30b8096 with the same counts as the old flow; wall time old 951 s → new 748 s cold, ~610 s warm without lock wait (m6a.32xlarge). merge-tester.md calls it (6aa45317c). The 40-60 min rounds are not the build: one Oracle test (oracle_sjis two_codes_of_one_character_in_ja16sjis, ~410-450 s, serial over programs) plus waits for the Oracle flock held by task sessions. Follow-ups: (1) parallelize that test loop (repo change, procobol/java owner); (2) PM: no task Oracle runs while a merge test runs (the lock wait cost 440 s here).

## Notes for others
- 2026-12-24 10:57 pm: dispatched after batch 237 (main fb30b8096); box up.
- 2026-12-24 11:08 pm: box stopped by Spot reclaim (not by idle check; AWS reason Server.SpotInstanceShutdown). Blocked: needs box.
- 2026-12-24 12:35 pm: new box i-07551972fe8713faa up; resumed.
- 2026-12-24 13:29 pm: verified 6aa45317c on origin/main (merge-tester.md uses full-merge4.sh). PM fixed the leftover box.sh down lines in merge-tester.md. Follow-ups: T0383 (parallel oracle_sjis loop). Moved to done.
