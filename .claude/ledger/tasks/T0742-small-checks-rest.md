---
id: T0742
title: Three points to confirm: EXTERNAL length in Java, currency default of IBM and GnuCOBOL, reference modified STRING receiver
state: todo
priority: medium
owner: runtime-engineer
size: S
estimate_h: 0.6
actual_min: 0
progress: 0
depends: []
kind: code
phases: [study, design, code, unit]
---

## Brief

1. Java checks the length of an EXTERNAL record only when the program uses it; does run refuse the same CALL (`done/T0312-*.md` line 37)? A difference is a wrong result. 2. Without a currency clause the backslash and yen sign count as currency symbols except for Micro Focus (`build.rs` 277 to 281; `done/T0414-*.md` line 50): read the IBM page. 3. ISO rule 3 of STRING forbids a reference modified receiver (`done/T0410-*.md` line 53).

## Time

## Log

- 2026-12-26 18:40 pm: created from the pass of T0724.

## Result
