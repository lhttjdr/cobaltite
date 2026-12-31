---
id: T0553
title: "ACUCOBOL-GT: reserved and unreserved words as names, from Appendix B"
owner: grammar-engineer
priority: low
size: S
estimate_h: 0.7
actual_min: 0
progress: 0
state: todo
worktree:
branch:
depends: T0011
claims: crates/cobaltite-grammars/kg (ACU reserved words), parser dialect tests
kind: code
phases: [study, design, code, unit]
---

## Brief

From T0009/T0011 research (evidence anchor netcobol-acu-hitachi-t0009). ACUCOBOL-GT Appendix B is in reference/: 8.1.3 appendices PDF B-2/B-3, 9.2.5 topic ORmk2pGKANz8X4Lfq7oLbg, 10.0/10.0.1/10.2 CHM pages from T0435.

Make the ACU reserved-word list follow Appendix B per version. Unreserved words may be used as names; words reserved only with -Cv or -Cp need tests against B-2.

Tests name B-2, B-3 and the topic ID. Golden full, because this is a grammar change.

## Time

## Log

## Result

## Notes for others
- 2026-12-25 18:35 pm: created from T0011 research.
