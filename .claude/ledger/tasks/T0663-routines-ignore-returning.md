---
id: T0663
title: Micro Focus - run-time routines ignore RETURNING/GIVING of their CALL silently
state: planned
priority: high
owner: runtime-engineer
size: S
estimate_h: 0.5
depends: [T0661]
---

## Brief

Read, not measured (review of T0661): in run the routines for unit tests, DL/I, Oracle (SQLLIB), OpenTP1 and the MQI ignore RETURNING of the CALL, numbers too (Machine::call, interp lib.rs about 1025): the item keeps its old value, silently. Trace native and Java. Find per routine family what its manual returns (a value by RETURNING, or RETURN-CODE only); set the item, or refuse before the call. Tests per family; docs en/zh/ja.

## Log

- 2026-12-26 11:46 pm: created from the review of T0661.
