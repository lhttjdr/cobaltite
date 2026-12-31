---
id: T1259
title: "Micro Focus: EXTERNAL file on a device, records of 4 and 8 bytes: a compiled program writes 4 bytes where run writes 8 (UFI052=unguaranteed)"
short: "Micro Focus：EXTERNAL 打印文件两种记录长度时编译版字节不同"
state: todo
priority: medium
size: S
estimate_h: 1.5
depends: [T1217]
claims: []
progress: 0
updated: 2026-12-30 17:56
kind: code
phases: [study, design, code, unit]
---

## Brief

Row FILES-1235, compiled wrong. cbl_write does not know which program writes.
- Also: OPEN EXTEND of an EXTERNAL file (finding of T1217 by reading; see studies/T1258.md).
