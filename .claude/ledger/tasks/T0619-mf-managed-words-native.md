---
id: T0619
title: "MF: words of managed COBOL (NEW, DECIMAL, CREATE, RAISE, AWAIT, END-TRY, END-SYNC) as data names in native programs"
owner: grammar-engineer
priority: high
size: M
estimate_h: 1
actual_min: 33
progress: 100
state: review
worktree: ../koopa-rs-t0621-mf-display-words
branch: t0621-mf-display-words
depends: T0564
commits: 283218fdf 7498ede7d
claims: same as T0621, same agent, after it; crates/cobaltite-core/src/{names,parse}.rs, crates/cobaltite-grammars/{src/dialects.rs,words/MF-MANAGED.txt}, crates/cobaltite-interp/tests/managed_words_as_names.rs
---

## Brief

T0564 (tasks/T0564-names-elsewhere-words.md, Result and Open) left these words pinned in crates/cobaltite-parser/tests/names_elsewhere.tsv: the grammar does not tell managed from native code, so valid native MF code using them as data names is misparsed. Find the MF pages on which directives make code managed (ILGEN, JVMGEN, ...) and whether the words are reserved in native code (2.3U2 first). Then free them in native programs. Look also at EXCEPTION-OBJECT, CONSTANT and CONDITION-VALUE (2.3U2). Done: tsv shrinks or the reason with its page stands there; tests as in T0564; golden full; docs en/zh/ja.

## Time
- 2026-12-26 02:52 → 2026-12-26 03:24 grammar-engineer (33 min, test runs included)

## Log

- 2026-12-26 02:05 pm: created from the T0564 report.
- 2026-12-26 02:56 grammar-engineer: started while the T0621 batch runs. Pages: MGD column of HRLHLHARES01U005 (NET up to 2.3) = JVMGEN, ILGEN or DOTNET; HRCDRHCDIRBL, HRCDRHCDIRCR, GUID-A042F670: off by default, command line only, not in $SET, so a source does not say which it is; HRLHLHNOTN: extra words reserved only with their directive. So: a source which defines an item of such a name is native, and the word is a name in all of it (Names::with_absent in cobaltite-core); no large change. With ILGEN, DOTNET or JVMGEN from outside the words are reserved (words/MF-MANAGED.txt). CONSTANT, EXCEPTION-OBJECT and BIT the same by column I2. Code, tests, docs and tsv (MF rows of SX4.0SP1 to 12.0 all gone) written, not yet tested. progress 50 (written, of written + tested + committed).

- 2026-12-26 03:22 grammar-engineer: found while testing: CREATE, DECLARE, SYNC and TRY after SET were swallowed as unknown text of the SET; fixed in somethingFollowingAStatement. Committed 283218fdf, see Result.
- 2026-12-26 03:24 grammar-engineer: 7498ede7d adds the cases of a file and an index to the test; check 0 warnings, dialects 175/175.

## Result

- 283218fdf: a source which defines an item, file, index or paragraph named NEW, DECIMAL, CREATE, DECLARE, RAISE, AWAIT, END-TRY, END-SYNC, CONDITION-VALUE, CONSTANT, EXCEPTION-OBJECT or BIT is native, and the word is a name throughout. Without such an item the managed syntax parses as before. ILGEN, DOTNET and JVMGEN from outside reserve the words of column MGD, and the message names the directive.
- Cobol.kg: CREATE, DECLARE, SYNC and TRY after a SET are statements (GUID-057A5A55).
- names_elsewhere.tsv: no row left for SX4.0SP1 to 12.0. MF levels 1 to 9 and products before SX4.0SP1 still have other words.
- Tests: micro_focus_managed_words_are_names_in_native_code_hrlhlhares01u005, micro_focus_managed_words_as_keywords_hrlhlhares01u005, interp managed_words_as_names. Docs strict-mode.md en/zh/ja. No spec changed, so no overview.
- Runs: check --workspace --tests 0 warnings; core, grammars, kg, parser, semantics, interp, java, cli mq_mode, rules manual_pages 2624 passed, 0 failed, 6 ignored; golden full 3/3 (510/510, 459/459, koopa 1/1, koopa_free 1/1); NIST sample 5/5.

## Notes for others
- 2026-12-26 02:58 grammar-engineer: claims widened by core names.rs and parse.rs, grammars dialects.rs, a new interp test file; no running or review task claims them (checked). T0596 claims interp micro_focus_* tests, so micro_focus.rs is left alone.
- 2026-12-26 02:41 pm: dispatched from main after batch 277 (t0621-mf-display-words); estimate now 1 h.
