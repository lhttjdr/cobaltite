---
id: T1276
title: "Micro Focus, level 01 with a longer redefinition: run has X'00' behind the first description where DEFAULTBYTE asks for spaces"
short: "Micro Focus：较长的重定义尾部填成 X"00" 而不是空格"
state: doing
priority: high
size: S
estimate_h: 2
actual_min: 41
sprint: 306
depends: [T1257]
claims: []
progress: 50
updated: 2026-12-31 14:01
kind: code
phases: [study, design, code, unit]
---

## Brief

SHS-150 in design/shared-storage.md (t1257-java edba63e37). run gives X'00', compiled only read. Which bytes does the page name for storage behind the first description?

## Time

- 2026-12-31 13:17 → 13:26 task-investigator (9 min)
- 2026-12-31 13:28 → 13:38 feasibility-checker (10 min)
- 2026-12-31 13:39 → 14:01 internal-designer (22 min)

## Log

- 2026-12-31 13:26 task-investigator: Study written (studies/T1276.md, 81 lines); pages HRCDRHCDIR2L (VC 11.0 ja etc.) and cyadir read; root `crates/cobaltite-ir/src/lower.rs:2162-2164` `cleared()` fills only `layout.total()`, `extents` at 1965-1969 has the reserved size; `run` and compiled reproduced `zeros` for `a.cbl`, `f.cbl`, `g.cbl`, `DEFAULTBYTE 0/64/65`; NOBOUND `h.cbl`, parameter `k.cbl`, inner group `e.cbl`, `n2.cbl` tried; Java state after T1257 read (existing binary predates it). Decisions D1-D5, open point A7 `first_of_external`. Study submitted at gate; 20% (loop 0).

## Result

Study: studies/T1276.md. No product code changed.
- 2026-12-31 13:26 pm: study PM decisions: D1 NOBOUND keeps X"00"; D2 all rule sets by run.data-without-value; D3 EXTERNAL open point out of T1276; D4 guide row wording as studied; D5 rows SHS 171-190 registered.
- 2026-12-31 13:38 feasibility-checker: base worktree t1276 bf24e61ef (product identical to local main 45881a6e7, 7 ledger-only commits ahead). Proved by reading + main binary trials: A1 (cleared 2164 fills layout.total; extents 1965-1969), A2 (fill extent for Own data records), A4 (emit embeds p.memory; no native fill), A6 (order cleared then initial_values, 879-881; GC+MF VALUE behind test), A7 (first_of_external 2108-2119 MF only; RM/GC surroundings), A8 (raw Byte in run.rs:362-368 and areas.rs:846). A3 corrected: memory is assembled at lower.rs:976 after blocks are lowered (909), so cleared()/initial_values() can move below statements; NOBOUND reaching already in semantics `leaves_its_table` + `self.program.uses` (Use.program holds nested uses), no new helper needed. Caveats design must handle: Java `find_reaching` needs IR Within.reach==Record, while `leaves_its_table` is also true where `is_checked` (slides Some for ODO with bytes after, or is_bits) and for non-literal arithmetic subscripts folded to a literal; replicate `slides`/`is_bits` in the detector or scan blocks via `unknown::places`/`end_places`. A5: ir.memory readers are areas.rs 777/794/867, data.rs 1258, assigned.rs 118, pointers.rs 595; existing `starting_values behind*` 3/3 pass in pool (17.9 s, i-0093dd7053ef96046 baseline), numeric item in tail follows new bytes as a normal MF record (needs case). Nested GLOBAL NOBOUND trial gives ZERO (main binary); level 77 trial ZERO, layout R=6. Size: 1.5 h tight, 2 h realistic. Verdict PASS.
- 2026-12-31 13:39 internal-designer: cannot begin design: selfcheck/T1276-points.md is missing (task-work: ask the PM for it and do not begin; gate.py proof refuses a design without P1.. lines). Also gates.tsv has no `pass study` for T1276 (only submit 13:26 and 13:38). Blocked on PM.
- 2026-12-31 14:01 internal-designer: PM fixed study pass and points; points bullets normalized to lines starting P# for gate.py proof (content unchanged). Design a3cc4c21d on t1276 (base origin/main a6219fb66, merged --ff-only; product same as bf24e61ef): design/shared-storage.md new section "The bytes behind the first description in run and compiled programs" + slice 9; design/cases/shared-storage.tsv SHS-150 updated (state ok) and SHS-171..190 added; matrix selfcheck/T1276-matrix.tsv 193 lines; proof selfcheck/T1276-design.tsv 45 lines, gate.py proof whole; rule-against-rows log selfcheck/T1276-logs/rule-against-rows.log 22 row programs tried today + 7 controls. Design uses post-pass after all programs lowered with note_reaching hook in placed/whole_table mirroring Java find_reaching via shared cobaltite_ir::reaches_record (no sem leaves_its_table), recorded values spans; cleared/initial_values stay at 879-880. Rows need call_cases harness to pass --rules for non-called cases (GC+MF/ACU/RM rows). Submitted design at gate; progress 50% (design loop handed over).
