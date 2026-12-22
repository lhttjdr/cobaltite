---
id: T0272
title: "Tests: IBM (TAG) partial-word COPY REPLACING; interpreter EVALUATE WHEN data-name (HRLHLHPDF903)"
owner: grammar-engineer
priority: medium
size: XS
estimate_h: 0.3
actual_min: 0
progress: 0
state: planned
worktree: ../koopa-rs-t0272-tag-evaluate-tests
branch: t0272-tag-evaluate-tests
depends: []
claims: [crates/cobaltite-cobol tests (replacing), crates/cobaltite-interp tests (evaluate), docs compatibility.md:1143-1150]
evidence: [tasks/done/T0269-lowering-defects-audit.md Result; IBM LR 6.4 pp. 693-694; MF HRLHLHPDF903]
updated: 2026-12-23
---

## Brief

From T0269: add an IBM-dialect test of `COPY ... REPLACING ==(TAG)== BY ==X==` on `(TAG)-ERR-NO` (IBM LR 6.4 pp. 693-694) and one sentence in compatibility.md (en/zh/ja) citing it beside the MF example; add an interpreter test of EVALUATE x WHEN data-name compared for equality, naming HRLHLHPDF903. Tests only, plus the doc sentence.

## Time

## Log

- 2026-12-23 pm: created from T0269 Open.

## Result

## Notes for others
