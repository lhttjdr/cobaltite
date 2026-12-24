---
id: T0438
title: "MF NE 3.0 J diagrams: read every picture into a same/differs/absent table per family (split a of T0438)"
owner: grammar-engineer
priority: medium
size: L
estimate_h: 2.0
actual_min: 49
progress: 100
state: merged
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0438-mf-ne30-ne40-diagrams
branch: t0438-mf-ne30-ne40-diagrams
depends: [T0434, T0437]
claims: [crates/cobaltite-parser/tests/diagrams/mf/**, diagrams.rs, syntax-diagrams docs]
updated: 2026-12-25 08:13
commits: [f3258e3e4]
---

## Brief

Transcribe/compare the diagrams of reference/micro-focus/net-express-3.0-ja and net-express-4.0-ja/bklr.pdf against the 3.0+ specs (which families the levels 11/12 have, which differ), so MF:NE3.0 and MF:NE4.0 can leave 'in part'. Split by part if XL after a first count. Source: tasks/T0435-old-manuals-browser.md (Result, Notes for others).

## Time
- 2026-12-25 07:22 → 07:33 grammar-engineer (11 min)
- 2026-12-25 07:34 → 08:12 grammar-engineer (38 min)

## Log

- 2026-12-25 05:41 pm: created from T0435's findings.
- 2026-12-25 07:24 grammar-engineer: first count on EC2 (PyMuPDF in a throwaway venv in /tmp/t0438, removed afterwards; no cargo). NE 3.0 J Language_Reference.pdf: 678 pages, 548 unique raster images, 533 at least 250 px wide (diagrams and figures). They are drawn at 5.549 times the size of the GIFs of VC/ED 3.0 and SX 2.2 J (lrpdfNNN.gif). 499 have a GIF of the same scaled size: 404 of them map to a 3.0 lrpdf/HRLHLH/GUID name, and 34 have no match. Pixel similarity cannot decide whether two pictures are the same: correlation and chamfer diffs overlap for right and wrong pairs, because the lines were redrawn with other weights. So each pair has to be read by eye. The mapping is in the scratchpad (session-local): C:/Users/lhttjdr/AppData/Local/Temp/claude/s/088245996656/scratchpad/t0438/ne30.cmp.tsv, with cmp.py beside it; a rerun takes about 1 min.
- 2026-12-25 07:27 grammar-engineer: NE 4.0 J bklr.pdf: 741 pages. Its text can be extracted (Word PDFMaker 5.0, not "no Unicode map" as T0435 said). But every diagram is cut into raster strips 1 px high (18963 images, 916 wider than 250 px), so no image can be compared: each diagram has to be read from a rendered page. The book has 293 "一般形式" headings and 22 "書き方" headings.
- 2026-12-25 07:29 grammar-engineer: structure. NE3.0 and NE4.0 are not in VERSIONS of diagrams.rs. Adding them (MF:11, MF:12) as partial versions makes NE3.0 the first version. by_level then needs, for each of the 678 families, a name of NE3.0/NE4.0 or a before: line, all in one commit, because the check cannot be met part by part. Every before: flagged would then also run at MF:11 and MF:12. The grammar has only 7 MF<11 and 16 MF<12 marks (14 MF<16), so most syntax of 2.1 to 3.0 would show up as strict-mode gaps that need grammar marks. That means Cobol.kg, which is outside my claims, plus golden full and NIST. Size XL, not L: about 4 h of reading per book (about 500 pairs by eye), plus the grammar gaps at levels 11 and 12 (unknown, probably 1 to 2 days). I stopped before any edit; the split proposal is under Notes for others. progress 5 (count done).
- 2026-12-25 07:50 grammar-engineer: (a) reading on EC2 (venv in /tmp/t0438). NE pictures are rasters stored upside down at 5.549x the GIF size; flipped, scaled, aligned and overlaid on the 3.0 picture (big ones), side by side (small, redrawn, via-2.x ones: the 2.x shortcut is not trusted, lrclan20/24 differ), NE-only ones read against the spec text; one-word pictures (FUNCTION names, PICTURE, SIGN, RENAMES, EXIT) matched by page order and read. Every body picture (p.1-549) viewed. Excluded as not syntax: 7 icon strips, 13 figures (listed in the TSV header).
- 2026-12-25 08:05 grammar-engineer: result 589 families named in 3.0: 303 same, 22 differs (each with what differs and the spec file), 264 absent (144 GUID: JVM/.NET/later; others report writer, XML, threads, function definitions, DBCS; PDF text check: no FUNCTION-ID, XML PARSE, EXIT FUNCTION in the book), 5 ne-only pictures (ref. modification p.65, OBJECT REFERENCE p.519, >>EVALUATE p.537, >>REPOSITORY p.539, lrpdf607 p.271). Appendix A (p.550-617) not compared pair by pair. diagrams.rs reads TSVs only in lists/<book> and specs in mf/, so the new TSV is read by no test.
- 2026-12-25 08:12 grammar-engineer: commit f3258e3e4 (TSV + evidence note en/zh/ja). EC2: cobaltite-rules --test manual_pages --test docs_contents → 2 binaries, 3+3 passed. diagrams test not run (no check added, no spec or VERSIONS change). /tmp/t0438 removed.

## Result

f3258e3e4: crates/cobaltite-parser/tests/diagrams/mf-ne30-ja-reading.tsv, one row per family named in 3.0 (589: 303 same, 22 differs, 264 absent) plus 5 ne-only rows, with the NE 3.0 J page and picture xref and a note; header says method, exclusions and that Appendix A (p.550-617) was not compared pair by pair. Evidence note appended to docs/{,zh/,ja/}evidence/micro-focus.md. No VERSIONS, grammar or compatibility-cell change (T0441). Earlier census (07:24-07:29) kept above.

## Notes for others
- 2026-12-25 07:21 pm: dispatched code-first from origin/main 36c1ae5ff.
- 2026-12-25 07:33 grammar-engineer → PM, split proposal: (a) T0438a: read NE 3.0 J pair by pair against the specs (ne30.cmp.tsv gives the 3.0 GIF for 404 pictures; 34 + 95 by page title). Output is a table, one row per family: same, differs or absent. Save it as tests/diagrams/mf-ne-differs.tsv, or the like, without wiring it into VERSIONS yet. About 4 h. (b) T0438b: the same for NE 4.0 J from rendered pages (293 formats). About 4 to 5 h. (c) T0438c, needs a grammar claim on Cobol.kg: add NE3.0/NE4.0 (MF:11/MF:12) as partial versions in diagrams.rs, name them in the specs from (a)/(b), add the before: lines, and close the strict-mode gaps at levels 11 and 12 with MF<12/MF<16 marks or known: lines. Golden full, semantics/interp and NIST. Size unknown until the first test run shows the gap count. Decision wanted: go with this split, or keep the NE cells ◐ and drop (c).
- 2026-12-25 07:33 pm: split (XL). This task = (a) NE 3.0 J reading table, output file crates/cobaltite-parser/tests/diagrams/mf-ne30-ja-reading.tsv (no VERSIONS change). (b) T0440 NE 4.0 J table. (c) T0441 wire NE3.0/NE4.0 into diagrams.rs + Cobol.kg level 11/12 gaps, after a+b.
- 2026-12-25 08:13 pm: f3258e3e4 checked (table counts 303/22/264/5 match report; docs en/zh/ja; no code); data input for T0441; ready-to-merge.
- 2026-12-25 08:41 pm: merged in batch 251 (main 95fe27ee2).
