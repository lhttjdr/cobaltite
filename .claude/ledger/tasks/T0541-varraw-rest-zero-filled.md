---
id: T0541
title: "After a short RAW, the rest of a VARRAW's data is set to zero bytes, which no page states"
owner: procobol-engineer
priority: high
size: S
estimate_h: 1
actual_min: 0
progress: 0
state: running
worktree:
branch:
depends: T0518
claims: description sql fitted_bytes, Java fittedBytes, sql.toml
---

## Brief

From T0518 (tasks/T0518-raw-length-mismatch.md, Open): When fewer bytes arrive than a VARRAW's data area, the rest is filled with zero bytes; no page says what SQLLIB leaves there. Search the Pro*COBOL guide once more (VARRAW, 4-18/4-19, 7-4); if silent, register a point (ask the PM for a USQ code) and refuse a program that reads that area, or leave it unchanged if a page says so. Literal decide, tests at default and non-default level. Tests name the page IDs; Rust and Java equal; docs en/zh/ja. Start after T0518 is merged.

## Time

## Log

- 2026-12-25 pm: created from T0518 report.

## Result

## Notes for others
- 2026-12-25 17:11 pm: unblocked once T0518 merges (ready-to-merge). Also fix the stray space before a comma in docs/using/input/sql.md (T0518 review nit).
- 2026-12-25 18:39 pm: dispatched after batch 267 (main 1b7641b8d), branch t0541-raw-varraw. One agent: T0541, T0544, T0542.
