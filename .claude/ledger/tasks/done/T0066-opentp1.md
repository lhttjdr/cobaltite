---
id: T0066
title: "OpenTP1 of Hitachi: execute its CALL services"
owner: manual-researcher
state: merged
priority: high
size: M
estimate_h: 1
actual_min: 17
progress: 100
started: 2026-12-21 23:51
finished: 2026-12-22 00:03
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0066-opentp1
branch: t0066-opentp1
depends: []
claims:
  - docs/evidence.md
  - docs/input.md
  - docs/compatibility.md
evidence:
  - OpenTP1 V7 COBOL言語編 3000-3-D55-A0 PCBL0027 PCBL0029 PCBL0030 PCBL0043 PCBL0083 PCBL0088 PCBL0114 PCBL0134 PCBL0139 PCBL0149 PCBL0163 PCBL0168 PCBL0179
  - OpenTP1 V7 プロトコル TP1/NET/TCP/IP編 3000-3-D70-50 TCPI0068-TCPI0086
commits: [d48e37d9f, 04d71b29b]
updated: 2026-12-22 01:00
---

## Brief

OpenTP1 is the transaction monitor of Hitachi (a peer of CICS). Programs call its services by CALL (CBLDC... routines: RPC, transaction start/commit, MCF message send/receive, DAM/TAM files; XATMI and TX of X/Open). Today only its copybooks are recognised (crates/cobaltite-copybooks, test opentp1_copybooks in crates/cobaltite-backend/tests/project.rs); the interpreter does not execute the calls. Plan: execute them with answers from the input description, as CICS. Look first in reference/hitachi for the OpenTP1 programming manuals (COBOL interface), then Hitachi manual site; record the search in docs/evidence.md.

Step 1 (this task): research only. Find what the manuals say and record the page IDs; write the search record to docs/evidence.md and the conclusion to docs/input.md (en/zh/ja). Then propose to the PM how to split the implementation (owner, sizes, what is refused). Done: the conclusion is in the docs and the cited pages pass `cargo test -p cobaltite-rules --test manual_pages` (or are listed for the implementing task). Never compare with vendor compilers.

### PM additions (2026-12-21 23:50)

Claims are shared with the other research tasks running now (T0063, T0066, T0069, T0070): in each claimed doc write only a section or table row of your own, in en/zh/ja, and do not reflow others; the merge keeps all. A separate session will add a link line for a new docs/precompilers.md to input.md and compatibility.md: leave such a line alone. Estimate re-sized by the PM to the new research bounds (estimates.md). No EC2. Commit with trailer `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`; if a doc cites page IDs in compatibility.md, say so under Notes for others (manual_pages runs at merge). Report in the format of .claude/rules/handoffs.md.

## Time
- 2026-12-21 23:51 → 2026-12-22 00:03 manual-researcher (12 min)
- 2026-12-22 00:09 → 00:14 manual-researcher (5 min)

## Log

- 2026-12-21 23:25 PM: entered on the user's request of 2026-12-21; priority high (user); drawn in grey in docs/architecture.svg

