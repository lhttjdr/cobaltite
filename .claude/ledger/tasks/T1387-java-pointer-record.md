---
id: T1387
title: "Java: a file record that is one POINTER alone: javac refuses the class; READ INTO from it is refused"
short: "Java：整条记录就是一个指针时翻译出错"
state: planned
priority: medium
size: S
estimate_h: 1.5
depends: [T1309, T1336]
claims: [crates/cobaltite-java/]
---

## Brief

- Two sights of one place: the class does not compile (found by T1336, on main too); READ INTO is refused as "not yet" (DAT-964 of T1309, a defect row).
- Done: the program runs in Java as with run, or is refused before anything runs; DAT-964 is no defect row any more; tests in the three ways.
- Design: a small case table first. Start: crates/cobaltite-java, places of T1336 (f76ca79290) and T1309 (7a85decf4d).

## Log

## Time

## Result

## Notes for others
