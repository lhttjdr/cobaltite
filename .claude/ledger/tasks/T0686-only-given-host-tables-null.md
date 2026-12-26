---
id: T0686
title: Pro*COBOL - elements of a host table that a block only gives values: Oracle gives NULL, our PL/SQL interpreter and the description answers keep them
state: planned
priority: high
owner: procobol-engineer
size: S
estimate_h: 0.6
depends: [T0656]
---

## Brief

From the Result of tasks/T0662-*.md (measured on Oracle Database Free) and its review; on main too for texts and numbers:

1. The PL/SQL interpreter and the answers of a description file keep the old elements where Oracle returns NULL. Make them equal, with tests against Oracle.
2. `BULK COLLECT INTO x LIMIT :V(1)`: V is taken as OUT and a text or RAW element loses its value. Add LIMIT to END_INTO, in Java and Rust.
3. The other candidates in the Result of T0662.

## Log

- 2026-12-26 16:15 pm: created from T0662.
4. onlyIn (CobolDatabase.java:2202) returns false for any compile error, not only PLS-00363: at JA16SJIS P(:E(1)) with IN in a block that does not compile that way gives NULL for a blank E(1) silently; refuse when the error is not PLS-00363. 5. At JA16SJIS a loop over blank elements is refused after the block though main ran it right when the loop covers all of them. 6. java.md (en/zh/ja): name the case IF ... THEN P(:E(1)) where the call does not run (NULL instead of the empty text, on main too).
