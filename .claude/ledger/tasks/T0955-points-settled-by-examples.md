---
id: T0955
title: Pro*COBOL and OpenESQL - points which the vendors' examples settle or narrow
short: 示例定论的 SQL 未定点
state: planned
priority: high
owner: procobol-engineer
depends: [T0951, T0911]
claims: []
size: M
estimate_h: 4
progress: 0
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


## Time

## Result
- 2026-12-30 pm: USQ081, 085 settled; 089, 030, 041, 053, 112, 038 narrowed: studies/points-2026-12-30.md; D3: 0 and 00000 at unguaranteed; D4: converted to COMP-5 at unguaranteed.
- 2026-12-30 14:12 pm: more from studies/points-web/procobol.md: settled USQ053 (COMP5=YES), USQ116 (ORA-01007), USQ133 (SQLCODE 0); narrowed USQ077, 032, 017, 028, 067, 076, 096, 118, 141; and from openesql-markup.md USQ055 (STOP RUN without COMMIT rolls back). USQ032: the READMEs of 10.1 and 11.1 and the guides disagree: it stays a point that names both. First read the bug lists of the four READMEs in reference/oracle whole (USQ028, 032, 067, 076, 077).
