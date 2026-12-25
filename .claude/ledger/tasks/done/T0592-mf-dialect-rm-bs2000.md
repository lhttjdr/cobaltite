---
id: T0592
title: "MF DIALECT\"RM\" and DIALECT\"BS2000\": find what the manuals define, then support or refuse with pages"
owner: manual-researcher
priority: high
size: M
estimate_h: 2
actual_min: 35
progress: 100
state: merged
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0592-dialect-rm-bs2000
branch: t0592-dialect-rm-bs2000
depends:
started: 2026-12-25 23:46
updated: 2026-12-26 00:26
finished: 2026-12-26 00:18
commits: [cda76ccf9, 35b59d94b, 5d47c93a4]
claims: docs/evidence (MF dialects), docs/dialects/compatibility-notes/diagrams.md
---

## Brief

From T0579 (tasks/T0579-todo-refs-in-code.md, Result): 574 MF spec reasons cite DIALECT"RM" and DIALECT"BS2000" as refused; no task covers their support. Valid MF code using these directive values is refused, so high. Research first: what MF manuals (Server Express, Net Express, ED/VC by version) say each DIALECT sets (directive list), and which syntax it enables; record in docs/evidence (en/zh/ja). Then the PM splits implementation (grammar/runtime) by what is found. Playwright browser for the web part.

## Time
- 2026-12-25 23:46 → 2026-12-26 00:18 manual-researcher (32 min)
- 2026-12-26 00:23 → 2026-12-26 00:26 manual-researcher (3 min)
- 2026-12-26 00:20 → 2026-12-26 00:25 reviewer (5 min, review)

## Log

- 2026-12-25 pm: created from T0579's report.
- 2026-12-25 23:48 manual-researcher: started; worktree koopa-rs-t0592-dialect-rm-bs2000 on branch t0592-dialect-rm-bs2000 from origin/main 6fd56164c.

- 2026-12-26 00:02 manual-researcher: local manuals read: DIALECT page HRCDRHCDIR2P all ED/VC 2.1-11.0 (RM only from 2.3U1); RM list GUID-FFB75D4D per version (2.3U1/U2 ALIGN"4", no NOFASTINIT; 3.0+ ALIGN"4 FIXED" NOFASTINIT; native-only note 4.0+); RM syntax HRLHLHDRMF01 U903-U924; BS2000 lists already in options.rs by version (T0401); BS2000 syntax HRLHLHDSNI01 U009-U999 (BYTE-LENGTH/LENGTH OF from ED 4.0; SE 4.0 SP1/SP2, NE 5.0, MFE 3.0 lhdsni01 without them). ED 12.0 en fetched: RM/BS2000 DIALECT settings, sjz1742952238557 (compiling without DIALECT"RM": the list of behaviours it enables), rmz1742952253454 (call convention bit 10 = 1024: first parameter is the RETURNING item), BASED clause fhc1742953080646 new in 12.0. progress 40% = local + rocket docs read; web browser search, reference storing, docs, commit left.
- 2026-12-26 00:10 manual-researcher: browser search (Playwright MCP): Google 429 /sorry/, DuckDuckGo html+lite image challenge (not bypassed), duckduckgo.com empty, Bing cn no results / en off-topic; Yahoo! JAPAN worked (EN/JA/ZH queries): found the Fujitsu BS2000 COBOL85 V2.3 manuals (stored), VC 6.0 readme fix #26440, nothing naming the IBMCOMP subset flags. RM/COBOL UG 12 p.315 (BINARY-ALLOCATION 2/4/8/16), App. C p.462 (COMP digits 00h-09h, sign 0Ch/0Dh), LR 12 p.139 (SYNC even byte).
- 2026-12-26 00:15 manual-researcher: stored 27 ED 12.0 pages, 7 VC 11.0 ja pages, 2 Fujitsu PDFs (reference/README rows + 36 SHA256SUMS lines; outside claims but required by the brief); docs/evidence micro-focus.md + README.md en/zh/ja; one pointer sentence in diagrams.md en/zh/ja.
- 2026-12-26 00:17 manual-researcher: EC2 `cargo test --locked -p cobaltite-rules --test manual_pages` → 3/3 passed; EC2 dir w/t0592 deleted; commit cda76ccf9. progress 100% = all brief steps done.
- 2026-12-26 00:25 manual-researcher: review fixes (en/zh/ja): "most blockers" of RM (FILETYPE"21" formats not described); COMP"UNPACKED" row quotes zms1742952256573 in full (one digit per byte, trailing sign byte = RM UG 12 App. C layout), only byte values open; commit 35b59d94b; merged origin/main (docs/todo.md deleted) clean as 5d47c93a4. No build needed (no new page IDs).
## Result

