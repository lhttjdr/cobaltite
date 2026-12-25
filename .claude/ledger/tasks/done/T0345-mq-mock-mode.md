---
id: T0345
title: "MQ mode mock: execute MQ calls without a queue manager, from the IBM MQ pages"
owner: manual-researcher, then runtime-engineer
priority: low
size: L
estimate_h: 1.0
actual_min: 16
progress: 100
started: 2026-12-24 04:26
state: merged
worktree: ../koopa-rs-t0345-mq-mock
branch: t0345-mq-mock
depends: [T0151]
claims: [crates/cobaltite-description/src/mq*, reference/ibm-mq]
evidence: see T0151 "Notes for others" (design and page list)
commits: [aa4d47d35]
updated: 2026-12-24 04:43
---

## Brief

Part F of T0151. First fetch the IBM MQ pages into reference/ibm-mq (MQMD fields incl. MsgId, PutDate/PutTime, context; MQGMO match options; MQPMO/MQOO options; reason codes per call; MQINQ/MQSET selectors; units of work), with README rows and SHA256SUMS. Then build `mode = "mock"` on the shared `mq::execute`, refusing what the pages do not settle. Split research and code before dispatch.

## Time

- 2026-12-24 04:26 → 04:42 manual-researcher (16 min)

## Log

