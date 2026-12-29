---
id: T1164
title: OpenESQL through ODBC: the session follows the current connection
short: ODBC：COMMIT 误关别的连接的游标
state: running
priority: high
size: S
estimate_h: 2
owner: procobol-engineer
worktree: ../koopa-rs-odbc298
branch: odbc298
depends: [T0913]
claims: []
progress: 0
batch: 298
---

## Brief

By reading: connections_after is skipped through ODBC, so COMMIT at connection B marks the cursors of A as closed; FETCH of them is refused, or -19519 with ANSI92ENTRY. With answers it is right. Files: crates/cobaltite-description/src/sql/to_odbc.rs, connections.rs. T0739 slice C rests on it (row ODC-074). Prove it first with tools/odbc-test.sh.

## Log
- 2026-12-30 00:59 procobol-engineer: proved on the unmodified code with PostgreSQL: after COMMIT at B, FETCH of the cursor of A is refused as not open. Correction: connection_at asks the driver; row OES-056.

## Time
- 2026-12-30 00:45 → (open) procobol-engineer

## Result

## Notes for others
