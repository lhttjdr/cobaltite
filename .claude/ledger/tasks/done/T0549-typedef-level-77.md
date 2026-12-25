---
id: T0549
title: "Research: TYPEDEF at level 77 (manual example sample.cpy vs syntax rule HRLHLHPDF40P)"
owner: manual-researcher
priority: high
size: S
estimate_h: 0.5
actual_min: 12
progress: 100
state: merged
worktree:
branch:
depends:
updated: 2026-12-25 17:44
claims: docs/evidence/README.md (one section), reference/ (new pages)
---

## Brief

The MF manual's own call-prototype example sample.cpy (HRLHLHEXAM02 for English 2.1 and 3.0–11.0, HRLHLHEXAM01 for Japanese 2.1–2.3U2) writes TYPEDEF at level 77. The syntax rule of HRLHLHPDF40P allows TYPEDEF only at level 01. build.rs reports TYPES_TYPEDEF_LEVEL, so check gives 2 errors on the manual's example.

Find out which one wins, for each MF version:
- Other versions of the TYPEDEF clause page: Server Express 4.0 SP2, Net Express, the Japanese Visual COBOL / COBOL Server 2.x on amc.rocketsoftware.co.jp, the 3.x–11.0 docs on docs.rocketsoftware.com.
- A COBCH compiler message about the TYPEDEF level, with its text and severity. This is the same approach as T0531 (tasks/done/T0531-*.md): the example plus a message.
- Other examples that use level-77 TYPEDEF.
- Search with WebSearch and with Playwright (Google, Bing, DuckDuckGo) in English and Japanese.

Store the pages found in reference/ (README row and SHA256SUMS line). Record every place searched in docs/evidence/README.md. Do not change code.

Result: the conclusion per version range with page IDs, and a proposal (accept from level X, accept with a flag, or stay refused). The PM rules on it.

## Time
- 2026-12-25 17:32 → 17:44 manual-researcher (12 min)

## Log

- 2026-12-25 17:32 pm: created from T0505's report.

- 2026-12-25 17:38 manual-researcher: local reference/: rule 01-only in COBOL 3.2 LR (HP MPE/iX reprint, 1994) through VC/ED 12.0 (HRLHLHPDF40P, HRLHLHPDF402, 12.0 qo51SC5ugeFXC~jy9tmaWQ); level-77 TYPEDEF in h2cpy output since COBOL 3.2 Additional Topics/User Guide, OC 4.1 and SE 2.0/4.0 SP2 prh2cp.htm, LR example sample.cpy NE 5.0 to 12.0 (E0xhRPhdpL~1Y3O2QRXHuw). COBCH 12.0: no message ties TYPEDEF to a level (0696, 0756, 1551, 1874, 1888, 2405 read; 0206/0344 generic 01-or-77). progress 50% (local done, web searches left).

- 2026-12-25 17:42 manual-researcher: web: WebSearch 5 queries en/ja; Playwright Google 429, DuckDuckGo captcha, Bing unrelated, Yahoo! JAPAN found HRLHLHEXAM01 prose and Fujitsu JMN1693I-S. Saved 11 COBCH pages; evidence section in en/zh/ja. progress 100%.

## Result

**Conclusion (all MF versions, COBOL 3.2 of 1994 to 12.0): the manuals contradict themselves, unchanged in every version; no later or more specific page settles it.**

- Rule, level 01 only: HRLHLHPDF40P and HRLHLHPDF402 (VC/ED 2.1-11.0 en/ja), 12.0 en qo51SC5ugeFXC~jy9tmaWQ and Tfjic764VsGVq1VCOQiEog, 11.0 en 4vTyLBh3YcG8IdJmgCZvbQ, NE 5.0 lhpdf40p.htm, lrpdf4.htm of NE 3.0-4.0, SE 1.0/2.0, OC 4.1, COBOL 3.2 LR p. 33 and 37 (HP MPE/iX reprint). "The TYPEDEF clause can be specified only in data description entries whose level-number is 01."
- Level 77, deliberate and explained: sample.cpy of the call-prototype example, HRLHLHEXAM02 (en 2.1, ja 3.0-11.0), HRLHLHEXAM01 (ja 2.1-2.3U2), 12.0 en E0xhRPhdpL~1Y3O2QRXHuw, lhexam02.htm (NE 5.0, SE 4.0 SP2, MX 3.0), COBOL 3.2 Additional Topics p. 51: "Level 77s that map all the basic C data types to COBOL typedefs" (ja: 「C の基本的なデータ型を COBOL の型定義にマッピングするレベル 77 のデータ項目」); the edited copy keeps four 77 typedefs.
- Level 77 as documented output of the supplied tool h2cpy: prh2cp.htm of OC 4.1, SE 2.0 and SE 4.0 SP2 ("general COBOL typedefs that correspond to equivalent C data types": 77 char ... is typedef, etc.); COBOL 3.2 User Guide p. 60 (Motif MainW.cpy: 77 data-pointer pointer is typedef). The modern h2cpy pages (VC 11.0 HHUI*) no longer print the generic list, and show only level-01 typedefs.
- No COBCH message on the TYPEDEF level: of 1929 COBCH titles (12.0 toc.json) six name TYPEDEF (0696, 0756, 1551, 1874, 1888, 2405), none about the level; the level messages 0206, 0219, 0225, 0298, 0344 do not name TYPEDEF (all 11 now in reference/micro-focus/vcedmessages-12.0-en/). Fujitsu NetCOBOL has JMN1693I-S for exactly this (01 only); MF has no counterpart. Unlike T0531 there is no message to settle it.

**Proposal (PM rules):** accept TYPEDEF at level 77 (elementary items, as the examples use) in every MF version that has TYPEDEF, treating it like level 01 (no storage, usable as USAGE typedef-name); keep TYPES_TYPEDEF_LEVEL for levels 02-49 (and 66/88, which cannot carry it anyway). Basis: the example states level 77 on purpose in prose, and MF own tool h2cpy is documented to generate level-77 typedefs that the compiler must take (since COBOL 3.2). If the PM prefers strictness: register a UB point (refuse by default, unguaranteed accept with a warning naming HRLHLHPDF40P vs HRLHLHEXAM02/prh2cp.htm); a measured source does not exist (MF only).

**Tests that should pin it (follow-up, not done here):** a dialects/semantics test such as micro_focus_typedef_at_level_77_hrlhlhexam02 checking the sample.cpy of HRLHLHEXAM02 (and the ja HRLHLHEXAM01 levels) checks with 0 errors at the MF levels, naming HRLHLHEXAM02, HRLHLHEXAM01 and prh2cp.htm (SE 4.0 SP2); a test that TYPEDEF at level 05 is still refused with TYPES_TYPEDEF_LEVEL naming HRLHLHPDF40P; if the UB route is taken, the refusal at the default and the warning at unguaranteed, both on sample.cpy.

**Files (uncommitted, main checkout; no commit was asked for):** docs/evidence/README.md, docs/zh/evidence/README.md, docs/ja/evidence/README.md (section mf-typedef-level-77; zh/ja added for the three-language rule though claims named only en); reference/README.md (one row), reference/SHA256SUMS (11 lines), reference/micro-focus/vcedmessages-12.0-en/ (11 pages, sources.tsv). No code changed.

## Notes for others
- 2026-12-25 17:45 pm: PM ruling: accept level-77 TYPEDEF (elementary) in every MF version, as level 01; 02-49 stay refused. Evidence moved to branch t0550-typedef-77 (227bd4f30 amended) from the main checkout. Implementation T0550.
