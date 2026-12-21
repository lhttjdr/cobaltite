---
id: T0103
title: "MF 2.1–2.3: grammar marks for the 16 syntaxes in PARTIAL_OPEN (485 checks)"
owner: grammar-engineer
state: running
priority: high
size: M
estimate_h: 3
actual_min: 0
progress: 0
started:
finished:
worktree: ../koopa-rs-t0103-mf-2x-marks
branch: t0103-mf-2x-marks
branch:
depends: [T0102]
claims: [crates/cobaltite-grammars/kg MF strict marks before 3.0, crates/cobaltite-parser/tests/diagrams.rs PARTIAL_OPEN MF_COVERAGE MF_STRICT, MF 2.x specs, docs compatibility-notes.md micro-focus-2x, syntax-diagrams overview]
  - crates/cobaltite-grammars/**
  - crates/cobaltite-parser/tests/diagrams.rs (PARTIAL_OPEN)
evidence:
  - docs/evidence.md (T0037 section on ED 2.1–2.3 English and managed pictures)
commits: []
updated: 2026-12-21 23:48
---

## Brief

Split from T0037 (first half reviewed separately; see tasks/T0037-mf-2x-partial.md Result and Notes for the counts). Emptying PARTIAL_OPEN fails 485 checks over 16 syntaxes: add the grammar marks (strict mode before 3.0) with page sources until it can be emptied; if a syntax cannot be marked, say why in a known line with its page. Never commit red; grammar changes need golden full, semantics+interp, NIST, regenerated overview. Report in the format of .claude/rules/handoffs.md.

## Time

## Log

- 2026-12-21 23:48 pm: created (split of the rest of T0037)

## Result

## Notes for others

- 2026-12-22 03:05 pm: note from T0101 (tasks/T0101-mf-2x-jvm-families.md, Notes): six JVM families were added to PARTIAL_OPEN in diagrams.rs (fbdabe4e5; 123C80FB, 129A6E5F, 7FC564F6, 81641E74, C13D0E12, DFCD0020): later syntax at levels 16/17 without an earlier date, needs grammar marks. Branch from fbdabe4e5.

- From T0036 (tasks/T0036-mf-syntax-coverage-cells.md): when removing known: lines from MF specs, update MF_COVERAGE in crates/cobaltite-parser/tests/diagrams.rs, note 7 and the MF Syntax cells (en/zh/ja), or diagrams_of_micro_focus fails.

- From T0165 (tasks/T0165-mf-strict-coverage.md Notes): Book gained a strict field; any spec change that alters flagged outcomes must update MF_STRICT and note 4 (en/zh/ja); 242 strict gaps listed in todo.md need a grammar mark by level or a page.
