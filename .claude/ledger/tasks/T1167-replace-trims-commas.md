---
id: T1167
title: REPLACE and COPY REPLACING drop a comma at the ends of pseudo-text
short: REPLACE 伪文本两端的逗号被丢掉
state: todo
priority: medium
size: S
estimate_h: 2
owner: grammar-engineer
worktree:
branch:
depends: [T1166]
claims: []
progress: 0
kind: code
phases: [study, design, code, unit]
---

## Brief

`REPLACE ==:P:== BY ==99,==.` with `PIC :P:.` gives a picture of 2 bytes in MF, GC and IBM, cobc 3.2 gives 3; `==9,9,==` 3 against 4; `PIC 99:P:.` with `==,==` 2 against 3; COPY REPLACING in GC 2 against 3; matching side: `REPLACE ==99,== BY ==9(3)==` on `PIC 99,.` gives length 4, cobc 3. Place: with_words_of in crates/cobaltite-parser/src/preprocessing/replacing.rs. Look up the rule for pseudo-text of each dialect (separators at its ends).

## Log

## Time

## Result

## Notes for others
