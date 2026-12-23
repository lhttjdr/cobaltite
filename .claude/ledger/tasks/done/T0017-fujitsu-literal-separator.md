---
id: T0017
title: "Separator required between a literal and the next word (.5E)"
owner: grammar-engineer
state: merged
priority: medium
size: S
estimate_h: 1.0
actual_min: 37
progress: 100
started: 2026-12-23 09:12
finished: 2026-12-23 09:40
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
  - testdata/koopa/test/cobol/koopa/cobol/grammar/test/GobackStatement.stage (approved by PM)
evidence: [ISO 1989:1985 4.2.1-4.2.2 p. IV-4, ISO/IEC 1989:2002 8.3.1 p. 68 and 8.3.2 p. 83, MF HRLHLHCLANU904 HRLHLHCLANU905 HRLHLHCLANU014F002, IBM Enterprise COBOL 6.4 LRM pp. 11, 45, 49, Fujitsu COBOL文法書 p. 12]
commits: [12da9c7f5, ec8dcfaf7, 50be2d535]
updated: 2026-12-23 10:02
---

## Brief

todo.md "Versions of dialects" 7: the parser needs no separator between a literal and the word after it, so `VALUE .5E` is `.5` plus alphabet-name `E`. A character-string such as `.5E` is one word and should be refused (found with tests/diagrams/fujitsu/lr12a.ebnf p. 12). Golden full required.

## Time
- 2026-12-23 09:12 → 09:40 grammar-engineer (28 min)
- 2026-12-23 09:43 → 09:47 grammar-engineer (4 min)
- 2026-12-23 09:59 → 10:01 grammar-engineer (2 min)
- 2026-12-23 10:01 → 10:04 grammar-engineer (3 min)

## Log

- 2026-12-21 pm: entered from docs/todo.md
- 2026-12-23 09:12 grammar-engineer: started; worktree at 2bffa4228
- 09:15 claims widened (no running task holds them): crates/cobaltite-grammars/kg/CobolPreprocessing.kg, crates/cobaltite-parser/tests/{dialects.rs,diagrams/fujitsu/lr12a.ebnf}, docs/{,zh/,ja/}compatibility-notes.md, docs/todo.md. The defect is in the grammar, not cobaltite-cobol/core: decimal and signed integerLiteral had no lookahead after their digits (only unsigned integerLiteral had, for 404-NOT-FOUND)
- 09:17 fix: private rule `delimited` (no hyphen, underscore, word, or period+digits next) after integerLiteral and decimal; evidence ISO 1985 4.2.1/4.2.2 p. IV-4, ISO 2002 8.3.1 p. 68 / 8.3.2 p. 83, MF HRLHLHCLANU904/905, IBM 6.4 LRM ch. 3 p. 11, ch. 4 p. 49, floating p. 45
- 09:24 EC2: new test a_numeric_literal_ends_at_a_separator failed for IBM `VALUE 1.5E.`: parsed as VALUE 1 + period + entry `5 E.`; a period is a separator only before a space (ISO 4.2.1 rule 3), so period+digits added to `delimited`; rerun 1/1 passed
- 09:27 docs: Note 23 in compatibility-notes en/zh/ja; todo.md item 7 sentence removed (todo.md is English only). Progress 60% (code+test+docs done; golden full, semantics, interp, NIST, check, overview remain). Golden+NIST full running
- 09:30 batch 1 on EC2: parser 128+ ok, golden full 3/3, NIST 5/5, interp ok; semantics understood::gnucobol_strictly failed on `78 A VALUE 1.5-2+3.` (GnuCOBOL list). cobc 3.2 measured: takes 1.5-2+3 and 1.5+2 in a 78 constant, refuses 1-2 (word), 1.5-A, -1_2, 1.5E, .5E, +1A; so for GC a minus+digits after a decimal starts another literal (`%only(GC) %at (- ++ NUMBER)` in decimal); test and Note 23 table added
- 09:33 batch 2 running (parser, semantics, interp, golden full, NIST full, manual_pages, overview, check). Progress 75%
- 09:39 batch 2 green: parser+semantics+interp 71 test binaries ok, 0 failed; golden full cobol85 510/510 and cobol85_pp 459/459 checked, 0 differ, no expectation changed; NIST full (IBM, GC, ISO1985) 5/5, failures equal failures.tsv, 0 water; manual_pages 2/2; overview regenerated, byte-identical (only a comment of lr12a changed); cargo check --workspace --tests 0 warnings (an unused import `Certainty` in the semantics example compare_cobc shows under cargo test: not touched here)
- 09:40 committed 12da9c7f5 on t0017-literal-separator; EC2 line removed; box left up (others in use)
- 09:47 review fix (docs only): Note 23 en/zh/ja narrowed to what `delimited` refuses; + * / = < >, an opening quote, and what follows an exponent (1.5E+3.5, 1.5E3_X) listed as not checked yet (T0307); measured cobc row `78 A VALUE 1.5+2` added; manual_pages 2/2 on EC2; commit ec8dcfaf7
- 10:01 batch 218 red: stages cobol_stages, GobackStatement.stage 14-15 `-[ GOBACK GIVING 1.5 ]`, `-[ GOBACK RETURNING 1.5 ]`. Cause: gobackStatement (Cobol.kg 6194) is `(addressOf | identifier | integer) (%not moreArithmeticOp) | %except(MF) arithmeticExpression`. On main, integer matched the `1` of `1.5` (nothing checked the `.5` after it), the ordered choice stopped there, and the stage rejected only because `.5` was left over. Now integer refuses `1` before `.5`, so the choice falls through to arithmeticExpression, which takes the whole decimal 1.5. Stages run without a dialect, so every %except alternative is open. cobc 3.2 measured 10:00: `GOBACK RETURNING 1.5` and `GOBACK GIVING 1.5` taken, `GOBACK RETURNING 1 + 2` refused. So no grammar change can reject 1.5 without a dialect and still be right for GC. The old reject was an accident of the missing separator check. Proposed: flip lines 14-15 to `+` with a comment citing cobc 3.2, as ec4f2ad93 and 22254b7d4 did for ACCEPT and RETURN. The PM forbade editing the stage, so blocked waiting for a decision. Separate finding: arithmeticExpression is too wide for GC, since cobc refuses `1 + 2` (follow-up)
- 10:04 PM approved the stage change: GobackStatement.stage lines 14-15 now `+` with a comment (cobc 3.2, accidental old reject); new test a_decimal_after_goback (MF strict reports 1.5, HRLHLHPDF908; GC takes it). EC2: stages 10/10 binaries... ok (cobol_stages included), dialects 129/129, golden full cobol85 510/510 and pp 459/459, 0 differ; check cobaltite-parser 0 warnings. Commit 50be2d535. arithmeticExpression width for GC left to T0310

