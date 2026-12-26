---
id: T0782
title: Pro*COBOL - the line COMP-5= of the pcbcfg.cfg that Oracle ships on Windows is refused, so with ORACLE_HOME set every program stops
state: planned
priority: high
owner: procobol-engineer
size: S
estimate_h: 0.8
progress: 0
depends: [T0746]
claims: [COMP5 option]
commits: []
---

## Brief

Since T0746 the file under ORACLE_HOME counts. Its line `COMP-5=` is refused with a message, so every Pro*COBOL program on such a machine needs CONFIG= or a changed file. Find what the option does (Pro*COBOL guides for Windows, all versions; COMP5 in the options table; release notes) and carry it out; where a page settles that a value changes nothing that Cobaltite writes, take it. Docs: the worked example of the guide changes then.

## Time

## Log

- 2026-12-27 01:45 pm: created from the report of T0746.

## Result

## Notes for others
- 2026-12-27 02:46 pm: take along: in apps/cobaltite-cli/tests/settings.rs the second half of `the_configuration_file_of_pro_cobol_gives_the_same_options_14_8_8` only asserts that the output differs; it should check what POST reports with MODE=ANSI (review of batch 283).
