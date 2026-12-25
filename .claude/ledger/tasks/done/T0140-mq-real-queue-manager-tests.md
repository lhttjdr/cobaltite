---
id: T0140
title: IBM MQ: tests against a real queue manager on EC2 (pinned 9.4.5.1-r1 container)
owner: runtime-engineer
priority: 2
size: L
estimate_h: 1.5
actual_min: 23
progress: 100
state: merged
worktree: ../koopa-rs-t0140-mq-real-qm
branch: t0140-mq-real-qm
depends: [T0130, T0138]
claims: [MQ runtime mode "ibm-mq" and its tests, tools/ MQ helper script, docs/{,zh/,ja/}communication.md MQ setup paragraph, compatibility.md MQ rows]
evidence: [docs/communication.md MQ licence and plan (T0130 961a36ff8), L-HYGL-6STWD6, evidence.md#ibm-mq-calls]
commits: [07ac14c65, d4e484ff9 (plus merges of 961a36ff8 and b5ddb39c5 in the branch)]
updated: 2026-12-22
finished: 2026-12-22 03:16
started: 2026-12-22 02:46
---
## Brief

User decision 2026-12-22: accept L-HYGL-6STWD6 (IBM MQ Advanced for Developers 9.4) and run real-MQ tests on EC2. Follow the plan in docs/communication.md as corrected by T0130 (branch t0130-mq-licence-open-points, 961a36ff8): only the pinned 9.4.5.1-r1 image digest, password from /run/secrets/mqAppPassword, client jars (allclient, bc*-jdk18on, org.json, jms) taken from the image at test time, nothing of IBM committed or bundled. Tests skip when the queue manager is absent (like COBALTITE_ORACLE). First check what exists of mode "ibm-mq" in the code; split if L is too big and report the split.

EC2: the box has no docker; installing it on the running box per test run is fine, a change of the box setup scripts in C:/Users/lhttjdr/.cobaltite/ec2 needs the PM. Done: tests naming pages, docs en/zh/ja, compatibility rows, 0 new warnings, committed, not red.

## Time
- 2026-12-22 02:46 → 03:06 runtime-engineer (20 min)
- 2026-12-22 03:13 → 03:16 runtime-engineer (3 min)

## Log
- 2026-12-22 02:46 runtime-engineer: started; creating worktree, reading plan (961a36ff8) and existing ibm-mq mode
- 2026-12-22 03:00 runtime-engineer: worktree made; merged 961a36ff8 and b5ddb39c5 (conflicts, not expected: docs/{,zh/,ja/}evidence.md, graph-export.md, todo.md, all resolved as unions; T0138's branch sits on an older main)
- 2026-12-22 03:00 runtime-engineer: found: nothing of mode "ibm-mq" exists, and no runtime MQ at all (no mock mode either): MQ is only copybooks (cobaltite-copybooks) and graph export (cobaltite-graph/src/mq.rs). Size is XL, not L. Split: A = setup scripts (tools/mq-qm.sh, mq/cobaltite.mqsc, mq-test.sh: licence gate, pinned digest, secret, C client by SHA-256, jars from the image) verified on EC2 + tests of the refusals (this session, ~1.5 h); B = C client binding behind feature mq (MQCONNX with MQCSP, MQOPEN/PUT/GET/CLOSE/DISC; needs the MQCNO/MQCSP/MQMD/MQGMO/MQPMO pages, not read) ~1 d; C = interpreter mode "ibm-mq" for CALL 'MQ*' (byte order of BINARY vs MQENC, open in todo) ~1-2 d; D = native same as run or refused ~0.5 d; E = Java (refuse first) ~0.5 d; F = mock mode and both-ways comparison ~1-2 d. Remaining after A: ~5-7 d
- 2026-12-22 03:02 runtime-engineer: part A written (tools/mq-qm.sh, tools/mq/cobaltite.mqsc, tools/mq-test.sh, apps/cobaltite-cli/tests/mq_queue_manager.rs). EC2: pinned image pulled (digest matched), QM COBALTITE running in 76 s, AUTHREC CBL.** set, amqsputc/amqsgetc put+get through DEV.APP.SVRCONN as app with the secret password, 6 jars copied from the image; first run failed only for missing unzip (now installed by the script); rerun: mq_queue_manager 4/4 passed (incl. the ignored client-version test); cargo check --workspace --tests: 0 warnings. Container removed. progress 60 (of part A: scripts+tests done, docs left)
- 2026-12-22 03:06 runtime-engineer: docs en/zh/ja communication.md (setup built, what is built, what is not, licence accepted 2026-12-22), todo.md licence item removed; manual_pages 2/2, mq_queue_manager 3 passed 1 ignored without QM; committed 07ac14c65; progress 100 counted by part A of the split (scripts, tests, docs); the rest needs new tasks
- 2026-12-22 03:12 reviewer: part A review (07ac14c65 + merges f32dfca25, 566adb6db): plan (1) held, nothing of IBM and no secret committed (2), merges keep both sides (3), skip clean (4); fix before batching: tools/*.sh and mq/*.mqsc have no eol=lf attribute, so a CRLF checkout (main checkout, box.sh sync) breaks bash on mq-qm.sh and the `\n` asserts of mq_setup_keeps_to_the_plan, failing 3 tests; minor: mq-test.sh appends `-- --include-ignored` after "$@", so `mq-test.sh -- --nocapture` runs 0 tests green; a running cobaltite-mq is reused without checking its image against the pin; sourcing into an interactive shell keeps set -euo and exits it on refusal; diagnostics go to stdout. Verdict: changes requested (the eol fix), rest optional.
- 2026-12-22 03:16 runtime-engineer: review fixes in d4e484ff9: .gitattributes *.sh and tools/mq/*.mqsc eol=lf (renormalize changed no other file), mq-test.sh passes --include-ignored before the options after -- (dry run COBALTITE_MQ_DRY_RUN=1, tested), mq-qm.sh reuses a kept container only with .Config.Image = pinned (checked on EC2: a busybox cobaltite-mq was replaced), refuses interactive sourcing, diagnostics to stderr, export lines quoted with %q. EC2: mq_queue_manager without QM 7 passed 1 ignored, with QM via mq-test.sh -- --nocapture 8\/8; manual_pages 2\/2; check --workspace --tests 0 warnings

## Result

Part A of the split (see log 03:00) done in t0140-mq-real-qm, commit 07ac14c65 on top of the merges of 961a36ff8 (T0130) and b5ddb39c5 (T0138); both merges had doc conflicts (evidence, graph-export, todo; en/zh/ja), resolved as unions.
- tools/mq-qm.sh, tools/mq/cobaltite.mqsc, tools/mq-test.sh: pinned digest only, licence gate COBALTITE_MQ_LICENSE=accept, password file mounted at /run/secrets/mqAppPassword, listener 127.0.0.1, C client 9.4.5.1 by SHA-256 into ~/mq/redist, 6 jars docker cp from the image into ~/mq/java, put+get check through DEV.APP.SVRCONN as app. Nothing of IBM committed.
- apps/cobaltite-cli/tests/mq_queue_manager.rs: 3 tests run everywhere (refusals without licence / other image, plan held), 1 ignored without COBALTITE_MQ (clients are 9.4.5.1). EC2 with the QM: 4/4; without: 3 passed 1 ignored. manual_pages 2/2. cargo check --workspace --tests: 0 warnings.
- Docs: docs/{,zh/,ja/}communication.md, docs/todo.md. compatibility.md unchanged: no support changed (MQ still not executed).
- Not in claims, not done: AGENTS.md line on tests that need services could name COBALTITE_MQ / tools/mq-test.sh.
- Open (new tasks proposed): B Rust client behind feature mq (needs MQCNO/MQCSP/MQMD/MQPMO/MQGMO pages read; ~1 d), C interpreter mode "ibm-mq" for CALL MQ* (byte order vs MQENC_NATIVE open; 1-2 d), D native same or refused (0.5 d), E Java refuse first (0.5 d), F mock mode + both-ways tests (1-2 d).

## Notes for others

- 2026-12-22 05:00 pm: part A (setup, 07ac14c65) done; the task is XL. Parts B-F are T0149 (MQ structure pages, research), T0150 (Rust client + interpreter mode ibm-mq), T0151 (native, Java refusal, mock and two-way tests). AGENTS.md services list: add COBALTITE_MQ / tools/mq-test.sh (docs-writer, with T0127).

- 2026-12-22 05:40 pm: fixes d4e484ff9 checked by PM against the 03:12 review (eol=lf, --include-ignored order, image check on reuse, minors, CR test). Ready for the next batch.
- 2026-12-22 PM: merged in batch 192 (origin/main bd91316e7), moved to done.
