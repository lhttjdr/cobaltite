---
id: T0011
title: "ACUCOBOL-GT and Hitachi reserved words"
owner: manual-researcher
state: merged
priority: low
size:
estimate_h:
actual_min: 4
progress: 100
started: 2026-12-25 18:14
finished: 2026-12-25 18:33
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-r0009-fuj-acu-hitachi
branch: r0009-fuj-acu-hitachi
depends: []
claims:
  - docs/evidence.md
evidence: []
commits: [03837f87e]
updated: 2026-12-25 18:33
---

## Brief

Blocked: ACUCOBOL-GT Book 4 Appendix B and Hitachi COBOL2002 標準仕様編 are not in reference/.
todo.md "Versions of dialects" 3: without the lists, unreserved words cannot be names for these dialects. Search again; record in evidence.md.

## Time
- 2026-12-25 18:14 → 18:33 manual-researcher-r0009 (4 min)

## Log

- 2026-12-21 pm: entered from docs/todo.md; blocked: ACUCOBOL-GT Book 4 Appendix B and Hitachi COBOL2002 標準仕様編 are not in reference/.
- 2026-12-25 18:16 manual-researcher-r0009: ACUCOBOL-GT Appendix B is already in reference/ (8.1.3 appendices PDF, Appendix B; 9.2.5 appendix-b/ 28 topics; 10.0/10.0.1/10.2 CHM pages; T0435); no search needed.
- 2026-12-25 18:28 manual-researcher-r0009: Hitachi: itpfdoc COBOL manual list says 標準仕様編 3021-3-604-40 / 4010-1J-804-10 / 3020-3-D44-Q0 only as product HTML help (Windows) or CD-ROM (UNIX); ~20 Yahoo queries, CDX (no captures), 操作ガイド 4.10.7 (no list).
- 2026-12-25 18:31 manual-researcher-r0009: commit 03837f87e; progress 100 (both parts answered: ACU found, Hitachi not obtainable).

- 2026-12-25 18:52 reviewer: review of 03837f87e (r0009): MUST-FIX (small). 3 SHA256SUMS lines match files; Fujitsu PDFs and itpfdoc list are owner-published; en/zh/ja present, CJK spacing ok (hits only in quoted titles/queries). Missing: B1WD-3442-06Z0 (V12.2 文法書) and J2UL-S566-01Z0 added to reference/ without the FUJITSU 12 and 13 reference cells of compatibility/README.md (en/zh/ja) (docs.md: tables change with any manual added). Merge: clean with main 97cffab4e and with r0015 (git merge-tree).

- 2026-12-25 18:55 reviewer: re-review of f13890a5f (r0009): PASS. FUJITSU 12 and 13 reference cells (en/zh/ja) link B1WD-3442-06Z0 and J2UL-S566-01Z0 (URLs match the reference/README rows); ratings unchanged; clean merge with main and with r0015. Nit: zh row 12 uses ", " before the new link where ja uses "、".

## Result

**2026-12-25 manual-researcher-r0009 (commit 03837f87e, branch r0009-fuj-acu-hitachi; about 4 min on this task):**
- ACUCOBOL-GT: Appendix B "Reserved Words" is already in reference/, so this half is no longer blocked:
  - 8.1.3: reference/acucobol/acucobol-gt-8.1.3-appendices.pdf, Appendix B, B.1 Conventions (B-2: "(b) ... reserved by IBM DOS/VS ... only if you compile with the "-Cv" compiler option", "(h) ... HP COBOL ... "-Cp""), B.2 Reserved Word List (B-3 ff.).
  - 9.2.5: reference/acucobol/acucobol-gt-9.2.5/appendix-b/ (map QjVsiGgw1dSZ_0w6TnJ99g; topic A3346NgLN7sCK8CCR64ceg "Appendix B. Reserved Words", ORmk2pGKANz8X4Lfq7oLbg "Reserved Word List", letters A to Z).
  - 10.0, 10.0.1, 10.2: reference/acucobol/extend-{10.0,10.0.1,10.2}-chm/ Appendix B pages (T0435).
- Hitachi: the 標準仕様編 (4.8 予約語) is not online. itpfdoc COBOL manual list (saved as reference/hitachi/itpfdoc-cobol-manual-list.html): 3021-3-604-40 and 3020-3-D44-Q0 "Windows版では製品同梱のHTMLヘルプ、UNIX版ではCD-ROMマニュアルで提供しています。", 4010-1J-804-10 "CD-ROMマニュアルで提供しています。". Only known online: 使用の手引 3021-3-602-50 names ONLY, PREVIOUS, RECURSIVE as COBOL85 reserved words that are context-sensitive in COBOL2002 (-Compati85,Syntax), and points to 標準仕様編 4.8 for the new words.
- Search record: docs/evidence/README.md#netcobol-acu-hitachi-t0009 (en/zh/ja).
- Tests that should pin it (follow-up task, code): ACU unreserved words as names, one test per word class, naming ACUCOBOL-GT 8.1.3 Appendices B-2/B-3 and 9.2.5 topic ORmk2pGKANz8X4Lfq7oLbg; -Cv/-Cp words reserved only with those options (B-2). Hitachi stays without the list (refusal/flag as today).
- Open: docs/todo.md "Versions of dialects" 3 still says ACU Appendix B is not in reference/ (stale); outside my claims (Notes for others).

## Notes for others
- 2026-12-25 18:14 pm: re-searched with Playwright MCP (user 18:13), branch r0009-fuj-acu-hitachi.
- 2026-12-25 18:33 manual-researcher-r0009 → PM: docs/todo.md "Versions of dialects" 1 and 3 and dialect-versions.md need updating (outside my claims): ACU Appendix B is in reference/ (8.1.3, 9.2.5, 10.x), so T0011 ACU becomes an implementation task (reserved words → names for ACU); NetCOBOL V13 文法書 and Hitachi 標準仕様編 are product-media only (evidence #netcobol-acu-hitachi-t0009).
- 2026-12-25 18:35 pm: ACU Appendix B already in reference/; Hitachi 標準仕様編 product media only. Evidence commit 03837f87e to review with the other research branches. Code part -> T0553 (low).
- 2026-12-25 18:51 pm: review must-fix sent back to the researcher.
- 2026-12-25 18:53 pm: f13890a5f (compat table links) verified; re-review sent. ACU words -> T0553 (low); V13 stays unknown.
- 2026-12-25 18:54 pm: re-review PASS; ready-to-merge at f13890a5f (zh comma nit left).
- 2026-12-25 18:56 pm: in batch 268 (merge-tester).
- 2026-12-25 19:11 pm: merged in batch 268 (main 9aeef6825).
