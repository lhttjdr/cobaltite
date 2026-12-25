---
id: T0161
title: LSP: hover and completion (now -32601)
owner: runtime-engineer
priority: medium
size: M
estimate_h: 1.6
actual_min: 20
progress: 100
started: 2026-12-23 00:34
finished: 2026-12-23 00:59
state: merged
worktree: ../koopa-rs-t0161-lsp-hover-completion
branch: t0161-lsp-hover-completion
depends: [T0148]
claims: [cobaltite-lsp handlers]
evidence: [tasks/T0148-lsp-edit-latency.md Result; docs/performance.md "Language server: latency per edit"]
commits: [b9ea9ab4e]
updated: 2026-12-23 00:59
---

## Brief

The server answers -32601 to hover and completion. Implement both from the semantic model; tests.

## Time
- 2026-12-23 00:34 → 00:43 runtime-engineer (9 min)
- 2026-12-23 00:44 → 00:48 reviewer (4 min)
- 2026-12-23 00:49 → 00:52 runtime-engineer (3 min)
- 2026-12-23 00:55 → 00:59 runtime-engineer (4 min)

## Log

- 2026-12-22 pm: created from T0148 recommendations
- 2026-12-23 00:34 runtime-engineer: started; read apps/cobaltite-lsp (lib.rs, analysis.rs, tests/server.rs), backend `names()` → `Names { definitions: Vec<DefinitionInfo>, uses }`; DefinitionInfo already has kind, qualified name, detail (`05 PIC 9(4)` …), layout (`offset 0, length 4`), place (resource = copybook path). No backend change needed.
- 2026-12-23 00:36 runtime-engineer: reserved words: no public list in cobaltite-grammars, only `Dialect::reserves(word) -> Option<bool>`; reached via `cobaltite_project::syntax_of(settings)` (no new dependency). Candidates = union of the 52 word lists (include_str! of crates/cobaltite-grammars/words, read-only), filtered by `reserves`; `None` for any word (MF without version/MFLEVEL, ISO 2023) → no keywords offered. Unit test checks the include list equals the words folder.
- 2026-12-23 00:38 runtime-engineer: scope of completion: definitions whose place.start lies in the innermost outline Program around the cursor, not in a nested one (copybook definitions have the offset of their COPY). GLOBAL of containing programs not derivable from DefinitionInfo → not offered (documented; note below).
- 2026-12-23 00:41 runtime-engineer: code + 5 protocol tests + docs written, uncommitted. progress 80% = code, tests, docs done (4/5 steps); EC2 check/test run and commit remain.

