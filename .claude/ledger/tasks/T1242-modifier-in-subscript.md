---
id: T1242
title: "A reference modification inside a subscript is taken for the operand's own: 15 other places in semantics"
short: "下标里的部分引用被当成字段本身的：另外 15 处"
state: running
priority: high
size: S
estimate_h: 2
depends: [T1196]
claims: []
progress: 0
batch: 303
updated: 2026-12-30 14:20
---

## Brief

Found by grep in T1196 (list in its task file), none tried. Table: each place x form x reader (check, lint, graph, run, compiled, Java). One function for the question.
