---
id: T0165
title: "MF Strict mode cells: measure the ~770 known MF:nn flagged lines; ✔ only if pinned"
owner: grammar-engineer
priority: high
size: S
estimate_h: 0.8
actual_min: 0
progress: 0
state: planned
worktree:
branch:
depends: [T0036]
claims: [crates/cobaltite-parser/tests/diagrams.rs (strict coverage), docs/{,zh/,ja/}compatibility.md Strict mode cells]
evidence: [tasks/T0036-mf-syntax-coverage-cells.md Needs: ~770 known `MF:nn flagged` lines while Strict mode cells for 3.0-12.0 say ✔]
commits: []
updated: 2026-12-22
---

## Brief

The Strict mode cells of MF 3.0–12.0 say ✔ although the specs carry about 770 known `MF:nn flagged` lines. Measure strict coverage per version the way T0036 measured syntax (pinned counts in the diagrams test), and set the cells to ✔ only where complete; otherwise ◐ with the measured gap (en/zh/ja). Overlaps T0102/T0103 on diagrams.rs: run before them or coordinate via the ledger.

## Time

## Log

- 2026-12-22 pm: created from T0036 Needs (possible inflated ✔)

## Result

## Notes for others
- 2026-12-22 PM: use the rule decided in T0036 Log (2026-12-22 PM): sourced known:/flagged decisions are not gaps; only real gaps keep ◐.
