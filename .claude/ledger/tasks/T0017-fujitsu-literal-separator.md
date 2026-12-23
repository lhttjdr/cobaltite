---
id: T0017
title: "Separator required between a literal and the next word (.5E)"
owner: grammar-engineer
state: running
priority: medium
size: S
estimate_h: 1.0
actual_min: 0
progress: 5
started: 2026-12-23 09:05
finished:
worktree: ../koopa-rs-t0017-literal-separator
branch: t0017-literal-separator
depends: []
claims:
  - crates/cobaltite-cobol/**
  - crates/cobaltite-core/**
evidence: []
commits: []
updated: 2026-12-23 09:05
---

## Brief

todo.md "Versions of dialects" 7: the parser needs no separator between a literal and the word after it, so `VALUE .5E` is `.5` plus alphabet-name `E`. A character-string such as `.5E` is one word and should be refused (found with tests/diagrams/fujitsu/lr12a.ebnf p. 12). Golden full required.

## Time
- 2026-12-23 09:05 → (open) grammar-engineer

## Log

- 2026-12-21 pm: entered from docs/todo.md
- 2026-12-23 09:05 grammar-engineer: started; worktree at 2bffa4228

## Result

## Notes for others
- 2026-12-23 09:10 pm: dispatched from main be2c74869 (more parallel work, user 09:10).
