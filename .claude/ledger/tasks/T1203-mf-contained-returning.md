---
id: T1203
title: "Micro Focus: a contained program with RETURNING is refused"
short: "Micro Focus：内含程序带 RETURNING 被拒绝"
state: running
priority: high
size: S
estimate_h: 2.5
depends: []
claims: [crates/cobaltite-semantics/src/{calls,uses,prototypes}.rs, crates/cobaltite-graph/src/again.rs, crates/cobaltite-ir/src/calls.rs, crates/cobaltite-java/tests/micro_focus.rs, design/calls.md, design/cases/calls.tsv]
branch: t1203-returning
worktree: ../koopa-rs-t1203-returning
progress: 30
batch: 303
updated: 2026-12-30 16:56
---

## Brief

Valid code refused: crates/cobaltite-ir/src/calls.rs:572; HRLHLHDPF602, HRLHLHPDF403. Found by the study of T1145. run, compiled, Java; the graph, check and lint.

## Log
- 2026-12-30 15:08 task-investigator: study written: studies/T1203.md, selfcheck/T1203-points.md, T1203-matrix.tsv (119 lines, 115 programs). One condition refuses it (ir/calls.rs:571); run and compiled are shown right by a stand-in (call convention 1024), Java by reading. New: USING or RETURNING of a GLOBAL LINKAGE item of the container panics in every dialect (semantics/calls.rs:1173, 1908). Estimate 2.5 h in two slices.
- 2026-12-30 16:13 feasibility-checker and internal-designer: study checked and passed; design written: design/calls.md 'Programs within another one', rows CALLS-1500 to 1509 (slice 1, crash) and 1520 to 1545 (slice 2, rule). The crash comes with every GLOBAL item of the container, also WORKING-STORAGE and FD. Java of slice 2 is by reading: first thing in its code.

- 2026-12-30 16:13 internal-designer: design handed in, f84d2c9df; docs tests green. No product code.

- 2026-12-30 16:56 internal-designer: review 1 answered, b3b1a467f: CALLS-150 to 159 restored (my script had dropped them by a prefix); crash for all dialects and header forms; GnuCOBOL as defect with the measurement; check and graph tell that the effect is not known.

## Time
- 2026-12-30 14:35 → 2026-12-30 15:08 task-investigator (T1203 and T1242 together)
- 2026-12-30 15:09 → 2026-12-30 16:13 feasibility-checker, internal-designer (T1242 and T1203 together; paused about 40 minutes)
- 2026-12-30 16:27 → 2026-12-30 16:56 internal-designer (T1242 and T1203 together)
