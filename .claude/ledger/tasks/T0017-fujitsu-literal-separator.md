---
id: T0017
title: "Separator required between a literal and the next word (.5E)"
owner: grammar-engineer
state: planned
priority: medium
size:
estimate_h:
actual_min: 0
progress: 0
started:
finished:
worktree:
branch:
depends: []
claims:
  - crates/cobaltite-cobol/**
  - crates/cobaltite-core/**
evidence: []
commits: []
updated: 2026-12-21
---

## Brief

todo.md "Versions of dialects" 7: the parser needs no separator between a literal and the word after it, so `VALUE .5E` is `.5` plus alphabet-name `E`. A character-string such as `.5E` is one word and should be refused (found with tests/diagrams/fujitsu/lr12a.ebnf p. 12). Golden full required.

## Time

## Log

- 2026-12-21 pm: entered from docs/todo.md

## Result

## Notes for others
