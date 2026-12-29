---
id: T1153
title: OpenESQL through ODBC: DISCONNECT is refused though the vendor's examples end with it
short: ODBC：DISCONNECT 被拒
state: planned
priority: high
size: S
estimate_h: 1
owner: procobol-engineer
worktree:
branch:
depends: []
claims: []
progress: 0
batch: 297
---

## Brief

Found by studies/T0739.md, section 8. Check which forms (CURRENT, ALL, a name) the pages have, run and Java, and what happens with open cursors and transactions.

## Log
- 2026-12-30 PM: option (b): the evidence of USQ058 is searched again with the five VC 12.0 examples; `commit` as a possible value, still refused by default; touches CONNECT RESET and USQ055.

## Time

## Result

## Notes for others
