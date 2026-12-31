---
id: T1262
title: "check tells DAT001 falsely for a table whose bytes an item behind it shows after the count changes (ODOSLIDE, IBM)"
short: "check：可变长表的字节改由后面项目显示时误报未使用"
state: doing
priority: high
size: S
estimate_h: 4.5
depends: [T1187]
claims: []
progress: 15
updated: 2026-12-31 13:30
---

## Brief

Row DFL-1011 of the design of T1187 (defect).

## Time
- 2026-12-31 13:19 → 2026-12-31 13:30 task-investigator (11 min)

## Log
- 2026-12-31 13:30 task-investigator: loop 0 study `studies/T1262.md` (70 lines): 15 trials with the 12-30 12:41 binary (`~/.cobaltite/scratch-moved/T1262`); defect is in both directions (DAT001 and DAT003) for IBM, MF ODOSLIDE, GC, FUJITSU; controls (NOODOSLIDE, no count change, literal T(1), DFL-1002 overwrite) stay true; code places named (uses.rs Judge::facts/remarks/sharing/overlap, counts.rs moved/room, graph moved.rs); no manual search needed (pages SC27-8713-03 p. 206, HRLHLHPDF40F; warnings are ours); 12 assumptions A1-A12; size: 1.5 h too low, S1 4-5 h (M), S2 +3-4 h, exact graph-solver reuse L; decisions D1-D5. Blocked on claims: T1268 and T1242 (doing) claim semantics/src/uses.rs, docs/using/unused-values.md, design/cases. Gate: study submitted. Progress 15% (study written).
- 2026-12-31 13:30 pm: study PM decisions: D1 both directions DAT001+DAT003 (same root); D2 graph reachability match; D3 unknown dialects treated as may-move (withhold remark); D4 small rule in semantics now, one-walk root as follow-up; D5 code waits T1268 merge into next and T1242 code; DFL 1080-1100 registered; estimate 1.5 -> 4.5 h, M.
