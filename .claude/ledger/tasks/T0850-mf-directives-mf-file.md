---
id: T0850
title: Micro Focus - directives.mf (from 9.0 on) is executed, not refused; `set` lines of cobopt and COBOPT are told or done
state: planned
priority: high
owner: grammar-engineer
size: M
estimate_h: 0.8
actual_min: 0
progress: 0
depends: [T0847]
claims: [directives.rs]
commits: []
---

## Brief

directives.mf in the folder of the source or above gives directives by file pattern and block (pages in T0847's evidence, docs/evidence/README.md). Cobaltite refuses it where it would count: valid projects of 9.0 and later stop. Execute it by its pages: order against cobol.dir, $SET and the command line, blocks by pattern, MFCROW_DISABLE.
Second: `set NAME=value` lines in cobopt / COBOPT are ignored without a word (COBCPY would change where copybooks are found): do them or say so.

## Log

- 2026-12-27 16:46 pm: created from T0847.
