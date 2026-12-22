---
id: T0231
title: IBM CURRENCY literal case and unquoted form; GC CBL DEFINE when the parser gets no dialect (library use)
owner: runtime-engineer
priority: 2
size: S
estimate_h: 0.5
actual_min: 0
progress: 0
state: running
worktree: ../koopa-rs-t0231-ibm-currency-gc-define
branch: t0231-ibm-currency-gc-define
depends: [T0206]
claims: [crates/cobaltite-rules/src/options.rs (CURRENCY), parser CBL option literal case, GC DEFINE skip wiring]
evidence: [tasks/T0206-ibm-gc-esql-options-batch.md Log (pre-review) and Notes]
commits: []
updated: 2026-12-23
---

## Brief

From the T0206 pre-review, older over-accepts: (1) CURRENCY('f') is upper-cased by the parser to 'F' (the sign's case matters, PG SC27-8714-03 p.358); (2) unquoted CURRENCY(F) is accepted although the page asks for a literal; (3) CURRENCY(X'nn') still refused - check whether the page allows it. (4) A caller using Rules GC with a parser given no dialect (lowered(GC, …) helper, library use, e.g. an indexer linking the crates) would count a CBL DEFINE silently; make the skip follow the rules, or refuse. Tests naming pages / cobc 3.2 measurements.

## Time

## Log

- 2026-12-22 pm: created from the T0206 pre-review.

## Result

## Notes for others
- 2026-12-23 pm: dispatched (box down; write uncommitted, pre-review, then test in the next box round). T0234 waits for this (shares options.rs).
