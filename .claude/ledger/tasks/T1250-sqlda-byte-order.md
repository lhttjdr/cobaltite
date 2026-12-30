---
id: T1250
title: "OpenESQL SQLDA: an entry of SQLTYPE 500 (496, 492 by reading) is read and written big-endian"
short: "OpenESQL：SQLDA 整数项字节序错误"
state: running
priority: high
size: S
estimate_h: 2
depends: [T1212]
claims: []
batch: 304
progress: 0
updated: 2026-12-30 15:58
---

## Brief

A COMP-5 item described by an SQLDA got 256 for 1 through ODBC, though the guide says COMP-5 (native byte order). Found by T0739/T1212, 2026-12-30. All types and lengths of the SQLDA, both directions, run, compiled, Java; also Db2 and HiRDB descriptors (their page decides). See also: with answers, a static CALL reads an OUT parameter and its indicator before the call, through ODBC it does not.

## Time

- 2026-12-30 18:12 → (open) task-investigator (study)
