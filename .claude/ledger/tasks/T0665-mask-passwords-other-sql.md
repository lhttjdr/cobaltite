---
id: T0665
title: Mask passwords in SQL other than CONNECT (CREATE or ALTER USER ... IDENTIFIED BY, database links)
short: SQL 里的密码遮盖
state: blocked
priority: high
owner: procobol-engineer
size: S
worktree: ../koopa-rs-t1007-sql
branch: t1007-t0627-t0665
estimate_h: 0.4
depends: [T0513]
actual_min: 15
---

## Brief

T0513 masks every CONNECT form in messages, the statement record, JSON, ir, Java comments and the graph export (cobaltite-core). Statements such as CREATE USER, ALTER USER, CREATE DATABASE LINK, SET ROLE ... IDENTIFIED BY are not masked. Go by the SQL Language Reference; the same outputs, the same table test.

## Time

- 2026-12-29 11:43 → 12:25 procobol-engineer (T1007, T0627 and T0665 together)

## Cases

Pages: SQL Language Reference 26, chapters 10 to 19 (syntax of each statement with IDENTIFIED BY, REPLACE, SECRET, transport_secret); the same in 21.

| where | cases | rows |
|---|---|---|
| form | each statement of crates/cobaltite-core/tests/data/statement-passwords.txt; EXTERNALLY, GLOBALLY, USING package, EXTERNAL STORE are none | PST-366 |
| place | static; literal of EXECUTE IMMEDIATE, PREPARE, block; host variable with the statement; variable joined with `||`; USING | PST-367 |
| output | message, refusal, record (json, sql), ir, unknown, graph (format 24), Java comment; not the SQL sent | PST-366 |
| nested | CONNECT in a refused statement of COBOL (`shortened`) | PST-368 |
| none | value of INSERT, SELECT; MOVE and VALUE of COBOL; statements of SQL Server and Db2 (not yet) | unit tests, guide |

## Log

- 2026-12-26 11:58 pm: created from T0513.
- 2026-12-26 12:13 pm: also: `shortened` in crates/cobaltite-ir/src/syntax.rs quotes the first 60 characters of an unsupported statement, which could hold the password of a nested CONNECT (from T0513, not proven). Test the masking of EXECUTE SQL CONNECT in Java too.
- 2026-12-26 12:15 pm: the leak through `shortened` is shown by reading (review of T0513), on main too: dialect MF, F indexed, READ F PREVIOUS AT END EXEC SQL CONNECT 'U/PW1' END-EXEC END-READ; files.rs:939-951 quotes PW1 in the refusal.
- 2026-12-29 12:25 Committed 4710ede06. Patches: ~/.cobaltite/patches/batch295/t1007-t0627-t0665/. Not compiled in Rust, no test run: javac without errors, rustfmt as a parse check, `precheck.py text 569d9b11d` clean. Waits for a machine; commands in T1007. The Java reading of the passwords was run by itself over both files of forms and the 57 pairs of the unit tests: all equal.

## Result

The passwords of the statements of Oracle are *** in messages, the record, ir, unknown, the graph and the Java comments, also in dynamic statements, host variables and USING. The leak by `shortened` is closed (with --dialect ibm: READ F PREVIOUS with a CONNECT in it).

Affected: who reads a password in these outputs, or copies an answer from them, finds ***; a base layer of graph format 23 is refused, write it anew (docs/using/input/sql.md, "Passwords in the statements of Oracle"; docs/ai/graph-export/README.md).

At the join: the graph format is 24 here, and also in the data-flow tree (t0924-snap); one 24 is enough where both are in the batch.

Open: GRANT ... IDENTIFIED BY and ADMINISTER KEY MANAGEMENT are not understood by the grammar and refused, though valid (SQL Language Reference 26, chapters 10 and 18). The passwords of SQL Server and Db2 (CREATE LOGIN, SET ENCRYPTION PASSWORD) are not masked.
