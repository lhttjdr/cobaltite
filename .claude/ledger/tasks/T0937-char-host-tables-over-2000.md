---
id: T0937
title: Pro*COBOL - host tables bound as CHAR over 2000 characters come short where the sets differ
short: CHAR 宿主表超 2000 字符
state: planned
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
