---
id: T0596
title: "RM binary storage, BINARY(n), SYNC (R3)"
owner: runtime-engineer
priority: high
size: M
estimate_h: 3
actual_min: 0
progress: 0
state: planned
worktree:
branch:
depends: T0594
claims:
---

## Brief

Binary items 2/4/8 bytes without raising explicit BINARY(n) (sjz1742952238557, RM User Guide 12 p.315); SYNC per RM/COBOL Language Reference 12 p.139. Evidence and the proposed split are in tasks/T0592-mf-dialect-rm-bs2000.md (Result) and docs/evidence/micro-focus.md#mf-dialect-rm-bs2000. Tests name the page IDs; docs in en/zh/ja; compatibility table.

## Time

## Log

- 2026-12-26 pm: created from T0592's split.

## Result

## Notes for others
- 2026-12-26 00:46 pm: note (T0594 review): the RM tests pin exact refusal messages; when you clear a refused directive of the list, do not just update the expected text: implement or refuse the IBMCOMP subset / CALL flag effects first.
