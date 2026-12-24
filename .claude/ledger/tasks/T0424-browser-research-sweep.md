---
id: T0424
title: "Re-search recent 'not found' conclusions with a real browser (Google/Bing/DDG via Playwright)"
owner: manual-researcher
priority: high
size: M
estimate_h: 2.0
actual_min: 0
progress: 5
started: 2026-12-25 03:14
state: running
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0424-browser-research
branch: t0424-browser-research
depends:
updated: 2026-12-25 03:14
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
- 2026-12-25 03:14 → (open) manual-researcher

## Log

- 2026-12-25 pm: created from the user's message.
- 2026-12-25 03:14 manual-researcher: started; reading the prior search records (T0385, T0406/T0412, T0405, T0384, T0401, T0419).

## Result

## Notes for others
- 2026-12-25 03:14 pm: dispatched (npx/Playwright route; no Playwright MCP configured).
