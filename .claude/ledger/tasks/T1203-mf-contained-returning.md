---
id: T1203
title: "Micro Focus: a contained program with RETURNING is refused"
short: "Micro Focus：内含程序带 RETURNING 被拒绝"
state: running
priority: high
size: S
estimate_h: 2.5
depends: []
claims: []
progress: 0
batch: 303
updated: 2026-12-30 13:05
---

## Brief

Valid code refused: crates/cobaltite-ir/src/calls.rs:572; HRLHLHDPF602, HRLHLHPDF403. Found by the study of T1145. run, compiled, Java; the graph, check and lint.

## Log
- 2026-12-30 15:08 task-investigator: study written: studies/T1203.md, selfcheck/T1203-points.md, T1203-matrix.tsv (119 lines, 115 programs). One condition refuses it (ir/calls.rs:571); run and compiled are shown right by a stand-in (call convention 1024), Java by reading. New: USING or RETURNING of a GLOBAL LINKAGE item of the container panics in every dialect (semantics/calls.rs:1173, 1908). Estimate 2.5 h in two slices.

## Time
- 2026-12-30 14:35 → 2026-12-30 15:08 task-investigator (T1203 and T1242 together)
