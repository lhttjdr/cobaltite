---
id: T0480
title: "GC literal separators rest: 'A'- 'B', C- 2, 'A' & ZERO / 'A'-ZERO accepted, strict C=1"
owner: grammar-engineer
priority: medium
size: M
estimate_h: 1.5
actual_min: 20
progress: 75
state: waiting-for-box
worktree: ../koopa-rs-t0480-gc-literal-separator-rest
branch: t0480-gc-literal-separator-rest
depends: T0462
updated: 2026-12-25 11:07
claims: crates/cobaltite-grammars/kg, crates/cobaltite-parser, crates/cobaltite-core/src/sources/separation.rs, crates/cobaltite-ir/src/operands.rs, crates/cobaltite-interp/tests/programs.rs, apps/cobaltite-cli/tests/golden.rs, docs/todo.md, compatibility-notes en/zh/ja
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
- 2026-12-25 11:10 → (open) grammar-engineer

## Log
- 2026-12-25 10:47 grammar-engineer: started; reading T0462 result and code.
- 2026-12-25 10:55 grammar-engineer: cobc 3.2 measured (-std=default; mf/ibm/cobol2002 alike for C- 2 and 'A'- 'B'): 'A'- 'B', 'A'-  'B', 'A'- X'42', NC'A'-N'B', 'AB'-'C'- 'D', DISPLAY'A'-'B', VALUE'A'-'B', 'A'- *> c + next line 'B' taken (AB/ABCD); NX'41'-N'B', X'41'- 'B', ALL'A'-'B', ALL 'A' & 'B' refused; 'A' & ZERO, 'A'&ZERO, 'A'-ZERO(S), ZERO & 'A' refused (category), SPACE/QUOTE/HIGH-VALUE taken; C- 2, C-  C, (C- 2)*3, A1- 2, E(C- 1) taken, DISPLAY C- 2 refused; C=5, C>4, C= 5, C<>4, C>=5, C NOT=4 taken.
- 2026-12-25 11:00 grammar-engineer: claims extended (unclaimed by running tasks): crates/cobaltite-core/src/sources/separation.rs (tokenizer), crates/cobaltite-ir/src/operands.rs (ZERO refusal), crates/cobaltite-interp/tests/programs.rs, apps/cobaltite-cli/tests/golden.rs (comment). Not touched: crates/cobaltite-java (T0479 claims its tests).
- 2026-12-25 11:05 grammar-engineer: code + tests + docs written, uncommitted in worktree (not committed untested: box down). (1) separation.rs: '-<ws> is a floating continuation only when the rest of the line is blank (ISO FCD 2001 6.2.4 p.25, 6.1.2.1 SR 2b); hyphens ending a word before a space and more text are separators (8.3.1.1 p.68); base.rs matches_word rewinds trailing hyphen separators. (2) operands.rs: GC refuses ZERO/ZEROS/ZEROES in a concatenation at lowering. (3) Cobol.kg relational symbols wrapped in spaceAroundOperator (ISO 8.7.5 p.120, MF HRLHLHPDF60A, IBM 6.4 p.273). (4) Java E(C+1): not yet, reason in Note 23 + interp test comment (harness parses without dialect, common/mod.rs:137, T0479's claim). (5) minusAfterPlainQuote: only real prefixes (B BX C G H ND NX U UX X Z) refuse; NC allowed; GC ALL+concatenation reported (figurativeConstant); E(C+1) unspaced non-GC test; golden.rs SM202A comment. Docs Note 23 en/zh/ja; todo "Separators of literals" section removed. Progress 75% = all 5 items coded; tests/golden/check not run.
- 2026-12-25 11:07 grammar-engineer: waiting for box (status: stopped). To run: cargo check --locked --workspace --tests; cargo test --locked --no-fail-fast -p cobaltite-core --lib separation; -p cobaltite-parser --test dialects; -p cobaltite-grammars; -p cobaltite-semantics -p cobaltite-interp; -p cobaltite-rules --test manual_pages; COBALTITE_GOLDEN=full cargo test --locked --release --no-fail-fast -p cobaltite-cli --test golden. Then commit.

- 2026-12-25 pm: created from T0462 report.

## Result

Uncommitted, untested (box stopped): worktree diff of 11 files (separation.rs, base.rs, Cobol.kg, operands.rs, dialects.rs, programs.rs, golden.rs, Note 23 en/zh/ja, todo.md). Commit after the related tests and golden full pass; then state review.

## Notes for others
- 2026-12-25 10:47 pm: dispatched code-first (box down; user 09:36 "派").
- 2026-12-25 11:07 grammar-engineer: Needs the box (tests + golden full) before commit. Java follow-up after T0479: the Java cross-check harness parses without the parser dialect (crates/cobaltite-java/tests/common/mod.rs:137), so GC E(C+1) cannot be cross-checked there; passing `ParserConfig::dialect` would change every GC Java test's parse.
- 2026-12-25 11:08 pm: code written uncommitted (11 files), waiting for box; claims extended (4 paths, none claimed by running tasks). User 11:00: open box when all four are written -> starting.
