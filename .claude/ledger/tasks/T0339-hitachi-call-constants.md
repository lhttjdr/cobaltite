---
id: T0339
title: "Hitachi COBOL2002: CALL constants by 拡張仕様編 25.4.5 (BY CONTENT/BY VALUE constants, NULL), replacing the 16.3.2 reading"
owner: runtime-engineer
priority: low
size: M
estimate_h: 1.5
actual_min: 0
progress: 0
state: planned
worktree:
branch:
depends: [T0024]
claims: [crates/cobaltite-semantics/src/calls.rs, crates/cobaltite-ir/src/calls.rs, rules HITACHI.toml, interp tests/pointers.rs]
evidence: 拡張仕様編 25.4.5 (04-70 p.502), 25.1.4 (e), 使用の手引 17.1.3 (2) p.345; T0024 Result and Notes for others
updated: 2026-12-23
---

## Brief

Implement 25.4.5 as T0024 found it (paths in tasks/T0024-calls-hitachi-channel.md Notes for others). Check table 17-1 cells in the PDF, not only the text layer. Tests name the pages; docs en/zh/ja; compatibility rows.

## Time

## Log

- 2026-12-23 pm: created from T0024.

## Result

## Notes for others
