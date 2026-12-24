---
id: T0420
title: "MF levels below 16: DIALECT\"MF\"/\"ANS85\" sets per product (SE 4.0 SP2 cyadir etc.)"
owner: manual-researcher
priority: medium
size: M
estimate_h: 2.0
actual_min: 0
progress: 0
state: running
worktree: ../koopa-rs-t0420-mf-pre16-dialect-lists
branch: t0420-mf-pre16-dialect-lists
depends: T0401
claims: crates/cobaltite-rules/src/options.rs
---

## Brief

After T0401, DIALECT"MF"/"ANS85" are refused at MF levels below 16 because their directive sets differ from 11.0 (e.g. SE 4.0 SP2 cyadir DIALECT"MF": no FASTINIT, has NOCOMS85, DBCS"3", SEG). Research the sets per product for levels below 16 (reference/micro-focus, amc SE40SP2 mirror), then implement them and lift the refusal where a page gives the set. Source: T0401 review Log.

## Time

## Log

- 2026-12-25 pm: created from T0401 review must-fix 2.

## Result

## Notes for others
- 2026-12-25 pm: also check PERFORM-TYPE ENTCOBOL/VSC2 values at level 12 and below (from T0401 report).
- 2026-12-25 pm: T0424 found REUZE Developer 6.0d (2009) directive book (reference/, rhcdirb0–bc, rhcdirb4 DOSVS, rhcdir4e levels 1–12): use it for the DIALECT lists of levels ≤ 12; levels 13–15 still without a book.
- 2026-12-25 05:03 pm: dispatched (user: medium too, code first). Box is down; each start needs user approval via the PM. When only tests are left write "waiting for box" in the Log and report.
