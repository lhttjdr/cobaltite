---
id: T0200
title: Audit refused directives - IBM, CICS, OpenESQL, GnuCOBOL, others
owner: manual-researcher
priority: high (user request 2026-12-22)
size: M
estimate_h: 1
actual_min: 0
progress: 0
state: running
worktree: none (read-only audit of main)
branch: none
depends: []
claims: []
evidence: T0195 found HOSTARITHMETIC refused with a stale reason (runtime already cuts, number.rs:558) and NATIVE-FLOATING-POINT refused too broadly; refusal tests only pin "is refused", not that the reason still holds.
commits: []
updated: 2026-12-22
---
## Brief
Scope: crates/cobaltite-rules/src/options.rs lines 1384-2655 (preprocessor, other, ibm, cics_translator, cics_ecm, open_esql, gnucobol, ...). Skip HOSTARITHMETIC and NATIVE-FLOATING-POINT (T0196). For every refused directive/option value in scope: read the refusal reason and its page, then check the current code (runtime, interp, IR, semantics, grammar) and the manual: does the gap still exist? Classify each: (S) stale - already implemented, can be accepted; (N) narrower - only part needs refusing; (V) valid - gap is real; (U) unclear - manual unclear, research needed. For S/N give the code location proving it and the test to add (page ID). Output a table in Result (directive, value, line, class, evidence, est. size); group S/N into implementation batches by file. No code changes, no EC2.
## Time
## Log
## Result
## Notes for others
