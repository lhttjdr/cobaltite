---
id: T0404
title: "MF grammar: marks by product for 2.3U1/2.3U2 (OPERATOR-ID B-NOT/B-LEFT/B-RIGHT, 78 VALUE TRUE/FALSE, DBCS class tests, $REGION)"
owner: grammar-engineer
priority: high
size: M
estimate_h: 1.5
actual_min: 0
progress: 0
state: planned
worktree:
branch:
depends: T0392 merged (same spec files)
claims: crates/cobaltite-grammars/kg (MF marks), crates/cobaltite-parser/tests/diagrams (the 5 known: lines, GUID-30277FCB, GUID-C858519F), docs strict-mode.md (en/zh/ja), docs/todo.md counts
---

## Brief

T0392 found that 2.3U1/2.3U2 draw OPERATOR-ID B-NOT, B-LEFT and B-RIGHT, and 2.3U2 draws 78 VALUE TRUE/FALSE, but the grammar accepts them only from level 19 (5 sentences recorded as known: gaps at MF:18). The DBCS class tests (GUID-30277FCB) and $REGION (GUID-C858519F) are drawn by the updates with the 3.0 bytes too.
Decision (PM, from the user's MF:18 = 2.3U2): level 18 follows 2.3U2; MF:2.3 (and 2.2U2) keep the 2.3 behaviour. Add grammar marks by product so that 2.3U1/2.3U2/18 accept what their pages draw and MF:2.3 does not; remove the known: lines; extend the two specs; update strict-mode.md (en/zh/ja) and the todo.md counts of partial versions. Golden full and -p cobaltite-semantics -p cobaltite-interp on EC2 (grammar change).

## Time

## Log

- 2026-12-25 pm: created from T0392's open points.

## Result

## Notes for others