- 2026-12-23 00:48 reviewer: pre-review of the uncommitted diff (read-only, nothing compiled). Verdict: changes needed (1 item), rest passes.
- 2026-12-23 00:48 reviewer: BUG words.rs:602-627: the reserved-word cache is keyed by serialized ParserSettings only, but syntax_of also depends on cobol.dir / COBDIR / COBOPT / directive files (cobaltite-project/src/lib.rs:436-459, cached only while those files are unchanged). Editing cobol.dir (MFLEVEL"24", REMOVE"CURSOR", ADDRSV, NOMF) leaves the old list until the server restarts; MF without version stays at no words after MFLEVEL is added. Fix: call syntax_of every time (it caches itself) and key the words by the returned Dialect (Copy+Eq+Debug), not the settings; add a test that writes cobol.dir with MFLEVEL after a first completion.
- 2026-12-23 00:48 reviewer: doubt analysis.rs in_scope (`before`, max end): if the outline Program item of OUTER ends before its nested programs, a cursor after END PROGRAM OUTER gets INNER's names. Check OutlineItem.end for nested programs; add a case (cursor after the last END PROGRAM) to completion_offers_the_names_of_the_program_there.
- 2026-12-23 00:48 reviewer: MF without version → no words is the right call: it is what the parser does (Dialect::reserves None, dialects.rs:1747; detect.rs:438). Note: cobaltite-rules/src/lib.rs:524 says `MF` alone is "the last level" for Rules::mf_level, while the reserved words treat it as unknown; a project-level inconsistency for the PM, not this task.
- 2026-12-23 00:48 reviewer: minor: words added only by MAKESYN/ADDSYN/ADDRSV (not in any list) are never offered (candidates come from the lists only); the IBM CURSOR comment in completion_offers_names_and_reserved_words cites no page (testing.md wants one: Enterprise COBOL LRM reserved-words appendix).
- 2026-12-23 00:48 reviewer: inferred expectations checked against code, all consistent: detail `{:02} {clauses}` (backend semantics.rs:295) → "01 PIC 9(4)"/"05 PIC 9(4)"; Place.line is 1-based (offset_at test) → lines 7, 14, copybook line 2; default dialect Ibm (cobaltite-api types.rs:31) → EIBCALEN "CICS: PIC S9(4) COMP" as backend tests/project.rs:420; words/mf/11.0.txt has CURSOR 1, MOVE 1; IBM.txt lacks CURSOR; MF alone → None. Unverified only: REC-BAD (PIC Q(4)) still being an item of kind "data item".
- 2026-12-23 00:52 runtime-engineer: review fixes. (1) words.rs: `syntax_of` is called on every completion (it caches itself and checks cobol.dir/COBDIR/COBOPT); the words are kept by the resolved Dialect (its Debug text, which includes `words` and `outside`; Dialect has no Hash), at most 64 then cleared. New test `completion_follows_the_directives_of_cobol_dir`: REMOVE"CURSOR" ADDRSV"MYWORD" written to cobol.dir after a first completion changes the next one; MF without version gets words after MFLEVEL"24". (2) in_scope: by the grammar (Cobol.kg:213, nested `sourceUnit` inside programDefinition) the outer outline Program contains its nested ones, so after END PROGRAM OUTER `before` picks OUTER (largest end) and INNER is excluded; case added to `completion_offers_the_names_of_the_program_there`. (3) IBM comment cites Table 83, Appendix E "Reserved words", p. 761 ff., Enterprise COBOL 6.4 LRM SC27-8713-03 (CURSOR listed without a Reserved mark). ADDRSV/ADDSYN/MAKESYN words: `Dialect.words` is public and holds them, so its keys are added to the candidates (covered by MYWORD in the new test). README en/zh/ja bullet updated (outside directives count).
- 2026-12-23 00:48 reviewer: compile read-through: no errors or unused imports found; LISTS has 52 entries = 52 files; no test takes another's #[test]; fixture folder names unique. UTF-16/char offsets consistent with definitions (Text offsets are chars, ranges via Text::range). Docs en/zh/ja synced, CJK spacing fine. performance.md: T0161 edits en:135, zh/ja:137; T0159 edits 125/127 — no overlap.

- 2026-12-23 00:57 runtime-engineer: EC2: check -p cobaltite-lsp --tests clean; tests 18/20, failed completion_offers_the_reserved_words_of_the_version and completion_follows_the_directives_of_cobol_dir: my guess was wrong, not the code: `dialect = "mf"` without a version does have a known table in the parser (reserves gives Some; it offered a 3.0+ table incl. JSON). Tests corrected: versions compared by JSON (11.0 has it at level 19, MF:OC4.1 not), cobol.dir MFLEVEL"10" takes JSON away; README en/zh/ja and words.rs doc no longer claim MF needs a version. REMOVE/ADDRSV part passed as written.
- 2026-12-23 00:59 runtime-engineer: EC2 rerun: cobaltite-lsp 3 unit + 20 server tests pass; cargo check --workspace --tests no warnings; manual_pages 2/2. target/tmp deleted. Committed b9ea9ab4e. progress 100%.

## Result

Committed b9ea9ab4e in t0161-lsp-hover-completion. Tests: -p cobaltite-lsp 23/23 (3 unit, 20 server), workspace check --tests 0 warnings, manual_pages 2/2.

