---
id: T0054
title: "CICS ED 11.0 gaps: behaviour pages for SYSID, RBA/XRBA, TOKEN, SET of SEND MAP, container conversion"
owner: manual-researcher
state: merged
priority: high
size: M
estimate_h: 2
actual_min: 18
progress: 100
started: 2026-12-21 22:47
finished: 2026-12-21 23:05
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0054-cics-research
branch: t0054-cics-research
depends: []
claims:
  - docs/{,zh/,ja/}cics.md: a new subsection under "Enterprise Developer of Micro Focus" for these five gaps
  - docs/{,zh/,ja/}evidence.md: a section of your own for this search (T0033 adds another; the merge keeps both)
evidence:
  - ED 11.0 HRRHCAPIAR01 AR02 AR03 AW0X AR06 AW13 AL01 AS2C AS2F AS03 AS04 AS09 AP0H AG0F (labels only)
  - CICS TS 5.3 API ref SC34-7402-00 dfhp4_write dfhp4_read dfhp4_readnext dfhp4_readprev dfhp4_link dfhp4_sendmap dfhp4_putcontainerchannel dfhp4_getcontainerchannel (6.x checked for write, readnext)
  - CICS TS 5.3 APG SC34-7401-00 "Using SET" (tables 51, 52), "The output datastream", dfhp3_dcprep
  - CICS TS 5.3 Intercommunication Guide SC34-7415-00 "Function shipping exception conditions"
  - CICS TS 5.5 dfha4_attributes (RLSACCESS default NO); 5.6 dfht8kn, dfht8c0067 (IANA names)
  - CICS/MVS 2.1.2 APR SC33-0512-1 (1991) "Full function BMS" p.189 (data stream format not guaranteed)
commits: [eb4fd618b]
updated: 2026-12-22 01:00
---

## Brief

Research step split from T0044 (implementation follows, by the PM, in M-size tasks). For each of the five gaps named in T0044 and docs/todo.md "Execute more of COBOL" (CICS part), find what CICS does, with page IDs:
1. SYSID naming another system (function shipping): what the program sees when the remote system is not defined, and what the system description (cobaltite-description) would have to supply.
2. WRITE with RBA / XRBA (ESDS and KSDS addressing): RIDFLD contents, conditions raised.
3. TOKEN of READNEXT/READPREV (and READ UPDATE TOKEN pairing).
4. SET option of SEND MAP (pointer to the built map, no send).
5. Container data conversion (CHANNEL/CONTAINER, DATATYPE CHAR/BIT, INTOCCSID/FROMCCSID, CODEPAGE).

