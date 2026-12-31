---
id: T0560
title: "OpenESQL [NOPLAN] with TARGETDB=POSTGRESQL: pages disagree, register as a USQ point"
owner: procobol-engineer
priority: medium
size: S
estimate_h: 0.7
actual_min: 0
progress: 0
state: todo
worktree:
branch:
depends: T0540 T0545
claims: crates/cobaltite-rules/unspecified/sql.toml, docs/unspecified-behaviour.md (en/zh/ja), OpenESQL prefix lowering
kind: code
phases: [study, design, code, unit]
---

## Brief

T0540 refuses `[NOPLAN]` with TARGETDB=POSTGRESQL plainly at every level because pages disagree (ogr1742952786371 vs the NOPLAN page; contradiction recorded in docs/evidence/sql.md:150). The T0540 reviewer (tasks/T0540-openesql-statement-prefixes.md, Log 19:31) notes that no page settles which is right, so under design.md it is a point: register the next free USQ code (ask the PM; USQ079 is T0545's), refused by default and at measured (no measured source), accepted at unguaranteed with its warning. Tests at the refusing place at the default level and at unguaranteed with the level texts; registry and inventory counts; docs en/zh/ja.
After T0540 and T0545 merge (both touch the registry).

## Time

## Log

- 2026-12-25 pm: created from the T0540 review.

## Result

## Notes for others
