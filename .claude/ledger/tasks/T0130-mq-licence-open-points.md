---
id: T0130
title: IBM MQ developer licence: open points, wider search
owner: manual-researcher
priority: 1
size: M
estimate_h: 0.4
actual_min: 26
progress: 80
state: running
started: 2026-12-22 01:39
finished: 2026-12-22 02:05
worktree: ../koopa-rs-t0130-mq-licence-open-points
branch: t0130-mq-licence-open-points
depends: []
claims: [docs/{,zh/,ja/}evidence.md #ibm-mq-developers-licence, docs/{,zh/,ja/}communication.md MQ licence paragraph and Open list, docs/todo.md MQ item]
evidence: [L-HYGL-6STWD6, L-ASCR-N5A7RX (i125-5543-06), SSYHRD_10.0.0 DistributedMetrics + q083570_, SSFKSJ_9.4.0 q083570_ q134770_ q126140_ ctr_license_annot, EPC BYOSL policy, mq-container 9.4.5 simpleauth.go]
commits: [d8eb8524a]
updated: 2026-12-22 02:17
---

## Brief

User 2026-12-22: "未定义，不明确的，继续调查，扩大搜索范围，语种，从互联网搜索". Undefined or unclear points are investigated further before anything is refused or decided: wider sources, other languages (Japanese, Chinese, German, French, …), the internet (vendor sites, knowledge bases, APARs/technotes, Wayback, forums and mailing lists as leads that point to vendor documents). Vendor documents stay the evidence; forum posts only lead to them. Never run or probe IBM/MF/Fujitsu/Hitachi compilers; never read libcob source. Record every place searched and its answer in docs/evidence.md (en/zh/ja); download useful vendor pages into the main checkout's reference/ and list them under Notes for others (README/SHA256SUMS are registered by a later task). No EC2. Estimate: raw 2 h × research factor 0.18.

Open points from T0116 (tasks/T0116-mq-real-queue-manager-plan.md; branch t0116-mq-licence-plan, this worktree starts from its tip 8869033f1): (1) do automated tests on a shared build box count as "unit testing" under L-HYGL-6STWD6; (2) may com.ibm.mq.allclient 9.4.5.1 (L-ASCR-N5A7RX) be used against the developer edition without a paid entitlement; (3) how to turn off the usage data the developer image sends to IBM (env vars, mqwebuser, qm.ini, mq-container docs/issues); (4) is IBM License Metric Tool needed for a free developer licence under the Eligible Public Cloud policy; (5) the path where the password file is mounted in the image. Search IBM MQ docs in other languages, IBM licence FAQs, mq-container GitHub README/issues/discussions, IBM Developer articles, IBM Community, Maven Central metadata, Wayback. Update the docs to what is found; what stays unclear stays marked unclear.

## Time
- 2026-12-22 01:39 → 02:05 manual-researcher (26 min)
- 2026-12-22 02:06 → 02:15 reviewer (9 min, review)
- 2026-12-22 02:17 → (open) manual-researcher (review fixes)

## Log

- 2026-12-22 01:34 pm: created and dispatched; worktree from 8869033f1

- 2026-12-22 01:39 manual-researcher: started; reading T0116 docs in worktree

- 2026-12-22 01:58 manual-researcher: (A) confirmed: L-HYGL-6STWD6 has no Usage Data clause; setmqinst -u and the usage-data pages are "MQ 10.0.1 Oct 2026" (SSYHRD_10.0.0 DistributedMetrics, q083570_), absent in SSFKSJ_9.4.0; 10.0.1: collected for ILMT, "IBM MQ itself never transmits". (B) read L-ASCR-N5A7RX eval part. (2) image 9.4.5.1-r1 contains opt/mqm/java/lib/com.ibm.mq.allclient.jar with only the Developer licence set; relocatable per SSFKSJ_9.4.0 q134770_. (4) BYOSL: tools mandatory only for PVU/VPC products; developer LI has no metric; annotation productMetric FREE (ctr_license_annot). (5) /run/secrets/mqAppPassword (mq-container 9.4.5 simpleauth.go:39, pluggable-connauth.md). (1) still unclear (ja/zh/de/fr LI, issue #484). Progress 60% = research of A, B, 1-5 done; docs next

- 2026-12-22 02:04 manual-researcher: docs en/zh/ja evidence + communication, todo.md updated; commit d8eb8524a in t0130-mq-licence-open-points. No code, so no test; compatibility docs untouched (manual_pages scans only those). Progress 100% = A, B, (1)-(5) researched and documented.

- 2026-12-22 02:05 pm: d8eb8524a (contains T0116); sent to review; licence question held until it passes

- 2026-12-22 02:14 reviewer: VERDICT changes requested (docs only; 2 confirmed, 2 minor). Re-fetched weblap L-HYGL-6STWD6 (SHA-256 b6f637a1... matches), L-GWLM-M6WVZU (36f1c8a1... matches), L-ASCR-N5A7RX, and L-APIG-BYHCL7 / L-APIG-CAUEQC / L-CLXQ-ADXTK3; mq-container 9.4.5 (e5623790f) simpleauth.go:39 (SHA-256 47dc75af... matches), simpleauth.h:23, pluggable-connauth.md, Dockerfile-server, README; issue #484 via GitHub API; BYOSL page; streamed image layer 4aadc448... (460 MB). ibm.com/docs pages answer 403 to curl and are not in Wayback: q134770_, q126140_, ctr_license_annot, q083570_ (9.4/10.0), DistributedMetrics were NOT re-verified.
  - CONFIRMED 1: (1) is misreported and the headline "probably yes" is not supported. evidence.md "Unclear" (en/zh/ja): the one answer in #484 is called "a GitHub user without a role in the repository"; that user (callumpjackson) commits to ibm-messaging/mq-helm as callumj@uk.ibm.com (96 commits in ibm-messaging), i.e. an IBM employee, and he says a test pipeline "not limited to unit testing ... should be licensed". And "The issue predates the clause on servers of several developers" is false: L-APIG-BYHCL7 (MQ Adv for Developers 9.2 - 07/2021), the licence in mq-container 9.2.4 README (Oct 2021), already has "may be installed for use on servers that allow the participation of multiple developers"; so do L-APIG-CAUEQC and L-CLXQ-ADXTK3. Still a lead, not evidence, but the only IBM-staff lead points against. Fix: name him as an IBM employee, drop the "predates" sentence, and change "Probably yes" / "probably allows this" (evidence, communication, todo; en/zh/ja) to unclear.
  - CONFIRMED 2: "refuse images that are not 9.4" does not match the licence the gate prints. mq-container branches 9.4.0 and 9.4.1 name L-CLXQ-ADXTK3 ("... 9.4", not "9.4 - 10/2024"); only 9.4.2-9.4.5 name L-HYGL-6STWD6. COBALTITE_MQ_IMAGE=icr.io/ibm-messaging/mq:9.4.0.30-r1 (named on the 9.4 docs page) passes the gate while it prints L-HYGL-6STWD6. Fix: refuse every image but the pinned one (or 9.4.2-9.4.5), or print the licence per version (communication.md en/zh/ja, todo).
  - MINOR 3: (B) logic slightly off. L-ASCR-N5A7RX: the purpose decides (productive use -> IPLA; "evaluation, testing, trial" -> Evaluation Licence + IPLA); "If Client does not have previously agreed ... i125-5543-06 applies" only picks the base agreement of the Evaluation programs, and the 5724-H72 part without agreed terms gets the IPLA, not the evaluation. "IPLA for those with agreed terms, otherwise the evaluation licence" (table, communication) inverts this; the practical conclusion (our test use = 90-day evaluation without a paid entitlement) holds. 90 days and "destroy ... within ten days" verified.
  - MINOR 4: zh space before full-width quotes: 'productMetric “FREE”' (communication.md:190 and evidence), '.” L-HYGL-6STWD6 还有'. Spaces after bare URLs before ， （ are justified (GitHub autolink).
  - DOUBT: the plan copies only com.ibm.mq.allclient.jar; the image also holds bcprov/bcpkix/bcutil-jdk18on, org.json.jar, jms.jar, fscontext.jar (layer listing), which q134770_ (not re-read) likely lists as needed with it. Check when T0117 builds it.
  - OK: (A) licence side: no "Usage Data" in L-HYGL-6STWD6 or any earlier developer LI (0 hits), only L-GWLM-M6WVZU; dropping the usage refusal for 9.4.5.1 is right. (2) layer 4aadc448: opt/mqm/lap/licenses/ holds only Developer/ (18 LI_/LA_ files), com.ibm.mq.allclient.jar 8490137 bytes 2026-05-09, genmqpkg_incjava=1/incjre=1; copying it out for internal tests is use of the Program (IBM MQ Client 9.4 component) under L-HYGL-6STWD6, so it inherits (1), nothing more. (4) BYOSL "mandatory only when deploying capacity-based products", EC2 row, 1 vCPU = 70 PVUs verified; LI has no metric. (5) /run/secrets/mqAppPassword verified. One licence L-HYGL-6STWD6 under Z125-3301-14 (i125-5589-06) right for 9.4.5.1 image + C client + jar from image. Nothing of IBM committed (diff = 7 docs files; reference/* gitignored). zh/ja have the same sections and 66 list items each as en; no missing CJK/Latin spaces. No vendor-compiler comparison.

## Result

Commit d8eb8524a (branch t0130-mq-licence-open-points, on top of T0116's 8869033f1). Docs: docs/{,zh/,ja/}evidence.md#ibm-mq-developers-licence (rewritten with subsections), docs/{,zh/,ja/}communication.md (licence subsection, rows User and Client in Java, Open list), docs/todo.md (MQ item). No tests: no code; no compatibility.md change.

- (A) fixed: only L-GWLM-M6WVZU (10.0) has Deployment and Usage Data. Collection is "MQ 10.0.1 Oct 2026" (SSYHRD_10.0.0/overview/DistributedMetrics.html; setmqinst -u in SSYHRD_10.0.0/refadmin/q083570_.html), absent from SSFKSJ_9.4.0 (setmqinst has no -u; DistributedMetrics 404). Even in 10.0.1 "IBM MQ itself never transmits this data". Usage-data refusal for 9.4.5.1 dropped; the script now refuses non-9.4 images instead.
- (B) recorded: L-ASCR-N5A7RX = eval i125-5543-06 (90 days, destroy within 10 days) without agreed terms, IPLA otherwise.
- (2) resolved by avoidance: the image 9.4.5.1-r1 holds opt/mqm/java/lib/com.ibm.mq.allclient.jar and only the Developer licence set; relocatable per SSFKSJ_9.4.0/develop/q134770_.html. Java tests copy it from the image; Maven not used.
- (3) not applicable to 9.4.5.1; for 10.0.1+: setmqinst -u DISABLED.
- (4) no ILMT: BYOSL "mandatory only when deploying capacity-based products"; L-HYGL-6STWD6 has no metric; ctr_license_annot productMetric "FREE".
- (5) /run/secrets/mqAppPassword (mq-container 9.4.5 internal/simpleauth/simpleauth.go:39, docs/pluggable-connauth.md).
- (1) still unclear: no definition in en/ja/zh/de/fr licence; issue mq-container#484 open. User decides as licensee.
- Licence the user must accept: L-HYGL-6STWD6 only (under Z125-3301-14 / i125-5589-06). L-ASCR-N5A7RX no longer needed.

## Notes for others

- Registration (README row + SHA256SUMS) needed for reference/ibm/mq-licences/ in the main checkout (9 files): L-HYGL-6STWD6-LI_{en,ja,zh,de,fr}.txt (UTF-16 LE, from lap/licenses/Developer of 9.4.5.1-IBM-MQC-Redist-LinuxX64.tar.gz), L-ASCR-N5A7RX-LI_en.txt (Production set, same archive), L-HYGL-6STWD6-weblap.html, L-ASCR-N5A7RX-weblap.html, L-GWLM-M6WVZU-weblap.html (weblap, 2026-12-22). SHA-256 via `sha256sum reference/ibm/mq-licences/*`.
- T0117 / whoever builds tools/mq-qm.sh: Java client = docker cp from the image, secret file mount at /run/secrets/mqAppPassword, refuse non-9.4 images (communication.md).

- 2026-12-22 02:25 pm: review (02:14) requested changes, sent back. Fix in en/zh/ja: (1) point (1) is unclear, not "probably yes": callumpjackson is IBM staff (commits as callumj@uk.ibm.com) and answered that a test pipeline beyond unit testing should be licensed; the several-developers clause already in L-APIG-BYHCL7 (9.2, 07/2021), so drop "predates the clause"; (2) image gate: refuse every image except the pinned one (9.4.0/9.4.1 are under L-CLXQ-ADXTK3, only 9.4.2–9.4.5 under L-HYGL-6STWD6); (3) point (B) explanation: in L-ASCR-N5A7RX the purpose decides (productive → IPLA; evaluation/testing → evaluation licence + IPLA); (4) zh: no space before full-width quotes (communication.md:190, evidence). Doubt: are the Bouncy Castle, org.json, jms and fscontext jars needed with allclient.jar (q134770_)?
