---
id: T1263
title: "RETURN from an SD with several record lengths gives undefined bytes (892739616, status 0): IBM, Micro Focus with HOSTFD"
short: "SORT 文件多种记录长度时 RETURN 读到未定义字节"
state: todo
priority: high
size: M
estimate_h: 2.5
depends: [T1228,T1230]
claims: []
progress: 0
updated: 2026-12-30 18:52
kind: code
phases: [study, design, code, unit]
---

## Brief

The real defect behind T1230 (studies/T1230.md).
- 2026-12-30 20:12 PM: FILES-1332 belongs here: RETURN INTO of a short record sends the whole area in IBM, ISO 1985, Micro Focus and HOSTFD; the length of the record at RETURN is needed.
