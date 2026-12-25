---
id: T0393
title: "MF diagrams: 3.0-5.0 claims that do not hold (about 45 rows)"
owner: grammar-engineer
priority: medium
size: S
estimate_h: 1.5
actual_min: 15
progress: 100
state: merged
worktree: ../koopa-rs-t0393-mf-diagrams-claims
branch: t0393-mf-diagrams-claims
depends: T0386 merged; after T0392 (same files)
commits: 6e72f3712 (t0393-mf-diagrams-claims)
claims: crates/cobaltite-parser/tests/diagrams/mf, generated docs/{,zh/,ja/}dialects/syntax-diagrams*
---

## Brief

image: lines or @3.0-5.0 files for lrpdf325, lrpdfb17 (READ B06-B10), lrpdfc48, 901/902; read the GIF/PNG pairs.
Source: T0386 Result (tasks/T0386-mf-ja-editions-coverage.md, "Proposed split"), mf-ja-editions-differs.tsv, tools/mf-manuals/ja-editions-directives.tsv.

## Time
- 2026-12-25 11:21 → 11:36 grammar-engineer (15 min)

## Log

- 2026-12-24 pm: created from T0386's proposed split.
- 2026-12-25 11:21 grammar-engineer: started; reading the 3.0-5.0 rows of mf-ja-editions-differs.tsv (26 unshown, 2 image-missing, 14 format) and their specs.
- 2026-12-25 11:28 grammar-engineer: read pictures and contents (tocView.html ED30/ED40, tocViewVC.html VC30/VC40, mf-toc.html ED50/VC50): ED vs VC draw READ/RAISE/ENTRY/XML PARSE differently; ED50 Eclipse links READ to an old RAISE page and 404s lrpdfb17/lrpdf915 (VC50 serves 4.0 bytes); lrpdf325 = HRLHLHPDF325IMG bytes 2.1-4.0; 4.0/5.0 GIFs vs later PNGs (206/208/209/210/301) same drawings. progress 60 (all 42 rows read)
- 2026-12-25 11:31 grammar-engineer: tried HRLHLHPDF901IMG versions 3.0-12.0 (VC 3.0/4.0 draw the mnemonic-name): test shows MF_COVERAGE 3.0 588/4604, 4.0 510/4142, MF_STRICT MF:19 541/169/76; reverted because diagrams.rs and todo.md are claimed by T0480 (see Notes). progress 75
- 2026-12-25 11:35 grammar-engineer: EC2 diagrams 10/10, manual_pages 3/3, overview regenerated (mf.md en/zh/ja only; other pages LF-only, dropped); committed 6e72f3712. progress 100

## Result

Commit 6e72f3712 on t0393-mf-diagrams-claims. All 36 rows of 3.0-5.0 in mf-ja-editions-differs.tsv that did not hold are settled: HRLHLHPDF325IMG names lrpdf325 for 3.0/4.0 (image: lines + lists/old row; same bytes 2.1-4.0; the wrong 2.x comment fixed, its 12 rows gone); the others get `#` lines with the reading (ED vs VC pages, ED 5.0 Eclipse faults, GIF vs PNG) and are noted. Evidence paragraph in docs/evidence/micro-focus.md en/zh/ja; overview mf.md en/zh/ja. Tests on EC2: cobaltite-parser --test diagrams 10/10, cobaltite-rules --test manual_pages 3/3. No Rust changed (no check needed). Rows left in the TSV outside the brief: GUID-0B8BD1F7 9.0 (2 unshown), 48 english-only (T0396/T0394 scope).

## Notes for others
- 2026-12-25 11:36 grammar-engineer: follow-up after T0480 merges (diagrams.rs and docs/todo.md are in its claims): HRLHLHPDF901IMG.ebnf should name 3.0-12.0 (VC 3.0/4.0 HRLHLHPDF902 draw the mnemonic-name; its `#` line says so) and drop its `known: ENTRY "LIT1" MN1 . | MF:19 flagged` line; measured: MF_COVERAGE 3.0 coverage(588,2,4604,84,15,1), 4.0 coverage(510,2,4142,56,15,3), MF_STRICT MF:19 strict(541,169,76); then compatibility README tables (en/zh/ja: 3.0/4.0 rows and MF:19 296/541, 76) and todo.md (remove "a mnemonic-name in ENTRY (lrpdf901)", 77 -> 76 at level 19). Also touched docs/evidence/micro-focus.md (en/zh/ja; not in claims, no running task claims it).
- 2026-12-25 11:18 pm: dispatched (user "继续"; box up for other tasks).
- 2026-12-25 11:38 pm: 6e72f3712 verified; review dispatched. ENTRY 901 follow-up -> T0482.
- 2026-12-25 11:40 pm: review (a7498531e18e9385e) passed; ready-to-merge.
- 2026-12-25 12:26 pm: merged in batch 256 (main f0f88393e).
