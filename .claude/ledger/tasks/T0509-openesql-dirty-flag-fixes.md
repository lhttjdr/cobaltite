---
id: T0509
title: "OpenESQL: no-row UPDATE/DELETE marks connection dirty; side-effect SELECT; CONNECT RESET with uncommitted; small open items"
owner: runtime-engineer
priority: high
size: S
estimate_h: 1.5
actual_min: 0
progress: 70
started: 2026-12-25 13:16
updated: 2026-12-25 13:38
state: running
worktree: ../koopa-rs-t0509-openesql-dirty-flag
branch: t0509-openesql-dirty-flag
depends: T0144
claims: crates/cobaltite-description sql/odbc + to_odbc.rs, cobaltite-interp sql (OpenESQL), tests, docs/using/input/openesql.md, compatibility README
---

## Brief

T05090
Find the OpenESQL pages first (VC 12.0 / 11.0 ja; SE 4.0 SP2), cite them in tests. Run through ODBC against PostgreSQL (tools/odbc-test.sh). Java: refuse as "not in Java yet" before running (T0514 ports it). Every refusal added: list it in Result with the test that reaches it. Docs en/zh/ja; compatibility table.

## Time
- 2026-12-25 13:16 → (open) runtime-engineer

## Log

- 2026-12-25 pm: created by splitting T0498 (OpenESQL part 2).
- 2026-12-25 13:17 runtime-engineer: started; read brief, T0144 Result round 3, T0498 log.
- 2026-12-25 13:38 runtime-engineer: pages searched: CONNECT bcj1764777205979, DISCONNECT iij1742952484981/HRDBRHESQL0D/rhesql0d, nbj1742952474252, SE 4.0 SP2 dbesql/dbembe silent on RESET with open transaction -> USQ058; -19701/-19702 two texts in every version (hqm1742952528237, SE 2.0-5.1, VC 3.0-10.0) -> USQ059.
- 2026-12-25 13:38 runtime-engineer: code: driver tracks touched connections (Maybe/Surely), PostgreSQL asked via txid_current_if_assigned (no-row UPDATE/DELETE and reads = no change, side-effect SELECT = change), other kinds Maybe -> USQ055 with 'may have changed' text; CONNECT RESET checks changes before any disconnect (USQ058, unguaranteed rolls back first); USQ059 in own_code when SQLERRM read; SQL_NO_TOTAL via got() helper. First EC2 run: 14/16 interp odbc ok (2 used take_reached instead of interp reached(), fixed), description 10/10, docs table test failed (rows added since). progress 70 (code+tests+docs written, rerun pending).

## Result

## Notes for others
- 2026-12-25 13:16 pm: dispatched (main fef5e85fd).
