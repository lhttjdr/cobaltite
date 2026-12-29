---
id: T1153
title: OpenESQL through ODBC: DISCONNECT is refused though the vendor's examples end with it
short: ODBC：DISCONNECT 被拒
state: planned
priority: high
size: S
estimate_h: 1
owner: procobol-engineer
worktree: /home/demo/Workspaces/koopa-rs-t0739-describe
branch: t0739-describe
depends: []
claims: []
progress: 0
batch: 298
---

## Brief

Found by studies/T0739.md, section 8. Check which forms (CURRENT, ALL, a name) the pages have, run and Java, and what happens with open cursors and transactions.

## Log
- 2026-12-30 internal-designer: designed: design/openesql-odbc-disconnect.md, design/cases/openesql-odbc-disconnect.tsv (ODD-001 to 027), second commit of t0739-describe. The evidence of t1153-disconnect has to be joined before the code, as the texts of USQ058 rest on it.
- 2026-12-30 PM: decided by the evidence (t1153-disconnect, docs/evidence/sql.md#openesql-open-transaction-at-disconnect): USQ058 keeps its only value rollback and is extended to DISCONNECT; CONNECT RESET the same; refusal stays the default; no point after COMMIT/ROLLBACK or with AUTOCOMMIT. `why` and `searched` of USQ055 and USQ058 are corrected. Designed with T0739 C, same files.
- 2026-12-30 PM: option (b): the evidence of USQ058 is searched again with the five VC 12.0 examples; `commit` as a possible value, still refused by default; touches CONNECT RESET and USQ055.

## Time

## Result

## Notes for others
