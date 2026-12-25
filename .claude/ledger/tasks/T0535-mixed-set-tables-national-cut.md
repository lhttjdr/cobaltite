---
id: T0535
title: "plsql=database, mixed sets: VARCHAR2 host-table elements and national binds are not checked for a silent cut"
owner: procobol-engineer
priority: high
size: S
estimate_h: 2
actual_min: 0
progress: 0
state: planned
worktree:
branch:
depends: T0506
claims: description sql/to_database.rs table and national binds, Java equivalent
---

## Brief

From T0506 (tasks/T0506-db-path-text-bind-cut.md, Notes for others): In mixed character sets, VARCHAR2 host-table elements and national (NCHAR/NVARCHAR2) binds may be cut silently, as single text binds were; neither has been measured on Oracle Free. Measure, then apply USQ056 (or the right point) before any host variable gets a value. Tests name the page IDs; Java equal or refused before running; docs en/zh/ja. Points: ask the PM for a USQ code. Start after T0506 is merged.

## Time

## Log

- 2026-12-25 pm: created from T0506 report.

## Result

## Notes for others
