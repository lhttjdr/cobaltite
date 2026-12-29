---
id: T0908
title: Pro*COBOL - PIC X(32767) with PICX=VARCHAR2 gives ORA-06502 for its last bytes
short: 最长字符变量的末尾字节
state: running
priority: high
owner: procobol-engineer
worktree:
branch:
depends: [T0659, T0906]
claims: []
size: S
estimate_h: 1
actual_min: 0
progress: 0
updated: 2026-12-29
---

## Brief

Open point 1 of T0659 (its Result): PIC X(32767) with PICX=VARCHAR2 and NLS_LANG in the set of the database: the last 3 bytes (AL32UTF8) or the last byte (JA16SJIS) give ORA-06502 in run, compiled programs and Java, where a Pro*COBOL program runs. A bind sized in bytes may correct it. Neighbours: PICX=CHARF, VARCHAR items, RAW, host tables, the national set.

## Cases

## Log

## Result

## Notes for others

### Research, 2026-12-29, 2

Rows PLB-060 to 069 (f2db7e0dd); evidence docs/evidence/sql.md#procobol-text-of-32767-bytes. The brief is right: bind by bytes (sizeIsBytes of dpiConn_newVar; vendor/oracle has it for CHAR and RAW). PLB-011 pins ORA-06502 as right and changes; docs/using/input/interpreters.md tells the limit, in three languages. To measure at both databases first.

### Measured, 2026-12-29, procobol-engineer

~/.cobaltite/patches/batch295/t0937-t0908/measured-binds.tsv (code beside it: measure.patch); columns: bytes of a byte bind or 0, set of the database, NLS_LANG, case, result of Oracle Database Free 23.26.4.
- Now, VARCHAR2 sized in characters, OUT of 32765 to 32767 bytes: ORA-06502 at AL32UTF8 with NLS_LANG AL32UTF8; at JA16SJIS with NLS_LANG AL32UTF8 the value comes cut to 32764 without an error of Oracle.
- Sized as 32767 bytes (`sizeIsBytes`): every OUT and IN OUT from 100 to 32767 bytes comes whole, both databases, NLS_LANG AL32UTF8, UTF8, JA16SJIS and US7ASCII; also 10922 katakana at AL32UTF8.
- Still ORA-06502 with it: 10923 katakana at AL32UTF8, which are 32769 bytes there. At JA16SJIS 16383 katakana (32766 bytes) with NLS_LANG AL32UTF8 come cut to 32766 bytes without an error.
- Elements of a table: whole where our own size limit let them through; the limit refuses 32765 and more with AL32UTF8.
