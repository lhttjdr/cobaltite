---
id: T1389
title: "Java: INITIALIZE of a group puts x\"00\" into an index data item, run and compiled leave it alone"
short: "Java：INITIALIZE 组项时把索引数据项清成零"
state: planned
priority: medium
size: S
estimate_h: 1.5
depends: [T1228]
claims: [crates/cobaltite-java/]
---

## Brief

- Wrong result on main: the file written gets other bytes; with HOSTFD Java goes on where run and compiled stop (CHK-240, CHK-249 of T1273, design/checks-of-operations.md in t1273).
- Done: Java leaves out what run leaves out (index item, pointer, object reference, FILLER; REPLACING), cases in the three ways; the exceptions for Java in CHK-240 and 249 go. After T1228, whose flag "What INITIALIZE passed over" Java needs too.

## Log

## Time

## Result

## Notes for others
