---
id: T0994
title: Java - a stop by division by zero or a subscript has the message of run
short: Java 报错文字与 run 一致
state: running
priority: high
size: S
estimate_h: 2
owner: java-engineer
worktree: ../koopa-rs-t0994-java-error-texts
branch: t0994-java-error-texts
depends: [T0968]
claims: [crates/cobaltite-java]
progress: 0
batch: 294
---

## Brief

Defect 19 of T0896 (MDR-056 to 061, 131): division by zero and a subscript outside its table stop Java with the text of the Java library ("Division by zero", "Index 4 out of bounds for length 3"); place and status are right. The message of run in Java too, with a test which compares the ways. T0960 (place of errors in Java) is beside it.

## Log

## Time

- 2026-12-29 11:13 → (open) java-engineer

## Result

## Notes for others
