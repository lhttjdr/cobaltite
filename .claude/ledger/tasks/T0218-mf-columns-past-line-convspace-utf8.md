---
id: T0218
title: MF byte columns: Position::column past line end, CONVSPACE U+3000 in UTF-8
owner: grammar-engineer
priority: 2
size: S
estimate_h: 0.4
actual_min: 0
progress: 0
state: running
worktree: ../koopa-rs-t0218-mf-columns-edges
branch: t0218-mf-columns-edges
depends: [T0215]
claims: [crates/cobaltite-core/src/data.rs (Position::column), crates/cobaltite-semantics/src/syntax.rs (~78 spaces_after), CONVSPACE handling]
evidence: [T0215 reviewer line 2026-12-22]
commits: []
updated: 2026-12-22
---

## Brief
Pre-existing, found in the T0215 review (tasks/T0215-mf-tab-after-multibyte-columns.md):
1. Past the last place of a line `Position::column` falls back to the character position; `spaces_after` (cobaltite-semantics syntax.rs:78, offset_by(1)) is then wrong on MF lines with tabs/multibyte characters.
2. CONVSPACE counts U+3000 as 2 columns in UTF-8, where it is 3 bytes (MF columns are bytes, HRCDRHCDIRCH).
Fix at the source, tests with pages, docs en/zh/ja if behaviour is documented. Core change: golden full at test time.

## Time

## Log

## Result

## Notes for others

- 2026-12-22 17:45 pm: dispatched (code only, box down).
