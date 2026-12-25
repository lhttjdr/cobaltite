---
id: T0619
title: "MF: words of managed COBOL (NEW, DECIMAL, CREATE, RAISE, AWAIT, END-TRY, END-SYNC) as data names in native programs"
owner: grammar-engineer
priority: high
size: M
estimate_h: 1
actual_min: 0
progress: 0
state: running
worktree: ../koopa-rs-t0621-mf-display-words
branch: t0621-mf-display-words
depends: T0564
claims: same as T0621, same agent, after it
---

## Brief

T0564 (tasks/T0564-names-elsewhere-words.md, Result and Open) left these words pinned in crates/cobaltite-parser/tests/names_elsewhere.tsv: the grammar does not tell managed from native code, so valid native MF code using them as data names is misparsed. Find the MF pages on which directives make code managed (ILGEN, JVMGEN, ...) and whether the words are reserved in native code (2.3U2 first). Then free them in native programs. Look also at EXCEPTION-OBJECT, CONSTANT and CONDITION-VALUE (2.3U2). Done: tsv shrinks or the reason with its page stands there; tests as in T0564; golden full; docs en/zh/ja.

## Time

## Log

- 2026-12-26 02:05 pm: created from the T0564 report.

## Result

## Notes for others
- 2026-12-26 02:41 pm: dispatched from main after batch 277 (t0621-mf-display-words); estimate now 1 h.
