---
id: T0855
title: Graph JSON tells why a copybook was not found or was refused
state: merged
priority: high
owner: runtime-engineer
size: S
estimate_h: 0.6
actual_min: 124
progress: 100
depends: [T0850]
updated: 2026-12-28 11:15
claims: [graph JSON export (crates/cobaltite-graph, preprocessing problems into it), docs of the graph JSON (en, zh, ja)]
branch: t0855-graph-copybooks
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0855-graph-copybooks
commits: [094c8870b]
---

## Brief

`cobaltite analyze … -o graph` shows a missing or refused copybook only as `copybook:?NAME`, without the reason, as the backend passes no preprocessing problems to the graph. The indexer reads this JSON: a refusal (such as UCB001, UCB006, UCB007) must be told there with code, message, file and line, and count in the incremental key as it does now. Source: tasks/T0850-mf-directives-mf-file.md, "Third review", point 3. Update docs of the JSON (en, zh, ja).

## Time

- 2026-12-28 01:25 → 02:22 runtime-engineer (57 min)
- 2026-12-28 03:10 → 03:20 runtime-engineer (10 min)
- 2026-12-28 05:45 → 05:52 runtime-engineer (7 min)
- 2026-12-28 08:55 → 09:45 runtime-engineer (50 min)

## Log

- 2026-12-27 pm: created from the third review of T0850.

- 2026-12-28 01:25 pm: batch 290, code first; dispatched, the box is off.

- 2026-12-28 02:22 runtime-engineer: code, tests and docs written; nothing compiled or run (blocked, needs EC2). Patch: C:/Users/lhttjdr/.cobaltite/patches/T0855.patch (whole diff of the worktree on main cee675998; not committed).
  What: parser keeps each preprocessing problem with its place (`cobaltite_parser::Problem` / `ProblemPlace`: text, file, line, column; None where no statement of the source tells, e.g. LIBRARIAN with PANVALET from outside the source); `preprocessing_problems` texts are unchanged and in the same order. Backend `graph_shared` puts them in `Unit.warnings` (kind `preprocessing`, id `check.preprocessing.problem` = the code check --json gives, text, position with file, line, column; line and column left out where place is None) and, when a unit has any, adds `PREPROCESSING-PROBLEMS=<hash>` to `read.variables` (no env variable; key_of hashes it, so a change of a problem changes the unit key; a unit without problems keeps its key). Graph::Warning line/column are Option; analyze manifest warnings and stderr follow (stderr prints file:line:column when known, else file). Graph lines unchanged: the problem's position is that of the COPIES edge to the copybook:?NAME vertex. run, check, lint, java and LSP messages unchanged (same texts and order).
  Tests: parser preprocessing_problems_have_places_hrlhlhcomp02_hrcdrhcdir93; index_cache preprocessing_problems_count_in_the_key; graph copybook_problems_are_told_with_their_code_place_and_message_hrlhlhcomp02_hrcdrhcdir27_hhbuchcomp0d, preprocessing_problem_without_a_place_has_the_file_only_hrcdrhcdir93, refused_directive_that_stops_a_copy_is_told_10_2_2_1_2. Docs: docs/ai/graph-export/{README,units}.md en, zh, ja (key list, warnings list, Copybook row, Unknown). Self-check: every doc claim has a test; refusal texts and places driven through analyze/check; zh and ja changed with en; git diff --check clean; no compile/run yet.
  EC2 (all --locked --no-fail-fast): `cargo check --workspace --tests` (0 warnings); `-p cobaltite-parser`; `-p cobaltite-backend`; `-p cobaltite-cli --bin cobaltite preprocessing_problems_count_in_the_key`; `-p cobaltite-cli --test graph`; `-p cobaltite-cli --test copybooks --test line_endings --test guide_directives --test with_data --test bad_bytes --test scan`; `-p cobaltite-rules --test manual_pages`; `-p cobaltite-lsp`; `-p cobaltite-semantics -p cobaltite-interp`; `COBALTITE_GOLDEN=full cargo test --release -p cobaltite-cli --test golden`; NIST samples `-p cobaltite-cli --test nist`. Measure: all new tests green; existing graph fixtures unchanged (expected.jsonl not touched); analyze stderr tells the problems; upper-layer reuse keys equal.
  Note: no FORMAT bump: warnings list shape unchanged (as when USR001 warnings were added in T0429); an old base reused keeps its warnings (documented). No commit (trailer when committed in the EC2 round: `Co-Authored-By: Claude Code <noreply@anthropic.com>`).
  Open: `code` is `check.preprocessing.problem`; UCB001/UCB006/UCB007 are proposals in docs/unspecified-inventory.tsv (T0367), not codes in the code yet.

