---
id: T0723
title: Pro*COBOL - line rules for lines of copybooks and EXEC SQL INCLUDE members
state: dropped
priority: medium
owner: procobol-engineer
size: S
estimate_h: 0.6
actual_min: 0
progress: 0
depends: []
---

## Brief

`oracle.rs` `input_line_problems` is never applied to lines from copybooks or INCLUDE members (`compiler_directives.rs` `check_precompiler_line` returns early; `done/T0175-*.md`, line 52). Pro*COBOL reads INCLUDE members. Decide per release from the guide, apply, test. Points 2 to 5 of the same line are smaller: IBM literals with multibyte characters cannot be continued (SC28-3117-01 p. 48), variable format past column 250.

## Time

## Log

- 2026-12-26 18:40 pm: created.

## Result
Already done by T0176 (lines of INCLUDE members) and T0177; COPY copybooks are not parsed by Pro*COBOL and stay unchecked.
