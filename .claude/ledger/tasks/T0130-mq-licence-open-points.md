---
id: T0130
title: IBM MQ developer licence: open points, wider search
owner: manual-researcher
priority: 1
size: M
estimate_h: 0.4
actual_min: 0
progress: 0
state: running
started: 2026-12-22 01:39
worktree: ../koopa-rs-t0130-mq-licence-open-points
branch: t0130-mq-licence-open-points
depends: []
claims: [docs/{,zh/,ja/}evidence.md #ibm-mq-developers-licence, docs/{,zh/,ja/}communication.md MQ licence paragraph and Open list, docs/todo.md MQ item]
evidence: []
commits: []
updated: 2026-12-22 01:39
---

## Brief

User 2026-12-22: "未定义，不明确的，继续调查，扩大搜索范围，语种，从互联网搜索". Undefined or unclear points are investigated further before anything is refused or decided: wider sources, other languages (Japanese, Chinese, German, French, …), the internet (vendor sites, knowledge bases, APARs/technotes, Wayback, forums and mailing lists as leads that point to vendor documents). Vendor documents stay the evidence; forum posts only lead to them. Never run or probe IBM/MF/Fujitsu/Hitachi compilers; never read libcob source. Record every place searched and its answer in docs/evidence.md (en/zh/ja); download useful vendor pages into the main checkout's reference/ and list them under Notes for others (README/SHA256SUMS are registered by a later task). No EC2. Estimate: raw 2 h × research factor 0.18.

Open points from T0116 (tasks/T0116-mq-real-queue-manager-plan.md; branch t0116-mq-licence-plan, this worktree starts from its tip 8869033f1): (1) do automated tests on a shared build box count as "unit testing" under L-HYGL-6STWD6; (2) may com.ibm.mq.allclient 9.4.5.1 (L-ASCR-N5A7RX) be used against the developer edition without a paid entitlement; (3) how to turn off the usage data the developer image sends to IBM (env vars, mqwebuser, qm.ini, mq-container docs/issues); (4) is IBM License Metric Tool needed for a free developer licence under the Eligible Public Cloud policy; (5) the path where the password file is mounted in the image. Search IBM MQ docs in other languages, IBM licence FAQs, mq-container GitHub README/issues/discussions, IBM Developer articles, IBM Community, Maven Central metadata, Wayback. Update the docs to what is found; what stays unclear stays marked unclear.

## Time
- 2026-12-22 01:39 → (open) manual-researcher

## Log

- 2026-12-22 01:34 pm: created and dispatched; worktree from 8869033f1

- 2026-12-22 01:39 manual-researcher: started; reading T0116 docs in worktree

## Result

## Notes for others
