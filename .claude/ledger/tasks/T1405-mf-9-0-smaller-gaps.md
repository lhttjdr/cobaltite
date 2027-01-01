---
id: T1405
title: "Micro Focus 9.0: ARITH, UUID4, CONTENT-OF, DECLARE with typedef and OCCURS, a comma without a space, CBL_STRING_CONVERT, CBL_GET_ERROR_INFO, reasons for bare refusals"
short: "Micro Focus 9.0：ARITH、UUID4、DECLARE 等几处还不支持的写法"
state: running
updated: 2027-01-01 13:36
priority: high
size: M
estimate_h: 9
owner: task-investigator
depends: [T1402]
after: []
claims: []
kind: code
batch: -
phases: [study, design, code, unit]
---

## Brief

- studies/T1401.md rows 7 to 11 and 15; tasks 5, 6 and 9 of its section 7. To be cut in three when it starts.

- From the check of T1402: at 9.0 and 10.0 `**`, `B-AND` and `B-OR` in a level 78 end as "not supported: K"; at 9.0 `SET ... AS` a type on a pointer can end as "not supported: G AS TYPE2": reasons.

## Log
- 2027-01-01 13:37 task-investigator: study (loop 0) started; read T1401 rows 7-11, 15 and section 7 tasks 5, 6, 9, T1402 findings, ledger neighbours; T1402 is not in main (batch311), devbox binary is Dec 31 21:52, so trials at 9.0 use --dialect MF:VC-9.0 --rules MF.

## Time
- 2027-01-01 13:37 → (open) task-investigator

## Result

## Notes for others