- 2026-12-28 05:52 runtime-engineer: `box.sh status` says stopped; `box.sh admit` says "the box is stopped; 'up' admits the current address"; `ec2.sh t0855-graph-copybooks 'echo ok'` times out on port 22 (05:52). Cannot run the EC2 tests; PM to check/start the box (I cannot run `box.sh up`). Worktree uploaded? ec2.sh printed tree fbce2fb8 before ssh timed out, so no command ran.

- 2026-12-28 03:20 runtime-engineer: review fixes; nothing compiled or run (blocked, needs EC2). Patch renewed: C:/Users/lhttjdr/.cobaltite/patches/T0855.patch.
  1. units.md en/zh/ja example: removed `copy/missing.cpy` from `inputs`, so `warnings: []` and `variables: []` match the code.
  2. units.md en/zh/ja warnings intro: "each with the shape of the diagnostic which check --json gives ... a preprocessing problem has the line and column of its statement, which check --json leaves out."
  3. `record_problems` (cobaltite-backend/src/lib.rs) calls `inputs::variable(PREPROCESSING-PROBLEMS=<hash>)` in `index_file` (export/find `index_or_error`) and adds the hash in `index_parsed` (GUI); `graph_shared` uses the same helper inside `recorded`. New test `index_key_has_preprocessing_problems` (cli project) checks `.cobaltite/index.json` has the hash for TOTALS (missing copybook), none for MAIN, and loses it with another key when the copybook is added. Docs bullet says manifest and export/find index keep the hash alike.
  4. Old base (format 20) without PREPROCESSING-PROBLEMS: docs add a conclusion that such a unit is reused as it is and keeps its warnings; `analyze -o` writes them all.
  Extra EC2 command: `-p cobaltite-cli --test project index_key_has_preprocessing_problems` (and `--test project`).

- 2026-12-28 09:45 runtime-engineer: EC2 (box up 08:50): `cargo check --locked --workspace --tests` 0 warnings; `-p cobaltite-parser` ok; `-p cobaltite-backend` ok; `-p cobaltite-semantics -p cobaltite-interp` ok; `-p cobaltite-rules --test manual_pages` 3/3; `-p cobaltite-lsp` ok; `-p cobaltite-cli --bin cobaltite preprocessing_problems_count_in_the_key` 1/1; `-p cobaltite-cli --test graph` 69/69 (2 ignored); `--test project` 12/12; `--test copybooks --test line_endings --test guide_directives --test with_data --test bad_bytes --test scan` all ok; `COBALTITE_GOLDEN=full cargo test --release --locked --no-fail-fast -p cobaltite-cli --test golden` 3/3. Committed 094c8870b (trailer `Co-Authored-By: Claude Code <noreply@anthropic.com>`); worktree clean; ec2.md line removed; T0855 target/tmp and target/release cleaned on the box.

- 2026-12-28 09:43 pm: paused by the user; box stopped; patches as last renewed in C:/Users/lhttjdr/.cobaltite/patches/.

## Result

- crates/cobaltite-parser: `Problem`/`ProblemPlace` (text, file, line, column or None); `preprocessing_problems` texts and order unchanged; parser, copybooks, SQL INCLUDE, REPLACE and BASIS problems carry their place.
- crates/cobaltite-backend: `graph_shared` puts them in `Unit.warnings` (kind `preprocessing`, id `check.preprocessing.problem`, text, position file/line/column) and records `PREPROCESSING-PROBLEMS=<hash>` via `inputs::variable` (index_file, index_parsed, graph_shared), so the manifest and export/find index keys change with a problem; `ParseOutcome.preprocessing` and `Retained.preprocessing` carry them.
- cobaltite-graph: `Warning.line/column` are Option; analyze manifest warnings and stderr tell the problems; graph lines unchanged.
- Tests (new): parser `preprocessing_problems_have_places_hrlhlhcomp02_hrcdrhcdir93`; index_cache `preprocessing_problems_count_in_the_key`; graph `copybook_problems_are_told_with_their_code_place_and_message_hrlhlhcomp02_hrcdrhcdir27_hhbuchcomp0d`, `preprocessing_problem_without_a_place_has_the_file_only_hrcdrhcdir93`, `refused_directive_that_stops_a_copy_is_told_10_2_2_1_2`; project `index_key_has_preprocessing_problems`.
- Docs: docs/ai/graph-export/{README,units}.md en, zh, ja.
- EC2: check --workspace --tests 0 warnings; parser, backend, semantics/interp, rules manual_pages, lsp, cli index_cache unit, graph 69/69 (2 ignored), project 12/12, copybooks/line_endings/guide_directives/with_data/bad_bytes/scan all green, golden full 3/3. Commit 094c8870b in t0855-graph-copybooks.

