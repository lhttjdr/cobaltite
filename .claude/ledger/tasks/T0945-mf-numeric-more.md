---
id: T0945
title: Micro Focus numbers - unused half byte not zero, BINARY-LONG to PIC X, false remark of check, rows accepted without a registered point
short: MF 数值遗留 4 项
state: planned
priority: high
size: M
estimate_h: 3
owner: runtime-engineer
depends: [T0915]
claims: []
progress: 0
---

## Brief

From the review of T0915 (its Review section, "Later"): run accepts a non-zero unused half byte of COMP-3 (9(4) x"12345F") and Java stops; MOVE of BINARY-LONG to PIC X runs against HRLHLHPDFA02; `check` makes a false remark for Micro Focus comparisons; Java messages name no item; rows 262, 264 and 265 of design/cases/move-arithmetic.tsv look only for "163"; rows 272, 291, 228 and 103 are accepted without a word and have no registered point.

## Time

## Log

## Result

## Notes for others
