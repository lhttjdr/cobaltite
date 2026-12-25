---
id: T0542
title: "Java fails a PL/SQL block whose VARRAW group has length 0 ('(1:0) is not within 4 characters'); Rust runs it"
owner: procobol-engineer
priority: medium
size: S
estimate_h: 1
actual_min: 0
progress: 0
state: running
updated: 2026-12-25 18:40
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0541-raw-varraw
branch: t0541-raw-varraw
depends: T0518
claims: Java CobolSql block binds
---

## Brief

From T0518 (tasks/T0518-raw-length-mismatch.md, Open): Java rejects a VARRAW group of length 0 as a block bind, while run executes it. Make Java bind it as run does (cross-check test with RG-LEN 0), or refuse before running. Tests name the page IDs; Rust and Java equal; docs en/zh/ja. Start after T0518 is merged.

## Time

- 2026-12-25 18:40 → (open) procobol-engineer

## Log

- 2026-12-25 pm: created from T0518 report.

## Result

## Notes for others
- 2026-12-25 18:39 pm: dispatched after batch 267 (main 1b7641b8d), branch t0541-raw-varraw. One agent: T0541, T0544, T0542.
