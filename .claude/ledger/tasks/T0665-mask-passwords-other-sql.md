---
id: T0665
title: Mask passwords in SQL other than CONNECT (CREATE or ALTER USER ... IDENTIFIED BY, database links)
short: SQL 里的密码遮盖
state: planned
priority: high
owner: procobol-engineer
size: S
worktree: ../koopa-rs-t1007-sql
branch: t1007-t0627-t0665
estimate_h: 0.4
depends: [T0513]
---

## Brief

T0513 masks every CONNECT form in messages, the statement record, JSON, ir, Java comments and the graph export (cobaltite-core). Statements such as CREATE USER, ALTER USER, CREATE DATABASE LINK, SET ROLE ... IDENTIFIED BY are not masked. Go by the SQL Language Reference; the same outputs, the same table test.

## Time

- 2026-12-29 11:43 → (open) procobol-engineer (T1007, T0627 and T0665 together)

## Log

- 2026-12-26 11:58 pm: created from T0513.
- 2026-12-26 12:13 pm: also: `shortened` in crates/cobaltite-ir/src/syntax.rs quotes the first 60 characters of an unsupported statement, which could hold the password of a nested CONNECT (from T0513, not proven). Test the masking of EXECUTE SQL CONNECT in Java too.
- 2026-12-26 12:15 pm: the leak through `shortened` is shown by reading (review of T0513), on main too: dialect MF, F indexed, READ F PREVIOUS AT END EXEC SQL CONNECT 'U/PW1' END-EXEC END-READ; files.rs:939-951 quotes PW1 in the refusal.
