---
id: T0116
title: "MQ: licence of IBM MQ Advanced for Developers in a container on EC2, and the setup plan (mode \"ibm-mq\")"
owner: manual-researcher
state: dropped
priority: medium
size: S
estimate_h: 1
actual_min: 23
progress: 100
started: 2026-12-22 01:04
finished: 2026-12-22 01:30
worktree: ../koopa-rs-t0116-mq-licence-plan
branch: t0116-mq-licence-plan
depends: [T0130]
claims: [docs/{,zh/,ja/}evidence.md (new section only), a new plan doc or section in docs/{,zh/,ja/}communication.md, docs/todo.md (IBM MQ items, per PM 01:13)]
  - docs/{,zh/,ja/}evidence.md: a section of your own
evidence: [L-GWLM-M6WVZU (MQ Adv for Developers 10.0), L-HYGL-6STWD6 (9.4), Z125-3301-14, SSFKSJ_9.4.0/container/developers-container-image.html]
commits: [60499ffee, cd58f95de, 8869033f1]
updated: 2026-12-22 01:40
---

## Brief

User-approved (relayed): the MQ interpreter is checked against a real IBM MQ queue manager (mode "ibm-mq"), e.g. IBM MQ Advanced for Developers in a container on EC2, as with Oracle Free. Verify its licence terms first (may it run on our EC2 build box for tests?), and write the setup plan (image, ports, how tests reach it, like tools/oracle-test.sh). A modern broker (RabbitMQ, Kafka, Artemis) is only a possible transport later, never the source of MQ semantics. No EC2. Done = tests naming page IDs where code changes; docs en/zh/ja; commit with trailer `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`; never red. Report in the format of .claude/rules/handoffs.md.

## Time

- 2026-12-22 01:04 → 01:14 manual-researcher (10 min)
- 2026-12-22 01:13 → 01:19 manual-researcher (6 min, PM follow-up)
- 2026-12-22 01:23 → 01:30 manual-researcher (7 min, review fixes)
- 2026-12-22 01:19 → 01:24 reviewer (5 min, review)

## Log

- 2026-12-22 00:48 pm: created

- 2026-12-22 01:03 pm: dispatched; worktree from main 86b95394a. 

- 2026-12-22 01:06 manual-researcher: licence L-GWLM-M6WVZU (10.0) read: Developer Limitation + added term "may be installed for use on servers that allow the participation of multiple developers"; same in L-HYGL-6STWD6 (9.4, image licence). Z125-3301-14: no hosting for third parties, no reverse engineering. Usage data on by default.
- 2026-12-22 01:09 manual-researcher: image icr.io/ibm-messaging/mq:9.4.5.1-r1 digest sha256:28cd7e9d... (no 10.0 image); dev config, ports, secrets from mq-container 9.4.5 docs; C redist client and com.ibm.mq.allclient 10.0.1.0 located (licences not read).
- 2026-12-22 01:12 manual-researcher: docs en/zh/ja evidence.md#ibm-mq-developers-licence and communication.md#ibm-mq-against-a-real-queue-manager; commit 60499ffee. No code, so no cargo run; no test reads these docs (manual_pages scans only compatibility*.md). progress 100 (both deliverables written).

- 2026-12-22 01:13 pm: 60499ffee verified. Sent back: client licences (C redist, allclient L-MKDD-7KHY2Q) and todo.md update. User must accept the MQ developer licence before the first run (asked)
- 2026-12-22 01:16 manual-researcher: PM follow-up. Redist 10.0.1.0 tarball (sha256 f8f467d5...) read: lap/licenses/Developer/LI_en = L-GWLM-M6WVZU, Production = L-MKDD-7KHY2Q + others. L-MKDD-7KHY2Q (IBM MQ 10.0) read via weblap: client is a component not counted for entitlements; Redistributables only in a value-added app; "IBM MQ Redistributable Components" (10.0.x) requires the connected QM entitled under a paid edition (Developers not listed). allclient jar has no licence file. Conclusion: download and use on EC2 yes, commit/bundle nothing.
- 2026-12-22 01:18 manual-researcher: docs en/zh/ja evidence.md + communication.md updated, todo.md MQ item replaced by what is open; commit cd58f95de. Downloads deleted from scratchpad.

- 2026-12-22 01:18 pm: cd58f95de verified; sent to review

