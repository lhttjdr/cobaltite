---
id: T0435
title: "Browser search (Playwright) for the missing language references"
owner: manual-researcher
priority: high
size: M
estimate_h: 2.0
actual_min: 0
progress: 0
state: running
worktree: ../koopa-rs-t0435-old-manuals-browser
branch: t0435-old-manuals-browser
depends: []
claims: [reference/**, docs/evidence/**, docs/*/evidence/**]
---

## Brief

Several versions have no Language Reference (or only fragments) in reference/. The earlier searches (2026-12-17/20) used curl, the Wayback CDX and WebSearch, never a browser. Search again with the Playwright MCP tools (mcp__playwright__browser_*), in this order:

1. Micro Focus (first): the Language References of levels 13–15 (Net Express 5.1 WrapPack 2 to 6.0 SP1, Server Express 5.1 WP2 to 6.0, Visual COBOL R1, Studio EE 6.0); levels 2–9 (MF COBOL/2, COBOL 3.x for UNIX/DOS/OS2, Workbench); COBOL 3.2 System Reference and any 3.2J/3.1J manual; the diagram images missing for OC 4.1, NE 3.0/3.1, SX 1.0/2.0/2.2, NE 4.0/5.0 (see docs/dialects/compatibility-notes/diagrams.md#micro-focus-diagrams).
2. Then: IBM Enterprise COBOL 3.x/4.1 and 6.5 Language References (IBM publishes PDFs openly; check ibm.com/docs and publibfp), ACUCOBOL-GT 9.0–10.2 reference manuals (Rocket/MF docs), Fujitsu NetCOBOL 13 language reference, Hitachi COBOL2002 標準仕様編.

How: Google, Bing, DuckDuckGo, Yahoo! JAPAN with site: filters (docs.rocketsoftware.com, amc.rocketsoftware.co.jp, supportline/microfocus, web.archive.org, bitsavers, archive.org, ibm.com, software.fujitsu.com, itdoc.hitachi.co.jp), in en/ja/zh; open the hits; walk amc support/manuals.asp and each mf-toc.html; try archive.org full-text search. No captcha bypassing: if an engine blocks, move on. Already searched and recorded: docs/evidence/micro-focus.md (lines ~33, 47, 68, 92, 106-111) and reference/README.md rows 138-143; do not repeat those exact URLs.

Done: every find saved to reference/ with a README row and SHA256SUMS line; every place searched recorded in docs/evidence/ (en, with zh/ja for changed paragraphs); a Result list per version: found (path) / not found (where searched). No code changes. Commit with the trailer `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`. No box needed.

## Time
- 2026-12-25 04:55 → (open) manual-researcher

## Log

- 2026-12-25 04:55 pm: created after the user asked whether the missing versions were searched with Playwright (they were not).
- 2026-12-25 04:56 manual-researcher: started; reading earlier search records.
- 2026-12-25 05:02 manual-researcher: Playwright MCP: Google /sorry (429 captcha), DuckDuckGo duck captcha (html and JS), Bing returns unrelated results (poisoned); Yahoo! JAPAN works (batch fetch from its page). Found via Yahoo hit NE40/books/bkmc.pdf → NE40/books/bklr.pdf = Net Express 4.0 Language Reference ja, 741 pages, May 2003. progress 20 (MF first item partly).

## Result

## Notes for others
