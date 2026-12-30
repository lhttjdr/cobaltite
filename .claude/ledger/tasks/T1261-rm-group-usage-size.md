---
id: T1261
title: "RM/COBOL and Micro Focus DIALECT"RM": the size of a group's USAGE also goes to items with a USAGE of their own: wrong layout"
short: "RM 与 DIALECT"RM"：组的 USAGE 长度误用到有自己 USAGE 的项目"
state: running
priority: high
size: S
estimate_h: 1
depends: []
branch: t1256-usage
claims: []
batch: 304
progress: 30
updated: 2026-12-30 19:09
---

## Brief

build.rs:2338; LRM 12 p. 141, HRLHLHDRMF01U909. Slice E of studies/T1256.md.

## Time
- 2026-12-30 18:44 → 2026-12-30 19:09 feasibility-checker (0 min, counted in T1256; study check and designs of T1261, T1256, T1253)

## Log
- 2026-12-30 18:54 feasibility-checker: study passed with corrections (studies/T1256.md section 11); points written; design begun in koopa-rs-t1256-usage
- 2026-12-30 19:09 feasibility-checker: design handed over: 11c87d919, design/usage-bytes.md, UBY-001 to 011, proof whole; docs tests green. MF with DIALECT"RM" does not run: only layout, check and graph are wrong there. Progress 30 % = study passed, design handed over