- 2026-12-22 01:23 reviewer: VERDICT changes requested (docs only; 2 confirmed, 3 minor). Re-fetched via weblap L-GWLM-M6WVZU (page SHA-256 matches 36f1c8a1...), L-HYGL-6STWD6, L-MKDD-7KHY2Q, Z125-3301-14; streamed the redist 10.0.1.0 tarball (SHA-256 f8f467d5... matches; lap/licenses/Developer/LI_en = L-GWLM-M6WVZU; it holds inc/CMQ* copybooks and only com.ibm.mq.tools.ras.jar, no allclient). Quotes accurate. "IBM MQ Redistributable Components" page is JS-only, not re-verified.
  - CONFIRMED 1: wrong licence to accept. The pinned image 9.4.5.1-r1 is under L-HYGL-6STWD6 (mq-container README, branch 9.4.5; master names L-GWLM-M6WVZU), but communication.md "Open before it is built" (en/zh/ja) and todo.md ask the user to accept only L-GWLM-M6WVZU. Needed: image -> L-HYGL-6STWD6, 10.0.1.0 C client -> L-GWLM-M6WVZU (or pin the 9.4.5.1 client for one licence), Maven jar -> L-MKDD-7KHY2Q; the gate should print the right number(s). The PM's pending question to the user must name these.
  - CONFIRMED 2: unclear points not carried into the plan. communication.md states "allows this, within limits" and "so the Java client is used as the client of the developer edition" as settled; the two unclear points of evidence.md (do automated tests count as "unit testing"? may the jar under L-MKDD-7KHY2Q, an IPLA i125-3301-15 licence of paid editions, be used without a paid entitlement?) are in neither the licence paragraph, nor "Open", nor todo.md. Mark them unclear there (en/zh/ja) and in todo.
  - MINOR 3: Z125-3301-14 1.a applies IBM software policies incl. "IBM approved cloud environment" (ibm.com/softwarepolicies); not recorded. The Eligible Public Cloud BYOSL policy page lists "Amazon EC2 Instances & Dedicated Instances", which supports running on EC2; add to evidence.md.
  - MINOR 4: the gate covers only the image LICENSE=accept; say the script also refuses to start while Usage Data is not disabled (now only "turned off before the first run", method unknown).
  - MINOR 5: zh adds 15 half-width spaces before full-width quotes (e.g. "安装在 “servers", "而它 “does"); docs.md says none next to full-width punctuation; existing zh evidence.md mostly has none (31 vs 10).
  - OK: image pinned by digest; listener only on 127.0.0.1, 9443/9157 unpublished; nothing committed or bundled; no vendor COBOL compiler; zh/ja agree with en; todo keeps only open MQ items (licence research removed, conclusion in communication.md/evidence.md); no compatibility.md change needed.

- 2026-12-22 01:23 pm: review findings 1-5 sent back; licence question to the user held until it names all licences
- 2026-12-22 01:29 manual-researcher: review fixes, commit 8869033f1. (1) C client pinned to 9.4.5.1 (sha256 d01fa657...; Developer LI = L-HYGL-6STWD6, Production = L-ASCR-N5A7RX), so image+C client share L-HYGL-6STWD6; allclient 9.4.5.1 POM = L-ASCR-N5A7RX (IPLA i125-3301-15, client "not used to determine entitlements"). Licence table in evidence+communication; gate prints both. (2) both unclear points in communication licence paragraph, Open list, todo.md; Java tests against QM wait for (b). (3) Z125-3301-14 1.a software policies + BYOSL policy page lists "EC2 Instances & Dedicated Instances"; also unclear whether ILMT is needed for a free licence. (4) gate refuses while usage data on. (5) zh quotes without spaces.

- 2026-12-22 01:31 pm: fixes 8869033f1; sent to re-review

- 2026-12-22 01:40 pm: re-review (reviewer, 01:31-01:35, 4 min; its own write was blocked, PM records the outcome): changes requested — (A) the usage-data clause is only in L-GWLM-M6WVZU (10.0), not L-HYGL-6STWD6; the gate's refusal for 9.4.5.1 rests on it; (B) L-ASCR-N5A7RX also carries evaluation licence i125-5543-06 (90 days). Both fixes moved into T0130, which branches from 8869033f1; T0116 merges through T0130's tip

## Result

Review fixes (8869033f1): licences to accept: L-HYGL-6STWD6 (image 9.4.5.1-r1 + C client 9.4.5.1) and L-ASCR-N5A7RX (com.ibm.mq.allclient 9.4.5.1, Java tests only). Unclear, carried into plan and todo: automated tests as "unit testing"; jar without paid entitlement; ILMT for a free licence (evidence only + noted). Gate refuses without acceptance and while usage data is on.

Follow-up (cd58f95de): the clients may be downloaded onto EC2 and used by the tests; nothing of them (libs, headers, copybooks, jar) is committed or bundled with translated Java. The C redist carries L-GWLM-M6WVZU; allclient names L-MKDD-7KHY2Q, whose redistribution needs a QM of a paid edition; used here as the client of the developer edition (L-GWLM-M6WVZU lists "IBM MQ Client 10.0"). Unclear point recorded: whether L-MKDD-7KHY2Q requires a paid entitlement for using the jar alone. todo.md updated.

Allowed within limits: L-GWLM-M6WVZU / L-HYGL-6STWD6 allow installation on servers shared by several developers for internal development and unit testing; forbidden: distribution, hosting for third parties (Z125-3301-14), reverse engineering; usage data on by default. Plan in docs/communication.md#ibm-mq-against-a-real-queue-manager (image pinned by digest, 127.0.0.1:1414, COBALTITE_MQ_LICENSE=accept gate, tools/mq-qm.sh + tools/mq-test.sh). Open: how to disable usage data; licence files of the C redist client and com.ibm.mq.allclient (L-MKDD-7KHY2Q); secret mount path; first MQI calls with IBM MQ page IDs. Needs: the user, as licensee, accepts the IBM MQ developer licence before the first run.

## Notes for others

- PM: docs/todo.md MQ items updated in cd58f95de (per your follow-up).

- 2026-12-22 03:20 pm: dropped: the plan is superseded by T0130 (961a36ff8, corrected licence and gate). User decision 2026-12-22: accept L-HYGL-6STWD6 and run real-MQ tests on EC2; implementation is T0140.
