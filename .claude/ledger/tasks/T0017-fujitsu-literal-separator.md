---
id: T0017
title: "Separator required between a literal and the next word (.5E)"
owner: grammar-engineer
state: running
priority: medium
size: S
estimate_h: 1.0
actual_min: 0
progress: 75
started: 2026-12-23 09:12
finished:
worktree: ../koopa-rs-t0017-literal-separator
branch: t0017-literal-separator
depends: []
claims:
  - crates/cobaltite-cobol/**
  - crates/cobaltite-core/**
  - crates/cobaltite-grammars/kg/CobolPreprocessing.kg
  - crates/cobaltite-parser/tests/dialects.rs
  - crates/cobaltite-parser/tests/diagrams/fujitsu/lr12a.ebnf
  - docs/{,zh/,ja/}compatibility-notes.md (Note 23)
  - docs/todo.md
evidence: [ISO 1989:1985 4.2.1-4.2.2 p. IV-4, ISO/IEC 1989:2002 8.3.1 p. 68 and 8.3.2 p. 83, MF HRLHLHCLANU904 HRLHLHCLANU905 HRLHLHCLANU014F002, IBM Enterprise COBOL 6.4 LRM pp. 11, 45, 49, Fujitsu COBOL文法書 p. 12]
commits: []
updated: 2026-12-23 09:33
---

## Brief

todo.md "Versions of dialects" 7: the parser needs no separator between a literal and the word after it, so `VALUE .5E` is `.5` plus alphabet-name `E`. A character-string such as `.5E` is one word and should be refused (found with tests/diagrams/fujitsu/lr12a.ebnf p. 12). Golden full required.

## Time
- 2026-12-23 09:12 → (open) grammar-engineer

## Log

- 2026-12-21 pm: entered from docs/todo.md
- 2026-12-23 09:12 grammar-engineer: started; worktree at 2bffa4228
- 09:15 claims widened (no running task holds them): crates/cobaltite-grammars/kg/CobolPreprocessing.kg, crates/cobaltite-parser/tests/{dialects.rs,diagrams/fujitsu/lr12a.ebnf}, docs/{,zh/,ja/}compatibility-notes.md, docs/todo.md. The defect is in the grammar, not cobaltite-cobol/core: decimal and signed integerLiteral had no lookahead after their digits (only unsigned integerLiteral had, for 404-NOT-FOUND)
- 09:17 fix: private rule `delimited` (no hyphen, underscore, word, or period+digits next) after integerLiteral and decimal; evidence ISO 1985 4.2.1/4.2.2 p. IV-4, ISO 2002 8.3.1 p. 68 / 8.3.2 p. 83, MF HRLHLHCLANU904/905, IBM 6.4 LRM ch. 3 p. 11, ch. 4 p. 49, floating p. 45
- 09:24 EC2: new test a_numeric_literal_ends_at_a_separator failed for IBM `VALUE 1.5E.`: parsed as VALUE 1 + period + entry `5 E.`; a period is a separator only before a space (ISO 4.2.1 rule 3), so period+digits added to `delimited`; rerun 1/1 passed
- 09:27 docs: Note 23 in compatibility-notes en/zh/ja; todo.md item 7 sentence removed (todo.md is English only). Progress 60% (code+test+docs done; golden full, semantics, interp, NIST, check, overview remain). Golden+NIST full running
- 09:30 batch 1 on EC2: parser 128+ ok, golden full 3/3, NIST 5/5, interp ok; semantics understood::gnucobol_strictly failed on `78 A VALUE 1.5-2+3.` (GnuCOBOL list). cobc 3.2 measured: takes 1.5-2+3 and 1.5+2 in a 78 constant, refuses 1-2 (word), 1.5-A, -1_2, 1.5E, .5E, +1A; so for GC a minus+digits after a decimal starts another literal (`%only(GC) %at (- ++ NUMBER)` in decimal); test and Note 23 table added
- 09:33 batch 2 running (parser, semantics, interp, golden full, NIST full, manual_pages, overview, check). Progress 75%

## Result

## Notes for others
- 2026-12-23 09:10 pm: dispatched from main be2c74869 (more parallel work, user 09:10).