Commit cda76ccf9 on t0592-dialect-rm-bs2000 (docs + reference rows only, no code).

Conclusion: both dialects are fully defined lists of directives (per-version table in docs/evidence/micro-focus.md#mf-dialect-rm-bs2000) and stay refused for now.
- RM: ED/VC 2.3 Update 1 and later only (HRCDRHCDIR2P); not in SE/NE. Lists: 2.3U1/U2 26 directives with ALIGN"4", 3.0-12.0 27 with ALIGN"4 FIXED" NOFASTINIT (GUID-FFB75D4D, byc1742952256386). The refusal reason (IBMCOMP subset, CALL internal flag) is mostly settled: call convention 1024 bit 10 "first parameter is always the RETURNING item" (HHMXCHMIXL19, rmz1742952253454) + sjz1742952238557/GUID-DE0AF376 (~45 behaviours that need DIALECT"RM"); binary sizes 2/4/8 without raising BINARY(n) length specifiers, SYNC per RM LR 12 p.139. Other blockers in the list: ASSIGN-PRINTER"" (now likely defined, sej1742953123279), COMP"UNPACKED" UDI016 (RM UG 12 App. C vs "display representation" of the 12.0 COMP page: to reconcile), DEFAULTCALLS"1024" (defined), FILETYPE"21"/IDXFORMAT"21" (status codes defined BKCGCGRMSCS003; RM file formats not described).
- BS2000/BS2000-OFFLOAD: SE 2.0 to 12.0; lists already in options.rs (T0401); 12.0 = 11.0 with Rocket names. Syntax chapter HRLHLHDSNI01 (U009-U999; BYTE-LENGTH and LENGTH OF in characters from ED 4.0; BASED clause in 12.0). Blocked by BS2000 (chapter), NOANS85 and ISO2002 (shared refusals, no manual), FLAG"BS2000"+FLAGAS"S" (UDI003), and for BS2000 also SWITCH-TYPE"3" (BS2000 add-on, not described; OFFLOAD uses SWITCH-TYPE"2").

Tests: manual_pages 3/3 (EC2). No compatibility-table change: no support changed. Docs: docs/{,zh/,ja/}evidence/micro-focus.md, docs/{,zh/,ja/}evidence/README.md, docs/{,zh/,ja/}dialects/compatibility-notes/diagrams.md (pointer); reference/README.md, reference/SHA256SUMS.

Proposed split (for the PM):
- R1 (S): DIALECT"RM" per version: refuse before 2.3U1 with "came with 2.3 Update 1" (as ACU), lists 2.3U1/U2 vs 3.0+, RM"ANSI" via the dialect without RM_ANSI_SETS; still refused until R2-R5.
- R2 (M): call convention 1024 (DEFAULTCALLS"1024", CALL-CONVENTION 1024, RETURNING/GIVING of any type, nonnumeric RETURNING in the header, CALL "SYSTEM"); rmz1742952253454, sjz1742952238557.
- R3 (M): RM binary storage: word sizes without raising BINARY(n), binary allocation override USAGE BINARY(n) n=1-16 (HRLHLHDRMF01U909), SYNC per RM LR 12 p.139; register a point if SYNC stays unclear.
- R4 (S-M): COMP"UNPACKED" (UDI016) decision with RM UG 12 App. C; ASSIGN-PRINTER"" from sej1742953123279.
- R5 (L): RM files: FILETYPE"21" status codes (BKCGCGRMSCS003), LOCK MODE AUTOMATIC/FILESHARE/RETRYLOCK and U924, RECORD DELIMITER, CODE-SET in SELECT, NO REWIND, REWRITE line sequential, OPEN retry lock rule; RM file formats stay refused.
- R6 (L): RM syntax and semantics of HRLHLHDRMF01 and sjz (device types, implicit key qualification and forward data-names, procedure-name = data-name, empty groups warning, MOVE alnum to numeric U917, STOP RUN literal, index 4 bytes, no subscript check); R6b (L, lower) RM ACCEPT/DISPLAY/CONTROL/pop-up windows/CRT STATUS conversion.
- B1 (L): the BS2000 chapter (grammar: ID DIVISION, paragraph order, KEY-YY, EXIT PERFORM, IS DYNAMIC, ADDR/BYTE-LENGTH functions, SORT of tables, NO LOCK placement, BASED at 12.0; runtime: BINARY vs COMP truncation U910, index range U012, READ AT END = NEXT, USE PERFORM, LENGTH OF in characters from 4.0). Even done, DIALECT"BS2000" stays refused while NOANS85, ISO2002 and FLAG"BS2000"/FLAGAS"S" are; so medium priority unless those are lifted. SWITCH-TYPE"3" stays refused.

Open: the flags of the IBMCOMP subset are not named anywhere (inferred from sjz + RM UG); RM file formats (FILETYPE"21") are not described; the BS2000 add-on is not described.

## Notes for others
- 2026-12-25 23:47 pm: dispatched (manual-researcher creates worktree t0592-dialect-rm-bs2000).
- 2026-12-26 00:20 pm: cda76ccf9; review dispatched; split R1-R6/B1 to become tasks.
- 2026-12-26 00:25 reviewer: review of cda76ccf9: PASS. Checked: 36 SHA256SUMS lines match the files in the main checkout's reference/ (sha256sum -c, 36/36 OK; reference/* is gitignored, so nothing over 2 MB is committed: the two Fujitsu PDFs, 2.1 and 2.3 MB, are on disk only); each stored page has a sources.tsv row; README rows give docs-be.rocketsoftware.com, amc.rocketsoftware.co.jp and bs2manuals.ts.fujitsu.com/download/manual/1135, 1136 (owner sites); cited IDs verified in stored files (HRCDRHCDIR2P x37, GUID-FFB75D4D x21, BYTE-LENGTH on HRLHLHDSNI01U905 from 4.0 only, ALIGN"4" without NOFASTINIT in 2.3U1/U2, ALIGN"4 FIXED"+NOFASTINIT in 3.0, quotes of rmz/sjz/byc/fhc/sej); pdftotext: no BYTE-LENGTH in the Fujitsu reference manual; en/zh/ja same structure (122 added lines each), anchors resolve, CJK spacing clean; no todo.md added; no code, no support claim, no compatibility-table change (correct: support unchanged). Non-blocking: (1) the lead of micro-focus.md#mf-dialect-rm-bs2000 says "the blockers of RM can be cleared from the manuals" while its own table says the FILETYPE"21" file formats are not described and COMP"UNPACKED" is only "perhaps": "most blockers" would be exact (en/zh/ja); (2) the COMP"UNPACKED" row quotes only "display representation" of zms1742952256573, whose next words are "one decimal digit per byte with a trailing sign byte if the data item is signed", the RM UG 12 App. C layout; only the byte values (00h-09h vs display digits) remain to reconcile; (3) GUID-6B17F40E (ED 2.2 U2) is a search hit, not stored: fine as a search record; (4) branch base 6fd56164c predates the T0578/T0579 merge: check at batch merge.
- 2026-12-26 00:24 pm: review PASS; two optional doc wording fixes + merge of main sent to author; then ready-to-merge (batch 276).
- 2026-12-26 00:26 pm: 35b59d94b+5d47c93a4 verified; ready-to-merge at 5d47c93a4 (batch 276).
- 2026-12-26 00:41 pm: will be merged through T0594 (which merges this branch).
- 2026-12-26 01:06 pm: merged in batch 276 (main a480da89b).
