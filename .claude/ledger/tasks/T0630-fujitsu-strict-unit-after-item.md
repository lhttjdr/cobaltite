---
id: T0630
title: "Fujitsu strict mode accepts UNIT directly after the item of ACCEPT/DISPLAY"
owner: grammar-engineer
priority: medium
size: S
estimate_h: 0.3
actual_min: 0
progress: 0
state: todo
depends: T0620
claims: crates/cobaltite-grammars/kg/Cobol.kg (ACCEPT, DISPLAY), parser tests of the Fujitsu diagrams
kind: code
phases: [study, design, code, unit]
---

## Brief

Seen in T0620 and its review: strict FUJITSU accepts UNIT directly after the item in ACCEPT and DISPLAY, though no Fujitsu format has it there. Check the ACCEPT and DISPLAY formats of every version held in reference/ (V12.2 pp. 491-496 and the pages named in T0620's specs), then report it in strict mode, with tests naming the pages and the docs in en/zh/ja.

## Notes for others
- 2026-12-26 03:39 pm: created from the review of T0620.