Sources, in this order: Enterprise Developer 11.0 CICS docs (start from docs/cics.md#enterprise-developer-of-micro-focus and reference/micro-focus/other-books/cics-su*); IBM CICS TS API reference; CICS/MVS 2.1.2 (1991, SC33-0512 etc.) only where TS is silent. Also state which of these ED 11.0 supports, if its docs say.

Done: per gap a short conclusion (behaviour, conditions/RESP values, what the description must provide, page IDs) in docs/cics.md en/zh/ja, search record in docs/evidence.md, committed (trailer `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`). Per gap a recommendation under Notes for others: implement (with size S/M/L) or refuse (with the pages checked). No code changes, no EC2. Report in the format of .claude/rules/handoffs.md.

## Time
- 2026-12-21 22:47 → 23:05 manual-researcher (18 min)
- 2026-12-21 23:08 → 23:15 reviewer (7 min, review only)

## Log

- 2026-12-21 22:52 pm: created from T0044 (split), dispatched
- 2026-12-21 22:47 manual-researcher: started; reading docs/cics.md and reference/
- 2026-12-21 22:55 manual-researcher: ED 11.0 cics-support.tsv: all five 完全サポート (SEND MAP MAPPINGDEV SET 構文許容), pages give labels only. Downloaded CICS TS 5.3 API ref SC34-7402-00, APG SC34-7401-00, ISC guide SC34-7415-00 (publibfp, scratch only); ibm.com/docs 403 to curl, WebFetch works for 6.x/5.x pages. Progress 60 (5/5 gaps researched)
- 2026-12-21 23:03 manual-researcher: docs/cics.md "Five options of Enterprise Developer" en/zh/ja, evidence.md section cics-five-options-of-enterprise-developer en/zh/ja. Progress 95
- 2026-12-21 23:05 manual-researcher: committed eb4fd618b (docs only, no tests run: no code; cics.md is not checked by manual_pages). Progress 100 (all steps of the brief)
- 2026-12-21 23:15 reviewer: eb4fd618b mostly correct (RESP2 130/4/18, INVREQ 51/54/59, RESP2=23 'might', DPL quotes, SC33-0512-1 p.189 quote and page, TS silence on stream format checked against the 5.3 PDF texts and the 1991 PDF); one wrong claim: EIBRCODE bytes 1-2 of SYSIDERR are documented (5.3 API ref p.899, Figure 5), fix before T0058 refuses START EIBRCODE reads. Findings under Notes for others.

- 2026-12-21 23:25 pm: review found EIBRCODE bytes 1–2 documented (SC34-7402-00 p.899); doc fixes handed to T0058 (its branch contains eb4fd618b, it claims cics.md); T0054 merges with T0058. Follow-up after T0033 frees reference/README.md and SHA256SUMS: save the three CICS TS 5.3 PDFs (SC34-7402-00, SC34-7401-00, SC34-7415-00) into reference/ with README and SHA256SUMS lines.

- 2026-12-21 23:51 pm: review passed (T0058 tip d97270c8a, contains T0054 eb4fd618b); ready-to-merge together

- 2026-12-22 01:00 pm: merged in batch 188, main 947c9d18e pushed

## Result

Commit eb4fd618b in t0054-cics-research: docs/{,zh/,ja/}cics.md subsection `#five-options-of-enterprise-developer` (under "Enterprise Developer of Micro Focus"; also one link added to the existing bullet), docs/{,zh/,ja/}evidence.md section `#cics-five-options-of-enterprise-developer`. No code, no tests run (none needed; cics.md is outside cited_pages_are_tested). docs/todo.md not touched (not in claims): its CICS paragraph stays open until implementation; it could link to cics.md#five-options-of-enterprise-developer.

Conclusions (details and quotes in cics.md):
1. SYSID other system: undefined name → SYSIDERR, RESP2 130 files, 4 READQ/WRITEQ TS, 18 LINK, none for DELETEQ TS/TD/START/CANCEL (START: EIBRCODE byte 2 unknown → refuse reading it). Defined remote → same conditions as local (ISC guide). SYSID without LENGTH/KEYLENGTH: "might" INVREQ 23 → refuse.
2. WRITE RBA/XRBA: appended at end, RBA/XRBA returned in RIDFLD, "calculated for you by CICS"; INVREQ 59 (XRBA on non-extended), 51 (RBA on RLS KSDS). Formula not in any CICS/MF page → description must give new RBAs.
3. TOKEN of READNEXT/READPREV: non-RLS (default, dfha4_attributes) → INVREQ 54; with RLS one token per REQID, invalidated by next READNEXT/READPREV/RESETBR/ENDBR/REWRITE/DELETE/UNLOCK.
4. SEND MAP SET: page list (4-byte entries, X'FF' end, 24-bit TIOA addresses); TIOA stream bytes not documented, and "format ... not guaranteed to remain unchanged" (SC33-0512-1, 1991) → keep refused.
5. Container conversion: DATATYPE/BIT/CHAR rules already done; conversion tables are the site's z/OS conversion image (technique not stated) → table conversions refused; NOCONVERT, 1200/1201/1202 transforms and IANA-name→CCSID mapping need no table.

## Notes for others

PM, recommendations per gap (sizes are raw):
1. SYSID other system — implement, in two parts. (a) S: `cics.systems` list of names; a SYSID neither local nor listed → SYSIDERR with RESP2 130/4/18/none per command (dfhp4_read, dfhp4_write, READQ/WRITEQ TS, dfhp4_link); refuse missing LENGTH/KEYLENGTH with SYSID. (b) M: function shipping to a listed system with its own files/ts/td and `out-of-service` flag (same conditions as local, ISC guide SC34-7415-00); LINK SYSID as a DPL server (INVREQ 200 for terminal commands, no RESP2 on DPL) is a further M if wanted; START SYSID only written out (S).
2. WRITE RBA/XRBA — implement, S: description gives `new-rbas` per entry-sequenced file in WRITE order; WRITE beyond the list refused; INVREQ 59 for XRBA on non-extended; RBA on a key-sequenced file stays refused (dfhp4_write).
3. TOKEN of READNEXT/READPREV — implement, S–M: INVREQ 54 for files without `rls = true` (default RLSACCESS(NO), dfha4_attributes 5.5); with `rls = true` the token lifetime of dfhp4_readnext/readprev, REWRITE/DELETE/UNLOCK with it. Side note: CICS makes CONSISTENT/REPEATABLE/NOSUSPEND on non-RLS files INVREQ 52/53/55 while Cobaltite ignores them following ED's 構文チェック; with an `rls` flag the PM may want to revisit (MF priority says keep ignoring).
4. SET of SEND MAP — refuse (keep). Checked: dfhp4_sendmap, APG 5.3 "Using SET" and "The output datastream", SC33-0512-1 (1991) p.189 ("format of the data stream is not guaranteed"), ED HRRHCAPIAS03. Optional later M/L: SET + SEND TEXT MAPPED round trip with page bytes unreadable to the program, only if the interpreter can refuse reads of them.
5. Container conversion — implement partly, S: CONVERTST(NOCONVERT) with CCSID; FROMCODEPAGE/INTOCODEPAGE as IANA names → CCSID from dfht8kn group pages (or numeric CCSID text); 1200/1201/1202 transforms (BE output). Table conversions stay refused (dfhp3_dcprep: site's z/OS conversion image, technique not stated). Needs a user/PM decision first: Cobaltite's program bytes are ASCII/UTF-8 while LOCALCCSID on z/OS is EBCDIC, so what "the CCSID of the region" means for conversion must be fixed before any conversion from it.

Review of eb4fd618b (reviewer, 2026-12-21 23:15). Checked against the text of dfhp4h00.pdf, dfhp3h00.pdf, dfht1h00.pdf (researcher's scratchpad C:/Users/lhttjdr/AppData/Local/Temp/claude/s/088245996656/scratchpad/ibm/) and reference/ibm/cics-mvs-2.1.2-application-programmers-reference-sc33-0512-1.pdf.

Confirmed wrong (affects T0058 first):
1. docs/cics.md:544 (zh/ja same bullet): "the second byte of the EIBRCODE, whose value no page gives: a program which looks at it is refused" is false. The 5.3 API reference, EIB fields / EIBRCODE, gives byte 0 X'D0' for SYSIDERR under EIBFN 04, 06, 08, 0A, 10 (already in crates/cobaltite-description/src/cics/exec/commands.rs RETURN_CODES) and note 1: "When SYSIDERR occurs, further information is provided in bytes 1 and 2 of EIBRCODE, as shown in Figure 5 on page 899". Figure 5 "Bytes 1 and 2 of EIBRCODE for SYSIDERR": X'0Cxx' sysid definition error, X'0C00' name not that of TCTSE, X'0C04' name not that of remote TCTSE, X'0C08' mode name not found, X'0C0C' profile not found; X'08..' sysid not available, ... (pdftotext scrambles the columns; this pairing is by order, confirm on the rendered page 899). So T0058 should set EIBRCODE bytes 1-2 (undefined name: likely X'0C00') for every SYSIDERR of an undefined name (files, TS, TD, START, CANCEL) instead of refusing programs that read EIBRCODE after START. Fix the bullet in en/zh/ja and drop "EIBRCODE byte 2 unknown → refuse" from recommendation 1(a).

Doubts / incomplete (do not block T0058):
2. Container paragraph: "whose tables are those which the site gives to the z/OS conversion services" omits APG 5.3 dfhp3_dcprep: "Earlier releases of CICS used a set of tables to carry out conversions, and conversions that use those tables continue to be supported. If CICS needs to carry out a conversion between a pair of CCSIDs that are not supported by these tables, the z/OS conversion services are used." The conclusion (table conversions refused) likely stands, but the statement and the evidence.md "not found" entry should mention CICS's own tables and whether any page gives their bytes.
3. .claude/rules/evidence.md step 3: the CICS TS 5.3 PDFs (SC34-7402-00, SC34-7401-00, SC34-7415-00) were not put in reference/ with README rows and SHA256SUMS lines. Size is no reason: reference PDFs are not tracked by git (only README and SHA256SUMS), like the SC33 PDFs. They now exist only in a session scratchpad that cleanup can remove. Recommend a follow-up commit adding them and changing the "Not saved" sentence in evidence.md (en/zh/ja).
4. "a described one runs the command ... with the conditions of a local one": the ISC guide 5.3 (dfht1h00 p.252-253) also lists remote-only outcomes: SYSIDERR when the link is busy and QUEUELIMIT is reached or an exit rejects queueing, ISCINVREQ, mirror abends AIPM/ATNI/AZI6. Matters only for T0058 part (b).
5. "none for ... START": true for the undefined name, but START's SYSIDERR has RESP2 1 (dynamic routing rejected) and 2 (CHANNEL shipped to a system without support). Wording nit.
6. zh/cics.md: `RIDFLD “is an output field...` has a space before a full-width quote (docs.md: none next to full-width punctuation). Nit.

Checked and fine: RESP2 130 (files), 4 (READQ/WRITEQ TS), 18 (LINK); INVREQ 59, 51, 54; KEYLENGTH "might occur" RESP2=23 and LENGTH "must be specified if SYSID"; the 130 quote wording is in 5.3 too; TOKEN lifetime quotes and READPREV without RESETBR; DPL quotes (INVREQ 200, no RESP2); tables 51/52, TIOAPFX X'0C'; 1200/1201/1202 and NOCONVERT quotes. The SC33-0512-1 quote is on page 189, chapter 3.2-4 "Full function BMS", and the 5.3 APG/API reference have no such statement, so the 1991 manual is used within the rule. No vendor-compiler comparison. Structure: conclusion first, lists, search record in evidence.md; zh/ja match en; anchors (#micro-focus-的-enterprise-developer, #存储与通道, #記憶域とチャネル) exist; no wraps in CJK paragraphs.
