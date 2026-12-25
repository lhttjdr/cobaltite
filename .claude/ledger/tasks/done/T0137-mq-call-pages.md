---
id: T0137
title: IBM MQ manual pages of the MQI calls and MQOD — fetch, store, record parameters and directions
owner: manual-researcher
priority: 1
size: S
estimate_h: 0.4
actual_min: 11
progress: 100
state: merged
worktree: ../koopa-rs-t0137-mq-pages
branch: t0137-mq-pages
depends: []
claims: [reference/ibm-mq/ (files, main checkout), docs/{,zh/,ja/}evidence.md #ibm-mq-calls]
evidence: [9.1 q101740_, 9.3 q101710_, 9.3 q097780_, q023750_ (T0114)]
commits: [8c20dbdfa]
updated: 2026-12-22 02:15
---

## Brief

User approval 2026-12-22 ("批准抓取 IBM MQ 页面"): agents may fetch the IBM MQ manual pages with WebFetch or the Wayback Machine. T0114 (tasks/T0114-mq-export.md, Result/Notes) recognises 14 MQI calls but has parameter directions only for MQCLOSE and MQBUFMH; ibm.com/docs returns 403 to curl. Fetch the call pages of the remaining 12 calls (MQCONN, MQCONNX, MQDISC, MQOPEN, MQPUT, MQPUT1, MQGET, MQINQ, MQSET, MQBEGIN, MQCMIT, MQBACK, and any others of T0114's list) and the MQOD structure page (fields, offsets, lengths; ObjectName), for one IBM MQ version (9.3 or 9.4; say which). Save each page into the main checkout's reference/ibm-mq/ and list path, URL, date and SHA-256 under Notes for others (registration in README/SHA256SUMS comes with T0104). Record in evidence.md#ibm-mq-calls (en/zh/ja), per call, its parameters in order with input/output/input-output and page ID. No code. No EC2. Then T0138 fills the table in crates/cobaltite-graph/src/mq.rs. Estimate raw 2 h × 0.18.

## Time
- 2026-12-22 02:04 → 02:15 manual-researcher (11 min)

## Log

- 2026-12-22 02:04 pm: created and dispatched (user approval); worktree from T0114 tip 34b634977
- 2026-12-22 02:10 manual-researcher: curl to ibm.com/docs 403, Wayback CDX 9.4 offline/none; WebFetch works. Read IBM MQ 9.4.x: Function calls q101640_ (child IDs), 18 call pages (MQBACK..MQSUB, MQCLOSE/MQBUFMH rechecked), MQOD q098100_ + q098105_, data types q093560_. progress 60 (fetch done; save, evidence en/zh/ja, commit left)
- 2026-12-22 02:13 manual-researcher: saved 20 extracts (.md, WebFetch gives no raw HTML) in main reference/ibm-mq/; evidence.md#ibm-mq-calls en/zh/ja: table of 18 calls + MQOD; commit 8c20dbdfa. progress 100 (all brief steps)

- 2026-12-22 02:19 reviewer: verdict PASS. All 18 rows (order, in/out/in-out, page ID) match the saved 9.4.x extracts; MQOD ObjectName offset 12 and PIC X(48) check (X(4) + 2 x S9(9) BINARY = 12), version-1 end at 168 checks; zh/ja tables identical to en, prose matches, no CJK spacing faults; commit is docs only, three short quotes from q098105_. Minor: "version 2 and 3 fields follow (pointers, ...)" (en/zh/ja) omits RecsPresent..ResponseRecOffset and leaves the MQCHARV groups unversioned (extract states no versions; wording only). Stale, for T0138: docs/todo.md:860 and docs/{,zh/,ja/}graph-export.md (en :392) still say the pages are not read. For T0104: extracts quote IBM COBOL declaration blocks verbatim (MQCONN, MQOPEN, MQSET, MQBEGIN).
- 2026-12-22 02:17 → 02:20 reviewer (3 min, review)

## Result
Commit 8c20dbdfa (branch t0137-mq-pages): docs/{,zh/,ja/}evidence.md#ibm-mq-calls, table of 18 calls (14 of mq.rs + MQBACK, MQCMIT, MQINQ, MQSET), parameters in order with in/out/in-out and page ID, IBM MQ 9.4.x; MQOD layout (q098100_ COBOL declaration, q098105_ field details).
- Conclusions for T0138 (mq.rs table): MQCONN q101760_ QMgrName in, Hconn out; MQCONNX q101770_ adds ConnectOpts in/out; MQDISC q101800_ Hconn in/out; MQOPEN q101870_ Hconn in, ObjDesc in/out, Options in, Hobj out; MQPUT q101880_ / MQPUT1 q101890_ MsgDesc and PutMsgOpts in/out, Buffer in; MQGET q101830_ MsgDesc, GetMsgOpts in/out, Buffer out, DataLength out; MQSUB q101930_ Hobj in/out; MQCB q101720_ all in but CompCode/Reason; full table in evidence.md. CompCode and Reason always output and last.
- MQOD: ObjectName = MQOD-OBJECTNAME PIC X(48) at offset 12 (derived from the declaration; IBM states no offsets); input, input/output only on MQOPEN of a model queue (q098105_).
- MQCLOSE and MQBUFMH in 9.4.x agree with the 9.1/9.3 pages mq.rs cites.
- Pages saved are WebFetch extracts (.md), not the HTML: curl 403, Wayback has no 9.4.x copy. MQGET/MQINQ CALL statement only summarised by WebFetch (order and directions stated).
- No code, no tests (T0138 pins: one unit test per call naming its page ID, plus MQOD ObjectName q098105_). No EC2. evidence.md is not in manual_pages' cited_pages scan.
- Open: not read MQCTL, MQDLTMH, MQDLTMP, MQINQMP, MQSETMP, MQSTAT, MQSUBRQ, MQCB_FUNCTION (not recognised by T0114), and structures MQMD/MQPMO/MQGMO/MQCNO/MQSD.

## Notes for others
- PM / T0104: 20 IBM MQ 9.4.x extracts saved (uncommitted) in the main checkout's reference/ibm-mq/, read 2026-12-22 with WebFetch; URL https://www.ibm.com/docs/en/ibm-mq/9.4.x?topic=<slug> (slug in each file's Source line), SHA-256:
  - reference/ibm-mq/mq-9.4-q098100_-mqod.md https://www.ibm.com/docs/en/ibm-mq/9.4.x?topic=mqi-mqod-object-descriptor bbe1ccdcc3d4944efafdbcfea274ca2f7604bc32d8bc4f31dcb66f33af7121f2
  - reference/ibm-mq/mq-9.4-q101640_-function-calls.md https://www.ibm.com/docs/en/ibm-mq/9.4.x?topic=reference-function-calls 9222b986457189e6f9708b9a323e6b91359f21be6bfa82d79b6c140d155d3877
  - reference/ibm-mq/mq-9.4-q101690_-mqback.md https://www.ibm.com/docs/en/ibm-mq/9.4.x?topic=calls-mqback-back-out-changes ff628d4f4c6a0d45be519bfa56352550e12ea223c22712c2cba4180574c45ac6
  - reference/ibm-mq/mq-9.4-q101700_-mqbegin.md https://www.ibm.com/docs/en/ibm-mq/9.4.x?topic=calls-mqbegin-begin-unit-work 8d4e3560eaaf53a8f9d71f031911ff72eee047102d29c6bda4838b90fa8c2a7c
  - reference/ibm-mq/mq-9.4-q101710_-mqbufmh.md https://www.ibm.com/docs/en/ibm-mq/9.4.x?topic=calls-mqbufmh-convert-buffer-into-message-handle 18785198fbb825ea84db637d7e43e3f30d6606ae96f3ac146a2d9c3be63bba66
  - reference/ibm-mq/mq-9.4-q101720_-mqcb.md https://www.ibm.com/docs/en/ibm-mq/9.4.x?topic=calls-mqcb-manage-callback c6f0eaebd25a878b3a4c6b043fcf6d15ebb480950063fc901b9f22679391f163
  - reference/ibm-mq/mq-9.4-q101740_-mqclose.md https://www.ibm.com/docs/en/ibm-mq/9.4.x?topic=calls-mqclose-close-object ebb2526c76348de50bcc32fc8847fa3a8403f8dbdc50782c2ada5f6df1bb3451
  - reference/ibm-mq/mq-9.4-q101750_-mqcmit.md https://www.ibm.com/docs/en/ibm-mq/9.4.x?topic=calls-mqcmit-commit-changes 0f5028f43f5009ed7ff1bfd1ab4f6c93418d269ca8ca87f2b95499cc4907e05e
  - reference/ibm-mq/mq-9.4-q101760_-mqconn.md https://www.ibm.com/docs/en/ibm-mq/9.4.x?topic=calls-mqconn-connect-queue-manager 042da16b80ba814a23931de6ca949d0a43488da3550ee61f49aeac93c94b5169
  - reference/ibm-mq/mq-9.4-q101770_-mqconnx.md https://www.ibm.com/docs/en/ibm-mq/9.4.x?topic=calls-mqconnx-connect-queue-manager-extended 6167c4d27de3318b0f1a0b2dc2a4575d9facb8d25bae01bbd056dd881d2ad71d
  - reference/ibm-mq/mq-9.4-q101780_-mqcrtmh.md https://www.ibm.com/docs/en/ibm-mq/9.4.x?topic=calls-mqcrtmh-create-message-handle 88b4804c6d0b93d3acec6b6cf914e94cbd380d167657d6eb1ae78d328a1d9885
  - reference/ibm-mq/mq-9.4-q101800_-mqdisc.md https://www.ibm.com/docs/en/ibm-mq/9.4.x?topic=calls-mqdisc-disconnect-queue-manager 4d79a20d3e04c2ded340464415abe4acba3ad1bf3aba34b221a785ddfc40b770
  - reference/ibm-mq/mq-9.4-q101830_-mqget.md https://www.ibm.com/docs/en/ibm-mq/9.4.x?topic=calls-mqget-get-message 1778a5689206c046bdffc4b3d973e5eba1f4e2693d07f26a41eae2e6074e2922
  - reference/ibm-mq/mq-9.4-q101840_-mqinq.md https://www.ibm.com/docs/en/ibm-mq/9.4.x?topic=calls-mqinq-inquire-object-attributes 02c840ce281aee70ef0056a2677aff878b1229c354447c5fa1ec73c54c0fba80
  - reference/ibm-mq/mq-9.4-q101860_-mqmhbuf.md https://www.ibm.com/docs/en/ibm-mq/9.4.x?topic=calls-mqmhbuf-convert-message-handle-into-buffer 68dadfd17a0e80a8e6519f55cab2b6d4c45b92d3c6f992f99893498677cb078f
  - reference/ibm-mq/mq-9.4-q101870_-mqopen.md https://www.ibm.com/docs/en/ibm-mq/9.4.x?topic=calls-mqopen-open-object df390aba8cd06773f80bad90d237e3bf446d599b9453e2685ccb2cb14118cfda
  - reference/ibm-mq/mq-9.4-q101880_-mqput.md https://www.ibm.com/docs/en/ibm-mq/9.4.x?topic=calls-mqput-put-message 377ab22ba48ebcac659607b6bdc8d1023b9ff151ac8c5a46c9dc1dd2c84a435b
  - reference/ibm-mq/mq-9.4-q101890_-mqput1.md https://www.ibm.com/docs/en/ibm-mq/9.4.x?topic=calls-mqput1-put-one-message 63bd06a9904af3edb606931b069c2b3e00a7a1f127db06224b422551b36a3a59
  - reference/ibm-mq/mq-9.4-q101900_-mqset.md https://www.ibm.com/docs/en/ibm-mq/9.4.x?topic=calls-mqset-set-object-attributes 9726a96e4d4e1ad1ab64562ed477565c65f04acae2adaccf69f9b78b45daa580
  - reference/ibm-mq/mq-9.4-q101930_-mqsub.md https://www.ibm.com/docs/en/ibm-mq/9.4.x?topic=calls-mqsub-register-subscription 3a49bb3f47d6e3654aa9f8f61bb4dc8e05eea7ca25f215f9c7256de707fe16b3

- 2026-12-22 06:10 pm: merged in batch 191 (main 9dee63d7e).
