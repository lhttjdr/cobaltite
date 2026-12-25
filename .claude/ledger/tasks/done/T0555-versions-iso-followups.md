---
id: T0555
title: "Use the T0009/T0015 sources: dialect-versions.md and todo, ISO 1985/2014 function lists, version tests"
owner: docs-writer
priority: low
size: M
estimate_h: 1
actual_min: 7
progress: 100
state: merged
worktree: ../koopa-rs-t0555-versions-followups
branch: t0555-versions-followups
depends: T0011 T0015
claims: docs/dialects/dialect-versions.md (en/zh/ja, lines 109/120/133/137/138), docs/todo.md "Versions of dialects" items 1, 3, 5, ISO function tables
commits: [c70252ba0]
updated: 2026-12-25 19:19
---

## Brief

After r0009-fuj-acu-hitachi (03837f87e) and r0015-versions-iso (5ebd6c7f3) merge. The evidence sections are netcobol-acu-hitachi-t0009 and versions-and-iso-t0015.

1. Update docs/dialects/dialect-versions.md: lines 109, 120, 133, 137 and 138, plus whatever T0009 found, in en/zh/ja. Update todo.md "Versions of dialects" items 1, 3 and 5. Delete handled items and move their conclusions into the docs.
2. Tests the researchers proposed (hand them to an engineer if code is needed):
   - ILE V6R1 Appendix E p. 637: COMP-5 not supported.
   - ACU 10.1.1 and 10.2.1: no syntax change.
   - Hitachi edition functions: 付録D GD450588 and 付録C GD450576.
   - ISO 1985 functions: X3.23a sections 2.5–2.46.
   - ISO 2014 functions: N4561 clause 15.
3. NonStop reserved words: a word-level diff of the 2010 and 2018 editions. pdftotext breaks hyphenated words in the 2018 edition.

## Time
- 2026-12-25 19:12 → 19:19 docs-writer (7 min)

## Log
- 2026-12-25 19:12 docs-writer: started in worktree koopa-rs-t0555-versions-followups (main 9aeef6825).
- 2026-12-25 19:17 docs-writer: read evidence sections netcobol-acu-hitachi-t0009 and versions-and-iso-t0015, T0009/T0011/T0015 Results, and the Hitachi HTML histories (GD450588, GD450576, GD450003, GD450002) in reference/hitachi to check the facts.
- 2026-12-25 19:17 docs-writer: commit c70252ba0: dialect-versions.md en/zh/ja (ISO, ACU and Fujitsu rows; ILE; ACU 10.1.1/10.2.1; Hitachi; NonStop; ACU INITIALIZE line) and todo.md items 1, 3, 5. progress 100 (all goal items done). Nothing run (docs only).

- 2026-12-25 19:33 reviewer: review of c70252ba0+4777a6478: MUST-FIX (small). Counts verified with pdftotext: N4561 clause 15 = 87 headings 15.7-15.93, names identical to the test list; FIPS 21-3 TOC 2.5-2.46 = 42, identical (OCR noise only). Old refusal texts appear nowhere else (git grep); no Java or golden copies. en/zh/ja equal (22 added lines each in dialect-versions). ILE V6R1: only manual facts, stated as not used for versions, OK. Must-fix: dialect-versions.md (en/zh/ja) Hitachi bullet says tests pin that the formats the histories add are in 04-70, but hitachi_syntax_by_edition_gd450576_gd450588 checks only lr190a, lr71a, lr492b; dynamic-length elementary items (lists c22, lr433t1) and Japanese group items (03-01/03-02) are not checked. Extend the test or narrow the sentence. Nits: todo.md T0038 item ends with a resolved clause ("COBOL 1985 has the text of its amendment, FIPS PUB 21-3"); item 5 still says "T0015 for the others".

- 2026-12-25 19:37 reviewer: re-review of 0c0dc6cee: PASS. lr433t1, lr433t2, lr435t1 (c22) and lr40b (c1) are syntax rows of 04-70 with specs of versions 04-70, so the extended test matches the lists; en/zh/ja bullet now excepts only the 04-70 STRING rule; both todo nits removed.

