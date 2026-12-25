---
id: T0480
title: "GC literal separators rest: 'A'- 'B', C- 2, 'A' & ZERO / 'A'-ZERO accepted, strict C=1"
owner: grammar-engineer
priority: medium
size: M
estimate_h: 1.5
actual_min: 73
progress: 100
state: merged
worktree: ../koopa-rs-t0480-gc-literal-separator-rest
branch: t0480-gc-literal-separator-rest
depends: T0462
updated: 2026-12-25 12:15
commits: [67ad7ad4e, 4222994cc, be3b04cf9]
claims: crates/cobaltite-grammars/kg, crates/cobaltite-parser, crates/cobaltite-core/src/sources/separation.rs, crates/cobaltite-ir/src/operands.rs, crates/cobaltite-interp/tests/programs.rs, apps/cobaltite-cli/tests/golden.rs, docs/todo.md, compatibility-notes en/zh/ja, crates/cobaltite-java/tests/gnucobol.rs, crates/cobaltite-cobol/tests/golden*, crates/cobaltite-core/tests/golden.rs, tools/golden, tools/golden-parser, crates/cobaltite-cobol/src/sources/replacing.rs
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
- 2026-12-25 10:47 → 11:07 grammar-engineer (20 min)
- 2026-12-25 11:10 → 11:36 grammar-engineer (26 min)
- 2026-12-25 11:43 → 11:59 grammar-engineer (16 min)
- 2026-12-25 12:04 → 12:15 grammar-engineer (11 min)

## Log
- 2026-12-25 10:47 grammar-engineer: started; reading T0462 result and code.
- 2026-12-25 10:55 grammar-engineer: cobc 3.2 measured (-std=default; mf/ibm/cobol2002 alike for C- 2 and 'A'- 'B'): 'A'- 'B', 'A'-  'B', 'A'- X'42', NC'A'-N'B', 'AB'-'C'- 'D', DISPLAY'A'-'B', VALUE'A'-'B', 'A'- *> c + next line 'B' taken (AB/ABCD); NX'41'-N'B', X'41'- 'B', ALL'A'-'B', ALL 'A' & 'B' refused; 'A' & ZERO, 'A'&ZERO, 'A'-ZERO(S), ZERO & 'A' refused (category), SPACE/QUOTE/HIGH-VALUE taken; C- 2, C-  C, (C- 2)*3, A1- 2, E(C- 1) taken, DISPLAY C- 2 refused; C=5, C>4, C= 5, C<>4, C>=5, C NOT=4 taken.
- 2026-12-25 11:00 grammar-engineer: claims extended (unclaimed by running tasks): crates/cobaltite-core/src/sources/separation.rs (tokenizer), crates/cobaltite-ir/src/operands.rs (ZERO refusal), crates/cobaltite-interp/tests/programs.rs, apps/cobaltite-cli/tests/golden.rs (comment). Not touched: crates/cobaltite-java (T0479 claims its tests).
- 2026-12-25 11:05 grammar-engineer: code + tests + docs written, uncommitted in worktree (not committed untested: box down). (1) separation.rs: '-<ws> is a floating continuation only when the rest of the line is blank (ISO FCD 2001 6.2.4 p.25, 6.1.2.1 SR 2b); hyphens ending a word before a space and more text are separators (8.3.1.1 p.68); base.rs matches_word rewinds trailing hyphen separators. (2) operands.rs: GC refuses ZERO/ZEROS/ZEROES in a concatenation at lowering. (3) Cobol.kg relational symbols wrapped in spaceAroundOperator (ISO 8.7.5 p.120, MF HRLHLHPDF60A, IBM 6.4 p.273). (4) Java E(C+1): not yet, reason in Note 23 + interp test comment (harness parses without dialect, common/mod.rs:137, T0479's claim). (5) minusAfterPlainQuote: only real prefixes (B BX C G H ND NX U UX X Z) refuse; NC allowed; GC ALL+concatenation reported (figurativeConstant); E(C+1) unspaced non-GC test; golden.rs SM202A comment. Docs Note 23 en/zh/ja; todo "Separators of literals" section removed. Progress 75% = all 5 items coded; tests/golden/check not run.
- 2026-12-25 11:07 grammar-engineer: waiting for box (status: stopped). To run: cargo check --locked --workspace --tests; cargo test --locked --no-fail-fast -p cobaltite-core --lib separation; -p cobaltite-parser --test dialects; -p cobaltite-grammars; -p cobaltite-semantics -p cobaltite-interp; -p cobaltite-rules --test manual_pages; COBALTITE_GOLDEN=full cargo test --locked --release --no-fail-fast -p cobaltite-cli --test golden. Then commit.
- 2026-12-25 11:25 grammar-engineer: box up; check --workspace --tests clean (0 warnings). First test run: every grammar load failed (%except after a lookahead in figurativeConstant is no grammar syntax); fixed as %except(GC) ((%at ...) literal); cobaltite-grammars 30/30. Rerunning core/parser/semantics/interp.
- 2026-12-25 11:36 grammar-engineer: second run: cobaltite-core tests/golden (Java tokens) differed for quotes.txt ("abc"- next, "abc"-<tab>z) and fullwidth.txt (WORD-WITH-DASHES- -LEAD), the intended deviations: added tools/golden/expected/{quotes,fullwidth}.{basic,bash}.corrected, preferred by the test. parser dialects micro_focus_has_these_with_the_words_of_ibm: MF OSVS "IF A (= 'X' OR > 'Y')" reported: added spaceBeforeRelation (spaced | afterLeftParenthesis | GC), ISO 8.3.2 rule 9, HRLHLHPDF60Q; docs en/zh/ja. Final: check --workspace --tests 0 warnings; core+grammars+parser 29/29 targets ok; semantics+interp+rules manual_pages 63/63 ok; COBALTITE_GOLDEN=full golden 3/3 (cobol85, cobol85_preprocessing, koopa_samples) unchanged. Commit 67ad7ad4e. Progress 100%.
- 2026-12-25 11:59 grammar-engineer: review items done in 4222994cc: (1) interp test HIGH-VALUE taken + ZEROES refused (cobc measured ZEROES refused; H(2:1)=HIGH-VALUE comparison behaves oddly in Windows cobc, so the test shows H(1:1) only); (2) Java cross-check gnucobol.rs a_minus_sign_with_a_space_after_it_and_zero_in_a_concatenation ('A'- 'B', C- 2, C- at line end, C=5, HIGH-VALUE; ZERO refusal at translation); (3) wording: found GC gap C- at line end + 2 next line (cobc subtracts): tokenizer now splits trailing hyphens before space or line end, matches_word rejoins continued words (new test a_word_continued_after_a_hyphen_is_one_word); Note 23 en/zh/ja exact. Golden: +1 token per line-end word hyphen in NC205A, SG204A, SM101A(pp), koopa test.CBL (corrected rows), cobaltite-cobol continuation_*_all (3 files). Tests: check 0 warnings; core/grammars/parser/interp programs/java gnucobol 31/31 targets; semantics/interp/cobol/lint/stage/kg/lsp/rules 108/108 (cobol after fix); golden full 3/3.
- 2026-12-25 12:15 grammar-engineer: re-review bug fixed in be3b04cf9: word_goes_on/rest_of_word (parser preprocessing/replacing.rs) and Replacing::word_goes_on (cobaltite-cobol src/sources/replacing.rs, claim added; unclaimed by running tasks: the copy of an unmatched word had the same defect, ==INUED== replaced the second part) step over skipped tokens after a hyphen. New test issues.rs a_word_continued_after_its_hyphen_is_one_text_word_for_replacing (COPY REPLACING whole/part/LEADING/TRAILING + REPLACE, fixed form, MF). Claims + crates/cobaltite-java/tests/gnucobol.rs and the golden paths already edited. Tests: check --workspace --tests 0 warnings; parser+core+cobol 29/29 targets; interp+semantics 62/62; golden full 3/3.

