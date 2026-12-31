---
id: T1207
title: "MQI: only the bytes a CALL names must be known"
short: "MQ：只检查实际用到的字节"
state: doing
priority: high
size: S
estimate_h: 3.5
depends: [T1141]
claims: []
progress: 0
updated: 2026-12-31 21:18
parent: T1141
kind: code
phases: [study, design, code, unit]
---

## Brief

Slice B of studies/T1141.md (section 3): MQINQ by its selectors, output-only fields left out. Test with the stub libmqic_r.so (~/.cobaltite/scratch-moved/T1141/stub), first a trial in the pool with feature mq.