## Result

- Commit c70252ba0 on t0555-versions-followups (docs only; 4 files, +76/-37).
- dialect-versions.md (en/zh/ja): ISO row (FIPS 21-3 for 1985 functions, FCD 1.0 N4561 for 2014, 2023 only a feature list); Fujitsu row (V12.2 COBOL文法書 B1WD-3442-06Z0; V13 文法書 only on product CD-ROM, J2UL-S566-01Z0 3.1); ACU row and INITIALIZE line (Appendix B is in reference/, the grammar does not follow it yet); ILE (V6R1 SC09-2539-06 next to 7.3, Appendix E p. 637 COMP-5, still one version); ACU 10.1.1 and 10.2.1 ECN lists, "Not found" replaced; Hitachi (one version; function and syntax changes per edition, read from the HTML histories and checked here); NonStop (no second owner-published edition, so no reserved-word diff: brief item 3 recorded as not possible, not done).
- todo.md "Versions of dialects": item 1 names J2UL-S566 3.1 and V12.2; item 3 says ACU Appendix B is in reference/ (T0553) and the Hitachi 標準仕様編 is product-only; item 5 drops ACUCOBOL-GT (10.1.1/10.2.1 found, no syntax change) and NonStop (no other release), keeps ILE marking by V6R1, RM/COBOL, COBOL2002 per-edition tests, GnuCOBOL.
- Compatibility tables: no support change; T0015 already updated the ILE and Hitachi rows.
- manual_pages: no page IDs of the checked forms (HR…, GUID-, Rocket, PCBL/TCPI) added outside docs/evidence; part numbers and Hitachi page names (GD450588) are not checked by it. Not run; not required for this commit, fine to leave to the batch.
- Tests to hand to an engineer (brief item 2; none exist yet, the doc claims rest on them):
  1. ILE V6R1 Appendix E p. 637: COMP-5/COMPUTATIONAL-5 not supported in V6R1, IBM extension in 7.3 (once ILE gets versions).
  2. ACU 10.1.1 and 10.2.1 add no syntax: ACU diagrams stay `versions: 8.1.3-10.2`, naming the ECN lists of the release notes.
  3. Hitachi per edition: functions (COUNT-CHAR, DISPLAY-OF, LENGTH-OF-SUBSTRING, NATIONAL-OF, SUBSTRING 03-05; CONVERT-CODE 04-60 Linux x64) and syntax (SPECIAL-NAMES command line 03-00; ALTERNATE RECORD KEY, APPLY FILE-SHARE 03-01; STRING rule 04-70), naming 付録D GD450588 and 付録C GD450576.
  4. ISO 1985 functions: the 42 of X3.23a-1989 sections 2.5-2.46 (FIPS 21-3, Table 1 pp. A-30 to A-32).
  5. ISO 2014 functions: the 86 of N4561 clause 15 (11 more than FCD 2001).

## Notes for others
- 2026-12-25 18:47 pm: created from T0015 research.
- 2026-12-25 19:12 pm: dispatched from main 9aeef6825. Note: NonStop 520347-006 was dropped on review (third-party copy), so item 3 (2010 vs 2018 diff) has only one owner-published edition: record it as not possible, do not diff. ACU Appendix B words are T0553.
- 2026-12-25 19:18 pm: c70252ba0 verified. Tests handed to T0557 on the same branch; review of the branch after T0557.
- 2026-12-25 19:33 pm: review must-fix (Hitachi bullet wider than test) + todo nits sent to T0557 author.
- 2026-12-25 19:36 pm: re-review PASS; ready-to-merge at 0c0dc6cee (merge test covers the unrerun check).
- 2026-12-25 19:42 pm: in batch 270.
- 2026-12-25 20:00 pm: batch 270 red only through T0552; stays ready-to-merge, rerun pending.
- 2026-12-25 20:20 pm: merged in batch 270 (main 5b64b76ce).
