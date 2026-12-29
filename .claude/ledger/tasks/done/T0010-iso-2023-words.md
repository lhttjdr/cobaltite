---
id: T0010
title: "ISO 2023: reserved words and marks"
owner: manual-researcher
state: merged
priority: low
size:
estimate_h:
actual_min: 7
progress: 100
started: 2026-12-25 18:14
finished:
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-r0015-versions-iso
branch: r0015-versions-iso
depends: []
claims:
evidence: []
commits: [5ebd6c7f3]
updated: 2026-12-29 12:48
---

## Brief

Blocked: needs the text of ISO/IEC 1989:2023 (only lists of new features are here).
todo.md "Versions of dialects" 2.

## Time
- 2026-12-25 18:14 → 18:46 manual-researcher (7 min, shared with the other tasks of this session)

## Log

- 2026-12-21 pm: entered from docs/todo.md; blocked: needs the text of ISO/IEC 1989:2023 (only lists of new features are here).
- 2026-12-25 18:46 manual-researcher: searched again (Yahoo! JAPAN ~55 queries en/ja/zh; Google 429, DDG captcha, Bing irrelevant; iso.org OBP and ANSI webstore Cloudflare; JISC down; SC22 open ends 2010; WG4/J4 archives end 2014). No open text of 1989:2023. Found only a feature list (COBOL Consortium, Takagi). Committed 5ebd6c7f3; progress 100 of the search, task stays blocked
- 2026-12-29 12:48 PM: closed, in main with 5ebd6c7f3. Left: none that can be done: no open text of ISO/IEC 1989:2023.

## Result

- Commit 5ebd6c7f3 (branch r0015-versions-iso), search record docs/evidence/README.md#versions-and-iso-t0015 (en/zh/ja).
- Conclusion: no openly published text of ISO/IEC 1989:2023 exists that we could reach; the reserved words and marks of 2023 stay unknown. Still blocked.
- Found (not the standard): COBOL コンソーシアム "2023年版COBOL国際規格の新機能の概要" (W. Takagi, WG4 convener; reference/iso/cobol-consortium-2023-new-features.html): 19 features after the Foreword list, without functions and directives; names B-XOR, B-SHIFT-L/R/LC/RC, 63-char words, CONTINUE seconds, DELETE FILE, EC-I-O-WARNING, PERFORM UNTIL EXIT, line sequential files, SUPPRESS WHEN, COMMIT/ROLLBACK, USAGE NO SIGN, EDITING in PICTURE, TYPEDEF EXTERNAL. It does not say which words are reserved.
- JIS: JIS X 3002:2024 follows ISO 2014 (ITSCJ report 2021), not 2023. JISC browse service stopped (502), so not checkable. kikakurui.com/jis.eomec.com copies are not the owner's: not used.
- ISO/IEC DIS 1989 (iso.org 87736) is a further edition under way.
- For 2014 (bonus): ISO/IEC FCD 1989 FCD 1.0 of 2010 (SC22 N4561, open-std.org): reserved words 8.9 identical to CD 1.2 2009.

- 2026-12-25 18:14 manual-researcher: started re-search (Playwright MCP); ISO part only of T0039

## Notes for others
- 2026-12-25 18:14 pm: re-searched with Playwright MCP (user 18:13), branch r0015-versions-iso.
- 2026-12-25 18:47 pm: blocked: no open text of ISO 1989:2023 (only a 19-feature list); JIS X 3002:2024 follows 2014.
