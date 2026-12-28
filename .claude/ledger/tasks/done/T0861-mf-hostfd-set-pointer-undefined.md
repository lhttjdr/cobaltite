---
id: T0861
title: Micro Focus - SET P TO Q does not check undefined bytes of Q
state: dropped
priority: high
owner: runtime-engineer
size: S
estimate_h: 0.3
actual_min: 0
progress: 0
depends: [T0707]
claims: [cobaltite-ir undefined.rs, SET of pointers]
---

## Brief

SET P TO Q where Q has undefined bytes (short READ, HOSTFD record area) is not checked, so UFI040 can be missed silently. With HOSTFD it is reachable only when both points of the GLOBAL/HOSTFD refusals are unguaranteed; look at the marks of a short READ first. Fix in run, compiled and Java, with cases in mf_hostfd/cases.rs.

## Time

## Log

- 2026-12-28 23:04 pm: created from the report on batch 290 (T0707).
- 2026-12-28 23:06 pm: dropped: done within T0707 in batch 290 (review of 8911ba963).

## Result
