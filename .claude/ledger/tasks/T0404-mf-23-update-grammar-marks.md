---
id: T0404
title: "MF grammar: marks by product for 2.3U1/2.3U2 (OPERATOR-ID B-NOT/B-LEFT/B-RIGHT, 78 VALUE TRUE/FALSE, DBCS class tests, $REGION)"
owner: grammar-engineer
priority: high
size: M
estimate_h: 1.5
actual_min: 0
progress: 0
state: running
worktree: ../koopa-rs-t0404-mf-23-grammar-marks
branch: t0404-mf-23-grammar-marks
depends: T0392 merged (same spec files)
claims: crates/cobaltite-grammars/kg (MF marks), crates/cobaltite-parser/tests/diagrams (the 5 known: lines, GUID-30277FCB, GUID-C858519F), docs strict-mode.md (en/zh/ja), docs/todo.md counts, docs/dialects/compatibility/README.md (2.3U1/U2 rows: diagrams checked), docs/dialects/compatibility-notes/diagrams.md (manual list), crates/cobaltite-parser/tests/diagrams/README.md
---

## Brief

T0392 found that 2.3U1/2.3U2 draw OPERATOR-ID B-NOT, B-LEFT and B-RIGHT, and 2.3U2 draws 78 VALUE TRUE/FALSE, but the grammar accepts them only from level 19 (5 sentences recorded as known: gaps at MF:18). The DBCS class tests (GUID-30277FCB) and $REGION (GUID-C858519F) are drawn by the updates with the 3.0 bytes too.
Decision (PM, from the user's MF:18 = 2.3U2): level 18 follows 2.3U2; MF:2.3 (and 2.2U2) keep the 2.3 behaviour. Add grammar marks by product so that 2.3U1/2.3U2/18 accept what their pages draw and MF:2.3 does not; remove the known: lines; extend the two specs; update strict-mode.md (en/zh/ja) and the todo.md counts of partial versions. Golden full and -p cobaltite-semantics -p cobaltite-interp on EC2 (grammar change).

## Time
- 2026-12-25 01:13 → (open) grammar-engineer

## Log

- 2026-12-25 pm: created from T0392's open points.
- 2026-12-25 01:13 grammar-engineer: started; reading specs and grammar marks.

## Result

## Notes for others
- 2026-12-25 01:05 pm: from T0392 review: compatibility README 2.3U1/U2 rows say LR pages checked through diagrams; compatibility-notes/diagrams.md:24 manual list beyond MF:2.3; diagrams README "by_level and before: start at 3.0" -> 2.1 (strict-mode.md:39); # lines of GUID-2D5E9319 and GUID-F772A985 name U1 too.
