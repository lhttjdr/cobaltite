---
id: T0908
title: Pro*COBOL - PIC X(32767) with PICX=VARCHAR2 gives ORA-06502 for its last bytes
short: 最长字符变量的末尾字节
state: blocked
priority: high
owner: procobol-engineer
worktree: ../koopa-rs-t0908-binds
branch: t0908-t0937-binds (f393de8e7)
depends: [T0659, T0906]
claims: []
size: S
estimate_h: 1
actual_min: 14
progress: 85
updated: 2026-12-29
---

## Brief

Open point 1 of T0659 (its Result): PIC X(32767) with PICX=VARCHAR2 and NLS_LANG in the set of the database: the last 3 bytes (AL32UTF8) or the last byte (JA16SJIS) give ORA-06502 in run, compiled programs and Java, where a Pro*COBOL program runs. A bind sized in bytes may correct it. Neighbours: PICX=CHARF, VARCHAR items, RAW, host tables, the national set.

## Cases

## Time
- 2026-12-29 11:14 → 11:42 procobol-engineer (T0907, T0908 and T0937 together)

## Log
- 2026-12-29 11:42 Code, Java, tests, tables, guide and evidence written; not compiled in Rust (javac without errors, precheck text ok): waits for a machine. Patch ~/.cobaltite/patches/batch295/t0937-t0908/0001-*.patch, on 1deb5a6a5.

## Result
A text of a block and an element of a host table are bound in bytes: 32765 to 32767 bytes come whole, in run, compiled programs, the interpreter and Java (PLB-011, 012, 070). Java refuses an element of exactly 32767 bytes, as its driver takes 32766; where the block gave it, its changes are undone (PLB-071). The research rows PLB-060 to 065 and 069 of f2db7e0dd become ok with it; 063, 066 to 068 are unchanged.

Affected: a program which got ORA-06502 for such a value gets the value; docs/using/input/interpreters.md, "The interpreter of PL/SQL" (en, zh, ja).

Known limit: a table which goes whole to a routine that gives an element of 32767 bytes ends in Java with the error of the driver.

To run: T0907, "Commands for the Oracle run". Not tested yet: everything in Rust and with a database.

## Notes for others

### Research, 2026-12-29, 2

Rows PLB-060 to 069 (f2db7e0dd); evidence docs/evidence/sql.md#procobol-text-of-32767-bytes. The brief is right: bind by bytes (sizeIsBytes of dpiConn_newVar; vendor/oracle has it for CHAR and RAW). PLB-011 pins ORA-06502 as right and changes; docs/using/input/interpreters.md tells the limit, in three languages. To measure at both databases first.

### Measured, 2026-12-29, procobol-engineer

~/.cobaltite/patches/batch295/t0937-t0908/measured-binds.tsv (code beside it: measure.patch); columns: bytes of a byte bind or 0, set of the database, NLS_LANG, case, result of Oracle Database Free 23.26.4.
- Now, VARCHAR2 sized in characters, OUT of 32765 to 32767 bytes: ORA-06502 at AL32UTF8 with NLS_LANG AL32UTF8; at JA16SJIS with NLS_LANG AL32UTF8 the value comes cut to 32764 without an error of Oracle.
- Sized as 32767 bytes (`sizeIsBytes`): every OUT and IN OUT from 100 to 32767 bytes comes whole, both databases, NLS_LANG AL32UTF8, UTF8, JA16SJIS and US7ASCII; also 10922 katakana at AL32UTF8.
- Still ORA-06502 with it: 10923 katakana at AL32UTF8, which are 32769 bytes there. At JA16SJIS 16383 katakana (32766 bytes) with NLS_LANG AL32UTF8 come cut to 32766 bytes without an error.
- Elements of a table: whole where our own size limit let them through; the limit refuses 32765 and more with AL32UTF8.
- Not measured: a DATE put into a bind of 32767 bytes at AL32UTF8.

