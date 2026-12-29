---
id: T0972
title: OpenESQL - forms which the examples show and we refuse: FOR READ ONLY of a prepared cursor, INCLUDE sqlca in lower case, CALL f INTO
short: OpenESQL 示例写法被拒绝
state: running
priority: high
size: S
estimate_h: 3
owner: docs-writer
worktree: /home/demo/Workspaces/koopa-rs-t0970-openesql-forms
branch: t0970-openesql-forms
depends: []
claims: [OpenESQL grammar and INCLUDE]
progress: 0
batch: 295
---

## Brief

NEW-PREPARED-CURSOR-READ-ONLY (dbdyna.htm, vrs1742952484075), NEW-INCLUDE-SQLCA-LOWER (GUID-0BEAA445, no platform set), NEW-CALL-INTO-OPENESQL (from VC 12.0, iaq1742951816041). Evidence and rows: /home/demo/.cobaltite/patches/examples/procobol.tsv (T0951), one test for each NEW- row, naming its page.

## Cases

| # | Case | Result |
|---|---|---|
| 1 | `DECLARE c1 SCROLL CURSOR FOR dsql2 FOR READ ONLY` (dbdyna) | opens and fetches as without |
| 2 | `... FOR UPDATE [OF columns]` (vrs1742952484075) | updatable cursor |
| 3 | 1 and 2 with another precompiler | refused, of OpenESQL |
| 4 | `INCLUDE sqlca` with no platform, unix, windows (GUID-0BEAA445, rfw1742951802437) | the built-in SQLCA |
| 5 | An own `sqlca.cpy` in a folder before | that one |
| 6 | `CALL f (:X) INTO :Y` (iaq1742951816041) | stays refused: PROCOB (iwp1742952484631 of 12.0) "Supports the Pro*COBOL syntax for calling database functions", needs DBMAN=ADO, .NET only; the message says so |

## Log

## Time
- 2026-12-29 11:36 → (open) docs-writer

## Result

## Notes for others
