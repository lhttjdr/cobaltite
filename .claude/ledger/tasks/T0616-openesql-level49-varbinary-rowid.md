---
id: T0616
title: "OpenESQL binary host variables: level-49 VARBINARY, ROWID, non-ASCII bytes under Shift_JIS, LONG-VARBINARY levels and dialect, NULL before length"
owner: procobol-engineer
priority: high
size: M
estimate_h: 3.5
actual_min: 0
progress: 0
state: planned
worktree:
branch:
depends: T0580
claims: crates/cobaltite-description/src/sql.rs (host types), to_odbc.rs, Java CobolSql types
---

## Brief

Left open by T0580 (tasks/T0580-openesql-host-tables-rest.md, Result): an implicit level-49 group (not SQL TYPE) used as VARBINARY with a binary column, and the expansion of SQL TYPE ROWID. Find the OpenESQL pages (GUID-B5BE97B5, GUID-03F56450, tvg1742952540748 and the ROWID page), implement or refuse at the place with a test; Java equal or NOT_YET; docs en/zh/ja.

Also from the T0580 review (tasks/T0580-openesql-host-tables-rest.md, Review):
2. `only_ascii` (sql.rs:2062): with a source encoding such as Shift_JIS, VARBINARY and BINARY host variables with non-ASCII bytes are refused before ODBC would send their bytes as they are (also BINARY before T0580). Valid code refused: fix with a test.
3. LONG-VARBINARY parts are always level 03, even when declared at 05 or deeper.
4. The VARBINARY/LONG-VARBINARY expansion applies to every dialect; GUID-03F56450 says LONG-VARBINARY is OpenESQL only.
5. `param` reads the VARBINARY length before the NULL indicator, so a NULL with a garbage length is an error.

## Time

## Log

- 2026-12-26 pm: created from T0580's Open.

## Result

## Notes for others
