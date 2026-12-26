---
id: T0783
title: PL/SQL interpreter - a call of an overloaded procedure with an element of a RAW table gives a false PLS-00306
state: planned
priority: medium
owner: procobol-engineer
size: S
estimate_h: 1.0
progress: 0
depends: [T0752]
claims: [PL/SQL interpreter overload resolution]
commits: []
---

## Brief

The PL/SQL interpreter refuses the call (PLS-00306), Oracle Database takes it. The t0656 Oracle test pins the interpreter's answer as a known gap (commit 51d8efcdb). Settle the rule from the PL/SQL Language Reference (overloading, conversion of the element's type), fix it, and change that expectation to Oracle's answer.

## Time

## Log

- 2026-12-27 02:46 pm: created from the report of T0752.

## Result

## Notes for others
