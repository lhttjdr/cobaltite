---
id: T1027
title: Micro Focus classes: check refuses PROPERTY-VALUE in a GETTER, Java refuses a WITH DATA class which run accepts
short: MF 类：check 与 Java 误拒
state: running
priority: high
size: S
estimate_h: 3
owner: java-engineer
worktree:
branch:
depends: [T1019]
claims: [crates/cobaltite-semantics, crates/cobaltite-java]
progress: 0
batch: 294
---

## Brief

Found by T1019: check says PROPERTY-VALUE is not defined in a valid GETTER; java says N is not defined for a class INHERITS ... WITH DATA which run accepts. Valid code refused; rows first, then run, compiled, Java, check, lint alike.

## Log

## Time

## Result

## Notes for others