Changed:
- `apps/cobaltite-lsp/src/lib.rs`: capabilities `hoverProvider: true`, `completionProvider: {}`; handlers `textDocument/hover` (Markdown `Hover` or null) and `textDocument/completion` (`CompletionList`, isIncomplete false).
- `apps/cobaltite-lsp/src/analysis.rs`: `Analysis::hover` (use → its definitions, all if ambiguous; built-in names (CICS/HiRDB/compiler) → `**built-in** NAME` + what is known; definition itself), `describe` (kind, name, ```cobol detail```, layout, "Defined in this file, line N" / "Defined in copybook `X.cpy`, line N"), `Analysis::completions` (names of the program at the cursor, deduped by label+kind, sort before keywords; reserved words), `programs_in`, `in_scope`, `completion_kind`; `Found.programs`.
- `apps/cobaltite-lsp/src/words.rs` (new): reserved words of the settings' syntax (lists ∪ words of outside directives), dialect re-resolved each time, cached per resolved Dialect.
- `apps/cobaltite-lsp/src/text.rs`: `Text::slice` (+ unit assertions).
- `apps/cobaltite-lsp/Cargo.toml`: description only (no dependency change, Cargo.lock untouched).
- Tests `apps/cobaltite-lsp/tests/server.rs`: capabilities asserted in `Editor::new`; new `hover_shows_declarations`, `hover_on_names_of_cics`, `completion_offers_names_and_reserved_words`, `completion_offers_the_names_of_the_program_there`, `completion_offers_the_reserved_words_of_the_version`, `completion_follows_the_directives_of_cobol_dir`; unit test `words::tests::has_every_list_of_the_parser`.
- Docs: README.md, docs/zh/README.md, docs/ja/README.md (feature line + "Language server" bullets), apps/cobaltite-vscode/README.md, docs/{,zh/,ja/}performance.md (the -32601 sentence marked as the state at measurement time). compatibility.md has no LSP table: unchanged.

EC2 commands (worktree name `t0161-lsp-hover-completion`):
```
ec2.sh t0161-lsp-hover-completion 'cargo check --locked -p cobaltite-lsp --tests 2>&1 | grep -E "^(warning|error)" -A5 | head -80'
ec2.sh t0161-lsp-hover-completion 'cargo test --locked --no-fail-fast -p cobaltite-lsp 2>&1 | grep -E "test result|FAILED|panicked|error:|overflow|signal"'
```
Then before commit: `cargo check --locked --workspace --tests` (warnings), and `cargo test -p cobaltite-rules --test manual_pages` (the test comments cite HRLHLHARES01U005, HRCDRHCDIR12, 13, 4C, 50, 5L, 4E; the docs added cite no page).

Inferred expectations: all held except "MF without version → no words", corrected (see Log 00:57).

Open:
- GLOBAL names of containing programs are not offered in nested programs (DefinitionInfo has no program index or GLOBAL flag).
- Reserved words ignore `$SET`/`>>SET` in the source (outside directives count); ISO 2023 has no list, so no words there.
- Hover/completion latency not measured.

## Notes for others
- 2026-12-23 pm: estimate 2 h raw x 0.8 = 1.6 h; dispatched (box down; write uncommitted, pre-review, test in the next box round with T0231). T0159 and T0161 run in parallel: T0161 reads the model through its existing API only, T0159 owns Worker::model/index_parsed.
- 2026-12-23 00:43 runtime-engineer → PM: T0161 used only `CobaltiteBackend::names()` (unchanged API) and `cobaltite_project::syntax_of`; nothing of Worker::model/index_parsed was edited, so no conflict with T0159. Wish for later (backend owner): a program index and a GLOBAL flag on `DefinitionInfo` would make completion scope exact in nested programs.
- 2026-12-23 pm: b9ea9ab4e verified; post-review changes were the reviewed fixes plus two corrected test expectations (MF without version does have a word table). ready-to-merge.
- 2026-12-23 01:06 integrator: merged in batch 205 (main a4439ab93, pushed); full merge test green (2674 passed, golden full ok, NIST Java 380/383/382, compiled 392/403/403).
- 2026-12-23 pm: merged in batch 205 (main a4439ab93, pushed); 2674 passed, golden full, NIST unchanged.