## Review

Verdict: RETURNED (docs only; code read twice, nothing compiled, no code defect found by reading; nothing printed or written before a refusal; check/run/lint/java/LSP texts and order unchanged; UCB001/UCB006/UCB007 being no codes yet is right: they are inventory proposals, docs/unspecified-inventory.tsv header and docs/unspecified-behaviour.md say proposed codes enter the registry only after the search, and check --json gives check.preprocessing.problem for every preprocessing problem).

1. `docs/ai/graph-export/units.md:93-99` (and `docs/zh/ai/graph-export/units.md:65-70`, `docs/ja/ai/graph-export/units.md:65-70`): the manifest example still shows `copy/missing.cpy` with `sha256: null` among `inputs` while `warnings` is `[]` and `read.variables` is `[]`. That unit now has a `check.preprocessing.problem` warning (HRLHLHCOMP02) and `PREPROCESSING-PROBLEMS=<hash>` in `read.variables`, so the example contradicts the new bullets and the code in all three languages. Update the example (show the warning and the variable for the missing copybook, or drop the missing copybook from it).

2. `docs/ai/graph-export/units.md:123` (zh:89, ja:89): "each as the diagnostic which `check --json` gives for it" no longer holds for the preprocessing warning: its `position` has `line` and `column` (those of the COPY statement) where `check --json` gives only `file` and `copy`; the bullet at line 128 admits the difference. Say the shape of the `check --json` diagnostic, with the place added for preprocessing problems.

3. `docs/ai/graph-export/units.md:22-24` and the paragraph after the list ("This is the key of the export index cache"): the new `PREPROCESSING-PROBLEMS` bullet holds for the manifest key (`graph_shared`, `crates/cobaltite-backend/src/lib.rs:395`), not for the export/find index key: `index_or_error`/`index_file` (`crates/cobaltite-backend/src/lib.rs:614-627`) take their `ReadInputs` from `parse_file` and never add the variable, so `.cobaltite/index.json` keys of units with preprocessing problems differ from the manifest keys and do not carry the hash. Either record the fingerprint there too (with a test) or scope the bullet to the manifest key in en, zh and ja.

### Second look (renewed patch, 24 files)

Verdict: PASS (by reading; nothing compiled).
1. Example manifest in en/zh/ja dropped `copy/missing.cpy`, so `warnings: []` and `variables: []` match the code.
2. `warnings` intro now says "with the shape of the diagnostic", with `line`/`column` added for preprocessing; accurate.
3. `record_problems` (`crates/cobaltite-backend/src/lib.rs:527`) calls `inputs::variable` inside the `recorded` closure of `graph_shared` and `index_file` (via `index_or_error`), so manifest and export/find index keys carry `PREPROCESSING-PROBLEMS=<hash>`; `index_parsed` (GUI/LSP) pushes the same hash onto `retained.read_for_classes` and sorts, so it matches the others for that path too. The new test `index_key_has_preprocessing_problems` in `apps/cobaltite-cli/tests/project.rs` reaches the export cache: fixture TOTALS.cbl has COPY GONE missing (one variable for TOTALS, none for MAIN), then writes copy/GONE.cpy (same folders/extensions, so found) and checks the variable is gone and the key differs; helpers and JSON paths match `Kept::save`.
4. Old-base paragraph is in en, zh, ja and matches the code (a base entry without the variable is reused).
Checked again for the edit: no stolen `#[test]` (new test appended after `project_option_names_its_commands`), no unused imports, CJK spacing fine.
Note (not a bug): `index_parsed` duplicates the push and sort of `record_problems` instead of calling a shared helper that takes a `Vec<String>`; harmless.
