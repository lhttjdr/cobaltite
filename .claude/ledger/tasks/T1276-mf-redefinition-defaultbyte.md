---
id: T1276
title: "Micro Focus, level 01 with a longer redefinition: run has X'00' behind the first description where DEFAULTBYTE asks for spaces"
short: "Micro Focus：较长的重定义尾部填成 X"00" 而不是空格"
state: doing
priority: high
size: S
estimate_h: 1.5
actual_min: 9
depends: [T1257]
claims: []
progress: 20
updated: 2026-12-31 13:26
---

## Brief

SHS-150 in design/shared-storage.md (t1257-java edba63e37). run gives X'00', compiled only read. Which bytes does the page name for storage behind the first description?

## Time

- 2026-12-31 13:17 → 13:26 task-investigator (9 min)

## Log

- 2026-12-31 13:26 task-investigator: Study written (studies/T1276.md, 81 lines); pages HRCDRHCDIR2L (VC 11.0 ja etc.) and cyadir read; root `crates/cobaltite-ir/src/lower.rs:2162-2164` `cleared()` fills only `layout.total()`, `extents` at 1965-1969 has the reserved size; `run` and compiled reproduced `zeros` for `a.cbl`, `f.cbl`, `g.cbl`, `DEFAULTBYTE 0/64/65`; NOBOUND `h.cbl`, parameter `k.cbl`, inner group `e.cbl`, `n2.cbl` tried; Java state after T1257 read (existing binary predates it). Decisions D1-D5, open point A7 `first_of_external`. Study submitted at gate; 20% (loop 0).

## Result

Study: studies/T1276.md. No product code changed.
- 2026-12-31 13:26 pm: study PM decisions: D1 NOBOUND keeps X"00"; D2 all rule sets by run.data-without-value; D3 EXTERNAL open point out of T1276; D4 guide row wording as studied; D5 rows SHS 171-190 registered.
