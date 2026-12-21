---
id: T0149
title: "IBM MQ 9.4.x: MQCNO, MQCSP, MQMD, MQPMO, MQGMO, MQSD pages, the 7 unread calls, and MQENC_NATIVE"
owner: manual-researcher
priority: 2
size: M
estimate_h: 0.3
started: 2026-12-22 03:08
actual_min: 0
progress: 60
state: running
worktree: ../koopa-rs-t0149-mq-structures
branch: t0149-mq-structures
depends: [T0137]
claims: [docs/{,zh/,ja/}evidence.md #ibm-mq-structures (new) and #ibm-mq-calls (7 unread calls rows)]
evidence: [T0137 method: WebFetch of ibm.com/docs child links of q101640_ (Function calls) and q093560_ (Data types); user approved fetching IBM MQ pages 2026-12-22]
commits: []
updated: 2026-12-22
---
## Brief

For the MQ client and interpreter mode (T0150): read the 9.4.x pages of MQCNO, MQCSP, MQMD, MQPMO, MQGMO, MQSD (COBOL declarations: fields, PIC, order, versions, initial values), the calls MQCTL, MQDLTMH, MQDLTMP, MQINQMP, MQSETMP, MQSTAT, MQSUBRQ, and what MQENC_NATIVE means for COBOL binary items on each platform (Encoding field, MQENC_* values). WebFetch as T0137 did (user approved fetching IBM MQ pages on 2026-12-22); save extracts to reference/ibm-mq/ (not committed) and list path/URL/SHA-256 in Notes for T0104. Tables in evidence.md en/zh/ja. Branch from 8c20dbdfa.

## Time
- 2026-12-22 03:08 → (open) manual-researcher

## Log
- 2026-12-22 03:08 manual-researcher: started; worktree ../koopa-rs-t0149-mq-structures from 8c20dbdfa
- 2026-12-22 03:19 manual-researcher: WebFetch (path form /docs/en/SSFKSJ_9.4.0/refdev/<id>.html works) read q093560_, MQMD q097390_/q097395_, MQCNO q095410_, MQCSP q095610_/q095615_, MQPMO q098650_, MQGMO q096710_/q096715_, MQSD q100010_ (+9.3), MQENC q091390_, q103950_..q104010_, COBOL prep q023730_/q023750_/q028680_/q028500_, 7 calls q101790_..q101940_. IBM page defects: MQCNO COBOL v6-v8 lines without PIC; MQSD COBOL declaration starts mid-structure (9.4 and 9.3); MQCSP Reserved2 COBOL X(4) vs C MQBYTE8; MQCSP Version initial 1 (q095610_) vs 3 (q095615_). progress 60 (reading done; extracts, docs, commit left)

## Result

## Notes for others
