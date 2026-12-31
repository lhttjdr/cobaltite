---
id: T1388
title: "Java, ISO 1985: DISPLAY of a separate sign that is neither + nor - shows +, run stops"
short: "Java（ISO 1985）：独立符号位无效时仍显示加号"
state: planned
priority: medium
size: S
estimate_h: 1
depends: [T1291]
claims: [crates/cobaltite-java/runtime/]
---

## Brief

- `' 012'` in S9(3) SIGN LEADING SEPARATE shows +012 in Java (showField in Cobol.java); run stops. T1291 (ded0b14c95) corrected the same for Micro Focus.
- Done: Java does as run, in the same words; cases in the three ways; guide row in en, zh, ja. Ask first for every other dialect which reaches showField.

## Log

## Time

## Result

## Notes for others
