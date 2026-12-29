---
id: T0598
title: "RM status codes, locks and clauses under DIALECT\"RM\" (R5, split b)"
short: RM 状态码和锁
owner: runtime-engineer
priority: high
size: M
estimate_h: 2.4
actual_min: 0
progress: 0
state: running
worktree:
branch:
depends: T0693 T0672
claims:
---

## Brief

RM status codes (BKCGCGRMSCS003), LOCK MODE AUTOMATIC/RETRYLOCK, RECORD DELIMITER, CODE-SET in SELECT, NO REWIND; RM file formats are not described: refuse FILETYPE"21". Split before dispatch. Evidence and the proposed split are in tasks/T0592-mf-dialect-rm-bs2000.md (Result) and docs/evidence/micro-focus.md#mf-dialect-rm-bs2000. Tests name the page IDs; docs in en/zh/ja; compatibility table.

## Time

## Log

- 2026-12-26 17:26 pm: narrowed to split b of T0687: status codes (BKCGCGRMSCS003), locks, RECORD DELIMITER, CODE-SET in SELECT, NO REWIND. The formats are T0693 to T0696.

- 2026-12-26 17:15 pm: order by the user: after T0688 to T0691 and T0692; T0598 also waits for T0687 (file formats).

- 2026-12-26 pm: created from T0592's split.

## Result

## Notes for others
- 2026-12-26 00:46 pm: note (T0594 review): the RM tests pin exact refusal messages; when you clear a refused directive of the list, do not just update the expected text: implement or refuse the IBMCOMP subset / CALL flag effects first.
