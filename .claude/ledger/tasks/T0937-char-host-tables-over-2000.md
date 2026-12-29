---
id: T0937
title: Pro*COBOL - host tables bound as CHAR over 2000 characters come short where the sets differ
short: CHAR 宿主表超 2000 字符
state: running
priority: high
size: M
estimate_h: 2
owner: procobol-engineer
depends: [T0906]
claims: []
progress: 0
---

## Brief

Possible silent wrong result, seen by T0906: a host table of `EXEC SQL VAR ... IS STRING/CHARZ` over 2000 characters, with NLS_LANG in another set than the database and `plsql = "database"`; Oracle Free gave LENGTH 2976 for 3000 characters. Find the page (OCI, bind of CHAR in PL/SQL, the 2000 bytes of CHAR), measure at both databases, for scalars and tables, CHARF, CHARZ and STRING, SQL statements and blocks; then the right value or a refusal before the block runs, alike in run, compiled and Java.

## Time

## Log

## Result

## Notes for others

### Research, 2026-12-29, 2

Rows PLB-040 to 052 (7f4556d9d); evidence docs/evidence/sql.md#procobol-text-tables-of-a-block. The cause for STRING is another than the brief has: Table 6-1 of the guide maps STRING, VARCHAR and LONG VARCHAR to a PL/SQL table of VARCHAR2, not of CHAR; the comment in crates/cobaltite-description/src/sql/to_database.rs (kinds) and database.rs (TableKind::Char) says the manuals give none, which is wrong. CHAR stays for CHARZ and CHARF. That a VARCHAR table goes as CHAR is read in the code, not run. The measurements needed are listed in the evidence.

### Measured, 2026-12-29, procobol-engineer

~/.cobaltite/patches/batch295/t0937-t0908/measured-binds.tsv (code beside it: measure.patch); columns: bytes of a byte bind or 0, set of the database, NLS_LANG, case, result of Oracle Database Free 23.26.4. ASCII letters; elements of 2000 to 8001 and 32767.
- Table of VARCHAR2: LENGTH is right for 2000 to 8001 bytes, both sets, each NLS_LANG. 32767 is refused by our own limit, but for US7ASCII, where it is right.
- Table of CHAR (now STRING): short from 2001 with US7ASCII (3000 gives 2844 or 2980), from 8000 with UTF8, at 8001 with AL32UTF8 at a JA16SJIS database. LENGTHB stays right.
- CHARF, bound by bytes: right up to 8001; a table of 32767 given to a TABLE OF CHAR parameter is short in five of eight combinations.
- A table of VARCHAR2 given to a parameter TABLE OF CHAR is ORA-06550, and so is CHAR to TABLE OF VARCHAR2: the change for STRING stops programs which pass it to a TABLE OF CHAR.
