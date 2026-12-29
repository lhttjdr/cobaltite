---
id: T1169
title: MF: a program with CLASS-CONTROL before IDENTIFICATION DIVISION is not executed and nothing tells it
short: CLASS-CONTROL 在最前：什么都不执行也不报
state: running
priority: high
size: S
estimate_h: 1.5
owner: grammar-engineer
worktree: ../koopa-rs-t1169-class-control
branch: t1169-class-control
depends: []
claims: []
progress: 0
batch: 298
---

## Brief

Micro Focus, `run` and `check` end with 0, show nothing and execute no statement. Smallest program: `class-control. k is class "k". identification division. program-id. M. procedure division. display "A" goback.` (found by T1001). Find whether the pages allow CLASS-CONTROL there (HRLHLHPDF page of the paragraph, object-oriented examples); valid: it runs; not valid: refused with its page. And the root: a source in which no program is found must never end with 0 without a word, in run, check, compile and java, for every dialect.

## Log

- 2026-12-30 04:16 pm: small task: study, design rows and code by one agent, reviewed by another.

## Time
- 2026-12-30 04:15 → (open) grammar-engineer

## Result

## Notes for others
