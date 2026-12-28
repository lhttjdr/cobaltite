---
id: T0953
title: Crashes found by comparing the three ways - Java translation, stack overflow, compiled CALL with ON EXCEPTION
short: 三种方式对比发现的崩溃
state: running
priority: high
owner: runtime-engineer
worktree: ../koopa-rs-t0953-crashes
branch: t0953-crashes
depends: [T0887]
claims: [crates/cobaltite-java/src/areas.rs, crates/cobaltite-java/src/sharing.rs]
size: S
estimate_h: 2
progress: 0
---

## Brief

Defects 28, 36, 37 and 38 of "## Defects" in tasks/T0887-three-ways-compared.md:

- 36: `cobaltite java` panics at crates/cobaltite-java/src/areas.rs:720 (20 Micro Focus programs, such as ACCEPT FROM ENVIRONMENT).
- 37: `cobaltite java` panics at sharing.rs:94 (GLOBAL item in the LINKAGE SECTION).
- 38: run, compile and java overflow the stack on `01 A. 02 B PIC 9 OCCURS 1 TO 5 DEPENDING ON A.`
- 28: a compiled CALL with ON EXCEPTION panics.

Correct the cause; where a form is not done yet, it is refused before anything runs. Look for the same mistake beside each (other places that index the same table, other ways to make a circle of ODO). A test for each in run, compiled and Java; the lines in differences.tsv go in the same commit.

## Log

## Time

## Result
