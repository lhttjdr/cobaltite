---
id: T1196
title: "check and lint: false findings on valid programs (DEPENDING ON N OF G first)"
short: "check/lint：合法程序被误报"
state: running
priority: high
size: S
estimate_h: 2.5
depends: []
claims:
  - crates/cobaltite-semantics/src
  - crates/cobaltite-lint/src/rules/file.rs
  - design/format-lint.md
  - docs/using/lint.md (en, zh, ja)
progress: 0
batch: 302
updated: 2026-12-30 13:04
---

## Brief

studies/found-2026-12-30.md section 2, No. 10: count_items.rs:52 judges DEPENDING ON N OF G by G; FML-036, 037, 053, 054; OLC-082.

## Time
- 2026-12-30 13:05 → (open) one author

## Log
- 2026-12-30 13:14: three roots, measured with target/debug/cobaltite of 12:41. (1) The name of an operand is looked for as "the first reference in the node", which is that of a qualifier: DEPENDING ON N OF G (count_items.rs), MOVE RETURN-CODE TO N OF G (address_size.rs: the valid program is REFUSED by run), counts.rs (graph: a false read of G), SET G::C in a user function (refused), SEARCH G::T, FILE STATUS G::ST (lint FIL001 missed). (2) FLW001 is told before the sections used as functions are in the flow (registers.rs put them in for the graph only). (3) DAT008 does not know the places of JSON, XML and COUNT of RM. OLC-082 has another root: the parser option `executing`; check, lint and graph read debugging lines as comments in every dialect. Left.
