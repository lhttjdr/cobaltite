---
id: T0482
title: "MF diagrams: HRLHLHPDF901IMG names 3.0-12.0 (ENTRY format 1 mnemonic-name), coverage/strict numbers"
owner: grammar-engineer
priority: medium
size: S
estimate_h: 0.75
actual_min: 14
progress: 100
state: merged
worktree: ../koopa-rs-t0482-mf-entry-901
branch: t0482-mf-entry-901
commits: 3d62d0a8f c56ed29ed
depends: T0480, T0393
claims: crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF901IMG.ebnf, crates/cobaltite-parser/tests/diagrams.rs (MF_COVERAGE, MF_STRICT), docs/todo.md, docs/{,zh/,ja/}dialects/compatibility/README.md, generated syntax-diagrams pages
---

## Brief

From T0393 (tasks/T0393-mf-ja-30-50-diagram-claims.md, Result/Notes): Visual COBOL 3.0/4.0 draw the mnemonic-name in ENTRY format 1, which Enterprise Developer's lrpdf901 lacks. Make HRLHLHPDF901IMG.ebnf name 3.0-12.0 and drop its `known … MF:19 flagged` line. T0393 measured the resulting values: 3.0 coverage(588,2,4604,84,15,1), 4.0 coverage(510,2,4142,56,15,3), MF:19 strict(541,169,76); update the compatibility README tables (en/zh/ja) and the todo.md level-19 gap (77 -> 76). Regenerate the overview on EC2. Start after T0480 and T0393 are merged.

Also (T0393 review): the evidence bullet and the B06-B10 `#` lines name only VC 4.0 B03; reference/visual-cobol-3.0-ja/HRLHLHPDFB03.html is also a READ page with lrpdfb06-10 — mention it.

## Time
- 2026-12-25 12:27 → 12:37 grammar-engineer (10 min)
- 2026-12-25 12:38 → 12:42 grammar-engineer (4 min, review fix)

## Log

- 2026-12-25 pm: created from T0393 report.
- 2026-12-25 12:29 spec 901 -> 3.0-12.0, known line dropped; MF_COVERAGE/MF_STRICT, README en/zh/ja, todo, B06-B10 # lines + evidence bullet (VC 3.0 B03) edited; diagrams test on EC2.
- 2026-12-25 12:31 diagrams_of_micro_focus failed with 7 checks `ENTRY "LIT1" MN1 .` not flagged at MF:16-18 (2.x levels): the old MF:19 known line was carried to them (carry_known). All Japanese 2.x HRLHLHPDF902 pages (ED 2.1-2.3U2, VC 2.3U2) show lrpdf901 (bytes of ED 3.0), no mnemonic-name; English 2.1 page names HRLHLHPDF901IMG-low.gif, bytes not kept, Wayback offline. Added `known: … | MF:16,MF:17,MF:18 flagged | a gap: …` (precedent GUID-5654E958) and a todo.md item among the 16-18 gaps. Not counted in MF_STRICT (19-22, MF), so T0393's numbers hold.
- 2026-12-25 12:34 EC2: cobaltite-parser --test diagrams 10/10 (MF_COVERAGE/MF_STRICT as measured by T0393); overview regenerated, only mf.md en/zh/ja changed (the row's version range), other pages LF noise.
- 2026-12-25 12:36 EC2: diagrams 10/10, cobaltite-rules --test manual_pages 3/3, cargo check --workspace --tests no warnings. Commit 3d62d0a8f. Also updated mf-ja-editions-differs.tsv line 6 note (outside claims; one clause saying the spec now names 3.0/4.0).
- 2026-12-25 12:41 review fix: 16-18 known line is `flagged (sourced)` by the English 2.1 HRLHLHPDF902 (names HRLHLHPDF901IMG; syntax rules give the mnemonic-name), todo item dropped; EC2 diagrams 10/10, overview unchanged; commit c56ed29ed.

## Result

Commit 3d62d0a8f on t0482-mf-entry-901. HRLHLHPDF901IMG.ebnf names 3.0-12.0; MF:19 known line dropped; MF_COVERAGE 3.0 (588,2,4604,84,15,1), 4.0 (510,2,4142,56,15,3), MF_STRICT MF:19 (541,169,76); compatibility notes 4/7 en/zh/ja; todo level-19 gap 77->76 (ENTRY removed from the 5.0-first list). Levels 16-18: a known line `flagged (sourced)` by the English 2.1 HRLHLHPDF902 (review fix c56ed29ed). VC 3.0/4.0 HRLHLHPDFB03 READ page mentioned in B06/B08-B10 # lines and docs/evidence/micro-focus.md en/zh/ja. Overview mf.md en/zh/ja regenerated. Tests: diagrams 10/10, manual_pages 3/3, check clean. Outside claims (tied, no running task claims them): B06/B08-B10 ebnf comments, docs/evidence/micro-focus.md, mf-ja-editions-differs.tsv line 6.

## Notes for others
- 2026-12-25 12:27 pm: dispatched (deps merged in batch 256, main f0f88393e).
- 2026-12-25 12:37 pm: 3d62d0a8f verified; review dispatched.
- 2026-12-25 12:40 pm: review must-fix (901 known line at 16-18 is sourced by en 2.1 HRLHLHPDF902 text; drop todo:621). Sent back.
- 2026-12-25 12:41 pm: c56ed29ed verified; ready-to-merge.
- 2026-12-25 12:55 pm: merged in batch 257 (main d2e1916dd).
