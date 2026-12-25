---
id: T0595
title: "Call convention 1024: RETURNING as first parameter (R2)"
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

Bit 10 of the call convention (HHMXCHMIXL19, rmz1742952253454); DEFAULTCALLS"1024" from DIALECT"RM". Evidence and the proposed split are in tasks/T0592-mf-dialect-rm-bs2000.md (Result) and docs/evidence/micro-focus.md#mf-dialect-rm-bs2000. Tests name the page IDs; docs in en/zh/ja; compatibility table.

## Time

## Log

- 2026-12-26 pm: created from T0592's split.

## Result

## Notes for others
- 2026-12-26 00:46 pm: note (T0594 review): the RM tests pin exact refusal messages; when you clear a refused directive of the list, do not just update the expected text: implement or refuse the IBMCOMP subset / CALL flag effects first.
- 2026-12-26 03:19 pm: T0596 left the CALL flag of DIALECT"RM" for GIVING/RETURNING to this task (T0596 Result/Open).
