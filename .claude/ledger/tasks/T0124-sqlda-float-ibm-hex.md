---
id: T0124
title: Method 4 FLOAT (4) buffers under IBM rules (COMP-1 hexadecimal?)
owner: manual-researcher, then procobol-engineer
priority: 2
size: L
estimate_h: 3
actual_min: 0
progress: 0
state: planned
worktree: ../koopa-rs-t0124-sqlda-float
branch: t0124-sqlda-float
depends: [T0109]
claims: [crates/cobaltite-runtime/src/sql.rs (oracle_sqlda float), crates/cobaltite-java/src/CobolSql.java (float)]
evidence: []
commits: []
updated: 2026-12-22 00:54
---

## Brief

Found by T0109 (see tasks/T0109-procobol-method4-byte-order.md, Open): method-4 FLOAT (4) buffers are read as little-endian IEEE under every rule set, IBM included, where COMP-1 may be hexadecimal float. Research first: what the Pro*COBOL guide (10.2 / 19c / 23ai) says about FLOAT external type 4 and COMP-1/COMP-2 per platform, and what our IBM rules say about COMP-1. Then fix or refuse, with a test naming the page. Starts after T0109 is merged.

Added 2026-12-22 00:54 from the T0109 review (tasks/T0109-procobol-method4-byte-order.md, Log 00:54):
- The method-4 length fields of VARCHAR/VARRAW/LONG VARCHAR/LONG VARRAW (types 9, 15, 94, 95) are read big-endian through `signed_prefix` (crates/cobaltite-description/src/sql.rs:934), also under MF rules. Search the manual first (guide table 11-2, VARYING, COMP5), then fix or refuse.
- Delete the leftover crates/cobaltite-interp/tests/sql/cases.rs.orig (from merge c5bdd0cfd).

## Time

## Log

## Result

## Notes for others
