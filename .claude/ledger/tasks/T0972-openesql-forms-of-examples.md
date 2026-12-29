---
id: T0972
title: OpenESQL - forms which the examples show and we refuse: FOR READ ONLY of a prepared cursor, INCLUDE sqlca in lower case, CALL f INTO
short: OpenESQL 示例写法被拒绝
state: blocked
priority: high
size: S
estimate_h: 3
owner: docs-writer
worktree: /home/demo/Workspaces/koopa-rs-t0970-openesql-forms
branch: t0970-openesql-forms
depends: []
claims: [OpenESQL grammar and INCLUDE]
progress: 85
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
- 2026-12-29 12:03 Written together with T0970 (same worktree, one patch); not compiled, no test run. Test commands: T0970, Result.

## Time
- 2026-12-29 11:36 → 12:03 docs-writer

## Result
Patch and test commands: T0970, Result. Blocked: needs a machine.

- `FOR READ ONLY` and `FOR UPDATE [OF ...]` behind a prepared statement; `INCLUDE sqlca` in either case on every platform.
- `CALL f INTO` stays refused with OpenESQL: it is for the directive PROCOB, "Applies to .NET applications only" (iwp1742952484631, iaq1742951816041 of Visual COBOL 12.0). The message says so.
- Affected: none, as these forms were refused.

## Notes for others
