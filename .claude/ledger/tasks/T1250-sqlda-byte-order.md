---
id: T1250
title: "OpenESQL SQLDA: an entry of SQLTYPE 500 (496, 492 by reading) is read and written big-endian"
short: "OpenESQL：SQLDA 整数项字节序错误"
state: running
priority: high
size: S
estimate_h: 3.5
depends: [T1212]
claims: []
batch: 304
progress: 0
updated: 2026-12-30 18:31
---

## Brief

A COMP-5 item described by an SQLDA got 256 for 1 through ODBC, though the guide says COMP-5 (native byte order). Found by T0739/T1212, 2026-12-30. All types and lengths of the SQLDA, both directions, run, compiled, Java; also Db2 and HiRDB descriptors (their page decides). See also: with answers, a static CALL reads an OUT parameter and its indicator before the call, through ODBC it does not.

## Time

- 2026-12-30 18:12 → 18:31 task-investigator (study; both T1194 and T1250 in this time, 19 min)

## Log

- 2026-12-30 18:31 task-investigator: Study done: studies/T1250.md, 3.5 h in 2 slices. OpenESQL settled by cck1742952470485: COMP-5 plain, 8192 for a COMP item, 4096 for a COMP indicator. COMP items with a plain SQLTYPE run right today and change. Open: web search for Db2 LUW and level 49, ODBC not run, decisions 1 to 4.
