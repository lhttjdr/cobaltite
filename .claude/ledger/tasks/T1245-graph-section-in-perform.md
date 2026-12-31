---
id: T1245
title: "Graph: the order of evaluation of a section used as a function in FROM, BY and UNTIL of PERFORM VARYING"
short: "流程图：PERFORM 条件里调用段函数时的求值顺序"
state: todo
priority: low
size: M
estimate_h: 2.5
depends: [T1196]
claims: []
progress: 0
updated: 2026-12-30 14:38
kind: code
phases: [study, design, code, unit]
---

## Brief

Split off T1196 (commit f9ea78265, in_perform in registers.rs; branch kept as t1196-in-perform). Serves only programs which run refuses. Review 3 of T1196: condition-1 goes to the end or to condition-2, condition-2 to the statements or to X going up (HRLHLHPDFB01); rows behind a PERFORM with AFTER; a section in a subscript of the varied item (P12 to P14 of selfcheck/T1196-points.md). DFL-957, 958, 970 to 987.
- `PERFORM WITH TEST AFTER` in line: the section is in the flow only once, before the first round (t1.cbl, t3.cbl of the T1196 review); it belongs to this task.
