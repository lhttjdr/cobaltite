---
id: T0749
title: Java tests - a JVM warning about /tmp/hsperfdata is taken for the answer of the compiler, so a test fails now and then
state: dropped
priority: medium
owner: java-engineer
size: XS
estimate_h: 0.2
actual_min: 0
progress: 0
depends: []
---

## Brief

Seen in batch 282: `a_stray_line_fails_one_request` (java `--test sql`) failed once and passed three times. Start the test compiler with `-XX:-UsePerfData`, or read only its own answers.

## Time

## Log

- 2026-12-26 19:33 pm: created from the report of the merge of batch 282.

## Result

- 2026-12-27 18:20 pm: dropped, done with T0852 (same warning).