- 2026-12-21 23:50 pm: dispatched by the PM (handed over by the other session)
- 2026-12-21 23:51 manual-researcher: started; reference/hitachi has no OpenTP1 manual (COBOL2002 only)
- 2026-12-21 23:53 manual-researcher: found OpenTP1 V7 プログラム作成リファレンス COBOL言語編 3000-3-D55-A0 (2024-04) on itpfdoc, HTML PCBL0001-0216; read PCBL0027/0029/0030/0114/0124/0129/0139/0140/0043/0083/0134/0069/0073/0149/0163/0168/0179; progress 50% (brief steps: find, read, record, propose)
- 2026-12-21 23:56 manual-researcher: PCBL0088 sends MCF SEND/REPLY/SENDRECV/SENDSYNC/RECVSYNC/RESEND to the protocol manuals; found TP1/NET/TCP/IP編 3000-3-D70-50 (2024-04), TCPI0068-0086 (COBOL), read TCPI0073; both PDFs saved locally in reference/hitachi (gitignored); progress 70%
- 2026-12-22 00:02 manual-researcher: docs written (input.md#opentp1, evidence.md#hitachi-opentp1, compatibility row; en/zh/ja), commit d48e37d9f; progress 100%. manual_pages detects only GUID-/HR/BK IDs, so PCBL/TCPI citations do not affect it (not run, no EC2)

- 2026-12-22 00:09 reviewer (written by pm; the reviewer's write was blocked): d48e37d9f matches the PDFs; merge after fixing DCDAMINT and the 00000 citation; the split needs per-request-code executed/refused lists (async RPC vs refused POLLANYR). Review ~18 min.
- 2026-12-22 00:12 manual-researcher: review items 1-5 fixed; DCDAMINT confirmed on PCBL0049/PCBL0055; DML inference reason from reference/iso/fips-21-2-ansi-x3.23-1985.pdf XIV-2..4; commit 04d71b29b; split in Result now lists every request code as executed or refused. Item 6 (manual_pages does not check PCBL/TCPI IDs) left to the PM as a follow-up.

- 2026-12-22 00:13 pm: review fixes 04d71b29b checked (DCDAMINT in en/zh/ja; per-request-code table); ready-to-merge. Item 6 (manual_pages ignores PCBL/TCPI) → T0108.

- 2026-12-22 01:00 pm: merged in batch 188, main 947c9d18e pushed

## Result

Commit d48e37d9f in t0066-opentp1 (docs only, 162 insertions, en/zh/ja): docs/input.md "## OpenTP1", docs/evidence.md "Hitachi: the CALL interface of OpenTP1", docs/compatibility.md row "Hitachi OpenTP1" in "Products which programs use". No tests (research); manual_pages not affected (it only extracts GUID-/HR…/BK… IDs).

Conclusion: the manuals are complete enough to implement. Calls are `CALL 'CBLDCxxx' USING id1 …`; id1 starts with the request code X(8) and the status code X(5), five digits, 00000 = success (PCBL0027); DAM uses 'DCDAMSVC' + function in id2 (PCBL0043), TAM a 4-char code (PCBL0134). Service programs have 4 USING items and no status (PCBL0030); service name → program ID via user service definition (PCBL0030, PCBL0011). MCF send formats are per protocol (PCBL0088 → TCPI0068-0086). XATMI/TX use the X/Open copybooks we have (PCBL0168, PCBL0179). DML (CD with OpenTP1 clauses, COMMIT, ROLLBACK WITH STOPPING) is not the standard communication module (PCBL0149).

Review fixes: commit 04d71b29b (DCDAMINT for CBLDCDMB, 00000 cited per service table, DML statement marked as inference with ANSI X3.23-1985 XIV-2..4 as reason, OpenTP1 out of the "we did not note it" row, zh URL spacing).

Proposed split (revised after review; each test names its PCBL/TCPI page). Every request code of the TOC (PCBL0032-0147, 0163-0191) is either executed (E, with its step) or refused (R, message names the page). A call the description does not answer stops the run with an error (no guessed status code). Asynchronous calls are refused as a group, so no executed call depends on a refused one.

| Program | Executed (step) | Refused |
| --- | --- | --- |
| CBLDCADM | COMPLETE (1) | COMMAND, STATUS |
| CBLDCADT | – | PRINT |
| CBLDCDAM | OPEN, CLOS, READ, WRIT, REWT, STRT, STAT, END (3) | HOLD, RLES (exclusive control) |
| CBLDCDMB ('DCDAMINT') | – | BSEK, CLOS, CRAT, DGET, DPUT, GET, OPEN, PUT |
| CBLDCIST | – | OPEN, CLOS, READ, WRIT |
| CBLDCJNL | UJPUT (1; written to the run report) | – |
| CBLDCJUP | – | OPENRPT, RDGETRPT, CLOSERPT |
| CBLDCLCK | GET, RELALL, RELNAME (1; one process, so no contention, unless the description gives another status) | – |
| CBLDCLOG | PRINT (1; run report) | – |
| CBLDCMCF | OPEN, CLOSE, MAINLOOP, RECEIVE, SEND, REPLY, COMMIT, ROLLBACK, CONTEND, TEMPGET, TEMPPUT (2; TCP/IP formats) | RECVSYNC, SENDSYNC, SENDRECV, RESEND, EXECAP, TIMERSET, TIMERCAN, ADLTAP, APINFO, TACTCN, TACTLE, TDCTCN, TDCTLE, TDLQLE, TLSCN, TLSCOM, TLSLE, TLSLN, TOFLN, TONLN; every code on protocols other than TCP/IP. (There is no 'BEGIN' among the CBLDCMCF codes, PCBL0074-0105.) |
| CBLDCPRF | – | PRFGETN, PRFPUT |
| CBLDCRAP | – | CONNECT, CONNECTX, DISCNCT |
| CBLDCRPC | OPEN, CLOSE, CALL with C = 0, 1, 4 (each also +32) (1) | CALL with C = 2 (asynchronous), POLLANYR, DISCARDF, DISCARDS, CLTSEND, GETCLADR, GETERDES, GETGWADR, GETSVPRI, SETSVPRI, GETWATCH, SETWATCH, SVRETRY |
| CBLDCRSV | MAINLOOP (1) | – |
| CBLDCRTS | – | RTSPUT |
| CBLDCTAM | FxxR, FxxU, VxxR, VxxU, MFY, MFYS, STR, WFY, WFYS, YTR, ERS, ERSR, ZRS, ZRSR (3) | GST, INFO |
| CBLDCTRN | BEGIN, C-COMMIT, C-ROLL, U-COMMIT, U-ROLL, INFO (1) | RMSELECT |
| CBLDCUTO | – | T-STATUS |
| CBLDCXAT | – | CONNECT |
| XATMI | TPCALL, TPRETURN, TPSVCSTART (4) | TPACALL, TPGETRPLY, TPCANCEL (asynchronous, as CBLDCRPC C = 2), TPADVERTISE, TPUNADVERTISE, TPCONNECT, TPDISCON, TPSEND, TPRECV |
| TX | TXOPEN, TXCLOSE, TXBEGIN, TXCOMMIT, TXROLLBACK, TXINFORM, TXSETCOMMITRET, TXSETTIMEOUT, TXSETTRANCTL (4) | – |
| DML | – | all of PCBL0149-0161 (parser task first: CD with FOR … STORAGE/JOURNAL/PROGRAM/COMMAND, COMMIT, ROLLBACK WITH STOPPING) |

Steps (runtime-engineer): 1 M ~3 h `[opentp1]` table, dispatch by program + request code, RPC/RSV/ADM/TRN/LCK/LOG/JNL; 2 M ~3 h MCF (TCPI0068-0086); 3 M ~2.5 h DAM and TAM over files of the description; 4 S-M ~2 h XATMI and TX. Refusals land in step 1 (one table of refused codes with page IDs). Java translation later.

## Notes for others

- PM: reference/README.md rows and reference/SHA256SUMS lines (not in my claims) for two PDFs saved locally (gitignored) in the main checkout: `hitachi/3000-3-d55-a0.pdf` = OpenTP1 V7 プログラム作成リファレンス COBOL言語編 3000-3-D55-A0, <https://itpfdoc.hitachi.co.jp/manuals/3000/30003D55A0/A03D55A0.PDF>, 2026-12-21, sha256 89d458db0a52a0ea8df45f7d03876f7cf85890433d18dbd2b3209e0b562c58d5; `hitachi/3000-3-d70-50.pdf` = OpenTP1 V7 プロトコル TP1/NET/TCP/IP編 3000-3-D70-50, <https://itpfdoc.hitachi.co.jp/manuals/3000/30003D7050/A03D7050.PDF>, 2026-12-21, sha256 e5f56a08144f69a45bd916540ef7e9ebae1494683a53612d17628472c954cbec.
- PM: docs/todo.md line 833 (OpenTP1) stays open for the implementation; it could point to docs/input.md#opentp1. compatibility.md now cites PCBL/TCPI page IDs only through input.md, none of the GUID/HR/BK kind, so manual_pages is unaffected.

- reviewer 2026-12-22 (via pm), findings on d48e37d9f:
  1. Split in Result: CBLDCRPC CALL with C=2 (async) is executed but POLLANYR/DISCARDF are refused — refuse C=2 or add them to step 1. Unlisted: CBLDCTRN RMSELECT and many CBLDCMCF codes (CONTEND, EXECAP, SENDSYNC, SENDRECV, RECVSYNC, RESEND, TIMERSET, TIMERCAN, ADLTAP, APINFO, BEGIN, TACTCN…TONLN). Every request code must be executed or refused.
  2. input.md "Exceptions" (en/zh/ja): CBLDCDMB uses 'DCDAMINT', not 'DCDAMSVC'.
  3. "00000 when it succeeded" is cited to PCBL0027, which only says 5 digits; the 00000 row is in each service's table (e.g. PCBL0114).
  4. DML bullet "not the communication module of the standard" is inference: mark it so, with the reason.
  5. compatibility.md:478 (en/zh/ja) still lists OpenTP1 under "we did not note it" (two rows now); zh/evidence.md half-width space before "，" after both URLs.
  6. Follow-up: manual_pages only checks GUID-/HR/BK IDs; PCBL/TCPI citations are never checked.
