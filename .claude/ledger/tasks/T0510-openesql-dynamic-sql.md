---
id: T0510
title: "OpenESQL through ODBC: dynamic SQL (PREPARE, EXECUTE, EXECUTE IMMEDIATE, DESCRIBE)"
owner: runtime-engineer
priority: high
size: M
estimate_h: 3
actual_min: 0
progress: 55
state: running
worktree: ../koopa-rs-t0510-openesql-dynamic
branch: t0510-openesql-dynamic
depends: T0509
claims: crates/cobaltite-description sql/odbc + to_odbc.rs, cobaltite-interp sql (OpenESQL), tests, docs/using/input/openesql.md, compatibility README
---

## Brief

T05100
Find the OpenESQL pages first (VC 12.0 / 11.0 ja; SE 4.0 SP2), cite them in tests. Run through ODBC against PostgreSQL (tools/odbc-test.sh). Java: refuse as "not in Java yet" before running (T0514 ports it). Every refusal added: list it in Result with the test that reaches it. Docs en/zh/ja; compatibility table.

## Time
- 2026-12-25 15:10 → (open) runtime-engineer

## Log

- 2026-12-25 pm: created by splitting T0498 (OpenESQL part 2).
- 2026-12-25 15:12 runtime-engineer: started; reading OpenESQL code and manuals.
- 2026-12-25 16:05 runtime-engineer: pages: PREPARE jmt1742952515913/HRDBRHESQL0M, EXECUTE xhp1742952515067/HRDBRHESQL0G, EXECUTE IMMEDIATE ezh1742952515167/HRDBRHESQL0H, OPEN xth1742952515813/HRDBRHESQL0L, DESCRIBE elf1742952514882/HRDBRHESQL0C, SQLCODE values hqm1742952528237 (-19957 empty text, -19199, -19313), SE 4.0 SP2/5.1 dbdyna.htm. Code written: Odbc prepare/prepared/execute_prepared/execute_immediate; to_odbc arms; points USQ063 (EXECUTE of a query), USQ064 (text/USING not allowed); SQLDA through ODBC refused before conversion; 3 interp tests. DESCRIBE stays refused (SQLTYPE mapping is a follow-up). progress 55 (code+tests written, not compiled; docs, registry docs left).

## Result

## Notes for others
- 2026-12-25 15:10 pm: dispatched (main e293fbb5e).
