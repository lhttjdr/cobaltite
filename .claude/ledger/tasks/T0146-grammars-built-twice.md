---
id: T0146
title: "check/lint --project build the grammars twice (cmd_semantic and each thread's Session::default)"
owner: grammar-engineer
priority: 1
size: S
estimate_h: 0.3
actual_min: 28
progress: 100
state: ready-to-merge
worktree: ../koopa-rs-t0146-grammars-once
branch: t0146-grammars-once
depends: [T0113, T0123]
claims: [apps/cobaltite-cli/src/main.rs cmd_semantic, apps/cobaltite-cli/src/reading.rs Session setup]
evidence: [T0113 984559b57 Result: 0.34 s of a 1.08 s check of a 3k program; 4.5 GB for 64 programs]
started: 2026-12-22 05:07
commits: [6579898cb, 95d725a79]
updated: 2026-12-22 05:36
finished: 2026-12-22 05:36
---
## Brief

`check`/`lint` with `--project` build the grammars once in `cmd_semantic` (apps/cobaltite-cli/src/main.rs) and again in `Session::default()` of each thread in reading.rs. Share one built grammar set (read-only, across threads). Starts after T0123 (which edits main.rs and reading.rs) is merged. Done: related cli tests green, before/after time and memory in performance.md en/zh/ja, 0 new warnings, committed.

## Time
- 2026-12-22 05:07 → 05:31 grammar-engineer (24 min)
- 2026-12-22 05:32 → 05:36 grammar-engineer (4 min)

## Log

- 2026-12-22 05:07 grammar-engineer: started in worktree koopa-rs-t0146-grammars-once (state running)
- 2026-12-22 05:18 grammar-engineer: fix: reading::Shared builds the grammars once in cmd_semantic (options: grammars_for; --project: GrammarSet for the settings of the first file plus the opened project); each thread's Reading::shared uses Session::with_grammars on it instead of Session::default; cmd_semantic no longer builds the unused option grammars with --project
- 2026-12-22 05:22 grammar-engineer: test reading::tests::threads_share_the_grammars_built_once (bin unit test: two threads, options and --project, Arc::ptr_eq with the one set) passes; cargo check -p cobaltite-cli --tests 0 warnings
- 2026-12-22 05:30 grammar-engineer: related cli tests (bin, calls, copybooks, input, json, lint, lint_cics, lint_file, lint_names, lint_scope, own_grammar, scan, graph): 13/13 binaries, 100 passed, 0 failed; progress 60% (fix+test+tests done; measure, docs, commit left)
- 2026-12-22 05:31 grammar-engineer: (the 05:18-05:30 stamps above were set by hand, not by date; order is right) release before/after bench on 3k/10k/30k corpora, two rounds: numbers in Result and docs/performance.md; docs en/zh/ja performance.md + ai-loop.md, todo entry removed; workspace check 0 warnings; committed 6579898cb; EC2 line removed, box left up (others in use); progress 100% (all steps of the brief); state review
- 2026-12-22 05:38 reviewer: review of 6579898cb 95d725a79: PASS, no wrong results found. (1) Per-file grammars: the shared set only seeds each thread's GrammarCache (GrammarCache::sharing, grammars.rs:111); each read still calls session.checking with the file's own settings, and GrammarCache::get compares the full Key (grammar dir + .kg fingerprints + word length + extended chars) and rebuilds on a mismatch, so no file parses with a set built for other settings. (2) Mixed --project settings: [[override]] (config.rs Override) cannot set grammars, word-length or extra word characters; those come only from project-wide [parser]/[copybooks] (lib.rs:138-147), so every file has the first file's Key; dialect/format/sql/directives/precompiler options/imply_format differ per file but do not enter the grammar set and are still applied per file in Reading::read. (3) Threads: &Shared captured by the scan::on_threads closures (needs Sync; compiles); Session and Project per thread as before. (4) Refusal claim confirmed: 0f708df39 main.rs:773 already refused every READING option incl. --grammars/--word-length with --project; [parser] keys `grammars`/`word-length` exist (config.rs:193-196, kebab-case); lint.rs grammars_with_a_project_are_refused has its own #[test], the next test's doc and attribute are intact. (5) Docs en/zh/ja performance.md, ai-loop.md, lint.md consistent, CJK spacing ok; todo.md entry removed. Nits (no fix needed): docs and the Shared doc comment say a thread builds its own set for a file asking for another grammar folder or word rules, which project config cannot express today (only a .kg changed mid-run triggers it), so that path has no test; session.rs:2 still calls the grammars non-Send (pre-existing, outside claims); Shared::new reports a broken grammar folder before the first file's read errors (same message and exit 3 as before).

## Result
Commit 6579898cb in t0146-grammars-once (on 0f708df39).

- Fix: `reading::Shared` (apps/cobaltite-cli/src/reading.rs) is built once in `cmd_semantic`: options → `grammars_for(o)`; `--project` → opened project + `GrammarSet` from `GrammarCache::get` for the project settings of the first file. `Reading::shared(o, &shared, …)` uses `CobolParser::with_grammars` or `Session::with_grammars` (was `Session::default()`, which built per thread). A file whose settings ask for other grammars (grammar folder, word rules) still gets them from its thread's cache. Project-open/lint-ID checks moved to `open_project`, same messages.
- Test: `reading::tests::threads_share_the_grammars_built_once` (bin unit test; two threads, with and without `--project`, `Arc::ptr_eq` with the one set).
- Tests (EC2): cobaltite-cli --bin cobaltite + calls, copybooks, input, json, lint, lint_cics, lint_file, lint_names, lint_scope, own_grammar, scan, graph: 13/13 binaries, 100 passed, 0 failed. `cargo check --locked --workspace --tests`: 0 warnings. No grammar/core change, so golden/NIST/semantics/interp not run.
- Measured (release, best of 3, two rounds): check --project one program 3k 1.09 s/92 MB → 0.74 s/80 MB, 10k 2.09 s/97 MB → 1.75 s/86 MB, 30k 5.53 s/204 MB → 5.26 s/191 MB; all programs 3k×64 4.13 s/4.5 GB → 1.55 s/1.3 GB; lint one program 1.12 → 0.78 s (3k). Now equal to check by options.
- Docs: performance.md new section "Grammars built once for check and lint (2026-12-22)" + two bullets, ai-loop.md (item 2 done, two sentences), en/zh/ja; todo.md entry removed.
- Correction (round 2): `--grammars` with `--project` was never ignored: parse_args refuses every READING option with --project for all commands (main.rs). Commit 95d725a79 makes the message for `--grammars`/`--word-length` name `grammars`/`word-length` of [parser]; test lint.rs `grammars_with_a_project_are_refused` (check, lint, format, run, analyze; existing and missing folder); docs/lint.md en/zh/ja. Tests: cli bin + 14 test files 15/15 binaries, 136 passed, 0 failed; workspace check 0 warnings.

## Notes for others
- 2026-12-22 05:32 grammar-engineer: PM decision: refuse --grammars with --project, message naming the project setting. Found: parse_args already refuses every READING option (incl. --grammars, --word-length) with --project for all commands (main.rs:773), so the Result's Open point was wrong: nothing was ignored. Adding the setting name to the message and a test
- 2026-12-22 05:36 grammar-engineer: committed 95d725a79 (message names [parser] setting, test, lint.md en/zh/ja); cli 15/15 binaries 136 passed; workspace check 0 warnings; EC2 line removed; state review