## Result

- 12da9c7f5: grammar rule `delimited` (CobolPreprocessing.kg) after integerLiteral (all forms) and decimal: no letter/digit word, hyphen, underscore, or period+digits right after the digits. `.5E`, `1.5E`, `+1A`, `-.5X`, `1.5-A`, `-1_2` refused in every dialect; `.5.`, `.5,`, `;`, `(1:2)`, `12E` (a word), floating `1.5E+3` (MF, IBM, Fujitsu) still taken.
- GnuCOBOL exception (cobc 3.2 measured): minus+digits after a decimal starts another literal (`78 A VALUE 1.5-2+3`), `%only(GC)`; strict mode of the others reports it.
- Test `a_numeric_literal_ends_at_a_separator` (crates/cobaltite-parser/tests/dialects.rs) names the pages. Docs: Note 23 compatibility-notes en/zh/ja; todo.md item 7 sentence removed. compatibility.md tables unchanged: no cell depends on this (a refusal of invalid text, no support change).
- Not covered: a level-number with a word right after it (`05E`) and a closing quote with no separator after it are the same class of rule (ISO 4.2.1) but were not part of this task.

## Notes for others
- 2026-12-23 09:10 pm: dispatched from main be2c74869 (more parallel work, user 09:10).
- 2026-12-23 09:41 pm: 12da9c7f5 verified; claims widened OK (no running task held them); sent to rules-reviewer. Open (05E level-number, closing quote without separator) -> later follow-up.
- 2026-12-23 09:45 pm: review passed (reviewer 09:41-09:45); Note 23 wording to be narrowed before merge; rule extensions -> T0307.
- 2026-12-23 09:47 pm: ec8dcfaf7 verified (Note 23 narrowed); ready-to-merge, batch 218.
- 2026-12-23 09:59 pm: batch 218 red: grammars stages cobol_stages GobackStatement should reject GOBACK GIVING/RETURNING 1.5 (stage lines 14-15); cause CobolPreprocessing.kg change (confirmed by merge-tester). Sent back.
- 2026-12-23 10:01 pm: decision: change GobackStatement.stage 14-15 to accept (cobc 3.2 accepts GOBACK GIVING/RETURNING 1.5; precedent ec4f2ad93, 22254b7d4), plus dialect test MF refuses / GC accepts. arithmeticExpression width -> T0310.
- 2026-12-23 10:03 pm: 50be2d535 verified (stage 14-15 accept + a_decimal_after_goback MF strict/GC); ready-to-merge, next batch.
- 2026-12-23 10:19 pm: merged in batch 219 (main 2e8dcc4ae, 2931/0).
