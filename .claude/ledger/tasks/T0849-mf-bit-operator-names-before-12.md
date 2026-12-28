---
id: T0849
title: Micro Focus - B-AND, B-OR, B-XOR, B-EXOR, B-NOT as data names before level 12
short: B-AND 等作数据名
state: planned
priority: high
owner: grammar-engineer
size: XS
estimate_h: 0.2
actual_min: 0
progress: 0
depends: [T0963]
claims: [Cobol.kg expressions]
commits: []
---

## Brief

These words are operators from level 12 on; before it an item may have such a name, but it is taken for the operator (`names_elsewhere.tsv`). Do as d2151a177 does for the B-SHIFT words in `moreArithmeticOp` and `shifted`. Done: the rows are gone from the table, a program with such names runs at MF:2.3 and 4.0.

## Log

- 2026-12-27 16:36 pm: created from T0838.
