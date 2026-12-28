---
id: T0954
title: Pro*COBOL - OPEN of a cursor of a prepared INSERT, UPDATE or DELETE is refused, but it is valid and executes the statement
short: OPEN 动态 INSERT 等被拒绝
state: planned
priority: high
owner: procobol-engineer
depends: [T0933]
claims: []
size: S
estimate_h: 2
progress: 0
---

## Brief

Found by T0951 in Oracle's examples; row `NEW-OPEN-DML` of `~/.cobaltite/patches/examples/procobol.tsv` (pages and code).

- Pro*COBOL 10.2, 11-25: "Then, OPEN executes the SQL statement"; samples 10 and 12 (dynamic SQL method 4); Pro*C 19: "If the statement is not a query ... completed after the OPEN".
- Today every OPEN at a database goes to `into_result_set`, which refuses what is no SELECT. Look at Java and compiled too, at the mock, and at DDL and PL/SQL blocks.
- Expected: SQLCODE 0, the row in the table, SQLDFND 0. SQLERRD(3): the samples print the row count from it, 8-8/8-9 says "zeroed after an OPEN": measure at Oracle Free (Pro*COBOL itself is not there: the count which the database gives) and register what stays open.
- `sample10.in` types only a SELECT: let sample 10 and 12 run with INSERT, UPDATE, DELETE and a DDL too, in all three ways.
- FETCH after such an OPEN, CLOSE, and a second OPEN are rows.

## Log

## Time

## Result
