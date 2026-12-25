---
id: T0462
title: "Separators of literals: the 4 remaining items"
owner: grammar-engineer
priority: medium
size: M
estimate_h: 2
actual_min: 0
progress: 50
state: running
started: 2026-12-25 09:38
updated: 2026-12-25 10:05
worktree: ../koopa-rs-t0462-literal-separators
branch: t0462-literal-separators
depends: 
claims: [crates/cobaltite-grammars/kg/{Cobol,CobolPreprocessing}.kg, crates/cobaltite-grammars/src/{base,decimal_comma}.rs, crates/cobaltite-core/src/{parse,decimal_comma}.rs, crates/cobaltite-parser/src/preprocessing/statement.rs, crates/cobaltite-parser/tests/{dialects.rs,copybooks/NOOP.CPY}, crates/cobaltite-interp/tests/programs.rs, crates/cobaltite-java/tests/gnucobol.rs, docs/{,zh/,ja/}dialects/compatibility-notes/README.md, docs/{,zh/,ja/}evidence/README.md, docs/todo.md (Separators of literals)]
---

## Brief

From docs/todo.md (item group 14 in tasks/T0451-todo-cleanup.md Result). Separators of literals: the 4 remaining items. Start with the todo entry and the merged task named there; research first where the manual is unclear (manual-researcher, browser search included).

## Time
- 2026-12-25 09:38 → (open) grammar-engineer

## Log

- 2026-12-25 08:22 pm: created from T0451's list of open todo items without a task (user: every todo item needs a task).

- 2026-12-25 10:05 grammar-engineer: measured cobc 3.2 for all 4 items (COPY REPLACING literals are text for cobc: 1,5 1.5 ,5 taken with and without DPC; 'A'-'B' concatenates only after a plain or N literal, X'41'-'B' and Z refused, 'A'-1 and -ZERO refused by category; E(C+1) two subscripts, E(C+ 1) relative, E2(C+1)=E2(C,1); C*2 C+C C +C C- 2 (C)*2 all taken). Evidence: ISO 2002 FCD 12.2.6 rule 14 NOTE, 8.7.1; IBM 6.4 LR p.74 relative subscripting spaces; MF HRLHLPDF603S001, HRLHLHCLANU045F003. Size: M looks like L, remaining ~4 h.

- 2026-12-25 10:05 grammar-engineer: code written (pre-scan marks COPY/REPLACE/$IF/$DISPLAY tokens as period; pp statement parse gets a period DecimalComma; GC '-' concatenation after a plain/N quote; spaceAroundOperator in expression/term/factor/relativeSubscript; GC signStartsLiteral for E(C+1)); tests added in parser dialects.rs, interp programs.rs, java gnucobol.rs; first EC2 run next. progress 50 (code+tests written, untested; docs open).
## Result

## Notes for others
- 2026-12-25 09:38 pm: dispatched code-first (box down; user 09:36 "派").
