---
id: T0758
title: Pro*COBOL Java - an EXEC SQL statement longer than 65535 bytes of UTF-8 makes a Java literal that does not compile
short: 超长 SQL 的 Java 翻译
state: planned
priority: high
owner: java-engineer
size: S
estimate_h: 0.5
actual_min: 0
progress: 0
depends: [T0725]
---

## Brief

Found by reading in T0725 (tasks/T0725-java-json-xml-statements.md), not tested. T0725 split long literals for JSON and XML; do the same for SQL and PL/SQL text. First prove it with a test (a long PL/SQL block with kanji). Check other long literals too (VALUE, DISPLAY).

## Time

## Log

- 2026-12-26 20:23 pm: created from the report of T0725.
