---
id: T1164
title: OpenESQL through ODBC: the session follows the current connection
short: ODBC：COMMIT 误关别的连接的游标
state: merged
priority: high
size: S
estimate_h: 2
owner: procobol-engineer
worktree: ../koopa-rs-odbc298
branch: odbc298
depends: [T0913]
claims: []
progress: 100
batch: 297
updated: 2026-12-30 03:13
---

## Brief

By reading: connections_after is skipped through ODBC, so COMMIT at connection B marks the cursors of A as closed; FETCH of them is refused, or -19519 with ANSI92ENTRY. With answers it is right. Files: crates/cobaltite-description/src/sql/to_odbc.rs, connections.rs. T0739 slice C rests on it (row ODC-074). Prove it first with tools/odbc-test.sh.

## Log
- 2026-12-30 00:59 procobol-engineer: proved on the unmodified code with PostgreSQL: after COMMIT at B, FETCH of the cursor of A is refused as not open. Correction: connection_at asks the driver; row OES-056.
- 2026-12-30 01:04 procobol-engineer: 392276e28; 72 odbc tests with PostgreSQL green, 11 of the answers green, manual_pages and docs_contents green. design_cases has 3 faults of procobol-host-variables.tsv (PHV-405, 407 twice) which are in unit297 as well.

## Time
- 2026-12-30 00:45 → 01:03 procobol-engineer

## Result
- 392276e28 on odbc298. connection_at (connections.rs) asks the driver for the current connection. Row OES-056; guide en, zh, ja under COMMIT.
- Affected: a program which reads a cursor on after COMMIT or ROLLBACK at another connection: it stopped, or got -19519 with ANSI92ENTRY; now the next row.

## Notes for others
- OES-056 is a new row id: register it in row-ids.md.
- 2026-12-30 03:13 pm: pushed with the first part of batch 297 (6a6b5bda6).
