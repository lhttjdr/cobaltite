---
id: T0424
title: "Re-search recent 'not found' conclusions with a real browser (Google/Bing/DDG via Playwright)"
owner: manual-researcher
priority: high
size: M
estimate_h: 2.0
actual_min: 34
progress: 100
started: 2026-12-25 03:14
finished: 2026-12-25 03:48
state: merged
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0424-browser-research
branch: t0424-browser-research
depends:
updated: 2026-12-25 03:48
commits: [1372eb298]
claims: docs/evidence/micro-focus.md, docs/evidence/sql.md (append-only records), reference/
---

## Brief

User 2026-12-25: WebSearch did not find all the references; use Playwright with Google etc. Re-run the searches behind recent "searched, not found" conclusions with a headless browser (cached Chromium in ~/AppData/Local/ms-playwright; `npx -y playwright` in a scratch folder), Google/Bing/DuckDuckGo, en/ja/zh, site: filters, and by walking amc.rocketsoftware.co.jp support/manuals.asp and each edition's mf-toc.html. Priority order:
1. MF 2.3J NCHAR conversion table and NCHAR"1" rules (T0385, tasks/done).
2. What the MF compiler does with a parenthesized alphanumeric operand / STRING INTO numeric (T0406/T0412).
3. Pro*COBOL tab inside EXEC SQL (T0405), CHAR binding of PL/SQL host tables (T0384).
4. MF DIALECT lists for levels 13–15 (T0401), COBCPY/COPYPATH order (T0419 is running: send findings as a note, do not edit its files).
For each: new page found → save to reference/ (README row + SHA256SUMS line), cite page ID, and state whether it changes the conclusion; else append the queries/engines/date to the search record. Do not change code. Report which conclusions change.

## Time
- 2026-12-25 03:14 → 03:48 manual-researcher (34 min)

## Log

- 2026-12-25 pm: created from the user's message.
- 2026-12-25 03:14 manual-researcher: started; reading the prior search records (T0385, T0406/T0412, T0405, T0384, T0401, T0419).
- 2026-12-25 03:35 manual-researcher (time corrected at 03:48; first written as 03:55 by mistake): Playwright 1.66.1 in scratch with cached chromium-1255: Google, Brave, Mojeek answer a captcha, Bing gives unrelated results to the headless client; DuckDuckGo (html) and Yahoo! JAPAN (Google index) answer. 46 queries x 2 engines (q1-q4). New: AMC FAQ (support.amc.rocketsoftware.co.jp amc_faqpublic.aspx, 190 entries: SX03005 COPY search order with COBCPY, CB05002/VC02020 Japanese cobol.dir = CURRENCY-SIGN"92" NCHAR"2", VC02017 source via iconv); AMC white paper VC_compatibility_nxsx_vc8.0.pdf (item 6.1-2: quoted all-DBCS literal taken as DBCS literal was a defect fixed in Visual COBOL); REUZE 6.0d directive book (rhcdir*, DIALECT lists rhcdirb0-bc) live on microfocus.com; Pro*COBOL 8.0.3 guide A54659-01 (Wayback of UMBC). progress 45% (topics searched 4/4, saving+records pending).
- 2026-12-25 03:47 manual-researcher: saved to main reference/ (gitignored): reuze-developer-6.0d/t0424 (304 rhcdir pages; DIALECT lists b0-bc = ED 2.1 HRCDRHCDIRB0-BC for 12/12 shared, plus DOSVS b4), other-books/t0424/amc-faq (190 + 6 indexes), VC_compatibility_nxsx_vc8.0.pdf, search scripts/results, oracle/pro-cobol-8.0.3-programmers-guide (18 pages); README rows + 533 SHA256SUMS lines; records en/zh/ja in docs/evidence/micro-focus.md#mf-browser-search-t0424 and sql.md#procobol-browser-search-t0424. Committed 1372eb298. DDG also captcha at query 93; KB KM000037005 behind login, Wayback copy empty; Studio EE 6.0 SP2 WS2 web help 444, Wayback only index.html. manual_pages not needed (evidence/ excluded). progress 100%.

## Result
Commit 1372eb298 in t0424-browser-research (docs/evidence en/zh/ja + reference/README.md + SHA256SUMS; no code). Engines: DuckDuckGo html + Yahoo! JAPAN usable; Google/Brave/Mojeek captcha, Bing unrelated results; no captcha bypass.

Conclusions that may change (PM decision, new task needed; no code touched):
1. NCHAR literal at levels 16-18 (national-dbcs.md, test nchar2_value_by_version_hrlhlhedbc01_s012): AMC white paper "Visual COBOL アプリケーション互換性ガイド" (2025-12-11) 6.1 item 2 calls the reading of a quoted all-DBCS literal (no N/G) as a DBCS literal a defect "Visual COBOL で修正されました"; example IF A-WK = "あいう" true in VC (SBCS padding), false in old products (DBCS padding). If followed: alphanumeric from VC 2.1 on (HRLHLHDBCS01S015 agrees from 3.0), NCHAR-literal reading only up to level 15. Pin with a test naming the white paper section 6.1-2.
2. DIALECT"MF"/"ANS85" refused below 16 (T0401/T0420, DIALECT_LISTS_BEFORE_16 says no book of 13-15): REUZE Developer 6.0d (2009) rhcdir2p/rhcdirb0-bc are a directive book of that era; its 12 lists shared with ED 2.1 are word-for-word equal; DOSVS list rhcdirb4 too. Caveat: its MF page rhcdir4e names levels 1-12 only (default MF"12"), while its lhares01 goes to MF14. Tests would cite rhcdirb7/rhcdirb0.
Unchanged: NCHAR SBCS->DBCS table and NCHAR"1" (still none; AMC FAQ VC02020 says compiler/runtime use OS functions for multibyte checks/conversions); paren operand / STRING INTO numeric (nothing new); Pro*COBOL tab and CHAR bind of host tables (8.0.3 guide A54659-01 silent too).
Found on the way: Japanese install cobol.dir = CURRENCY-SIGN"92" NCHAR"2" (FAQ CB05002, VC02020) - relevant to T0414 default-$ and to the downstream 2.3J setup; VC02017 source converted to Unicode via OS iconv; white paper: source converted to UTF-8 with 256-byte lines (COBCH1744).
Note: adding the 8.0.3 guide may need a Pro*COBOL row in docs/dialects/compatibility/README.md (outside my claims).

- 2026-12-25 03:14 pm: dispatched (npx/Playwright route; no Playwright MCP configured).
- 2026-12-25 03:49 pm: verified 1372eb298 (docs+reference only); ready-to-merge. Decisions: item 1 → T0428 (follow AMC white paper 6.1-2: quoted DBCS literal is alphanumeric from VC 2.1); item 2 → T0420 (REUZE 6.0d lists); 8.0.3 compatibility row → T0421.
- 2026-12-25 03:59 pm: merged in batch 245, main 2293a7260 (3279 passed, golden 3/3, NIST same, oracle 84, mq 21).
