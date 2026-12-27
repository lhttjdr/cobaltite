---
id: T0855
title: Graph JSON tells why a copybook was not found or was refused
state: review
priority: high
owner: runtime-engineer
size: S
estimate_h: 0.6
actual_min: 57
progress: 85
depends: [T0850]
updated: 2026-12-28 02:30
claims: [graph JSON export (crates/cobaltite-graph, preprocessing problems into it), docs of the graph JSON (en, zh, ja)]
branch: t0855-graph-copybooks
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0855-graph-copybooks
---

## Brief

`cobaltite analyze … -o graph` shows a missing or refused copybook only as `copybook:?NAME`, without the reason, as the backend passes no preprocessing problems to the graph. The indexer reads this JSON: a refusal (such as UCB001, UCB006, UCB007) must be told there with code, message, file and line, and count in the incremental key as it does now. Source: tasks/T0850-mf-directives-mf-file.md, "Third review", point 3. Update docs of the JSON (en, zh, ja).

## Time

- 2026-12-28 01:25 → 02:22 runtime-engineer (57 min)

## Log

- 2026-12-27 pm: created from the third review of T0850.

- 2026-12-28 01:25 pm: batch 290, code first; dispatched, the box is off.

- 2026-12-28 02:22 runtime-engineer: code, tests and docs written; nothing compiled or run (blocked, needs EC2). Patch: C:/Users/lhttjdr/.cobaltite/patches/T0855.patch (whole diff of the worktree on main cee675998; not committed).
  What: parser keeps each preprocessing problem with its place (`cobaltite_parser::Problem` / `ProblemPlace`: text, file, line, column; None where no statement of the source tells, e.g. LIBRARIAN with PANVALET from outside the source); `preprocessing_problems` texts are unchanged and in the same order. Backend `graph_shared` puts them in `Unit.warnings` (kind `preprocessing`, id `check.preprocessing.problem` = the code check --json gives, text, position with file, line, column; line and column left out where place is None) and, when a unit has any, adds `PREPROCESSING-PROBLEMS=<hash>` to `read.variables` (no env variable; key_of hashes it, so a change of a problem changes the unit key; a unit without problems keeps its key). Graph::Warning line/column are Option; analyze manifest warnings and stderr follow (stderr prints file:line:column when known, else file). Graph lines unchanged: the problem's position is that of the COPIES edge to the copybook:?NAME vertex. run, check, lint, java and LSP messages unchanged (same texts and order).
  Tests: parser preprocessing_problems_have_places_hrlhlhcomp02_hrcdrhcdir93; index_cache preprocessing_problems_count_in_the_key; graph copybook_problems_are_told_with_their_code_place_and_message_hrlhlhcomp02_hrcdrhcdir27_hhbuchcomp0d, preprocessing_problem_without_a_place_has_the_file_only_hrcdrhcdir93, refused_directive_that_stops_a_copy_is_told_10_2_2_1_2. Docs: docs/ai/graph-export/{README,units}.md en, zh, ja (key list, warnings list, Copybook row, Unknown). Self-check: every doc claim has a test; refusal texts and places driven through analyze/check; zh and ja changed with en; git diff --check clean; no compile/run yet.
  EC2 (all --locked --no-fail-fast): `cargo check --workspace --tests` (0 warnings); `-p cobaltite-parser`; `-p cobaltite-backend`; `-p cobaltite-cli --bin cobaltite preprocessing_problems_count_in_the_key`; `-p cobaltite-cli --test graph`; `-p cobaltite-cli --test copybooks --test line_endings --test guide_directives --test with_data --test bad_bytes --test scan`; `-p cobaltite-rules --test manual_pages`; `-p cobaltite-lsp`; `-p cobaltite-semantics -p cobaltite-interp`; `COBALTITE_GOLDEN=full cargo test --release -p cobaltite-cli --test golden`; NIST samples `-p cobaltite-cli --test nist`. Measure: all new tests green; existing graph fixtures unchanged (expected.jsonl not touched); analyze stderr tells the problems; upper-layer reuse keys equal.
  Note: no FORMAT bump: warnings list shape unchanged (as when USR001 warnings were added in T0429); an old base reused keeps its warnings (documented). No commit (trailer when committed in the EC2 round: `Co-Authored-By: Claude Code <noreply@anthropic.com>`).
  Open: `code` is `check.preprocessing.problem`; UCB001/UCB006/UCB007 are proposals in docs/unspecified-inventory.tsv (T0367), not codes in the code yet.

## Result
