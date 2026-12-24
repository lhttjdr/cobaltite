---
id: T0438
title: "MF NE 3.0 J diagrams: read every picture into a same/differs/absent table per family (split a of T0438)"
owner: grammar-engineer
priority: medium
size: L
estimate_h: 2.0
actual_min: 11
progress: 5
state: running
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0438-mf-ne30-ne40-diagrams
branch: t0438-mf-ne30-ne40-diagrams
depends: [T0434, T0437]
claims: [crates/cobaltite-parser/tests/diagrams/mf/**, diagrams.rs, syntax-diagrams docs]
updated: 2026-12-25 07:34
commits: []
---

## Brief

Transcribe/compare the diagrams of reference/micro-focus/net-express-3.0-ja and net-express-4.0-ja/bklr.pdf against the 3.0+ specs (which families the levels 11/12 have, which differ), so MF:NE3.0 and MF:NE4.0 can leave 'in part'. Split by part if XL after a first count. Source: tasks/T0435-old-manuals-browser.md (Result, Notes for others).

## Time
- 2026-12-25 07:22 → 07:33 grammar-engineer (11 min)
- 2026-12-25 07:34 → (open) grammar-engineer

## Log

- 2026-12-25 05:41 pm: created from T0435's findings.
- 2026-12-25 07:24 grammar-engineer: first count on EC2 (PyMuPDF in a throwaway venv in /tmp/t0438, removed afterwards; no cargo). NE 3.0 J Language_Reference.pdf: 678 pages, 548 unique raster images, 533 at least 250 px wide (diagrams and figures). They are drawn at 5.549 times the size of the GIFs of VC/ED 3.0 and SX 2.2 J (lrpdfNNN.gif). 499 have a GIF of the same scaled size: 404 of them map to a 3.0 lrpdf/HRLHLH/GUID name, and 34 have no match. Pixel similarity cannot decide whether two pictures are the same: correlation and chamfer diffs overlap for right and wrong pairs, because the lines were redrawn with other weights. So each pair has to be read by eye. The mapping is in the scratchpad (session-local): C:/Users/lhttjdr/AppData/Local/Temp/claude/s/088245996656/scratchpad/t0438/ne30.cmp.tsv, with cmp.py beside it; a rerun takes about 1 min.
- 2026-12-25 07:27 grammar-engineer: NE 4.0 J bklr.pdf: 741 pages. Its text can be extracted (Word PDFMaker 5.0, not "no Unicode map" as T0435 said). But every diagram is cut into raster strips 1 px high (18963 images, 916 wider than 250 px), so no image can be compared: each diagram has to be read from a rendered page. The book has 293 "一般形式" headings and 22 "書き方" headings.
- 2026-12-25 07:29 grammar-engineer: structure. NE3.0 and NE4.0 are not in VERSIONS of diagrams.rs. Adding them (MF:11, MF:12) as partial versions makes NE3.0 the first version. by_level then needs, for each of the 678 families, a name of NE3.0/NE4.0 or a before: line, all in one commit, because the check cannot be met part by part. Every before: flagged would then also run at MF:11 and MF:12. The grammar has only 7 MF<11 and 16 MF<12 marks (14 MF<16), so most syntax of 2.1 to 3.0 would show up as strict-mode gaps that need grammar marks. That means Cobol.kg, which is outside my claims, plus golden full and NIST. Size XL, not L: about 4 h of reading per book (about 500 pairs by eye), plus the grammar gaps at levels 11 and 12 (unknown, probably 1 to 2 days). I stopped before any edit; the split proposal is under Notes for others. progress 5 (count done).

## Result

No commit. First count only (Log 07:24 to 07:29): the task is XL, and its test check (by_level) cannot be met by parts, so I stopped before any edit and propose a split (Notes for others). The NE3.0/NE4.0 Reference cells stay ◐.

## Notes for others
- 2026-12-25 07:21 pm: dispatched code-first from origin/main 36c1ae5ff.
- 2026-12-25 07:33 grammar-engineer → PM, split proposal: (a) T0438a: read NE 3.0 J pair by pair against the specs (ne30.cmp.tsv gives the 3.0 GIF for 404 pictures; 34 + 95 by page title). Output is a table, one row per family: same, differs or absent. Save it as tests/diagrams/mf-ne-differs.tsv, or the like, without wiring it into VERSIONS yet. About 4 h. (b) T0438b: the same for NE 4.0 J from rendered pages (293 formats). About 4 to 5 h. (c) T0438c, needs a grammar claim on Cobol.kg: add NE3.0/NE4.0 (MF:11/MF:12) as partial versions in diagrams.rs, name them in the specs from (a)/(b), add the before: lines, and close the strict-mode gaps at levels 11 and 12 with MF<12/MF<16 marks or known: lines. Golden full, semantics/interp and NIST. Size unknown until the first test run shows the gap count. Decision wanted: go with this split, or keep the NE cells ◐ and drop (c).
- 2026-12-25 07:33 pm: split (XL). This task = (a) NE 3.0 J reading table, output file crates/cobaltite-parser/tests/diagrams/mf-ne30-ja-reading.tsv (no VERSIONS change). (b) T0440 NE 4.0 J table. (c) T0441 wire NE3.0/NE4.0 into diagrams.rs + Cobol.kg level 11/12 gaps, after a+b.
