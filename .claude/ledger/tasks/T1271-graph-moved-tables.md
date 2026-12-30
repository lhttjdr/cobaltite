---
id: T1271
title: "Data flow: tables which a count moves: before and after each single change of the count"
short: "数据流图：表里项目位移后读写配对"
state: running
priority: high
branch: t1187-graph
batch: 304
size: M
estimate_h: 3
depends: [T1187]
claims: []
progress: 0
updated: 2026-12-30 20:31
---

## Brief

Slice 3 of T1187, cut out: its rule keeps one before and one after set per count and is refuted by its own row DFL-997 (N set in statements 1 and 5, TAIL written in 2 and 3: the read gets {3}, not {2,3}). To correct in the design: E1 to E5 in tasks/T1187-graph-more-reads.md (Result), selfcheck/T1187-logs/code-stop.log and between_model.py: pairing by each single change (two node sets per change; cost and DFL-1031 anew), moved and layout.moves inside table elements and level 66 (DFL-1006), addresses.renewed without unknown ones (DFL-1003), INITIAL programs, SET of RM/COBOL with several groups. The rest of the design of slice 3 passed (d630cc8a7), binding points B1 to B4 of selfcheck/T1187-points.md belong here.

## Time

- 2026-12-30 19:27 → 2026-12-30 19:58 design (after T1268; about 12 minutes of it waiting for a place of local-run)
- 2026-12-30 20:31 → (open) semantics-engineer (code)

## Log

- 2026-12-30 19:58: design in 0adbc7ae0 (koopa-rs-t1268-places): design/dataflow.md "An item which the count moves", rows DFL-993 to 1011, 1028 to 1031, 1035 to 1049, 1055 to 1063. A bit for each count "changed since" in place of the pairs. Model and logs: selfcheck/T1271-logs (model.py, model.log, why.log, controls.log).
- 2026-12-30 20:14: return 1 answered in 20c8fa5d8 (rows in c3255c383): P14 to P17; model.py reads the expected values from the table; DFL-1068 to 1072; a mark for a write by another name too. Submitted again.
- 2026-12-30 20:31 semantics-engineer: code started in koopa-rs-t1187-graph, on slice 1 of T1187; no pool machine is up.
