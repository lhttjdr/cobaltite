---
id: T0860
title: GnuCOBOL - STOP RUN with a number is accepted by cobc and not executed here
state: todo
priority: medium
owner: runtime-engineer
size: S
estimate_h: 0.4
actual_min: 0
progress: 0
depends: [T0599]
claims: [rule types.stop-run-number for GC dialects, STOP RUN in run, compiled and Java]
kind: code
phases: [study, design, code, unit]
---

## Brief

Measured in T0599 (adc9d1399): cobc 3.2 takes `STOP RUN 7` and `STOP RUN N` with all 11 `-std` values tried; the exit codes were 7 and 5. Here the rule types.stop-run-number says "not executed" for GC. Execute it for the GC dialects (rule value with the measured source), with run, compiled and Java equal, and the exit code tested. Measure the edges first: negative numbers, more than 255, a data item with decimals.

## Time

## Log

- 2026-12-28 22:54 pm: created from the report on T0599.

## Result
