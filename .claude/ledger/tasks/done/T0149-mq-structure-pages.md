---
id: T0149
title: "IBM MQ 9.4.x: MQCNO, MQCSP, MQMD, MQPMO, MQGMO, MQSD pages, the 7 unread calls, and MQENC_NATIVE"
owner: manual-researcher
priority: 2
size: M
estimate_h: 0.3
started: 2026-12-22 03:08
finished: 2026-12-22 03:28
actual_min: 24
progress: 100
state: merged
worktree: ../koopa-rs-t0149-mq-structures
branch: t0149-mq-structures
depends: [T0137]
claims: [docs/{,zh/,ja/}evidence.md #ibm-mq-structures (new) and #ibm-mq-calls (7 unread calls rows), docs/todo.md MQ line, docs/{,zh/,ja/}graph-export.md MQ call sentence (fix round, by PM)]
evidence: [T0137 method: WebFetch of ibm.com/docs child links of q101640_ (Function calls) and q093560_ (Data types); user approved fetching IBM MQ pages 2026-12-22]
commits: [e19a5306e, 8be339f48]
updated: 2026-12-22
---
## Brief

For the MQ client and interpreter mode (T0150): read the 9.4.x pages of MQCNO, MQCSP, MQMD, MQPMO, MQGMO, MQSD (COBOL declarations: fields, PIC, order, versions, initial values), the calls MQCTL, MQDLTMH, MQDLTMP, MQINQMP, MQSETMP, MQSTAT, MQSUBRQ, and what MQENC_NATIVE means for COBOL binary items on each platform (Encoding field, MQENC_* values). WebFetch as T0137 did (user approved fetching IBM MQ pages on 2026-12-22); save extracts to reference/ibm-mq/ (not committed) and list path/URL/SHA-256 in Notes for T0104. Tables in evidence.md en/zh/ja. Branch from 8c20dbdfa.

## Time
- 2026-12-22 03:08 → 03:28 manual-researcher (20 min)
- 2026-12-22 03:33 → 03:37 manual-researcher (4 min)

## Log
- 2026-12-22 03:08 manual-researcher: started; worktree ../koopa-rs-t0149-mq-structures from 8c20dbdfa
- 2026-12-22 03:19 manual-researcher: WebFetch (path form /docs/en/SSFKSJ_9.4.0/refdev/<id>.html works) read q093560_, MQMD q097390_/q097395_, MQCNO q095410_, MQCSP q095610_/q095615_, MQPMO q098650_, MQGMO q096710_/q096715_, MQSD q100010_ (+9.3), MQENC q091390_, q103950_..q104010_, COBOL prep q023730_/q023750_/q028680_/q028500_, 7 calls q101790_..q101940_. IBM page defects: MQCNO COBOL v6-v8 lines without PIC; MQSD COBOL declaration starts mid-structure (9.4 and 9.3); MQCSP Reserved2 COBOL X(4) vs C MQBYTE8; MQCSP Version initial 1 (q095610_) vs 3 (q095615_). progress 60 (reading done; extracts, docs, commit left)
- 2026-12-22 03:28 manual-researcher: 16 extracts saved in main reference/ibm-mq/; evidence.md#ibm-mq-structures + 7 call rows en/zh/ja; commit e19a5306e. progress 100 (all brief steps). Over estimate: 0.3 h planned, 20 min actual
- 2026-12-22 03:31 reviewer: e19a5306e PASS with minor notes. MQMD (324/364), MQPMO (128/144+2p/168+2p), MQGMO (72/80/100/112), MQCNO (to 176+3p), MQCSP Reserved2 at 24+p re-summed from extracts: all match. Defects (MQSD starts at 20 OBJECTSTRING-VSPTR; MQCNO v6-8 no PIC; MQCSP Reserved2 X(4) vs MQBYTE8, Version 1 vs 3), MQENC_NATIVE 17 for MF Windows and no MF Linux/AIX row, 7 call rows: all match the extracts; zh/ja match en line for line. Minor: (1) "Each page says the COPY files hold ... Version 1" not supported by the MQGMO and MQSD extracts; (2) zh/ja 8 table cells have a space before a full-width paren ("MQFMT_NONE （空格）", lines for Encoding, Format, MsgId, CorrelId, AccountingToken, GroupId, MsgToken, Reserved2); (3) the MQCSP Reserved1 initial-value conflict (table blanks vs q095615_ all null) in the extract is not listed among the defects. None blocks merge.

- 2026-12-22 03:33 manual-researcher: fix round started (4 review notes)
- 2026-12-22 03:37 manual-researcher: fix round done, commit 8be339f48: (1) Initial-values bullet names only MQMD q097390_, MQPMO q098650_, MQCNO q095410_, MQCSP q095610_ (checked extracts; MQGMO/MQSD silent); (2) 8 zh + 8 ja cells " （" -> "（", no other in section; (3) MQCSP Reserved1 table vs q095615_ "all null" added to defects; (4) todo.md:860 and graph-export en/zh/ja: call pages read for all but MQCB_FUNCTION, export does not use them yet. No cargo. progress 100

## Result
Commit e19a5306e (branch t0149-mq-structures, docs only): docs/{,zh/,ja/}evidence.md, new #ibm-mq-structures, 7 rows + COBOL notes in #ibm-mq-calls, "Not read" line updated. No code, no tests, no EC2.
- Structures (IBM MQ 9.4.x): MQMD q097390_ (v2 current, COPY Version 1; ends 324/364 derived), MQPMO q098650_ (v3; 128 / 144+2p / 168+2p), MQGMO q096710_+q096715_ (v4; 72/80/100/112; Signal1 POINTER on z/OS), MQCNO q095410_ (v8; derivable to v5 = 176+3p), MQCSP q095610_+q095615_ (v3; derivable only to Reserved2 at 24+p), MQSD q100010_ (v1; no usable COBOL declaration). Per-field PIC/offset/initial-value tables for MQMD, MQPMO, MQGMO in the doc. Offsets derived by summing COBOL sizes, no slack (no SYNC); IBM states none.
- Page defects: MQCNO COBOL v6-8 lines have no PIC and order CCDTURLLENGTH/PTR/OFFSET vs C Length/Offset/Ptr; MQCSP Reserved2 COBOL X(4) vs C and q095615_ MQBYTE8; MQCSP Version initial 1 (table) vs 3 (q095615_); MQSD COBOL starts at 20 MQSD-OBJECTSTRING-VSPTR and ends with SUBLEVEL/RESOBJSTRING as S9(9) BINARY inside SELECTIONSTRING (9.3 same); MQGMO Reserved2 binary with initial '¬'; MQDLTMH page declares no HMSG.
- MQENC_NATIVE q091390_: IBM i 273, Linux 546, Linux on SPARC 273, Linux on x86 546, AIX and Linux 273, Windows 546, Micro Focus COBOL on Windows 17 (X'00000011' = INTEGER_NORMAL + DECIMAL_NORMAL, float undefined), z/OS 785. Meaning (q097395_): "default for the programming language and machine"; NORMAL = most significant byte at lowest address (q103960_). No value for Micro Focus on Linux/AIX; q028500_ compiles MF without byte-order option, IBM COBOL with -q"BINARY(BE)" -q"FLOAT(BE)" unexplained. No page says which byte order the MQI expects for binary fields of the structures.
- 7 calls: MQCTL q101790_, MQDLTMH q101810_ (Hmsg in/out), MQDLTMP q101820_, MQINQMP q101850_, MQSETMP q101910_, MQSTAT q101920_, MQSUBRQ q101940_; order/direction in the table.
- Tests to pin (T0150/T0138): one per call row naming its page ID; MQMD offsets (Encoding 24, Format 32, MsgId 48, CorrelId 72, end 324/364) q097390_; MQPMO/MQGMO ends q098650_/q096710_; MQGMO version boundaries q096715_; refusals for MQCNO v6+ fields q095410_, MQCSP past Reserved2 q095610_/q095615_, MQSD layout q100010_, MQENC_NATIVE for MF on Linux q091390_; MF Windows Encoding 17 q091390_.
- Not read: MQCB_FUNCTION q101730_; option structures MQCTLO, MQDMHO, MQDMPO, MQIMPO, MQPD, MQSMPO, MQSRO, MQSTS, MQCHARV; field details MQSD q100015_, MQPMO q098655_.

- Fix round 8be339f48: review notes 1-4 done (see Log 03:37).

## Notes for others
- PM / T0104: 16 more IBM MQ 9.4.x extracts (uncommitted, WebFetch 2026-12-22) in the main checkout reference/ibm-mq/, path URL SHA-256:
  - reference/ibm-mq/mq-9.4-q093560_-data-types.md https://www.ibm.com/docs/en/SSFKSJ_9.4.0/refdev/q093560_.html e7a59e5510f7ec6fabc4454145b07b815c06f152406134fe918dc8b99e6b3c4e
  - reference/ibm-mq/mq-9.4-q097390_-mqmd.md https://www.ibm.com/docs/en/SSFKSJ_9.4.0/refdev/q097390_.html f8d59b11b21a1fdaea1b0c58c7a09e92c810a7e7f08ee6fceb8e9ad6f704a456
  - reference/ibm-mq/mq-9.4-q095410_-mqcno.md https://www.ibm.com/docs/en/SSFKSJ_9.4.0/refdev/q095410_.html 71b0569c8f04fd16e50a8b95ed6a8dc5a87a569e1a2f58b33096ba4356668a59
  - reference/ibm-mq/mq-9.4-q095610_-mqcsp.md https://www.ibm.com/docs/en/SSFKSJ_9.4.0/refdev/q095610_.html 3004e23c474ba72c0260cb202855a89ee482dd5259c62c8beb82d46ae2cb74ac
  - reference/ibm-mq/mq-9.4-q098650_-mqpmo.md https://www.ibm.com/docs/en/SSFKSJ_9.4.0/refdev/q098650_.html cc7a9cca48d8ffdbaaa1aa9d2cac8139e9a1986faa4f3247cca857255975f4ac
  - reference/ibm-mq/mq-9.4-q096710_-mqgmo.md https://www.ibm.com/docs/en/SSFKSJ_9.4.0/refdev/q096710_.html 27c0b308299dce6910da1e02f52f13afac0732bc96bb5d42eb46b90290c9ce11
  - reference/ibm-mq/mq-9.4-q100010_-mqsd.md https://www.ibm.com/docs/en/SSFKSJ_9.4.0/refdev/q100010_.html 359b5b47607e8a8c71db6d222054d355a06d71fdf448e202743b469ef09e571a
  - reference/ibm-mq/mq-9.4-q091390_-mqenc.md https://www.ibm.com/docs/en/SSFKSJ_9.4.0/refdev/q091390_.html 72f20d924bc2f5012762b3ec79596974cb5593068983666cd346f95d579ab76f
  - reference/ibm-mq/mq-9.4-q023730_-cobol-preparation.md https://www.ibm.com/docs/en/SSFKSJ_9.4.0/develop/q023730_.html d6fbad831b54b6587bbbd9b25c4b4a33e6b439d345298e22441a493701de470c
  - reference/ibm-mq/mq-9.4-q101790_-mqctl.md https://www.ibm.com/docs/en/SSFKSJ_9.4.0/refdev/q101790_.html 625f43c1b8c74e5671bbc8af3ed42747d1959a1d88a390ee2f6d6bbbd3dfb99e
  - reference/ibm-mq/mq-9.4-q101810_-mqdltmh.md https://www.ibm.com/docs/en/SSFKSJ_9.4.0/refdev/q101810_.html b46d40d9fe2655e055a4c86351a1cad5a52de3e8437212208cab9dd50a9b4f84
  - reference/ibm-mq/mq-9.4-q101820_-mqdltmp.md https://www.ibm.com/docs/en/SSFKSJ_9.4.0/refdev/q101820_.html 48ab35d7f9e51803884ebe26459869a47cf1661ebc4ba42d002d27318e5a2931
  - reference/ibm-mq/mq-9.4-q101850_-mqinqmp.md https://www.ibm.com/docs/en/SSFKSJ_9.4.0/refdev/q101850_.html 9c101fcd6b647fc0152d070a5ce193305ad06718516a5eb60792212ddcf70391
  - reference/ibm-mq/mq-9.4-q101910_-mqsetmp.md https://www.ibm.com/docs/en/SSFKSJ_9.4.0/refdev/q101910_.html 96e450fed87c6bdf64b8f42f26b08b117c6fa15ae6d6e083a433d496722ff09f
  - reference/ibm-mq/mq-9.4-q101920_-mqstat.md https://www.ibm.com/docs/en/SSFKSJ_9.4.0/refdev/q101920_.html 497399909917435035a82fe667f5a181cee90d73866286acb132e2a33894a423
  - reference/ibm-mq/mq-9.4-q101940_-mqsubrq.md https://www.ibm.com/docs/en/SSFKSJ_9.4.0/refdev/q101940_.html f10df9f5b06bea853acea8752497366e8604aa7eabd65269698f4ac6319d71f9
- PM / T0138: todo.md:860 and graph-export updated in 8be339f48 (pages read; export still treats the other calls as update: T0138 work).
- T0150: MQCNO v6-8, MQCSP past Reserved2, MQSD and MQENC_NATIVE for Micro Focus on Linux/AIX have no layout/value in the manual (see evidence.md#ibm-mq-structures): refuse there.
- 2026-12-22 PM: review passed with 3 minor notes; fix round dispatched to docs-writer, claims extended to docs/todo.md (MQ call line) and docs/{,zh/,ja/}graph-export.md.
- 2026-12-22 PM: fix round 8be339f48 checked against the review notes (no space before full-width parens left, trailer ok); ready-to-merge.
- 2026-12-22 PM: merged in batch 192 (origin/main bd91316e7), moved to done.
