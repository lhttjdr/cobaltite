---
id: T0482
title: "MF diagrams: HRLHLHPDF901IMG names 3.0-12.0 (ENTRY format 1 mnemonic-name), coverage/strict numbers"
owner: grammar-engineer
priority: medium
size: S
estimate_h: 0.75
actual_min: 0
progress: 0
state: running
worktree: ../koopa-rs-t0482-mf-entry-901
branch: t0482-mf-entry-901
depends: T0480, T0393
claims: crates/cobaltite-parser/tests/diagrams/mf/HRLHLHPDF901IMG.ebnf, crates/cobaltite-parser/tests/diagrams.rs (MF_COVERAGE, MF_STRICT), docs/todo.md, docs/{,zh/,ja/}dialects/compatibility/README.md, generated syntax-diagrams pages
---

## Brief

From T0393 (tasks/T0393-mf-ja-30-50-diagram-claims.md, Result/Notes): Visual COBOL 3.0/4.0 draw the mnemonic-name in ENTRY format 1, which Enterprise Developer's lrpdf901 lacks. Make HRLHLHPDF901IMG.ebnf name 3.0-12.0 and drop its `known … MF:19 flagged` line. T0393 measured the resulting values: 3.0 coverage(588,2,4604,84,15,1), 4.0 coverage(510,2,4142,56,15,3), MF:19 strict(541,169,76); update the compatibility README tables (en/zh/ja) and the todo.md level-19 gap (77 -> 76). Regenerate the overview on EC2. Start after T0480 and T0393 are merged.

Also (T0393 review): the evidence bullet and the B06-B10 `#` lines name only VC 4.0 B03; reference/visual-cobol-3.0-ja/HRLHLHPDFB03.html is also a READ page with lrpdfb06-10 — mention it.

## Time
- 2026-12-25 12:27 → (open) grammar-engineer

## Log

- 2026-12-25 pm: created from T0393 report.

## Result

## Notes for others
- 2026-12-25 12:27 pm: dispatched (deps merged in batch 256, main f0f88393e).
