---
id: T1403
title: "Guide: a program of Micro Focus 2.3 Update 2 moves to 9.0: what is different"
short: "指南：程序从 Micro Focus 2.3 搬到 9.0，哪些地方不同"
state: running
updated: 2027-01-01 13:31
priority: high
size: S
estimate_h: 3
owner: docs-writer
depends: [T1402]
after: []
claims:
  - docs/using/from-2-3-to-9-0.md
  - docs/zh/using/from-2-3-to-9-0.md
  - docs/ja/using/from-2-3-to-9-0.md
  - docs/README.md
  - docs/zh/README.md
  - docs/ja/README.md
  - apps/cobaltite-cli/tests/guide_from_2_3_to_9_0.rs
kind: code
batch: -
phases: [study, design, code, unit]
sprint: 2027-01-01
---

## Brief

- List 2 of studies/T1401.md with tested examples, en, zh, ja. Three change results without a word: FASTINIT, INITIALIZE with DEPENDING ON, DISPLAY of signed numbers in dialects of the mainframe. Not shown at all: the default of OPTIMIZECURSORS, COBCH0649.

## Log
- 2027-01-01 13:31 → (open) docs-writer: worktree t1403 from main (d1495b61d8); T1402 not in main yet, so 9.0 commands without --rules MF in the guide need the tree with T1402 (batch311) to run the guide test.

## Time
- 2027-01-01 13:31 → (open) docs-writer

## Result

## Notes for others