- 2026-12-25 pm: created from T0462 report.

## Result

67ad7ad4e on t0480-gc-literal-separator-rest. All 5 items: (1) GC 'A'- 'B' (tokenizer: floating indicator only at line end, ISO 6.2.4) and C- 2 (word ends before trailing hyphen + space + text, 8.3.1.1; matches_word rewinds hyphens) as cobc; (2) GC ZERO/ZEROS/ZEROES refused in concatenation at lowering (interp test at the place); (3) strict reports C=1, C>=1, NOT=1, (C)=1 except GC and after a left parenthesis; (4) Java GC E(C+1): not yet (harness parses without dialect, common/mod.rs:137), in Note 23; (5) minusAfterPlainQuote prefixes, NC, GC ALL+concatenation reported, E(C+1) unspaced non-GC test, golden.rs SM202A comment. Tests: check 0 warnings; core/grammars/parser 29/29; semantics/interp/manual_pages 63/63; golden full 3/3 unchanged. Java-token golden: 4 .corrected files (intended deviation, explained in commit). Docs: Note 23 en/zh/ja; todo Separators section removed; compatibility tables unchanged (no ✔/◐ change).
## Notes for others
- 2026-12-25 10:47 pm: dispatched code-first (box down; user 09:36 "派").
- 2026-12-25 11:07 grammar-engineer: Needs the box (tests + golden full) before commit. Java follow-up after T0479: the Java cross-check harness parses without the parser dialect (crates/cobaltite-java/tests/common/mod.rs:137), so GC E(C+1) cannot be cross-checked there; passing `ParserConfig::dialect` would change every GC Java test's parse.
- 2026-12-25 11:08 pm: code written uncommitted (11 files), waiting for box; claims extended (4 paths, none claimed by running tasks). User 11:00: open box when all four are written -> starting.
- 2026-12-25 11:37 pm: 67ad7ad4e verified; review dispatched. E(C+1) Java cross-check follow-up -> T0461 note.
- 2026-12-25 11:43 pm: review (a1446845c8fdfb838) passed; 3 small items sent back (HIGH-VALUE/ZEROES tests, Java cross-check now T0479 merged, Note 23 wording).
- 2026-12-25 12:01 pm: 4222994cc (review items + trailing hyphen separator in shared tokenizer, golden corrections) re-review sent.
- 2026-12-25 12:04 pm: re-review (a1446845c8fdfb838) must-fix: replacing.rs word_goes_on/rest_of_word break on continued words after the tokenizer change; sent back.
- 2026-12-25 12:16 pm: be3b04cf9 verified; re-review sent.
- 2026-12-25 12:16 pm: re-review passed; ready-to-merge (batch 256).
- 2026-12-25 12:26 pm: merged in batch 256 (main f0f88393e).
