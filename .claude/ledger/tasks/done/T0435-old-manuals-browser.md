---
id: T0435
title: "Browser search (Playwright) for the missing language references"
owner: manual-researcher
priority: high
size: M
estimate_h: 2.0
actual_min: 45
progress: 100
state: merged
worktree: ../koopa-rs-t0435-old-manuals-browser
branch: t0435-old-manuals-browser
depends: []
claims: [new files under reference/; own rows/sections in reference/README.md, SHA256SUMS, docs/evidence/* (append-only, shared)]
commits: [2cea36d8f]
finished: 2026-12-25 05:41
updated: 2026-12-25 05:41
---

## Brief

Several versions have no Language Reference (or only fragments) in reference/. The earlier searches (2026-12-17/20) used curl, the Wayback CDX and WebSearch, never a browser. Search again with the Playwright MCP tools (mcp__playwright__browser_*), in this order:

1. Micro Focus (first): the Language References of levels 13–15 (Net Express 5.1 WrapPack 2 to 6.0 SP1, Server Express 5.1 WP2 to 6.0, Visual COBOL R1, Studio EE 6.0); levels 2–9 (MF COBOL/2, COBOL 3.x for UNIX/DOS/OS2, Workbench); COBOL 3.2 System Reference and any 3.2J/3.1J manual; the diagram images missing for OC 4.1, NE 3.0/3.1, SX 1.0/2.0/2.2, NE 4.0/5.0 (see docs/dialects/compatibility-notes/diagrams.md#micro-focus-diagrams).
2. Then: IBM Enterprise COBOL 3.x/4.1 and 6.5 Language References (IBM publishes PDFs openly; check ibm.com/docs and publibfp), ACUCOBOL-GT 9.0–10.2 reference manuals (Rocket/MF docs), Fujitsu NetCOBOL 13 language reference, Hitachi COBOL2002 標準仕様編.

How: Google, Bing, DuckDuckGo, Yahoo! JAPAN with site: filters (docs.rocketsoftware.com, amc.rocketsoftware.co.jp, supportline/microfocus, web.archive.org, bitsavers, archive.org, ibm.com, software.fujitsu.com, itdoc.hitachi.co.jp), in en/ja/zh; open the hits; walk amc support/manuals.asp and each mf-toc.html; try archive.org full-text search. No captcha bypassing: if an engine blocks, move on. Already searched and recorded: docs/evidence/micro-focus.md (lines ~33, 47, 68, 92, 106-111) and reference/README.md rows 138-143; do not repeat those exact URLs.

Done: every find saved to reference/ with a README row and SHA256SUMS line; every place searched recorded in docs/evidence/ (en, with zh/ja for changed paragraphs); a Result list per version: found (path) / not found (where searched). No code changes. Commit with the trailer `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`. No box needed.

## Time
- 2026-12-25 04:55 → 05:41 manual-researcher (45 min)

## Log

- 2026-12-25 04:55 pm: created after the user asked whether the missing versions were searched with Playwright (they were not).
- 2026-12-25 04:56 manual-researcher: started; reading earlier search records.
- 2026-12-25 05:02 manual-researcher: Playwright MCP: Google /sorry (429 captcha), DuckDuckGo duck captcha (html and JS), Bing returns unrelated results (poisoned); Yahoo! JAPAN works (batch fetch from its page). Found via Yahoo hit NE40/books/bkmc.pdf → NE40/books/bklr.pdf = Net Express 4.0 Language Reference ja, 741 pages, May 2003. progress 20 (MF first item partly).
- 2026-12-25 05:05 manual-researcher: amc support/manuals.asp lists Net Express 3.0 J (NE/books/*.pdf, 20) and 4.0 J (NE40/books/bk??.pdf, 16) and Server Express 2.0 J (SE/index.htm). Fetched NE/books/Language_Reference.pdf (678 p) + Additional_Topics (171 p). SE/books Language Reference crawled: same bytes as SE22 (659 of 662 files; 3 nav gifs differ) -> not kept.
- 2026-12-25 05:10 manual-researcher: docs.rocketsoftware.com search API: ACUCOBOL-GT extend V9.2.5 map QjVsiGgw1dSZ_0w6TnJ99g; Reference Manual 266 topics + App B (28) + App F (47) fetched. IBM publibfp igy3lr00 (3.1 SC27-1408-00), igy3lr20 (3.3 SC27-1408-02), igy5lr11 (5.1.1 SC14-7381-02) answer 200, fetched. progress 55.
- 2026-12-25 05:20 manual-researcher: Fujitsu V13 COBOL文法書 not on web (V13 manuals are in-product online manuals per B1WD-3696/3695); kept B1WD-3695 V13.0.0 リリース情報. IBM 6.5 English: www.ibm.com 403 to the browser; not bypassed. Hitachi 標準仕様編: nothing.
- 2026-12-25 05:30 manual-researcher: Wayback CHMs extend_10/1001/1020 (cut at 5 MiB): hh.exe -decompile gives all 239 BKRF Reference Manual pages whole in each; 1010 cut at 1 MiB (no BKRF). progress 85.
- 2026-12-25 05:40 manual-researcher: saved to main reference/ store; 7 README rows; 1233 SHA256SUMS lines (verified); evidence section #browser-search-t0435 en/zh/ja; reverted my edit of the shared "Looked for and not found" paragraph after the claim was narrowed to append-only. Commit 2cea36d8f. progress 100.

## Result
Commit 2cea36d8f in t0435-old-manuals-browser (reference/README.md 7 rows, reference/SHA256SUMS +1233 lines, docs/{,zh/,ja/}evidence/README.md section `browser-search-t0435`). Files are in the main checkout's reference/ store (gitignored). No code, no tests (evidence folder and reference/README are not scanned by manual_pages).

Per version:
- MF levels 13-15 (NE 5.1 WP2-6.0 SP1, SX 5.1 WP2-6.0, VC R1, Studio EE 6.0): not found (Yahoo! JAPAN, amc manuals.asp + folder probes, docs.rocketsoftware maps/search API, Wayback).
- MF levels 2-9 (COBOL/2, COBOL 3.x, Workbench): not found (Yahoo en/ja/zh, archive.org advanced search: lending-library only, bitsavers none).
- MF COBOL 3.2 System Reference, 3.2J/3.1J: not found.
- MF NE 3.0 diagrams: found, reference/micro-focus/net-express-3.0-ja/Language_Reference.pdf (+ Additional_Topics) (Japanese 3.0 J, diagrams in the PDF).
- MF NE 4.0 diagrams: found, reference/micro-focus/net-express-4.0-ja/bklr.pdf (Japanese 4.0 J, 741 p).
- MF SX 2.0 diagrams: amc SE/ (2.0 J) Language Reference is byte-identical to SE22 (server-express-2.2-ja, already here); no new pictures.
- MF OC 4.1, NE 3.1, SX 1.0, SX 2.2 SP1 English, NE 5.0 pictures: not found.
- IBM 3.1: found, reference/ibm/enterprise-cobol-3.1-language-reference-sc27-1408-00.pdf. IBM 3.3: found, reference/ibm/enterprise-cobol-3.3-language-reference-sc27-1408-02.pdf. IBM 5.1.1: found, reference/ibm/enterprise-cobol-5.1.1-language-reference-sc14-7381-02.pdf. IBM 4.1: already here. IBM 6.5 English: not found (www.ibm.com 403 to the browser, no Wayback capture).
- ACU 9.2.5: found, reference/acucobol/acucobol-gt-9.2.5/{reference-manual,appendix-b,appendix-f}/. ACU 10.0, 10.0.1, 10.2: found (Reference Manual pages whole from truncated CHMs), reference/acucobol/extend-{10.0,10.0.1,10.2}-chm/. ACU 9.0, 9.1, 9.2.0-9.2.4, 10.1: not found.
- Fujitsu NetCOBOL 13 COBOL文法書: not found (in-product only); release info kept as reference/fujitsu/b1wd-3695-01z0.pdf.
- Hitachi 標準仕様編: not found.

## Notes for others
- 2026-12-25 05:38 pm: claim narrowed: README/SHA256SUMS/evidence are shared append-only files (T0420, T0430, T0426, T0433 also add sections).
- 2026-12-25 05:41 manual-researcher: for the PM (outside my append-only claim): (1) the shared paragraph "Looked for and not found" in reference/README.md (line ~481) is now stale: IBM 3.1 and 3.3 and 5.1.1, ACU 9.2.5/10.0/10.0.1/10.2, NE 3.0 J/4.0 J are found; (2) docs/dialects/compatibility/README.md (en/zh/ja) rows for IBM 3.x, ACUCOBOL-GT, MF NE 3.0/4.0 and Fujitsu 13 need the new sources (docs.md rule: same commit as a manual added) and docs/dialects/compatibility-notes/diagrams.md#micro-focus-diagrams (NE 3.0/4.0 diagrams now in Japanese PDFs; SX 2.0 J = SX 2.2 J). Not edited: not in my claims.
- 2026-12-25 05:41 pm: 2cea36d8f checked (5 files, +1414, clean, trailer ok). Research only; ready-to-merge. Follow-ups T0437 (docs tables) and T0438-T0439 (transcribe new books).
- 2026-12-25 06:43 pm: merged in batch 248 (main f863807b4), moved to done.
