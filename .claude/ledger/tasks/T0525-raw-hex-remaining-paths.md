---
id: T0525
title: "RAW still arrives as hex: GET DESCRIPTOR without DATA, Java DBMS_SQL route, SQLDA SELDVTYP 23"
owner: procobol-engineer
priority: high
size: M
estimate_h: 2.5
actual_min: 0
progress: 0
state: running
worktree: ../koopa-rs-t0525-raw-hex-paths
branch: t0525-raw-hex-paths
depends: T0519
claims: description sql (descriptor GET, method 4 SQLDA), Java CobolDatabase DBMS_SQL route
---

## Brief

Wrong data left after T0519: (1) ANSI descriptor items without DATA, read later by GET DESCRIPTOR, still hold hex, so GET into a VAR RAW host variable gets the hex characters as bytes; (2) Java's DBMS_SQL route (normal cursor with a LONG column at a JA16SJIS database) does not apply the hex-to-bytes conversion; (3) Oracle Method 4 SQLDA with SELDVTYP 23 not looked into: confirm on Oracle Free, fix if hex. Same basis as T0501/T0519.

Source: tasks/T0519-ansi-descriptor-raw-fetch.md and T0516-returning-raw-varraw.md (Result, Open). Done: code checklist of the ledger README (refusals at their place, Java same or refused before running, docs en/zh/ja, compatibility table, Oracle Free on the task slot).

## Time

## Log

- 2026-12-25 pm: created from the T0516/T0517/T0519 report.

## Result

## Notes for others
- 2026-12-25 16:02 pm: dispatched after batch 263 (RAW branch merged, main 7810f2180).
