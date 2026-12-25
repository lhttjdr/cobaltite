---
id: T0395
title: "MF directives: read 2.3 / 2.3U1 / 2.3U2 text changes of cited pages (first part)"
owner: manual-researcher
priority: high
size: M
estimate_h: 3.0
actual_min: 18
progress: 100
state: merged
worktree: ../koopa-rs-t0395-mf-directives-23
branch: t0395-mf-directives-23 (from t0386-mf-ja-coverage)
depends: T0386 (branched from it)
claims: tools/mf-manuals, reference rows
started: 2026-12-24 23:47
finished: 2026-12-25 00:05
updated: 2026-12-25 00:05
commits: [ec79fd178]
---

## Brief

Read the token changes of ja-editions-directives.tsv, first the 22 pages that MF.toml and MF-run.toml cite and every page whose 2.3 or 2.3U2 text differs from 11.0 in words. Include what T0389 found but did not implement: $SET placement of DBSPACE, defaults of PRESERVECASE, SOURCETABSTOP, SIGN, SOURCE-ENCODING and COMP, new syntax of COMP/INDD/USE in 2.3U2. Record per page: version, change, whether Cobaltite already follows it; list implementation tasks for the PM (one per rules area). No docs/** edits.
Source: T0386 Result (tasks/T0386-mf-ja-editions-coverage.md, "Proposed split"), mf-ja-editions-differs.tsv, tools/mf-manuals/ja-editions-directives.tsv.

## Time
- 2026-12-24 23:47 → 2026-12-25 00:05 manual-researcher (18 min)

## Log

- 2026-12-24 pm: created from T0386's proposed split.
- 2026-12-24 23:47 manual-researcher: started; reading T0386 Result, the TSV and the cited pages.
- 2026-12-24 23:52 manual-researcher: page text extracted per edition (scratchpad t0395/out, node); $SET field compared over 2.1-11.0 for all 345 pages: only DBSPACE changes (任意 2.1-2.3 -> 初期 2.3U1); defaults compared 2.3/U1/U2/11.0 (63 pages, 40 non-IL). DIALECT 2P: ACU, RM, COB370-372 listed first in 2.3U1; 2.1-2.3 list COBOL370, B3 says COB370. progress 35 (extraction + $SET + defaults of 5 steps: extract, $SET, defaults, syntax/values of cited pages, write-up)
- 2026-12-24 23:55 manual-researcher: SOURCE-ENCODING (GUID-8D8BB85B) was linked but not held for 2.1-2.3: fetched from ED21..ED23/html (all 200): default "OEM", $SET 不可; U2 "ANSI".
- 2026-12-24 23:58 manual-researcher: 45 GUID directive pages of ED23 fetched (all 200), 78 of ED110 and FASTINIT of ED30/40/50 (00:00, all 200). FASTINIT default NOFASTINIT in 2.3-2.3U2, FASTINIT from 3.0; CHECKREFMOD unrestricted in 2.3. Dialect pages B0-BC of 2.3 vs 11.0 compared (ALIGN OPT, FASTINIT, TRUNCCALLNAME"8", COB370 names, HOSTNUM*"2"). progress 75 (4 of 5 steps).
- 2026-12-25 00:05 manual-researcher: tools/mf-manuals/ja-23-directive-changes.tsv (30 rows) + README rows + SHA256SUMS (139 lines) committed ec79fd178; Result written; state review. progress 100.

## Result

Commit ec79fd178 on t0395-mf-directives-23: `tools/mf-manuals/ja-23-directive-changes.tsv` (30 rows: page, field, 2.1-2.3 / 2.3U1 / 2.3U2 / later, Cobaltite now, follows?, area), `reference/README.md` (3 rows), `reference/SHA256SUMS` (+139). Copies in the main checkout's ignored folders: SOURCE-ENCODING page of ED 2.1, 2.2, 2.2U1, 2.2U2, 2.3; 45 GUID directive pages of ED 2.3; 78 of ED 11.0; FASTINIT of ED 3.0, 4.0, 5.0; scripts in reference/micro-focus/other-books/t0395/. No code, no docs, no EC2.

Conclusions (all Japanese Enterprise Developer pages; level 18 holds 2.2U2, 2.3, 2.3U1, 2.3U2, so the U1/U2 rows need T0389's products):
- $SET: of 345 HRCDRH pages only DBSPACE changes: 任意 in 2.1-2.3, 初期 from 2.3U1 (HRCDRHCDIR2J). (ARITHMETIC 1A says 不可 in 2.2 and 2.2U1 only.) Cobaltite refuses a late DBSPACE at every level.
- Defaults that differ in 2.3 from what Cobaltite assumes: PRESERVECASE (C9: NOPRESERVECASE, PRESERVECASE with DIALECT"ENTCOBOL", 2.2-2.3), FASTINIT (GUID-4ADDAE29: NOFASTINIT in 2.3-2.3U2, FASTINIT from 3.0), SOURCE-ENCODING (GUID-8D8BB85B: "OEM" 2.1-2.3U1, "ANSI" from 2.3U2). SOURCETABSTOP "8" (command line) and SIGN"ASCII" are followed already; SIGN"TRAILING" and COMP"BINARY" in the U1/U2 defaults name what Cobaltite does anyway.
- Values and forms accepted at MF:2.3 that its pages do not have: NO-SOURCETABSTOP (CE, from U1), SIGN MF/IBM/ACU/MBP/NCR/REALIA/VAX and the sign modes (61, from U1), COMP"opt" (1Z, from U2), RECMODE"RMCOBOL" (5H, from U1; and 2.3 names COB370 where Cobaltite takes COBOL370), CHECKDIV"ACOS"/"ISO2002" (1U, from 4.0), DIALECT"ACU" (2P, from U1), NOPRINT-EXT (58, from U1, no effect).
- INDD (3O) and USE (74) gain forms in U2; Cobaltite refuses both in every form, so nothing changes.
- DIALECT sets (B0-BC) are taken from 11.0. In 2.1-2.3U2: ALIGN"8"/"4" without OPT, no FASTINIT in DIALECT"MF", no TRUNCCALLNAME"8" in ANS85 (from 3.0), no TRUNCCALLNAME"8"/HOSTFD in ENTCOBOL (2.3 only), HOSTNUMMOVE"2"/HOSTNUMCOMPARE"2", RECMODE and PERFORM-TYPE "COB370", COMS85 in ANS85 and the mainframe dialects (to 4.0).
- Unclear: in 2.1-2.3U2 the DIALECT page lists COBOL370 while its sub-page HRCDRHCDIRB3 says DIALECT"COB370", "COB371", "COB372" (3.0 on: COBOL370..372). Searched: ED 2.1 English folder (no directive pages), English VC 2.3 (microfocus.com 404/redirect, already in evidence.md). Needs a decision or an unspecified-point code.
- CHECKREFMOD (GUID-874F9C72): 2.3 has no restriction (native too), U1/U2 managed only, 11.0 JVM only. Cobaltite refuses it at every level with "JVM only": refusal stays (no page says what a failed check does), but its reason is wrong for 2.3.

Proposed implementation tasks (one per rules area; all in crates/cobaltite-rules/src/options.rs and its tests, after T0389 lands the products 2.3U1/2.3U2):
- A (S) $SET placement by version: DBSPACE late in a source under MF:2.1-2.3 (2J 任意): accept before the first program, refuse inside a program with a reason naming 2J of 2.3 (no page tells what it does to the statements around it). Tests: dbspace_set_anywhere_until_2_3_hrcdrhcdir2j (MF:2.3 between programs ok, in a program refused; MF:2.3U1 refused naming 初期).
- B (M) defaults by version: preserves_case false for MF:2.x products up to 2.3 (C9; true after DIALECT"ENTCOBOL"); fast_init false for levels 16-18 (GUID-4ADDAE29 of 2.3; 3.0 FASTINIT), check level 12 too (cyadir); source_encoding Oem up to 2.3U1 (GUID-8D8BB85B). Tests: preservecase_default_2_3_hrcdrhcdirc9 (XML GENERATE upper case under MF:2.3), fastinit_default_2_3_guid_4addae29 (INITIALIZE of a table with FILLER differs at MF:2.3 and MF:3.0, through a program), source_encoding_default_guid_8d8bb85b.
- C (M) values by version: a table (directive, value, first product, page) refused below its product with "which came with ... (page of edition)": NO-SOURCETABSTOP (CE, U1), SIGN values (61, U1), COMP"opt" (1Z, U2), RECMODE"RMCOBOL" (5H, U1), CHECKDIV ACOS/ISO2002 (1U, 4.0), NOPRINT-EXT (58, U1), DIALECT"ACU" (2P, U1); also the ROCKET aliases (11.0). Each value gets a test through a program at the refusing place (MF:2.3 refused, MF:2.3U2 or later accepted).
- D (M-L) DIALECT sets by version: MF_DIALECTS of 2.x (B0-BC of 2.3) beside those of 11.0, at least ALIGN without OPT, FASTINIT, TRUNCCALLNAME"8" (ANS85 3.0+, ENTCOBOL 2.3U1+), HOSTFD, COMS85 (refused under level 18 as now: check that DIALECT"ANS85" at MF:2.3 is then refused or decided), COB370 names; plus the decision on COB370 vs COBOL370. Tests per dialect at MF:2.3 and MF:11.
- E (S) refusal reasons by version: CHECKREFMOD at levels ≤ 18 refused with "its page (GUID-874F9C72 of 2.3) does not tell what a failed check does" instead of "JVM only"; managed-only for 2.3U1/U2. Test at MF:2.3 and MF.

Tests that should pin each conclusion: named above under each area; each names the page ID (HRCDRHCDIR2J, C9, CE, 61, 1Z, 5H, 1U, 58, 2P, B0-BC, GUID-4ADDAE29, GUID-8D8BB85B, GUID-874F9C72) and the edition.

Docs to apply (after T0343; en, zh, ja):
- docs/evidence.md, a T0395 record: 2026-12-24/25, amc.rocketsoftware.co.jp manuals/<ED21,ED22,ED22U1,ED22U2,ED23>/html/GUID-8D8BB85B-... (200; 2.1/2.2 English text, 2.3 Japanese; default OEM); ED23/html 45 GUID directive pages (200); ED110/Eclipse 78 GUID directive pages (200); ED30/ED40/ED50 Eclipse FASTINIT (200). Searched without result for the COB370/COBOL370 question: reference/micro-focus/enterprise-developer-2.1-en (no directive pages), English VC/ED 2.3 on microfocus.com (redirect to 404, as recorded before).
- docs/semantic-rules.md or the MF rules doc, a paragraph "What changes in the directives between 2.3, its updates and 11.0": conclusion first, then the list of the TSV rows marked "no" with page IDs; link tools/mf-manuals/ja-23-directive-changes.tsv.
- docs/compatibility.md MF rows 2.1-2.3U2: "◐ directive defaults PRESERVECASE, FASTINIT, SOURCE-ENCODING and the 2.3 values of SIGN, RECMODE, COMP, SOURCETABSTOP, DIALECT not yet by version (T0395)", until A-E are done.

Not checked: GUID directive pages of 3.0-10.0 other than FASTINIT; VS books; pages outside the directive book.

## Notes for others
- PM: the result needs T0389 (products MF:2.3U1/2.3U2) before areas A-C can tell 2.3 from its updates; area D needs a decision on DIALECT"COB370" vs "COBOL370" for 2.1-2.3U2 (pages disagree). SHA256SUMS: this branch appends 139 lines after T0386's tail (joins like the T0385 tail).
- 2026-12-25 00:06 pm: ec79fd178 verified (research/tsv/reference only); ready-to-merge (batch 240, on top of T0386). Follow-ups T0398-T0401. COB370 vs COBOL370: register as unspecified point per policy (T0401).
- 2026-12-25 00:25 pm: batch 240 dispatched (without T0387, to unblock T0398-T0401).
- 2026-12-25 00:33 pm: merged in batch 240 (main 42477dc69, pushed).
