---
id: T0385
title: "Research: the Japanese 2.3J-11.0 manuals on amc.rocketsoftware.co.jp/support/manuals.asp (index never used): NCHAR table of MOVE, NCHAR\"1\", and what 2.3J states"
owner: manual-researcher
priority: high
size: M
estimate_h: 1.5
actual_min: 26
progress: 100
updated: 2026-12-24 23:15
commits: [9005e1ca7]
state: merged
worktree: ../koopa-rs-t0385-mf-23j-manuals
branch: t0385-mf-23j-manuals (reference/ only; docs edits routed by PM after T0343)
depends: []
claims: reference/micro-focus/ (new downloads)
---

## Brief

The index https://www.amc.rocketsoftware.co.jp/support/manuals.asp lists the Japanese HTML manuals of Visual COBOL and Enterprise Developer 2.2J, 2.3J (base, Update 1, Update 2), 3.0J, 4.0J and 5.0 to 11.0. We never used this index. evidence.md:2690 only checked the parked microfocus.co.jp page and a 403 directory listing. The 2.3J books were never searched.
Example links:
- manuals/VC23U2/vc23indx.html
- manuals/ED23U2/ed23indx.html
- manuals/ED23U1/vc23indx.html
- manuals/ED23/vc23indx.html

Open MF questions to settle from these books, 2.3J first and then the other unsearched editions:
1. The table of "equivalent double-byte characters" for MOVE from an alphanumeric item to an NCHAR item (HRLHLHEDBC0Y). Today Cobaltite stops the program at a one-byte non-space character because no edition has the table. See evidence.md "Micro Focus NCHAR: the SBCS to DBCS table of MOVE" for what was searched.
2. NCHAR"1": its rules beyond the expansion of spaces (HRCDRHCDIR4J). Now refused.
3. Any NCHAR, DBSPACE, DBCS or Japanese rule in 2.3J that differs from 11.0.
Also note which page IDs the 2.3J books use, so that later tasks can cite 2.3J.

Done:
- Each question answered with the page ID and book (VC 2.3J Update 2 etc.), or "searched, not there" with the list of pages checked.
- Pages that settle something downloaded into reference/micro-focus/visual-cobol-2.3-ja/ (README row + SHA256SUMS line).
- Findings written into this task file (Result).
- Do NOT edit docs/** now: T0343 is splitting the docs. The PM routes the evidence.md and dialect-versions.md edits after it merges.
- Never compare with or run any vendor compiler.

## Time
- 2026-12-24 22:49 → 23:15 manual-researcher (26 min)

## Log

- 2026-12-24 pm: created after the user pointed to the index page; dispatched.
- 2026-12-24 22:49 manual-researcher: started; reading evidence.md NCHAR section
- 2026-12-24 23:05 manual-researcher: VC23U2, ED23U2, ED23U1, ED23 (+ED21..ED22U2, ED30, VC30, VC40, ED40 for 2J/4J) fetched: HRLHLHEDBC01 MOVE section has no table; NCHAR"1" text same as 11.0; DBSPACE"MIXED" new in 2.3 U1; NCHAR items without VALUE initially half-width spaces (2.3 HRLHLHEDBC01, gone in 11.0). Now: Net Express 5.1 ja CHM help (NX51Help.zip), NE PDFs. progress 55
- 2026-12-24 23:00 manual-researcher: Net Express 5.1 ja help (NX51Help.zip, 142 CHMs decompiled), SE 2.0 ja books (manuals/SE/books), NE ja PDFs (NE/books Additional Topics, NE40 bklr), SE 5.0J PDFs: no table, no other NCHAR"1" rule.
- 2026-12-24 23:08 manual-researcher: 14 files stored in reference/micro-focus/visual-cobol-2.3-ja (ignored by git); README row + 14 SHA256SUMS lines committed 9005e1ca7 on t0385-mf-23j-manuals. progress 100 (all three questions answered).
- 2026-12-24 23:13 manual-researcher: scope extension (PM): 3.0–11.0 ja, VC and ED, every IDE book (51 roots: VC/ED30 Eclipse/VS2012/VS2015/VS2017, 40 Eclipse/VS2015/VS2017, 50–70 Eclipse/VS2017/VS2019, 80 +VS2022, 90–110 Eclipse/VS2022). Fetched HRCDRHCDIR4J, HRLHLHEDBC0Y, 0V, HRCDRHCDIR2J of each (all 200), plus the local HRLHLHEDBC* of all 23 local ja dirs: no table, no other NCHAR"1" rule. The IDE books are identical per edition; the differences between editions are wording only.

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

Scope extension, all Japanese editions 2.1J–11.0J (2026-12-24 23:13):
- Local reference/micro-focus/*-ja (ED 2.1, 2.2, 2.2U1, 2.2U2, 2.3: one HRLHLHEDBC01 each; VC/ED 3.0–11.0: 21 HRLHLHEDBC* each). In every edition the only hex values are the figurative/editing ones (x"8140", x"824F", x"851E", x"A1A1", x"A1BF", x"A3B0", and in 2.x also x"0000", x"818D", x"A1ED", x"FFFF"). "対応する2バイト" occurs 3 times (MOVE G1, MOVE to NCHAR-EDITED, ACCEPT 4/5), with no 変換表, 対応表 or 変換テーブル.
- Online, each IDE book of 3.0–11.0 (51 roots, list in the Log): HRCDRHCDIR4J has 2 text variants (3.0–4.0; 5.0–11.0). HRLHLHEDBC0Y has 4 (3.0, 4.0, 5.0, 6.0–11.0), HRLHLHEDBC0V 3 (3.0–4.0, 5.0, 6.0–11.0), HRCDRHCDIR2J 3 (3.0–4.0, 5.0–6.0, 7.0–11.0). The diffs are wording, line breaks or titles ("MOVE文" → "MOVE文(DBCS)"; "動作は不定" phrasing in 2J at 7.0). No rule changes, no table, and NCHAR"1" is still only the X"2020" sentence. Within an edition, Eclipse and VS books are identical (normalized text hash).
- Not stored (local copies of one IDE book per edition already exist; nothing new settled).

## Notes for others
- PM: route to docs/evidence.md (en/zh/ja) after T0343: the "searched without result" list in Result, in section "Micro Focus NCHAR: the SBCS to DBCS table of MOVE". Route to docs/dialect-versions.md: DBSPACE"MIXED" from 2.3 Update 1 (ED23 vs ED23U1 HRCDRHCDIR2J), the 2.3 DBCS default NODBCS (VC23U2 HRCDRHCDIR2I), and the amc manual index as a source.
- 2026-12-24 23:13 pm: verified 9005e1ca7 (reference rows only). ready-to-merge. Docs follow-up -> T0388 after T0343.
- 2026-12-24 23:28 pm: correction: HRLHLHEDBC01 of ja 2.1–2.3 U2 defines quoted NCHAR literals ("NCHAR 定数"), dropped from 3.0; T0385 did not cover that rule. Follow-up T0390.
- 2026-12-24 23:49 pm: batch 239 dispatched to merge-tester.
- 2026-12-25 00:07 pm: merged in batch 239 (main 6fed997bb, pushed).

- 2026-12-25 pm: correction: the Result section above holds MQ text pasted from T0345 by mistake; the T0385 findings are in its Log and in docs/evidence/micro-focus.md#mf-amc-ja-editions (T0388).
