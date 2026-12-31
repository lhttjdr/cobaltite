---
id: T1275
title: "Calls between dialects: RETURN-CODE after a program whose header has RETURNING, called without it"
short: "跨编译器调用：RETURNING 之后 RETURN-CODE 未知"
state: todo
priority: medium
size: M
estimate_h: 4
depends: [T1227]
claims: []
progress: 0
updated: 2026-12-30 20:01
kind: code
phases: [study, design, code, unit]
---

## Brief

studies/T1227.md section 10, CALLS-1753 to 1755. The CALL runs; a value both sides agree on is RETURN-CODE; else it is not known and the stop is where a statement looks at it. Decided by the PM 2026-12-30: at the end of the run the status is the called program's RETURN-CODE in run, compiled and Java alike, with a warning. Belongs here too: GC calls MF with RETURNING and an item of another description than the header: 1792 for 7, no message. And IBM TRUNC(BIN): MOVE 12345 TO RETURN-CODE gives 2345 (found.md).
- 2026-12-30 21:11 PM: also here (found by T1227): Java: a GnuCOBOL or IBM caller of a Micro Focus program with GOBACK GIVING 7 keeps RETURN-CODE 0, run gives 7 (call_one in java/src/calls.rs).
