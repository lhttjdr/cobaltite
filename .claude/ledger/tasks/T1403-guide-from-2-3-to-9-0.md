---
id: T1403
title: "Guide: a program of Micro Focus 2.3 Update 2 moves to 9.0: what is different"
short: "指南：程序从 Micro Focus 2.3 搬到 9.0，哪些地方不同"
state: running
updated: 2027-01-01 13:39
priority: high
size: S
estimate_h: 3
owner: docs-writer
depends: [T1402]
after: []
claims:
  - docs/using/from-2-3-to-9-0.md
  - docs/zh/using/from-2-3-to-9-0.md
  - docs/ja/using/from-2-3-to-9-0.md
  - docs/README.md
  - docs/zh/README.md
  - docs/ja/README.md
  - apps/cobaltite-cli/tests/guide_from_2_3_to_9_0.rs
kind: code
batch: -
phases: [study, design, code, unit]
sprint: 2027-01-01
---

## Brief

- List 2 of studies/T1401.md with tested examples, en, zh, ja. Three change results without a word: FASTINIT, INITIALIZE with DEPENDING ON, DISPLAY of signed numbers in dialects of the mainframe. Not shown at all: the default of OPTIMIZECURSORS, COBCH0649.

## Log
- 2027-01-01 13:31 → (open) docs-writer: worktree t1403 from main (d1495b61d8); T1402 not in main yet, so 9.0 commands without --rules MF in the guide need the tree with T1402 (batch311) to run the guide test.
- 2027-01-01 13:37 docs-writer: page docs/using/from-2-3-to-9-0.md with zh and ja (same 47 fenced blocks), the three README indexes, and `apps/cobaltite-cli/tests/guide_from_2_3_to_9_0.rs`. Local checks: `local-run.sh docs` 11/11 passed (design_cases 5, docs_contents 3, manual_pages 3); all fenced blocks identical in en/zh/ja; each block's command and the inline table programs tried with the built `target/debug/cobaltite` (Dec 31; 9.0 with `--rules MF` as main lacks T1402), all outputs, messages and files as the page says; `precheck.py text main` clean; rustfmt parses the test. Commit 261c0e9b7b in t1403.
- 2027-01-01 13:39 docs-writer: blocked on the pool for the guide test itself: `cargo test -p cobaltite-cli --test guide_from_2_3_to_9_0` was not compiled or run here (pool down; 8 GB free on /home so local-run check routes to the pool), and the test uses `--dialect MF:VC-9.0` without `--rules MF`, which needs T1402 (batch311; not in main at 13:39). All other checks are done.

## Where it stands
- Committed: 261c0e9b7b on t1403 (clean tree).
- Done: page en/zh/ja, README indexes, guide test; local docs tests 11/11, precheck text clean.
- Next: on the pool, on a tree with T1402 (batch311 or main after T1402 merges), run `cargo test --locked -p cobaltite-cli --test guide_from_2_3_to_9_0` and `tools/dev/precheck.sh <base>`; then review.
- Blocked: pool down; T1402 not in main yet.

## Time
- 2027-01-01 13:31 → 2027-01-01 13:39 docs-writer (8 min)

## Result
Page `docs/using/from-2-3-to-9-0.md` (zh, ja) and `apps/cobaltite-cli/tests/guide_from_2_3_to_9_0.rs` in commit 261c0e9b7b on t1403; README indexes updated. The page covers the three results which change without a message (FASTINIT, INITIALIZE with OCCURS DEPENDING ON, DISPLAY with DISPSIGN of a mainframe dialect), reserved words, removed directives and renamed values, ASSIGN TO a word declared nowhere, SSRANGE without a value, __unix/__windows/__native, the rows of P64/RETURN-CODE, the status of a run, COMP-5 to characters, RECORD DELIMITER and ODOSLIDE, what Cobaltite does not show (OPTIMIZECURSORS, COBCH0649, COBCH1888), and releases 8.0/9.0/10.0. The guide test runs each fenced program and command at MF:VC-2.3-U2 and MF:VC-9.0 (run; compile when clang, Java translation), tries the remedies and table rows, and names every cited page ID.
Tests: local `local-run.sh docs`: design_cases 5, docs_contents 3, manual_pages 3, all passed. `precheck.py text main` clean. Not run yet: the guide test in cargo (needs the pool and a tree with T1402), full precheck.
Affected: none; docs and a new test only.
Open: pool run of the guide test and precheck on the tree with T1402; review.
Needs: pool machine when machines return; T1402 merged into the tree before the test runs (batch311 has it).
Details: this task file.

## Notes for others
- T1393 claims `apps/cobaltite-cli/` broadly; this task adds one new file, `apps/cobaltite-cli/tests/guide_from_2_3_to_9_0.rs`, and touches none of its files.
- The guide test uses `--dialect MF:VC-9.0` without `--rules MF` (T1402): it is red on a tree without T1402. Run it on batch311 or on main after T1402 merges.
- For the pool: the command is `cargo test --locked --no-fail-fast -p cobaltite-cli --test guide_from_2_3_to_9_0`; compiled parity (FAST/DEP) is skipped when native::options() finds no clang, Java translation runs without javac.
- The inline COBOL strings in the guide test name page IDs in its header comment; no compatibility table changed (support unchanged).
