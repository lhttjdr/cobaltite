---
id: T1163
title: A COPY inside a data description whose copybook is missing is ignored and the program runs
short: 描述中的 COPY 缺文件仍执行
state: running
priority: high
size: S
estimate_h: 2
owner: grammar-engineer
worktree: ../koopa-rs-t1163-copy-left
branch: t1163-copy-left
depends: []
claims: []
progress: 0
batch: 298
---

## Brief

`01 X PIC X(4) COPY NOTHERE.` with a missing copybook: run, compile and java execute the program with rc 0, without a word (MF and IBM); `COPY NOTHERE.` alone and `01 X. COPY NOTHERE.` are refused (something is missing here). Refuse everywhere where a COPY stays in the text: run, compile, java and test, with and without preprocessing (T0964 rows OLC-039, 095, 096 expect this message). Also: check without --preprocess tells nothing of a program with COPY statements; say it once (design rule: nothing is lost without a word).

## Log

## Time

## Result

## Notes for others
