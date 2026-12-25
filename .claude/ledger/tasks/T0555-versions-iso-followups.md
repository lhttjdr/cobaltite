---
id: T0555
title: "Use the T0009/T0015 sources: dialect-versions.md and todo, ISO 1985/2014 function lists, version tests"
owner: docs-writer
priority: low
size: M
estimate_h: 1
actual_min: 0
progress: 0
state: running
worktree: ../koopa-rs-t0555-versions-followups
branch: t0555-versions-followups
depends: T0011 T0015
claims: docs/dialects/dialect-versions.md (en/zh/ja, lines 109/120/133/137/138), docs/todo.md "Versions of dialects" items 1, 3, 5, ISO function tables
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

## Log

## Result

## Notes for others
- 2026-12-25 18:47 pm: created from T0015 research.
- 2026-12-25 19:12 pm: dispatched from main 9aeef6825. Note: NonStop 520347-006 was dropped on review (third-party copy), so item 3 (2010 vs 2018 diff) has only one owner-published edition: record it as not possible, do not diff. ACU Appendix B words are T0553.
