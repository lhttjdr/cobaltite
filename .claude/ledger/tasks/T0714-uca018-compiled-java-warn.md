---
id: T0714
title: Micro Focus - UCA018 at unguaranteed in compiled programs and Java, where the warning can be printed
state: todo
priority: medium
owner: runtime-engineer
size: S
estimate_h: 0.4
actual_min: 0
progress: 0
depends: [T0663]
kind: code
phases: [study, design, code, unit]
---

## Brief

UCA018 (T0595) is refused at every level in compiled programs and Java "because they cannot give the warning". That is not so: Ctx::exit (cobaltite-native/src/described.rs:215) prints noted points, and Java prints such notices for SQL (CobolSql.java:57). Do as T0663 does for UCA040; look for other points with the same reason. Review of T0663, finding 2.

## Time

## Log

- 2026-12-26 18:09 pm: created from the review of T0663.

## Result
