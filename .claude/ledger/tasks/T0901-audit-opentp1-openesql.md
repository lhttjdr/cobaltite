---
id: T0901
title: Audit of finished work - OpenTP1 and OpenESQL
short: 补查：OpenTP1、OpenESQL
state: running
priority: high
owner: procobol-engineer
worktree: ../koopa-rs-t0901-audit-opentp1-openesql
branch: t0901-audit-opentp1-openesql
depends: []
claims: [design/cases/opentp1-openesql.tsv]
size: M
estimate_h: 2
actual_min: 0
progress: 0
updated: 2026-12-29
---

## Brief

One area of the audit; how: tasks/T0872-audit-other-areas.md ("How an audit is done"). Defects are noted, not corrected; the PM makes the tasks.

Area: OpenTP1 calls with their status codes over a transaction; OpenESQL statements, options and SQLCA.

## Time
- 2026-12-29 08:16 → (open) procobol-engineer

## Cases

## Log

## Result

## Added by the PM

Doubt of T0873: `Session::serve` sets `rollback_only` to false, so TXINFORM in a service may say TX-ACTIVE where the transaction of the client can only roll back (PCBL0183).
