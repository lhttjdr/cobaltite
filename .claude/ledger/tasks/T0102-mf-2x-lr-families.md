---
id: T0102
title: "MF 2.1–2.3: 55 Language Reference families without 2.x versions; re-check 80 before: lines; read lrpdf605/307/607, lrfrnt01"
owner: grammar-engineer
state: running
priority: high
size: L
estimate_h: 1.4
actual_min: 0
progress: 10
started: 2026-12-22 03:28
finished:
worktree: ../koopa-rs-t0102-mf-2x-lr-families
branch: t0102-mf-2x-lr-families
depends: [T0101]
claims: [crates/cobaltite-parser/tests/diagrams/mf specs of LR families, diagrams.rs lists, docs/{,zh/,ja/}compatibility-notes.md micro-focus-2x, evidence.md T0037 section, syntax-diagrams overview]
  - crates/cobaltite-parser/tests/diagrams/mf/** (LR families)
  - docs/{,zh/,ja/}compatibility-notes.md: micro-focus-2x section
  - docs/todo.md: MF strict section
evidence:
  - docs/evidence.md (T0037 section on ED 2.1–2.3 English and managed pictures)
commits: []
updated: 2026-12-22 03:45
---

## Brief

Split from T0037 (first half reviewed separately; see tasks/T0037-mf-2x-partial.md Result and Notes for the counts). 55 Language Reference families with no 2.x versions and no before:, the re-check of 80 before: lines at 2.1–2.3, and the pages lrpdf605, lrpdf307, lrpdf607, lrfrnt01. Also bring the micro-focus-2x section of compatibility-notes.md (en/zh/ja) up to date (T0037 note). Never commit red; grammar changes need golden full, semantics+interp, NIST, regenerated overview. Report in the format of .claude/rules/handoffs.md.

## Time
- 2026-12-22 03:28 → (open) grammar-engineer

## Log

- 2026-12-21 23:48 pm: created (split of the rest of T0037)
- 2026-12-22 03:28 grammar-engineer: started; worktree created from main
- 2026-12-22 03:45 grammar-engineer: inventory (node script over mf/*.ebnf): 55 families lacking 2.1 without before: (10 non-GUID: BKUI 3, DRMF 4, PDF605, PDFC48, ITERATOR-ID; 45 GUID LR families: RM/COBOL chapter, JVM COBOL sections of the LR, U* functions 2.2U2, collections, type specifiers ...); 80 before: lines confirmed. Re-check finds lines whose value differs at 16-18 (XML GENERATE SUPPRESS from 2.2U2, CONSTANT from 2.2U1 with grammar mark MF>=17, ACCEPT format 6 first in 4.0, SET SIZE OF format 18 from 4.0). before: is not checked at partial levels today (diagrams.rs skips them): plan = check it there, and add 'accepted from <version>'. Size: estimate 1.4 h is far too small; remaining about 6-8 h (55 page comparisons by amc SHA-256, 80 lines, diagrams.rs change, EC2 rounds, docs en/zh/ja). progress 10% (inventory step of 5)

## Result

## Notes for others

- 2026-12-22 03:05 pm: note from T0101: compatibility-notes.md micro-focus-2x (en/zh/ja ~line 717) PARTIAL_OPEN count is now 27, not 21 (fbdabe4e5).
