---
id: T0009
title: "NetCOBOL V13: reserved words and grammar marks"
owner: manual-researcher
state: merged
priority: low
size:
estimate_h:
actual_min: 11
progress: 100
started: 2026-12-25 18:14
finished:
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-r0009-fuj-acu-hitachi
branch: r0009-fuj-acu-hitachi
depends: []
claims:
  - docs/evidence.md
evidence: []
commits: [03837f87e, f13890a5f]
updated: 2026-12-29 12:48
---

## Brief

Blocked: the V13 Language Reference (COBOL文法書, cobwr32.pdf) was not found online.
todo.md "Versions of dialects" 1. Search again (other mirrors, release notes); then grammar marks per dialect-versions.md.

## Time
- 2026-12-25 18:14 → 18:33 manual-researcher-r0009 (9 min)
- 2026-12-25 18:52 → 18:52 manual-researcher-r0009 (2 min)

## Log

- 2026-12-21 pm: entered from docs/todo.md; blocked: the V13 Language Reference (COBOL文法書, cobwr32.pdf) was not found online.
- 2026-12-25 18:20 manual-researcher-r0009: Yahoo! JAPAN (~22 NetCOBOL queries), Bing/Google/DDG tried (junk/captchas); probes of resources.global.fujitsu b1wd-3439..3444, 3680..3730, j2ul-2295..2325.
- 2026-12-25 18:25 manual-researcher-r0009: found J2UL-S566-01Z0 3.1 (V13 manuals incl. "COBOL 文法書 (cobrxl.pdf)" only as PDFs on the product CD-ROM); newest online 文法書 is V12.2 B1WD-3442-06Z0 (May 2020); V13 release info table 1.2 lists no language item.
- 2026-12-25 18:31 manual-researcher-r0009: commit 03837f87e (evidence en/zh/ja section netcobol-acu-hitachi-t0009, reference README rows, SHA256SUMS); progress 100 (all search steps of the brief done; source not obtainable).
- 2026-12-25 18:52 manual-researcher-r0009: review fix: FUJITSU 12/13 rows of docs/{,zh/,ja/}dialects/compatibility/README.md now link B1WD-3442-06Z0 and J2UL-S566-01Z0 (no rating change); commit f13890a5f.
- 2026-12-29 12:48 PM: closed, in main with 03837f87e, f13890a5f. Left: none that can be done: the V13 language reference exists only on the product media.

## Result

**2026-12-25 manual-researcher-r0009 (commit 03837f87e, branch r0009-fuj-acu-hitachi; time: this session 18:14-18:33, about 9 min on this task):**
- Conclusion: the NetCOBOL V13 COBOL文法書 is not published online. Fujitsu says so: J2UL-S566-01Z0 (V13.0.0 EE Linux(64) ソフトウェア説明書, July 2023) 3.1 puts "NetCOBOL V13.0 COBOL 文法書 (cobrxl.pdf)" only as PDF on the product CD-ROM; B1WD-3696-01Z0 (Windows, Feb 2026) says the V13 manuals are online manuals read in the product. (The file name is cobrxl.pdf on Linux; cobwr32.pdf was the Windows name searched before.)
- Newest 文法書 online: NetCOBOL V12.2 COBOL文法書 B1WD-3442-06Z0 (May 2020), saved as reference/fujitsu/b1wd-3442-06z0.pdf (editions -01 to -05 also online, not kept).
- Indirect: V13 release information B1WD-3695-01Z0 table 1.2 lists only Studio/SSH/WINCBI items, none with a COBOL文法書 place; nothing says reserved words were added. This is not proof (dialect-versions.md already says so).
- Search record: docs/evidence/README.md#netcobol-acu-hitachi-t0009 (en/zh/ja).
- Tests: none (no code or rule change). If the PM decides V13 = V12.2 words, a test would name B1WD-3442-06Z0 and B1WD-3695-01Z0 table 1.2.
- Open: the 文法書 itself (product media only). docs/todo.md "Versions of dialects" 1 should name J2UL-S566 3.1 as the reason; outside my claims (Notes for others).

## Notes for others
- 2026-12-25 18:14 pm: re-searched with Playwright MCP (user 18:13), branch r0009-fuj-acu-hitachi.
- 2026-12-25 18:33 manual-researcher-r0009 → PM: docs/todo.md "Versions of dialects" 1 and 3 and dialect-versions.md need updating (outside my claims): ACU Appendix B is in reference/ (8.1.3, 9.2.5, 10.x), so T0011 ACU becomes an implementation task (reserved words → names for ACU); NetCOBOL V13 文法書 and Hitachi 標準仕様編 are product-media only (evidence #netcobol-acu-hitachi-t0009).
- 2026-12-25 18:35 pm: blocked for good: V13 文法書 ships only on product media (J2UL-S566-01Z0 3.1). PM: V13 stays unknown (no V12.2 assumption). Evidence 03837f87e (r0009).
