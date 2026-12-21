---
id: T0124
title: Method 4 FLOAT (4) buffers under IBM rules (COMP-1 hexadecimal?)
owner: manual-researcher, then procobol-engineer
priority: 2
size: L
estimate_h: 3
actual_min: 0
progress: 60
state: running
worktree: ../koopa-rs-t0124-sqlda-float
branch: t0124-sqlda-float
depends: [T0109]
claims: [crates/cobaltite-runtime/src/sql.rs oracle_sqlda FLOAT and VARCHAR prefixes, crates/cobaltite-description/src/sql.rs signed_prefix, CobolSql.java same parts, docs input.md method 4]
evidence: []
commits: []
updated: 2026-12-22 02:23
---

## Brief

Found by T0109 (see tasks/T0109-procobol-method4-byte-order.md, Open): method-4 FLOAT (4) buffers are read as little-endian IEEE under every rule set, IBM included, where COMP-1 may be hexadecimal float. Research first: what the Pro*COBOL guide (10.2 / 19c / 23ai) says about FLOAT external type 4 and COMP-1/COMP-2 per platform, and what our IBM rules say about COMP-1. Then fix or refuse, with a test naming the page. Starts after T0109 is merged.

Added 2026-12-22 00:54 from the T0109 review (tasks/T0109-procobol-method4-byte-order.md, Log 00:54):
- The method-4 length fields of VARCHAR/VARRAW/LONG VARCHAR/LONG VARRAW (types 9, 15, 94, 95) are read big-endian through `signed_prefix` (crates/cobaltite-description/src/sql.rs:934), also under MF rules. Search the manual first (guide table 11-2, VARYING, COMP5), then fix or refuse.
- Delete the leftover crates/cobaltite-interp/tests/sql/cases.rs.orig (from merge c5bdd0cfd).

## Time

- 2026-12-22 02:07 → (open) procobol-engineer

## Log

- 2026-12-22 02:06 pm: dispatched (user: finish high priority quickly); worktree from main
- 2026-12-22 02:23 procobol-engineer: research: Table 11-2 (10.2 11-12) FLOAT=COMP-1/COMP-2, 11-14 'length of COMP-1 numbers on your system'; VARYING expands to PIC S9(4) COMP (4-21); Getting Started Windows 10.2 2-2: COMP-5=yes makes generated items COMP-5, COMP-5=no 'do not run on Intel' -> SQLLIB reads length fields in machine order. Code: OracleSqlda.binary_floats, External.little_prefix (method 4 only; VAR stays big-endian, open), meta VERSION 25, Java same; test oracle_method_4_float_and_length_fields; cases.rs.orig deleted; docs en/zh/ja. progress 60 (code+docs, tests pending)

## Result

## Notes for others
