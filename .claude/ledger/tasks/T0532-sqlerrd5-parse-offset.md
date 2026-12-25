---
id: T0532
title: "Pro*COBOL: SQLERRD(5) (parse error offset) is never set; programs read a stale value"
owner: procobol-engineer
priority: high
size: S
estimate_h: 1.5
actual_min: 0
progress: 10
state: running
worktree: ../koopa-rs-t0532-sqlerrd5
branch: t0532-sqlerrd5
depends: T0473
claims: crates/cobaltite-description sql (SQLCA tell), Java CobolSql tell, tests, docs/using/input/sql.md
---

## Brief

From T0473 (tasks/T0473-sqlerrd1.md, Result item C): SQLERRD(5) should hold the offset of a parse error, as the Pro*COBOL Programmer's Guide says (find the page; the T0473 record names the SQLCA pages). Cobaltite never sets it, so a program reads a stale value: a wrong result. Set it from the database's parse error offset (ODPI-C/JDBC) and in the answers path, Rust and Java equal with cross-check tests. Where a page is silent (e.g. which statements reset it to 0), register a point (ask the PM for a USQ code), literal decide, tests at default and non-default level. Tests name the page IDs; docs en/zh/ja. Start after T0473 is merged (same tell code).

## Time
- 2026-12-25 16:54 → (open) procobol-engineer

## Log

- 2026-12-25 pm: created from T0473 report.
- 2026-12-25 16:54 procobol-engineer: started; reading T0473 Result and the code.
- 2026-12-25 17:12 procobol-engineer: evidence: Pro*COBOL 19 8.3.3.4 p. 8-7/8-8: offset in SQLERRD(5) on a parse error; "If your SQL statement does not cause a parse error, Oracle sets SQLERRD(5) to zero". Silent: which text the offset counts in (the precompiler rewrites static SQL; ODPI gives bytes of the text sent), and whether statements Oracle may not parse (FETCH, CLOSE, ...: the set of USQ028) set it. Plan: SqlArea.offset + reads_offset (IR), Ending.parse_offset with the text parsed, answers key `parse-offset`, Failed::Database offset from dpiErrorInfo.offset, JDBC OracleDatabaseException.getErrorPosition; USQ076 for the silent cases. Size is more than S: remaining estimate 4 h (database path in Rust and Java, tests). progress 10 (evidence + design).

## Result

## Notes for others
- 2026-12-25 16:53 pm: dispatched after batch 265 (main 6c6a8c9d7).
