---
id: T0538
title: "Pro*COBOL: cursors and prepared statements survive RELEASE and a new CONNECT"
owner: procobol-engineer
priority: high
size: S
estimate_h: 2
actual_min: 0
progress: 0
state: planned
worktree:
branch:
depends: T0522
claims: crates/cobaltite-description/src/sql (session state on RELEASE/CONNECT), Java CobolSql
---

## Brief

From T0522 (tasks/T0522-statements-after-release.md, Open): after COMMIT/ROLLBACK RELEASE and a new CONNECT, cursors opened and statements prepared before the RELEASE are still kept, so with the answers a FETCH or EXECUTE of them still runs (wrong result). The Pro*COBOL guide says RELEASE frees cursors (p. 3-11) and statements must be re-prepared after logging off and reconnecting (p. 9-10). Make RELEASE drop them (per context and AT database), so later use fails as the pages say; where the result code is not given, register a point (ask the PM for a USQ code). Rust and Java equal, cross-check tests at the database and answers paths. Docs en/zh/ja. Start after T0522 is merged.

## Time

## Log

- 2026-12-25 pm: created from T0522 report.

## Result

## Notes for others
