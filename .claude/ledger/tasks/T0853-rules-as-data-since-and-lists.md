---
id: T0853
title: Rules as data - `since` in the rule files; lists of DIALECT, ACU, RM, NORM and MS as data
short: 按版本的规则
state: ready-to-merge
worktree: ../koopa-rs-t0853-rules-since
branch: t0853-rules-since
priority: high
owner: runtime-engineer
size: M
estimate_h: 2.0
actual_min: 37
progress: 100
started: 2026-12-29 00:01
commits: [26fb67476, a7525441f, f00c13e53]
updated: 2026-12-29 00:38
depends: [T0690]
---

## Brief

Steps 3 and 4 of tasks/done/T0688-rules-as-data-design.md, section 6, left open by T0689: `since` in rules/*.toml with `with_syntax` and STORAGE_CHECKED; the lists as data. Decisions and tests wanted for `since."level N"`: tasks/done/T0689-rules-as-data-dialect-lists.md, reviews of 2026-12-26. The reader of T0690 step 1 (`Since`, `later` in directive_files.rs) can be used. After T0690, as both change options.rs. No behaviour changes: proved by options::dump.

## Time

- 2026-12-29 00:01 → 00:38 runtime-engineer (37 min)

## Log

- 2026-12-27 18:40 pm: created; found missing by the author of T0690.
- 2026-12-29 00:08 runtime-engineer: baseline: the dump also covers what the grammars read of each DIALECT; written from the old code, 26 rows added, all others identical; hashes.tsv sha256 8dce5d8a. progress 10 (baseline of baseline, step 3, step 4, docs).
- 2026-12-29 00:38 runtime-engineer: steps 3 and 4 done, tested and committed. progress 100.
- 2026-12-29 00:42 rules-reviewer: PASS (26fb67476, a7525441f, f00c13e53; read, not run). All lists equal the removed constants item for item, by script. Same commit: (1) docs/evidence/micro-focus.md:1369 (ja 1369, zh 1368) still names `MF_DIALECTS` and `DIALECT_DELTAS` of options.rs; (2) `DIALECTS` of options/dump.rs lacks ISO2000, whose list only the grammars read; (3) the reader takes a book before `each-dialect-from` with neither `[[list]]` nor `[[untold]]` for MF or ANS85, and the settings then take the last list silently.

## Result

- 26fb67476: baseline, 26 rows of the options dump on what the grammars read of each DIALECT, written from the old code. The table is unchanged by the two commits after it.
- a7525441f (step 3): `since` in the built-in rule files (`vendor`, `[since."..."]`; `src/file.rs`), used by `with_syntax`; `checked = { storage = "pages" }` in releases/*.toml in place of STORAGE_CHECKED. `Since` and `later` are in `src/releases.rs`.
- f00c13e53 (step 4): `directive-sets/MF.toml`, read by `src/directive_sets.rs`; the constants and the two enums of books in `options/mf.rs` are gone.
- Not as in the design: the folder is `directive-sets/`, not `directives/MF-dialects.toml`, as build.rs reads every file of `directives` as a file of directives.
- Tests on the pool: step 3 1124 passed, step 4 1695 passed (rules, grammars, project, semantics and backend with COBALTITE_GOLDEN=full; IR; selected test files of parser, interp, cli and java), 0 failed; `cargo check --workspace --tests` without warnings for both. Not run: golden of the CLI, NIST, Oracle.
- Start time: `run --dialect MF` of an empty program is 0.43 s with step 3 and with step 4 (dev build, 100 runs each).

### Notes for others

- `Rules::known`, so `cobaltite rules`, shows the value of the last release at older versions too, as before.
- `with_syntax` does not adjust a rule file whose own `syntax` is that version already, as before.
- `since` in files of users is refused (step 13 of the design).
- The alias BS2000OFFLOAD, which only the grammars take, is still in `options/mf.rs`.
