---
id: T1392
title: "Java: PERFORM VARYING ... AFTER J FROM E(I) with I outside the table: run stops at the subscript, Java goes on"
short: "Java：AFTER 的起始值取自表外元素时不停止"
state: planned
priority: medium
size: S
estimate_h: 1.5
depends: [T1385]
claims: [crates/cobaltite-java/]
---

## Brief

- While the outer condition holds and I is outside the table: run stops at the subscript; Java goes on if the items are used only in the loop, otherwise it stops with other words. On main too (found by T1385, P11).
- Done: Java stops where run stops, with the same words; a row in the three ways.

## Log

## Time

## Result

## Notes for others
