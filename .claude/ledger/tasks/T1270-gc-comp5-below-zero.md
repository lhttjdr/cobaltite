---
id: T1270
title: "GnuCOBOL: SUBTRACT, ADD, SET DOWN BY and SUBTRACT CORRESPONDING on an unsigned COMP-5 item which goes below zero"
short: "GnuCOBOL：无符号 COMP-5 减到负数时结果错"
state: running
priority: medium
branch: t1256-usage
batch: 304
size: S
estimate_h: 2
depends: []
claims: []
progress: 30
actual_min: 42
updated: 2026-12-30 20:00
---

## Brief

PIC 9(4) COMP-5, N = 0, SUBTRACT 1 FROM N: cobc 3.2 gives 65535, run and Java 1. ADD -3 to 1: 65534, ours 2; SET N DOWN BY 1: 65535, ours 1; SUBTRACT CORRESPONDING 65533, ours 3. COMPUTE and GIVING agree with cobc. Measured values: ~/.cobaltite/scratch-moved/T1253-review/negative.log. Measure too: other sizes, signed items, COMP-X, COMP, INDEX, ON SIZE ERROR, binary-truncate no, other -std. GC dialects alone: Micro Focus follows its page. Before T1253.

## Time
- 2026-12-30 19:18 → 2026-12-30 20:00 feasibility-checker (42 min)

## Log
- 2026-12-30 20:00 feasibility-checker: study (studies/T1270.md) and design handed over: NUM-740 to 757, design/move-arithmetic.md. Found: level 66 as receiver (NUM-754, defect row); 9(2)V99 COMP-5 with two operands and -std=ibm gives 2.00, ours 6.00
- 2026-12-30 20:00 PM: it changes results, so it is no small task by the README: its study is checked by a second reviewer beside the review of the design, though the gate took "small:".
