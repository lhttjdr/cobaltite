---
id: T1076
title: Java: PROGRAM-ID SHORT, STRING and the like give Java that javac refuses
short: Java：程序名与 java.lang 类同名
state: planned
priority: high
size: S
estimate_h: 1
owner: java-engineer
worktree:
branch:
depends: [T0942]
claims: [crates/cobaltite-java]
progress: 0
batch: 295
---

## Brief

A program whose class name is one of java.lang (Short, String, Integer, Object, System ...) hides it in the translation; javac refuses. Name the class otherwise or write the java.lang names in full; decide by what CALL and the class library need. Tests for each name used by the generated code; the guide if the class name changes.

## Log

## Time

## Result

## Notes for others
