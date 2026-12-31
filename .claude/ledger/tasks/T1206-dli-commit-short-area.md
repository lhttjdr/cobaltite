---
id: T1206
title: "DL/I: GU, CHKP and ROLB into a too short area are refused after the commit or rollback; CHNG ignores an options list"
short: "DL/I：提交后才因区域太短被拒绝"
state: todo
priority: medium
size: S
estimate_h: 1.5
depends: [T1141]
claims: []
progress: 0
updated: 2026-12-30 13:16
parent: T1141
kind: code
phases: [study, design, code, unit]
---

## Brief

Decision 3 of studies/T1141.md and 'Found beside it' of its report (IMS 13 p. 89).
- Symbolic CHKP with messages does not return the next message (IMS13 p. 40).
- DEQ with lock class A gives status GL; the page allows A to J (IMS 13 p. 7).
- Found by reading (T1141): with `mode = "single"` and no `now`, GU of the I/O PCB is refused only after the replies went out.
