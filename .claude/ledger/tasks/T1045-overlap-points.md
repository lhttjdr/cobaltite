---
id: T1045
title: Overlapping storage in STRING, UNSTRING, INSPECT, INITIALIZE and IBM MOVE: both vendors call the result undefined, run gives one without a word
short: 重叠存储：结果未定义的语句
state: planned
priority: high
size: S
estimate_h: 5
owner: runtime-engineer
worktree:
branch:
depends: [T1030, T1046]
claims: [crates/cobaltite-ir, crates/cobaltite-interp, crates/cobaltite-java, crates/cobaltite-llvm]
progress: 0
batch: 294
---

## Brief

Part B of the table in tasks/T1030-*.md (19 rows). Undefined by the page is a registered point: refused by default, a level that takes the value of run. Raised only where the parts really overlap, before anything is changed; the same in run, compiled and Java. It stops programs that run today: Affected, guide with a tested example.

## Log

## Time

## Result

## Notes for others

### Research, 2026-12-29

Rows: `design/cases/rules-to-code.tsv`, page `design/rules-to-code.md` (branch t0997-mf-research, dce94e7d4). A row moves with its id into the table of its area, with its case program, when it is coded. NUM-420 to 445, FILES-520 to 523; evidence `#overlapping-operands`. The rule is wider than the title: arithmetic, READ/RETURN INTO, WRITE/REWRITE/RELEASE FROM. Two defects which are no points: MF STRING within one data description (NUM-422), GC UNSTRING into its own sender (NUM-445). To decide first: for IBM the point also stops `MOVE x(2:) TO x(1:)` and `MOVE x TO x(2:)` (NUM-432). CALLS-580 to 596 and 608 then get the refusal at the default level.

### Research, 2026-12-29, 2

Second part, e7420372d: rows NUM-446 to 448 new, NUM-431, 441 and 443 changed. By IBM's own words two forms are settled and run: both operands begin at the same byte (NUM-446), and the fill with one character (NUM-447), where run gives a wrong value today. The shift to the left stays the point. Unguaranteed for a shift to the right: byte by byte from the left. A check message only for a certain overlap; the message names the setting.
