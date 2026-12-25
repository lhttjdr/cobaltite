---
id: T0604
title: "ASSIGN-PRINTER() / "" : printer file named after the SELECT name"
owner: runtime-engineer
priority: high
size: M
estimate_h: 2
actual_min: 0
progress: 0
state: planned
worktree:
branch:
depends: T0594 T0597 T0603
claims: crates/cobaltite-rules options.rs (ASSIGN-PRINTER), interp file assignment
---

## Brief

ASSIGN-PRINTER with the empty value: ASSIGN TO PRINTER without a file name writes to a file named after the SELECT file name, cut to the OS limit, no extension unless PRINT-EXT (HRCDRHCDIR58). Spelling () in OC 4.1, SE 1.0-5.1, ED 2.1-2.3; "" from ED/VC 2.3U1 to 12.0 (HRCDRHCDIR1E, sej1742953123279). A file name in the clause wins. Letter case of the name and dd_ mapping are not told: register a point (refuse at default) where a program reaches them. Evidence: tasks/T0597-mf-comp-unpacked-printer.md (Result) and docs/evidence/micro-focus.md#mf-comp-unpacked-assign-printer (branch t0597-mf-comp-unpacked, 07d1ef498). Tests name the page IDs; docs en/zh/ja; compatibility table; Java same or refused before running.

## Time

## Log

- 2026-12-26 pm: created from T0597's Result.

## Result

## Notes for others
- 2026-12-26 00:47 pm: note: T0597 review scopes the COMP"UNPACKED" bytes to 2.3U2 on (UNPACKED parameter from 2.3U2; ED 2.2 names RM/COBOL 2.0 with plus 0Bh); "" spelling from ED 2.3U1, VC from 2.3U2.