- 2026-12-23 pm: created from T0151 Open (part F).
- 2026-12-24 04:26 manual-researcher: started research part (no code).
- 2026-12-24 04:35 manual-researcher: www.ibm.com/docs 403 to curl; WebFetch of 30 topic pages for IDs; found whole 9.4 PDFs on public.dhe.ibm.com (curl 200): refdev, develop, reference downloaded to reference/ibm-mq (main checkout).
- 2026-12-24 04:42 manual-researcher: commit aa4d47d35 (README rows, SHA256SUMS, docs/{,zh/,ja/}evidence.md#ibm-mq-mock-pages); Result written. progress 30% = research part of the brief done (code part ~70% left, est. 1-1.5 d as in T0151). No cargo run (no code).

## Result

Research part done (commit aa4d47d35 in t0345-mq-mock). Sources: whole PDFs in reference/ibm-mq (main checkout; gitignored, README rows + SHA256SUMS in the commit): R = mq94.refdev.pdf (Developing Applications Reference 9.4), D = mq94.develop.pdf, C = mq94.reference.pdf (reason codes). Page map topic ID -> page in docs/evidence.md#ibm-mq-mock-pages. Constants with values: R pp. 7-175 (MQOO p.101, MQGMO p.65, MQPMO p.106, MQMO p.98, MQCO p.50, MQCC p.31, MQRC p.120, MQIA p.68, MQCA p.19, MQQA p.116, MQPER p.105, MQPRI p.107, MQMDS p.96, MQWI p.164, MQEI p.59).

What a mock must do, per call (mock = Multiplatforms queue manager; production is UNIX):
- General (R p.846 "Return codes"): MQCC_OK always with MQRC_NONE; MQCC_FAILED leaves QM state and other parameters unchanged unless noted. Order of checks when several errors apply is implementation-defined -> mock fixes and documents one order.
- MQCONN q101760_ (R p.635): blank QMgrName = default QM; repeat MQCONN -> same Hconn, MQCC_WARNING 2002; unknown name 2058. Hconn undefined after FAILED.
- MQDISC q101800_ (R p.658): closes open handles with MQCO_NONE; QM-coordinated UOW: MQCMIT on behalf (commit if possible). Hconn -> MQHC_UNUSABLE_HCONN (-1). Program end without MQDISC on Multiplatforms: note 2c, UOW backed out (R p.660). Bad Hconn 2018.
- MQOPEN q101870_ (R p.704) + q103830_ (R pp.847-848): at least one of BROWSE/INPUT_*/INQUIRE/OUTPUT/SET/BIND_* else 2046; only one INPUT_*; SAVE_ALL_CONTEXT needs INPUT_*; SET_*/PASS_*_CONTEXT need OUTPUT; implications SET_ALL > SET_IDENTITY/PASS_ALL > PASS_IDENTITY. INPUT_AS_Q_DEF uses DefInputOpenOption (q103170_). INPUT_EXCLUSIVE fails 2042 if open for input by anyone; INPUT_SHARED fails 2042 against an exclusive open; BROWSE never blocked. Unknown queue 2085. OUTPUT succeeds even if put-inhibited. BROWSE creates cursor before first message.
- MQCLOSE q101740_ (R p.624): MQCO_NONE for predefined queues (DELETE/DELETE_PURGE only for dynamic queues: 2045 otherwise); DELETE+DELETE_PURGE 2046; Hobj -> MQHO_UNUSABLE_HOBJ (-1); browse cursor destroyed, lock released; UOW outcome unaffected.
- MQPUT q101880_ (R p.721), MQPMO q098655_ (R pp.463-469), MQMD q097395_ (R pp.383-421): needs OUTPUT (2039); option rules R p.848 (SYNCPOINT+NO_SYNCPOINT, >1 context option, >1 response option, ALTERNATE_USER_AUTHORITY -> 2046); context options need matching MQOO (2093-2096, C p.1178); InhibitPut 2051 (q103260_); depth >= MaxQDepth 2053 (q103290_, R p.827); length > MaxMsgLength 2030 (q103280_); Priority > MaxPriority accepted at max with warning 2049, PRIORITY_AS_Q_DEF -> DefPriority (q103190_); PERSISTENCE_AS_Q_DEF -> DefPersistence (q103180_); MsgId: MQMI_NONE or NEW_MSG_ID -> generated and returned; CorrelId generated only with NEW_CORREL_ID (R pp.409-411); context: DEFAULT (assumed when none) -> UserIdentifier/AccountingToken/PutApplType/PutApplName from environment, ApplIdentityData/ApplOriginData blanks, PutDate YYYYMMDD and PutTime HHMMSSTH in GMT (R pp.468-469, 419-420); NO_CONTEXT -> blanks/nulls/zeros; SET_IDENTITY/SET_ALL take MQMD fields; neither SYNCPOINT nor NO_SYNCPOINT = not in UOW outside z/OS. Syncpoint put: counts in CurrentQDepth but not retrievable until MQCMIT; MQBACK deletes it (q103130_ R p.817; q026790_ D p.919). MaxUncommittedMsgs -> 2024.
- MQPUT1 q101890_ (R p.734): = MQOPEN+MQPUT+MQCLOSE; LOGICAL_ORDER 2046, ALTERNATE_USER_AUTHORITY allowed (R p.848); open-type errors as MQOPEN (2085 …).
- MQGET q101830_ (R p.666), MQGMO q096715_ (R pp.330-356): needs INPUT_* (2037) or BROWSE for browse (2036); option rules R pp.848-849; InhibitGet 2016 incl. browse (q103250_); selection: MsgDeliverySequence PRIORITY = highest priority then FIFO, FIFO = first match (q103300_ R p.827); MatchOptions ignored for MQGMO version 1, default MATCH_MSG_ID+MATCH_CORREL_ID, MQMI_NONE/MQCI_NONE match any (R p.410); none -> 2033 FAILED (C p.1152); WAIT: WaitInterval ms, mock with no other producer = no message -> 2033 after the interval (time from description clock); buffer too small: MsgDesc and DataLength filled, buffer gets BufferLength bytes, 2080 (WARNING, message stays) or with ACCEPT_TRUNCATED_MSG 2079 (removed) (R pp.666-668); syncpoint get: hidden, deleted on MQCMIT, on MQBACK stays in place and BackoutCount+1 (D p.919, R q097395_ BackoutCount); BROWSE_FIRST/NEXT cursor, end of queue 2033. CONVERT: as mode ibm-mq rules (refuses what it cannot).
- MQINQ q101840_ (R p.678): needs INQUIRE (2038); IntAttrs in MQIA order, extra elements unchanged; CharAttrs concatenated, fixed lengths, blank-padded, extra bytes unchanged; IntAttrCount too small -> fill as many as fit, WARNING 2022 (C p.1147); CharAttrLength too short -> only whole attributes, WARNING 2008 (C p.1140); selector invalid 2067; not for this queue type -> MQIAV_NOT_APPLICABLE/asterisks + 2068; SelectorCount 0..256 (2065/2066). Values: CurrentQDepth counts uncommitted puts, excludes uncommitted gets (q103130_).
- MQSET q101900_ (R p.744): needs SET (2040); settable only InhibitGet/InhibitPut, trigger attrs, TriggerData, DistLists (others 2067); bad inhibit value 2020; all-or-nothing; not affected by commit/backout (q026800_).
- MQCMIT q101750_ (R p.631) / MQBACK q101690_ (R p.603): scope = Hconn; only work of the current UOW; local UOW starts at first SYNCPOINT put/get (q101700_, q026870_).
- MQBEGIN q101700_ (R p.606): environment-dependent (client 2012; no external RMs 2121 WARNING; UOW in progress 2128).

Not settled (docs/evidence.md#ibm-mq-mock-pages): MQCMIT/MQBACK with no UOW in progress; generated MsgId/CorrelId bytes after "AMQ "+QM name (only uniqueness); error order; MQBEGIN environment; environment context values (description must supply them). Proposal for the code part: refuse MQCMIT/MQBACK without UOW and MQBEGIN unless the PM decides otherwise (or measure with the developer QM via tools/mq-test.sh, if the PM counts the QM as evidence like Oracle Free); MsgId = "AMQ " + first 12 chars of QM name (blank-padded) + 8-byte counter, and tests never compare generated ids with the QM.

Tests that should pin it (each names its page ID): mq_mock_open_options_q103830_, mq_mock_open_exclusive_in_use_q101870_, mq_mock_put_context_default_q098655_, mq_mock_put_msgid_generated_q097395_, mq_mock_put_inhibited_q103260_, mq_mock_queue_full_q103290_, mq_mock_get_priority_order_q103300_, mq_mock_get_match_v1_q096715_, mq_mock_get_no_message_q101830_, mq_mock_get_truncated_q101830_, mq_mock_syncpoint_commit_backout_q026790_, mq_mock_backout_count_q097395_, mq_mock_inq_short_buffers_q101840_, mq_mock_set_all_or_nothing_q101900_, mq_mock_disc_commits_q101800_, mq_mock_close_unusable_hobj_q101740_, mq_mock_begin_refused_q101700_.

## Notes for others
- 2026-12-24 04:25 pm: dispatched from main 84d7f25b8 (user asked for more parallel work; box up).
- 2026-12-24 04:43 pm: aa4d47d35 verified (docs + README/SHA256SUMS only, PDFs gitignored, trailer, clean). T0345 is now the research part only; code part split to T0355. PM decision: what no page settles is refused (design rule), not measured on a queue manager.
- 2026-12-24 05:12 pm: merged in batch 234 (main b151c0c06, pushed).
