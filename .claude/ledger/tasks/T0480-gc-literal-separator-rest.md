---
id: T0480
title: "GC literal separators rest: 'A'- 'B', C- 2, 'A' & ZERO / 'A'-ZERO accepted, strict C=1"
owner: grammar-engineer
priority: medium
size: M
estimate_h: 1.5
actual_min: 0
progress: 0
state: running
worktree: ../koopa-rs-t0480-gc-literal-separator-rest
branch: t0480-gc-literal-separator-rest
depends: T0462
claims: crates/cobaltite-grammars/kg, crates/cobaltite-parser (lexer/preprocessing), docs/todo.md, docs/{,zh/,ja/}dialects/compatibility-notes/README.md
---

## Brief

Follow-up of T0462 (tasks/T0462-literal-separators-rest.md, Result and Open). Start after T0462 is merged.
1. GC: `'A'- 'B'` is read as minus + space line continuation; `C- 2` is read as the word `C-`. Match cobc 3.2 (measure with any -std) or refuse with a message.
2. GC accepts `'A' & ZERO` and `'A'-ZERO`; cobc refuses them. Refuse at the place, tested.
3. Strict mode does not report `C=1` (no spaces around a relational operator) in non-GC dialects; check ISO/MF/IBM separator rules (same pages T0462 used) and report it.
4. Java: E(C+1) under GC is not cross-checked because the Java harness parses without a dialect; add a cross-check or list it as not yet with the reason.
5. From the T0462 review (doubts): GC `VALUE'A'-'B'` / `ALL'A'-'B'` with no space before the quote are refused by minusAfterPlainQuote (base.rs:235) — measure cobc; add a non-GC strict test with `E(C+1)` unspaced on both sides; golden.rs:51 comment for SM202A should give the decimal-point reason.
Done: tests naming the page or the cobc measurement, golden full if grammar changes, docs en/zh/ja, todo items removed, committed, not red.

## Time

## Log

- 2026-12-25 pm: created from T0462 report.

## Result

## Notes for others
- 2026-12-25 10:47 pm: dispatched code-first (box down; user 09:36 "派").
