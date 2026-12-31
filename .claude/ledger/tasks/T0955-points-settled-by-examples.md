---
id: T0955
title: Pro*COBOL and OpenESQL - points which the vendors' examples settle or narrow
short: 示例定论的 SQL 未定点
state: blocked
wait_reason: "第 1 部分已完成，第 2 到 4 部分还没立项"
priority: high
owner: procobol-engineer
sprint: 306
depends: [T0951, T0911]
claims: []
size: M
estimate_h: 4
actual_min: 19
progress: 20
started: 2026-12-31 05:57
updated: 2026-12-31 13:05
kind: code
phases: [study, design, code, unit]
---

## Brief

From T0951; pages and quoted code in `~/.cobaltite/patches/examples/procobol.tsv`. Read the page before you change a point.

- USQ085 (OpenESQL, SELECT INTO tables, more rows than the table): 30 rows into OCCURS 25 give 25 rows, SQLCODE +1, SQLSTATE 21000, SQLWARN4 W, SQLERRD(3) 25 (BKDBDBHOSTU002 of VC 11.0, dbhost.htm of SE 5.1 WP2, values of HRDBRHESQL0T). The joining of the pages is a reading: say so in the evidence.
- USQ027: RETURNING variables are those of the INTO descriptor (10-17, 10-14); numbering from 1 is a reading.
- USQ030: the name is cut to its buffer, DEPARTMENT with maximum 5 gives DEPAR (Pro*C 19, 15.3.8 and 15.3.11); CUR-VNAMEL stays open.
- USQ041: DESCRIBE INPUT with more place-holders than WITH MAX sets COUNT below 0 (sample 12, 10-22); we refuse. The amount is not told: Pro*COBOL's DESCRIBE of a select list tells it for the same field, look there.
- USQ053: the guide's own VAR example (COMP length, 4-36) is refused with little-endian rules unless COMP5=YES. Valid code of the guide has to run; what the byte order is stays the point.
- Narrowed: USQ089, USQ038, USQ042, USQ112: the text of each point takes in what the example shows.
- A point which is settled leaves the registry (retired, code not used again); its test runs the example.

## Log
- 2026-12-30 13:14 manual-researcher: study of the points in studies/points-2026-12-30.md (results, pages, decisions D1 to D5). No code.
- 2026-12-31 05:57 task-investigator: loop 0 started; read task file, studies/points-2026-12-30.md, points-web/procobol.md and openesql-markup.md.
- 2026-12-31 06:12 task-investigator: `studies/T0955.md` written (103 lines): pages for USQ085/030/041/053/089/038/042/112/027, 14 programs tried in run and Java (/tmp/T0955), code places, neighbours (T0739, T1250, T1212, T1225), affected, assumptions, size 9-12 h against 4, 6 decisions. Gate submit study; progress 15 = loop 0 handed over.
- 2026-12-31 06:24 feasibility-checker: study RETURNED, 6 points; PM decisions D1(a) USQ086 in slice 1; D2 new point for CUR-VNAMEL, unguaranteed=cut, default refuse where read; D3(b) new point, unguaranteed=-n, USQ041 over COUNT stays; D4(b) USQ053 own task after Oracle round-trip trial; D5 0/00000 fewer-at-end, driver error keeps code/state with rows before and SQLERRD(3); D6 reading only. Cut into slice tasks.
- 2026-12-31 07:21 task-investigator: `studies/T0955.md` revised (105 lines): 6 points fixed (USQ042 unregistered alias/stale row 206; sample 12 OUTPUT vs SQL-2149; Pro*C-only truncation; USQ053 COBSQL page and assumption 2 unproved; ODBC trial; D5 driver-error value), slices as separate tasks, decisions D1-D6 applied. ODBC trial on i-07b1f5893076ae67f (`tools/odbc-test.sh --no-fail-fast`): 34/34 + 86/86, 0 failed, exit 0, the USQ085/086/089/112 ODBC tests ok (assumption 8 proved); task folder cleaned. Gate submit study again; progress 20.

## Time
- 2026-12-31 05:57 → 06:12 task-investigator (15 min)
- 2026-12-31 07:17 → 07:21 task-investigator (4 min, loop 0 revision after return; ODBC trial waited on the pool machine in this time)

## Result
- 2026-12-30 pm: USQ081, 085 settled; 089, 030, 041, 053, 112, 038 narrowed: studies/points-2026-12-30.md; D3: 0 and 00000 at unguaranteed; D4: converted to COMP-5 at unguaranteed.
- 2026-12-30 14:12 pm: more from studies/points-web/procobol.md: settled USQ053 (COMP5=YES), USQ116 (ORA-01007), USQ133 (SQLCODE 0); narrowed USQ077, 032, 017, 028, 067, 076, 096, 118, 141; and from openesql-markup.md USQ055 (STOP RUN without COMMIT rolls back). USQ032: the READMEs of 10.1 and 11.1 and the guides disagree: it stays a point that names both. First read the bug lists of the four READMEs in reference/oracle whole (USQ028, 032, 067, 076, 077).
- 2026-12-31 13:05 pm: wake.py: umbrella; slice 1 (T1289 host tables) passed and in next; remaining slices 2-4 + USQ053: PM to create tasks.
