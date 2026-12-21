---
id: T0102
title: "MF 2.1–2.3: 55 Language Reference families without 2.x versions; re-check 80 before: lines; read lrpdf605/307/607, lrfrnt01"
owner: grammar-engineer
state: planned
priority: high
size: L
estimate_h: 4
actual_min: 0
progress: 0
started:
finished:
worktree:
branch:
depends: [T0101]
claims:
  - crates/cobaltite-parser/tests/diagrams/mf/** (LR families)
  - docs/{,zh/,ja/}compatibility-notes.md: micro-focus-2x section
  - docs/todo.md: MF strict section
evidence:
  - docs/evidence.md (T0037 section on ED 2.1–2.3 English and managed pictures)
commits: []
updated: 2026-12-21 23:48
---

## Brief

Split from T0037 (first half reviewed separately; see tasks/T0037-mf-2x-partial.md Result and Notes for the counts). 55 Language Reference families with no 2.x versions and no before:, the re-check of 80 before: lines at 2.1–2.3, and the pages lrpdf605, lrpdf307, lrpdf607, lrfrnt01. Also bring the micro-focus-2x section of compatibility-notes.md (en/zh/ja) up to date (T0037 note). Never commit red; grammar changes need golden full, semantics+interp, NIST, regenerated overview. Report in the format of .claude/rules/handoffs.md.

## Time

## Log

- 2026-12-21 23:48 pm: created (split of the rest of T0037)

## Result

## Notes for others

- 2026-12-22 03:05 pm: note from T0101: compatibility-notes.md micro-focus-2x (en/zh/ja ~line 717) PARTIAL_OPEN count is now 27, not 21 (fbdabe4e5).
