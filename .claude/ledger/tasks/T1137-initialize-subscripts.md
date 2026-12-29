---
id: T1137
title: INITIALIZE whose subscript lies in what it changes: what the pages say, and the point
short: INITIALIZE 下标在被改内容内
state: running
priority: high
size: S
estimate_h: 3.5
owner: internal-designer
worktree: ../koopa-rs-t1137-initialize
branch: t1137-initialize
depends: [T1126]
claims: []
progress: 10
actual_min: 24
batch: 298
---

## Brief

Taken out of T1126. Question: INITIALIZE G(I) / GE(I) where the subscript is in the storage the statement changes: evaluated once before, or again for each elementary item? Micro Focus, IBM, ISO 1985, GC. Start: docs/evidence/README.md#subscripts-by-the-general-rule and design/evaluate-when.md section 6 in worktree koopa-rs-t1126-evaluate-when (db5729cb4), review 2 in tasks/T1126 points 1 and 2. First the full search (skill evidence-search: vendor examples, other versions, web in three languages), then design and rows: a refusal asks what is certainly the same storage, so that a table and its subscript as two parameters still run; rows for both in LINKAGE and only one; code, message and --unspecified example. Then the loops of README, Stages.

Rows taken out of T1126: ~/.cobaltite/patches/batch297/t1126/part-b/initialize-for-T1137.tsv

## Log
- 2026-12-30 PM: decided 1a, 2a (IBM, ISO:1985, RM, MF; C of the old K), 3a, 4a. Slices 1 and 2 here, coded after T1126; GC later. Also here: Java, `INITIALIZE A(I) REPLACING NUMERIC-EDITED BY 5` drops the subscript and javac rejects it (statements.rs:774).

- 2026-12-30 00:06 task-investigator: study written, studies/T1137.md. progress 100 % is of loop 0 only. Pages read, cobc 3.2 measured, run and Java tried, web searched. No code, no commit.

## Time

- 2026-12-29 23:42 → 2026-12-30 00:06 task-investigator (study)
- 2026-12-30 00:18 → (open) internal-designer (design)

## Result

Loop 0: [studies/T1137.md](../studies/T1137.md). Once for IBM, ISO 1985/2002 and RM by the general rule; Micro Focus by ANSI only; GC again for each item, measured. Four decisions in section 8, one of them for T1126.

## Notes for others
