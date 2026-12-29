---
id: T0758
title: Pro*COBOL Java - an EXEC SQL statement longer than 65535 bytes of UTF-8 makes a Java literal that does not compile
short: 超长 SQL 的 Java 翻译
state: running
priority: high
owner: runtime-engineer
worktree: ../koopa-rs-t0758-long-sql
branch: t0758-long-sql
size: S
estimate_h: 0.5
actual_min: 0
progress: 70
depends: [T0725]
---

## Brief

Found by reading in T0725 (tasks/T0725-java-json-xml-statements.md), not tested. T0725 split long literals for JSON and XML; do the same for SQL and PL/SQL text. First prove it with a test (a long PL/SQL block with kanji). Check other long literals too (VALUE, DISPLAY).

## Cases

| # | situation | expected | row |
|---|---|---|---|
| 1 | block of PL/SQL with kanji, over 65535 bytes | as a short one | PST-175 |
| 2 | query of ASCII over 65535 bytes | as a short one | PST-175 |
| 3 | DISPLAY of many literals, with an item between two long parts; VALUE ALL of 70000 and MOVE ALL, bytes over X"80" | as run | test texts_longer_than_a_constant_of_java |
| 4 | backslash and u in a literal of a statement (found by reading: the comment above the constant had it, which javac reads as a character) | as run | PST-176 |
| 5 | JSON and XML statements | as before, by the same function | records_with_many_items |

- 2026-12-29 11:21: pages looked up in the Programmer's Guide 10.2 PDF: 6-6 (EXECUTE ... END-EXEC) and 5-6 (selecting rows), test renamed `..._6_6`; the query has OR instead of an IN list of 9000.

## Time

- 2026-12-29 11:11 → 2026-12-29 11:13 runtime-engineer (code only)

## Log

- 2026-12-26 20:23 pm: created from the report of T0725.
- 2026-12-29 11:13 runtime-engineer: `quoted` and `quoted_text` make `String.join` of constants of at most 8000 bytes (encoded.rs, `Literals`), so every long text is covered; `case` labels stay literals, as a long one is no `case`. Uncommitted on 0657ed1d4, never compiled. To run: `-p cobaltite-java --test sql --test programs --test markup`, then the java suite, `-p cobaltite-rules --test design_cases --test manual_pages --test docs_contents`, precheck 0657ed1d4. The proof that main fails: the new tests on main's code (stash the four files in src).
